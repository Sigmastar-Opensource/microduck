#!/bin/sh
# Shared by the D2 entry points; D is the deployment package directory.

d2_prepare() {
    . "$D/scripts/alsa-env.sh"
    export ORT_DYLIB_PATH="$D/lib/libonnxruntime.so"
    export SGS_MI_LIB_DIR="$D/lib/mi"
    # Keep the D2 voice stable unless an operator supplies another seed.
    : "${DUCK_VOICE_SEED:=42}"
    export DUCK_VOICE_SEED
    D2_PARAMS="$D/etc/robotd.toml"

    # Query the existing Rust TOML parser; an empty bank means audio is disabled.
    # The probe itself briefly appears in `pidof robotd`, so ignore its PID by
    # recognizing the audio-bank subcommand in /proc/PID/cmdline.
    D2_BANK=$("$D/bin/robotd" --params "$D2_PARAMS" audio-bank) || exit 1
    for d2_arg in "$@"; do
        case "$d2_arg" in --read-only|--commissioning) D2_BANK= ;; esac
    done
    if [ -n "$D2_BANK" ]; then
        d2_running_audio=false
        for d2_pid in $(pidof robotd 2>/dev/null || true); do
            d2_cmdline=$(tr '\000' ' ' <"/proc/$d2_pid/cmdline" 2>/dev/null || true)
            case "$d2_cmdline" in
                *" audio-bank"*) ;;
                *) d2_running_audio=true ;;
            esac
        done
        if [ "$d2_running_audio" = true ] || pidof aplay arecord >/dev/null 2>&1; then
            echo "D2: stop robotd/aplay/arecord before initializing audio" >&2
            exit 1
        fi
        sh "$D/scripts/audio-init.sh" "$D/etc/audio-mixer.tsv" >>"$D/audio-init.log" 2>&1 \
            || echo "D2: audio initialization failed; see $D/audio-init.log" >&2
        "$D/bin/sounds" ensure-bank --dir "$D2_BANK" --seed "$DUCK_VOICE_SEED" >>"$D/audio-init.log" 2>&1 \
            || echo "D2: voice-bank generation failed; see $D/audio-init.log" >&2
    fi

    mkdir -p /run
    if [ -e /etc/group ] && ! grep -q '^robot:' /etc/group; then
        echo 'robot:x:1000:' >> /etc/group
    fi
}
