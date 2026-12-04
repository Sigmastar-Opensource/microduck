# robotd

[简体中文](README_CN.md)

`robotd` runs the 50 Hz control loop for Microduck. On D2 it reads the IMU, drives the servos and runs the installed motion policies. In simulation it connects to a MuJoCo body on the PC.

On D2, run `/customer/microduck/start-real.sh`. The script loads `etc/robotd.toml` and writes to `robotd.log`. Check the running daemon before enabling the servos.

```sh
/customer/microduck/bin/robotctl --robot-socket /run/robotd.sock health
```

If health reports a problem, check `/customer/microduck/robotd.log` and the active `etc/robotd.toml`. The D2 configuration template and deployment steps are kept in the repository. [Configuration template](../deploy/d2/robotd.toml) · [D2 deployment](../3rdparty/README.md) · [Control loop design](../docs/design/robotd-design.md)
