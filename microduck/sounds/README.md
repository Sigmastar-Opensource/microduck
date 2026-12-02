# sounds

[简体中文](README_CN.md)

`sounds` generates the duck's sound bank. When audio is enabled, the D2 startup scripts run `sounds ensure-bank` before starting `robotd`. The scripts use the bank path from the active `etc/robotd.toml`. Set `DUCK_VOICE_SEED` before startup to choose a stable set of sounds for the robot. The D2 startup scripts default to `42`.

With `robotd` running, test playback from the deployment directory.

```sh
bin/robotctl --robot-socket /run/robotd.sock quack
```

To inspect the bank generation options, run `bin/sounds ensure-bank --help`. For mixer setup and playback diagnostics, see the [D2 audio guide](../3rdparty/README.md).
