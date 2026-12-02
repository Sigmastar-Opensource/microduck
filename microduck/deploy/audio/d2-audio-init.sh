#!/bin/sh
# SSC029D(D2): RDMA -> I2S0 -> AIC3104 line outputs; Mic3R -> right ADC -> WDMA.
# Run with audio applications stopped. I2C, pinmux and clocks belong in the BSP.
set -eu

fail() {
    echo "audio-init: $*" >&2
    exit 1
}

check_only=false
if [ "${1:-}" = "--check" ]; then
    check_only=true
    shift
fi
[ "$#" -eq 1 ] || fail "usage: $0 [--check] <audio-mixer.tsv>"
config=$1
[ -r "$config" ] || fail "cannot read configuration: $config"

# Normalize comments/blank lines and check the entire file before changing the mixer.
# Configuration is data, never sourced as shell code.
settings=$(awk '
BEGIN { FS = "\t" }
/^[[:space:]]*#/ || /^[[:space:]]*$/ { next }
{
    if (NF != 2 || $1 == "" || $2 == "" || $1 == "Line Playback Switch" || seen[$1]++) {
        print "audio-init: invalid or duplicate entry at line " FNR > "/dev/stderr"
        bad = 1
    } else {
        print $0
        count++
    }
}
END { exit (bad || !count) ? 1 : 0 }
' "$config") || fail "invalid mixer configuration"

if "$check_only"; then
    echo "audio-init: configuration valid: $config"
    exit 0
fi

package_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
[ -r "$package_root/scripts/alsa-env.sh" ] || fail "package ALSA environment is missing"
# Load the same package paths for manual runs and for startup.
D=$package_root
. "$D/scripts/alsa-env.sh" || fail "cannot load package ALSA environment"
amixer="$D/bin/amixer"
[ -x "$amixer" ] || fail "packaged amixer is missing: $amixer"
[ -r "$D/lib/libasound.so.2" ] || fail "packaged libasound.so.2 is missing"
[ -r "$ALSA_CONFIG_PATH" ] || fail "packaged ALSA configuration is missing: $ALSA_CONFIG_PATH"
i=0
while [ "$i" -lt 15 ]; do
    [ -e /dev/snd/controlC0 ] && break
    i=$((i + 1))
    sleep 1
done
[ -e /dev/snd/controlC0 ] || fail "card 0 did not appear within 15 seconds"

# Raw controls avoid loading the BSP simple mixer / AMP_CTL.
controls=$("$amixer" -c 0 controls) || fail "cannot enumerate card 0 controls"
require_control() {
    case "$controls" in
        *"name='$1'"*) ;;
        *) fail "required card 0 control is missing: $1" ;;
    esac
}
require_control 'Line Playback Switch'
tab=$(printf '\t')
while IFS="$tab" read -r control value; do
    require_control "$control"
done <<SETTINGS
$settings
SETTINGS

set_control() {
    "$amixer" -q -c 0 cset "name='$1'" "$2" || fail "cannot set $1 to $2"
}
set_control 'Line Playback Switch' off,off
while IFS="$tab" read -r control value; do
    set_control "$control" "$value"
done <<SETTINGS
$settings
SETTINGS
set_control 'Line Playback Switch' on,on

echo "audio-init: applied $config; verify codec I2C and clocks during PCM playback/capture"
