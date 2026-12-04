#!/bin/sh
# 板端「实物」启动：robotd 走真实舵机总线。
set -eu
D=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
. "$D/scripts/d2-common.sh"
d2_prepare "$@"

# Start the D2 Wi-Fi provisioning service before the robot daemons.
umask 077
mkdir -p /run
ifconfig lo up

if ! pidof configd >/dev/null 2>&1; then
    if pidof Sstar_iot_supplicant >/dev/null 2>&1; then
        echo 'D2: stop the standalone Sstar_iot_supplicant before starting configd' >&2
        exit 1
    fi
    if ! pidof Sstar_iot_supplicant >/dev/null 2>&1; then
        driver=/sys/bus/platform/drivers/sstar_sdmmc
        device=1f008400.sstar_sdmmc1
        if [ -e "$driver/$device" ]; then
            printf '%s\n' "$device" > "$driver/unbind"
        fi
        printf '%s\n' "$device" > "$driver/bind"
    fi
    "$D/bin/configd" --d2-wifi --state-dir "$D/etc/configd" --fake-pads >>"$D/configd.log" 2>&1 &
fi

"$D/bin/robotd" --params "$D2_PARAMS" --socket /run/robotd.sock "$@" >>"$D/robotd.log" 2>&1 &

if ! pidof duck-remote >/dev/null 2>&1; then
    "$D/bin/duck-remote" --listen 0.0.0.0:8081 --socket /run/robotd.sock \
        --setup-socket /run/configd.sock >>"$D/remote.log" 2>&1 &
fi
"$D/bin/duck-kws" --config "$D/etc/kws.toml" --model-dir "$D/policies/kws" >>"$D/duck-kws.log" 2>&1 &
"$D/bin/sgs-mediad" --iqbin "$D/etc/iqfile/gc2053_2M30fps.bin" --port 8080 >>"$D/sgs-mediad.log" 2>&1 &
echo "robotd/duck-remote/duck-kws/sgs-mediad started; web: http://duck-sigmastar.local:8081/; mjpeg: http://duck-sigmastar.local:8080/; voice: 小鸭; logs in $D"
