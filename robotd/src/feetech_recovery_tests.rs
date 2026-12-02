//! Exercise the real policy/control loop, including writes on missing reads.
use super::*;
use duck_control::io::{IoError, Result, Sensors};
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct Trace {
    pub(super) writes: Vec<(u32, [f64; NUM_JOINTS])>,
    pub(super) torque: Vec<bool>,
}

pub(super) struct RecoveryIo {
    pub(super) sensors: Sensors,
    pub(super) dropping: Arc<AtomicBool>,
    pub(super) fail_write: Arc<AtomicBool>,
    pub(super) trace: Arc<Mutex<Trace>>,
    pub(super) missing: u32,
}

impl RobotIo for RecoveryIo {
    fn reboot(&mut self, _id: u8) -> duck_control::io::Result<()> {
        Err(duck_control::io::IoError::Simulated)
    }
    fn read(&mut self) -> Result<Sensors> {
        if self.dropping.load(Ordering::Relaxed) {
            self.missing += 1;
            Err(IoError::Simulated)
        } else {
            self.missing = 0;
            Ok(self.sensors)
        }
    }
    fn write(&mut self, target: &duck_control::JointTargets) -> Result<()> {
        if self.fail_write.swap(false, Ordering::Relaxed) {
            return Err(IoError::Simulated);
        }
        self.trace
            .lock()
            .unwrap()
            .writes
            .push((self.missing, target.positions));
        Ok(())
    }
    fn last_commanded_positions(&self) -> Option<[f64; NUM_JOINTS]> {
        let trace = self.trace.lock().unwrap();
        if trace.torque.last() != Some(&true) {
            return None;
        }
        trace.writes.last().map(|(_, target)| *target)
    }
    fn set_gain(&mut self, _: u16) -> Result<()> {
        Ok(())
    }
    fn set_torque(&mut self, on: bool) -> Result<()> {
        self.trace.lock().unwrap().torque.push(on);
        Ok(())
    }
    fn imu_ready(&self) -> bool {
        true
    }
    fn feetech_diagnostics(&self) -> Option<duck_control::feetech::FeetechDiagnostics> {
        use duck_control::feetech::FeetechDiagnostics;
        // This fake starts with all motors off unless its trace explicitly
        // seeds a pre-existing powered state (daemon restart coverage).
        let torque = Some(
            self.trace
                .lock()
                .unwrap()
                .torque
                .last()
                .copied()
                .unwrap_or(false),
        );
        Some(FeetechDiagnostics {
            backend: "fake_feetech",
            read_timing_revision: "test",
            motion_enabled: true,
            calibration_complete: true,
            imu_mount_verified: true,
            torque_enabled: torque == Some(true),
            torque_state_confirmed: torque,
            gain_mode: "test",
            velocity_source: "test",
            velocity_rad_s_per_count: None,
            current_available: false,
            sample_age_ms: Some(0),
            imu_ready: true,
            imu_sequence: None,
            imu_age_ms: Some(0),
            imu_age_upper_bound_ms: Some(0),
            imu_status: None,
            command_clamps_total: 0,
            partial_samples_total: 0,
            all_joints_fresh: self.missing == 0,
            stale_joint_ids: vec![],
            held_joint_ids: vec![],
            joints: vec![],
            sync: Default::default(),
            telemetry: Default::default(),
            hd1910: duck_control::hd1910::State::default().diagnostics(),
        })
    }
    fn slow_sensors(&mut self) -> Result<duck_control::SlowSensors> {
        Ok(duck_control::SlowSensors {
            volts: 7.3,
            temps_c: [35.0; NUM_JOINTS],
        })
    }
    fn feetech_snapshot(&self) -> Option<duck_control::feetech_snapshot::Snapshot> {
        use duck_control::feetech_snapshot as raw;
        // This fake has no joint/register payload; publish exactly its existing
        // diagnostic facts through the new read-only hand-off.
        let d = self.feetech_diagnostics().unwrap();
        let metadata = Arc::new(raw::Metadata {
            backend: d.backend,
            read_timing_revision: d.read_timing_revision,
            motion_enabled: d.motion_enabled,
            calibration_complete: d.calibration_complete,
            imu_mount_verified: d.imu_mount_verified,
            velocity_source: d.velocity_source,
            velocity_rad_s_per_count: d.velocity_rad_s_per_count,
            current_available: d.current_available,
            joints: Vec::new(),
        });
        Some(raw::Snapshot {
            metadata: metadata.clone(),
            dynamic: raw::Dynamic {
                torque_enabled: d.torque_enabled,
                torque_state_confirmed: d.torque_state_confirmed,
                gain_mode: d.gain_mode,
                sample_age_ms: d.sample_age_ms,
                imu_ready: d.imu_ready,
                imu_sequence: d.imu_sequence,
                imu_age_ms: d.imu_age_ms,
                imu_age_upper_bound_ms: d.imu_age_upper_bound_ms,
                imu_status: d.imu_status,
                command_clamps_total: d.command_clamps_total,
                partial_samples_total: d.partial_samples_total,
                all_joints_fresh: d.all_joints_fresh,
                stale_joint_ids: Default::default(),
                held_joint_ids: Default::default(),
                joints: raw::JointSamples {
                    samples: Default::default(),
                    metadata,
                },
                sync: d.sync,
                telemetry: d.telemetry,
                hd1910: raw::HdState {
                    temporary_gains_applied: d.hd1910.temporary_gains_applied,
                    restore_pending: d.hd1910.restore_pending,
                },
            },
            hd1910: d.hd1910,
        })
    }
}

