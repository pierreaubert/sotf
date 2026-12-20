---
title: "Getting Started"
description: "Install the SotF AU, VST3, and CLAP plug-ins on macOS and load them in your DAW."
---

The plug-ins ship in three formats from the same build. Install whichever
your host uses — or all three.

## Install

### Audio Units (Logic Pro, GarageBand, AU hosts)

Run the **Audio Units (.pkg)** installer from the
[download table](/audio-plugins/). It installs **SOTFAudioUnits.app**
into `/Applications` — the 44 plug-ins are AUv3 app extensions inside it.
Launch the app once so macOS registers the extensions, then rescan in
your host.

### VST3

Extract the VST3 tarball into the system VST3 folder:

```bash
sudo tar -xzf sotf-plugins-vst3-*-macos-arm64.tar.gz -C /Library/Audio/Plug-Ins/VST3
```

### CLAP

Extract the CLAP tarball into the system CLAP folder:

```bash
sudo tar -xzf sotf-plugins-clap-*-macos-arm64.tar.gz -C /Library/Audio/Plug-Ins/CLAP
```

Per-user installs work too: use `~/Library/Audio/Plug-Ins/` instead (no
`sudo`).

## Scan in your host

- **Logic Pro / GarageBand** — Audio Units are validated automatically on
  launch. To force a rescan: **Logic Pro → Settings → Plug-In Manager →
  Reset & Rescan**.
- **VST3 hosts** (Cubase, Ableton Live, REAPER, …) — rescan plug-ins from
  the host's preferences if they don't appear after restarting it.
- **CLAP hosts** (Bitwig, FL Studio, REAPER, …) — same: restart or trigger
  a plug-in rescan.

The plugins then show up under the vendor name **SotF** (for example,
"SotF Parametric EQ").

## First steps

1. Insert **[Parametric EQ](/audio-plugins/reference/eq/)** on a track and
   add a peak filter — frequency, Q, and gain behave exactly as documented.
2. Browse the [full reference](/audio-plugins/reference/) — parameters,
   ranges, and defaults there are generated from the plugins themselves.
3. Coming from the SotF player? Chains saved there document their
   parameters in the [preset JSON format](/guides/plugin-presets/), which
   is a handy cross-reference when recreating a chain by hand in your DAW.

## Requirements

- macOS on Apple Silicon (arm64 builds)
- Any current AUv3, VST3, or CLAP host
