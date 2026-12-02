# Voice control

`duck-kws` is the D2 voice client of `robotd`. This page describes session timing,
action routing and audio modes. See the package README for operating instructions.
[English usage guide](../../duck-kws/README.md) · [中文使用指南](../../duck-kws/README_CN.md)

## Sessions

The default wake word is **小鸭**. Idle recognition never executes an ordinary
command. A wake opens a pending prompt state; the first valid command executes one
behavior, after which another wake is required. There is no ordinary action queue.
Negation, quotations and full-sentence semantics are deliberately outside this
keyword interface.

Before prompting, wait for **500 ms** of quiet audio so the encoder chunk and
lookahead can finish a following command. Ongoing speech never forces a cue. If
no command or pause arrives within the configured command window after the wake,
the pending session expires silently. A wake and following command decoded before
the cue execute directly. Otherwise, the process plays a short cue and opens the
**5000 ms** command window after playback, speaker tail suppression and draining
contaminated capture packets. Observation mode uses the same pause before opening
the window, without playing a cue. A repeated wake in an open window extends it
without another cue. Timeout is silent.

Session deadlines use audio positions, not inference receipt time. The recognised
watermark excludes encoder lookahead, so in-window audio is drained before expiry.
Audio loss increments the recognition generation and invalidates the session.
Switching sessions clears keyword history without discarding acoustic continuity;
playback contamination and capture discontinuities reset the full acoustic stream.

Stop/cancel can act without another wake while a session, behavior or audio mode is
active. Cancellation invalidates the executor epoch, discards stale completions and
requests `robot.stop`. A cancelled job cannot restore its previous interaction mode.
Echo and music remain active until stopped and do not expire with the original
command window.

## Execution

The microphone and inference path never wait for a body action or player. A single
worker accepts bounded work; it checks cancellation and updater activity before
state changes. JSON events use a bounded output queue so a blocked consumer stops
the voice service rather than blocking inference or a cleanup animation.

All robot traffic uses existing JSON-RPC routes, with an API-version hello and
bounded reads/writes. A refusal is reported. A lost response after a write is
ambiguous, so one-shot actions and posture toggles are never retried automatically.
The public `duck-ipc-proto` contract is unchanged.

Before movement, inspect policies, HOME and posture using the common state stream
available in simulation and on the real board. Enable the existing policy when
appropriate; robotd owns backend-specific bus and sensor readiness checks and the
final readiness verdict. A cold stand uses `robot.init`, whereas
a seated duck rises through `sit_toggle`. A sit result reports `sit_mode_entered`:
the daemon's seated latch does not prove physical settling.

Body skills must be listed in `robot.skills`. After acceptance, observe their
policy label, including an unwind phase, and their return to walking/standing before
reporting completion. Failure to observe a start or a final state is an error,
not successful execution. Custom skills use the same path.

Nod and shake use existing silent `emotion_silent_yes`/`emotion_silent_no` expressions through
the published expression catalog; observe their request ID and status, and cancel
that request on interruption. Tilt uses `robot.head` at about 25 Hz, with a bounded
model-checked roll amplitude. A step uses low-speed `robot.move` for a configured
duration; it promises neither an exact footstep nor a measured distance.

For tilt/step, launch an independent monitor before sending a nonzero intent. It
holds its own robot connection and resets head and velocity on heartbeat EOF or a
500 ms heartbeat timeout. Normal completion also clears intents directly and waits
for monitor cleanup before accepting another animation. The monitor handles
SIGINT/SIGTERM. This covers parent death/stall while robotd remains reachable; it
cannot promise cleanup if robotd or the whole process group is forcibly killed.

`robot.stop` zeros velocity, not torque or arbitrary scripted skills. Cancelling a
front roll stops voice work but may leave the daemon's body skill running. New body
requests are refused while the robot reports busy. A lost robot connection is
reported, never treated as successful cancellation.

Voice and web clients use existing robotd interfaces and can be used together.

## Capture and playback

One native 16 kHz S16_LE stereo `arecord` stream supplies right-channel Mic3R PCM.
The bounded queue holds eight 20 ms packets. Overflow invalidates stale work rather
than joining audio across a gap; generation validation occurs after inference and
before dispatch. A stalled capture invalidates the session and eventually exits.
SIGINT/SIGTERM stop capture and cancel worker activity.

The reader stamps speaker activity onto each packet, including activity that starts
while a read is in progress. Ordinary keywords from these packets are suppressed;
control words remain available during replay. A clean transition resets contaminated
model state. Speaker tail duration, self-trigger rate and playback-time stop-word
recognition require board calibration; this is not acoustic echo cancellation.

The voice client reuses the generated chirp/greet/coo/inquire WAV bank and owns the
`aplay` process. It observes actual process completion, imposes a duration bound and
kills/reaps playback on cancellation. A writer thread prevents a full audio pipe from
blocking cancellation. Wake cues are generated in memory.

Every keyword match is logged to stderr through the `duck_kws::keyword` tracing
target before session filtering. The record includes the keyword, whether it is the
wake word, recognition generation, audio sample offset, audio time, final token
posterior, session ID and current session mode. This includes matches suppressed
because they came from speaker playback or were outside the current session; JSON
session events remain on stdout for machine consumers. Separate diagnostics identify
speaker suppression, missing action bindings, session filtering and executor queue
rejection, so a keyword match is distinguishable from a dispatched command.

Echo buffers a bounded utterance in memory, segments it by RMS and silence, and
plays a linearly interpolated pitch shift. Pitch and duration change together.
Control words cancel before completed utterances are submitted for playback.
Music retains up to eight seconds of 20 ms RMS envelopes and uses normalised
correlation to choose an intentionally simple response to configured question
keywords: chirp, coo, greet or inquire. These are interaction heuristics, not claims
about musical genre or emotion accuracy. Neither mode records audio to disk.

## Deployment and evidence

Models and pinyin assets live under `/customer/microduck/policies/kws`; configuration
is `/customer/microduck/etc/kws.toml`. On first model open, `sgs-mi` loads the bundled MI runtime.
See [the runtime-loading details](../../sgs-mi/README.md).
Packaging ships `kws.toml.default` and preserves an existing configuration in the
staging output directory. The archive also contains an active `etc/kws.toml`;
copying it over a board's installation replaces the board's configuration. Follow
[the D2 refresh instructions](../../3rdparty/README.md) to preserve board tuning.
Both deployment entry points launch `duck-kws` and `duck-remote` by default.

Host tests cover token coverage, session timing/generation, continuous speech across
the prompt delay, draining contaminated packets after prompt completion, bounded
buffering, ambiguous RPC writes, observed skill completion/cancellation, and monitor
EOF/stall cleanup against a local fake daemon. Real IPU inference, recognition quality,
long-running model coexistence and action calibration still require D2 validation.
The service is not deployed to a robot merely by building a package.