pub(super) fn bus_status(state: &RobotState) -> Option<serde_json::Value> {
    state
        .raw
        .latest
        .load_full()?
        .bus
        .as_ref()
        .map(raw_stream::Bus::report)
}

pub(super) async fn until(predicate: impl Fn() -> bool) {
    tokio::time::timeout(Duration::from_secs(8), async {
        while !predicate() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    })
    .await
    .expect("control-loop condition timed out");
}

/// Cancelling a request before the control tick must cancel the request too,
/// rather than turning Start into a queued Walk launch.
#[test]
fn home_lb_pending_request_is_cancelled_by_start_home_disable_and_relax() {
    let params: Params =
        toml::from_str(include_str!("../../packaging/robotd-profile.toml")).unwrap();
    let state = RobotState::new(&params, Path::new("/tmp/home-lb-unused.toml"), false, false);
    state.homed.store(true, Ordering::Relaxed);
    state
        .home_start
        .store(Some(Arc::new(home_start::Guard::default().observe(
            Instant::now(),
            Some(&Sensors::default()),
            &duck_control::deployment::home(),
            home_start::Conditions {
                home_phase: true,
                all_joints_fresh: true,
                imu_ready: true,
                torque_confirmed: true,
            },
        ))));
    let intents = Intents::new();
    for cancel in 0..4 {
        let accepted: proto::IntentResult = dispatch(
            &state,
            &intents,
            proto::Id::Number(1),
            &proto::Call::RobotDo(proto::DoParams {
                skill: "stand_test".into(),
            }),
        )
        .result_as()
        .unwrap();
        assert!(accepted.accepted);
        assert!(!intents.enabled());
        assert!(intents.home_skill_pending());
        match cancel {
            0 => {
                let result: proto::IntentResult = dispatch(
                    &state,
                    &intents,
                    proto::Id::Number(2),
                    &proto::Call::RobotEnable(proto::EnableParams {
                        on: false,
                        toggle: true,
                    }),
                )
                .result_as()
                .unwrap();
                assert!(result.accepted);
            }
            1 => intents.request_init(),
            2 => intents.set_enabled(false),
            _ => intents.request_relax(),
        }
        assert_eq!(intents.take_home_skill(), None);
        assert!(!intents.enabled());
        intents.take_power_request();
    }
    intents.request_home_skill(1);
    assert_eq!(intents.take_home_skill().map(|r| r.index), Some(1));
    assert_eq!(
        intents.take_home_skill(),
        None,
        "one request runs only once"
    );
}

/// Repeated explicit HOME keeps supporting goals even if the knees remain sagged.
#[tokio::test]
async fn powered_home_reentry_keeps_goals_when_knees_sag() {
    let mut params = Params::default();
    params.bus.protocol = params::BusProtocol::Feetech;
    params.policy.enabled = false;
    params.safety.limp_fall = false;
    params.audio.enabled = false;
    let home = duck_control::deployment::home();
    let mut sagged = home;
    sagged[3] += 4.6_f64.to_radians();
    sagged[13] -= 5.5_f64.to_radians();
    let mut sample = Sensors {
        positions: sagged,
        ..Default::default()
    };
    sample.imu.gravity = [0.0, 0.0, -1.0];
    let trace = Arc::new(Mutex::new(Trace::default()));
    let state = Arc::new(RobotState::new(
        &params,
        Path::new("/tmp/home-reentry.toml"),
        false,
        false,
    ));
    let intents = Arc::new(Intents::new());
    let task = tokio::spawn(control_loop(
        RecoveryIo {
            sensors: sample,
            dropping: Arc::new(AtomicBool::new(false)),
            fail_write: Arc::new(AtomicBool::new(false)),
            trace: trace.clone(),
            missing: 0,
        },
        state.clone(),
        intents.clone(),
        params,
        PathBuf::from("/tmp/home-reentry.toml"),
        Duration::from_millis(5),
        Arc::new(|| {}),
    ));
    until(|| state.ticks.load(Ordering::Relaxed) >= 5).await;
    let first = trace.lock().unwrap().writes.len();
    intents.request_init();
    until(|| state.homed.load(Ordering::Relaxed)).await;
    // First torque-on still starts from the measured pose.
    let first_goal = trace.lock().unwrap().writes[first].1;
    for j in [3, 13] {
        assert!((first_goal[j] - sagged[j]).abs() < 0.2_f64.to_radians());
    }
    assert_eq!(trace.lock().unwrap().torque, vec![true]);
    assert!(!state.home_start.load_full().unwrap().ready);
    for _ in 0..3 {
        let before = trace.lock().unwrap().writes.len();
        let reply = dispatch(
            &state,
            &intents,
            proto::Id::Number(1),
            &proto::Call::RobotInit,
        );
        assert!(reply.result_as::<proto::IntentResult>().unwrap().accepted);
        until(|| trace.lock().unwrap().writes.len() >= before + 8).await;
        for (_, goal) in &trace.lock().unwrap().writes[before..] {
            for j in [3, 13] {
                assert_eq!(goal[j], home[j], "HOME must not retreat to the sagged knee");
            }
        }
        assert!(!intents.enabled(), "explicit HOME never enables a policy");
    }
    assert_eq!(
        trace.lock().unwrap().torque,
        vec![true],
        "HOME reentry never toggles torque"
    );
    state.shutdown.store(true, Ordering::Relaxed);
    task.await.unwrap();
}
