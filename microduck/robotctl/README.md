# robotctl

[简体中文](README_CN.md)

`robotctl` is the command-line client for Microduck. On D2, pass `/run/robotd.sock` explicitly for commands addressed to `robotd`.

```sh
cd /customer/microduck
bin/robotctl --robot-socket /run/robotd.sock health
bin/robotctl --robot-socket /run/robotd.sock quack
```

`health` checks the running daemon. `quack` plays a sound when audio is enabled and the sound bank is available. Use `bin/robotctl --help` to list commands and append `--help` to a command to see its options. [Command reference](../docs/robot/cheatsheet.md) · [D2 deployment](../3rdparty/README.md)
