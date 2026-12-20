---
title: "Troubleshooting"
description: "Fix a missing SotF Virtual Audio device, silence, and other Systemwide problems — and remove SotF cleanly."
---

## SotF Virtual Audio doesn't appear in Sound settings

1. **Restart the Mac.** CoreAudio loads HAL drivers at boot on current
   macOS versions; the device appears only after a restart following
   installation.
2. Check the driver is installed:

   ```bash
   ls /Library/Audio/Plug-Ins/HAL/
   ```

   You should see `SotFHAL.driver`. If it's missing, run the installer
   again (it needs an administrator password to write there).

## No sound after selecting SotF Virtual Audio

1. **Is the daemon running?** The menu-bar app shows processing status.
   From a terminal:

   ```bash
   launchctl print gui/$(id -u)/org.spinorama.sotf-daemon | head -5
   ```

   Restart it if needed:

   ```bash
   launchctl kickstart -k gui/$(id -u)/org.spinorama.sotf-daemon
   ```

2. **Is a physical output selected in the menu-bar app?** macOS output
   (SotF Virtual Audio) and the app's output (your DAC/speakers) are two
   different settings — both must be right.
3. **Did a USB device just re-enumerate?** Unplugging or rate-switching a
   USB DAC can leave the daemon pointed at a stale device; re-select the
   output in the menu-bar app.
4. Check the log for errors: `~/Library/Logs/SOTF/sotf-daemon.log`.

## Sound drops out when the sample rate changes

Changing the output sample rate rebuilds the processing chain, which
briefly interrupts audio. If sound doesn't come back, restart the daemon
(command above) and check the log around the rate change.

## Remove a plugin that keeps coming back

Deleting every plugin leaves a monitoring-only passthrough — that's
expected: an empty chain still forwards audio so meters keep working. To
bypass processing entirely, select your physical device directly in
System Settings → Sound → Output.

## Uninstall

The app bundles uninstallers in its Resources:

```bash
"/Applications/sotf-systemwide.app/Contents/Resources/uninstall-sotf.sh"
```

This removes the app, daemon, HAL driver, and launch agents
(`--keep-logs` preserves log files, `--hal-only` removes just the driver).
Restart afterwards so CoreAudio drops the virtual device. Before
uninstalling, switch macOS output back to a physical device.
