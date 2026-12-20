---
title: "User Guide"
description: "How SotF Systemwide works: the HAL driver, the daemon, the menu-bar app, sample rates, and source builds."
---

SotF Systemwide routes **all** macOS audio through a SotF plugin chain, so
your EQ, room correction, crossfeed, or upmixer apply to every app — no
per-app setup.

## Architecture

Three components work together:

1. **HAL driver** (`SotFHAL.driver` in `/Library/Audio/Plug-Ins/HAL`)
   publishes the **SotF Virtual Audio** output device and captures what
   apps play to it.
2. **Daemon** (`org.spinorama.sotf-daemon`, embedded in the app and kept
   running by a launch agent) receives that audio, runs your plugin chain
   with the same engine as the SotF player, and plays the result to the
   physical output device you selected.
3. **Menu-bar app** (`sotf-systemwide.app` in `/Applications`) is the
   control surface: output device, plugin rack, presets, and status.

Audio flows: `App → SotF Virtual Audio → plugin chain → physical device`.
Selecting a physical device directly in System Settings bypasses SotF
entirely; nothing needs to be stopped.

## The menu-bar app

- **Output device** — where processed audio goes. Pick hardware here
  (DAC, speakers, headphones), never the virtual device itself; the daemon
  rejects loopback selections.
- **Plugin rack** — add, reorder, bypass, and edit plugins. The full
  [plugin family](/audio-plugins/reference/) is available, with the same
  parameters as in the player and the DAW plug-ins.
- **Presets** — chains are the same JSON presets the player saves; see
  [Plugin Presets](/guides/plugin-presets/). Switching a preset rebuilds
  the chain live.
- **Status** — capture/playback activity and health at a glance. If
  something is wrong, start with [Troubleshooting](/systemwide/troubleshooting/).

## Sample rates

The virtual device follows the rate your output chain runs at. Changing the
output device's sample rate (for example in Audio MIDI Setup, or by
switching devices) reconfigures the engine; expect a brief interruption
while the chain rebuilds. Plugins that care about the rate (EQ, crossovers,
resampling) recompute their coefficients for the new rate.

## Logs and control

- Daemon log: `~/Library/Logs/SOTF/sotf-daemon.log`
- Restart the daemon without rebooting:

  ```bash
  launchctl kickstart -k gui/$(id -u)/org.spinorama.sotf-daemon
  ```

## Building from source

Systemwide lives in the `sotf-systemwide` workspace of the SotF monorepo.
The installer package is produced by:

```bash
cd sotf-systemwide
./scripts/build-systemwide.sh
```

Payload signing uses your Developer ID identity when `DEVELOPER_ID` is set;
container signing and notarization are a separate release step
(`scripts/sign-macos.sh`).
