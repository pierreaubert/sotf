---
title: "Hiss Reducer"
description: "Reduces high-frequency hiss and tape noise while preserving program content."
---

Reduces low-level, stationary high-frequency noise while preserving program content. The
threshold is a calibrated high-band level threshold, not a direct SNR measurement.

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Enabled | Bool | On / Off | On | - | Enable high-frequency hiss reduction |
| Threshold | Float | -60 .. -10 | -30 | dB | Absolute high-band RMS dBFS threshold for persistent-noise reduction |
| Frequency | Float | 1000 .. 16000 | 4000 | Hz | One-pole high-band edge (limited to 0.45 x sample rate) |
| Strength | Float | 0 .. 1 | 0.5 | - | Hiss attenuation strength |
| Spectral mode | Bool | On / Off | Off | - | Use the fixed-latency STFT minimum-statistics reducer |

### Noise Profile

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Learn Noise | Bool | On / Off | Off | - | Start a 1 s manual noise capture. Play noise only; speech is also learned. |
| Use Profile | Bool | On / Off | Off | - | Use the captured noise profile (time-domain threshold follows the measured floor; spectral per-bin noise uses it) |
| Clear Profile | Bool | On / Off | Off | - | Trigger: discard the captured profile. Always reads 0.0; indexed set is a no-op, use named set_parameter |

### Curve

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Curve Low | Float | 0 .. 1 | 1 | - | Spectral-only reduction scale at or below 1 kHz (applied spectrally; time-domain stores it) |
| Curve Mid | Float | 0 .. 1 | 1 | - | Spectral-only reduction scale at 4 kHz (applied spectrally; time-domain stores it) |
| Curve High | Float | 0 .. 1 | 1 | - | Spectral-only reduction scale at or above 12 kHz (applied spectrally; time-domain stores it) |

### Stereo

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Link | Choice (Independent, Linked) | 2 options | Independent | - | Channel linking: Independent keeps per-channel detectors; Linked shares them |

### Spectral

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Transient Guard | Bool | On / Off | Off | - | Spectral-only broadband-onset guard: lifts reduction during confirmed transients |

:::note
**Structural parameters** (Spectral mode, Learn Noise, Clear Profile) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
