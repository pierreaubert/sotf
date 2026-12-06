---
title: "Denoiser"
description: "Audio denoising using MCRA (Minima Controlled Recursive Averaging) and Wiener filtering."
---

Audio denoising using MCRA (Minima Controlled Recursive Averaging) and Wiener filtering.

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Reduction | Float | 0 .. 40 | 10 | dB | Noise attenuation amount |
| Floor | Float | -60 .. -10 | -20 | dB | Minimum gain floor (artifact limit) |
| Smoothing | Float | 0 .. 0.99 | 0.3 | - | Gain curve temporal smoothing |
| Low Latency | Bool | On / Off | Off | - | Smaller FFT for lower latency |
| Transparency | Float | 0 .. 1 | 0 | - | Blend denoised toward dry signal |
| Multi-Res | Bool | On / Off | Off | - | Multi-resolution FFT analysis |

### Timing

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Attack | Float | 0.1 .. 100 | 5 | ms | Time to apply reduction |
| Release | Float | 10 .. 500 | 50 | ms | Time to release reduction |

### Analysis

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Polyphonic | Bool | On / Off | Off | - | Detect multiple pitched signals |
| DD SNR | Bool | On / Off | On | - | Decision-Directed SNR estimator |
| DD Alpha | Float | 0.5 .. 0.999 | 0.98 | - | DD SNR smoothing coefficient |
| Psychoacoustic | Bool | On / Off | On | - | Use auditory masking curves |
| Spectral Smooth | Bool | On / Off | On | - | Smooth gain across frequency bins |
| Temporal Smooth | Bool | On / Off | On | - | Smooth gain across time frames |

### Advanced

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| MCRA Alpha S | Float | 0.5 .. 0.99 | 0.9 | - | Noise spectrum smoothing factor |
| MCRA Alpha P | Float | 0.1 .. 0.99 | 0.7 | - | Speech presence probability smooth |
| MCRA Window | Int | 10 .. 200 | 50 | fr | Min statistics window length |
| MCRA Delta | Float | 1 .. 20 | 5 | - | Speech/noise discrimination bias |
| Harmonic/Percussive | Bool | On / Off | Off | - | Separate tonal and transient components for differential denoising |
| Spatial Denoise | Bool | On / Off | Off | - | Use inter-channel coherence for noise detection (stereo+ only) |
| Spatial Strength | Float | 0 .. 1 | 0.5 | - | Weight of inter-channel coherence in noise estimation |

### Spectral Sub

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Spectral Sub | Bool | On / Off | Off | - | Enable spectral subtraction |
| Oversub Factor | Float | 0.5 .. 6 | 2 | - | Over-subtraction factor (alpha) |
| Spectral Floor | Float | 0.001 .. 0.5 | 0.02 | - | Spectral floor factor (beta) |

### Noise Profile

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Learn Noise | Bool | On / Off | Off | - | Trigger: capture noise-only reference. Fired via named set_parameter; the indexed API stores but never fires it |
| Use Profile | Bool | On / Off | Off | - | Use captured noise profile |
| Clear Profile | Bool | On / Off | Off | - | Trigger: discard captured profile. Always reads 0.0; indexed set is a no-op, use named set_parameter |

### Formant

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Formant Preserve | Bool | On / Off | Off | - | Protect vocal formant structure |
| Formant Strength | Float | 0 .. 1 | 0.5 | - | Formant preservation amount |

### Curve

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Curve Low | Float | 0 .. 1 | 1 | - | Reduction scale at or below 125 Hz |
| Curve Mid | Float | 0 .. 1 | 1 | - | Reduction scale at 1000 Hz |
| Curve High | Float | 0 .. 1 | 1 | - | Reduction scale at or above 8000 Hz |

### Monitor

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Audition Residual | Bool | On / Off | Off | - | Output the aligned residual (removed noise) instead of cleaned audio |

:::note
**Structural parameters** (Low Latency, Learn Noise, Clear Profile, Multi-Res) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
