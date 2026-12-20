---
title: "Perceptual Noise Diffusion"
description: "Perceptual noise diffusion (PND) for improving perceived audio quality through controlled noise shaping."
---

Perceptual noise diffusion (PND) for improving perceived audio quality through controlled noise shaping.

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Correction | Float | 0 .. 2 | 1 | % | Pitch correction strength |
| Analysis Window | Float | 20 .. 500 | 100 | ms | FFT analysis window size |
| Drift Time | Float | 0.001 .. 1 | 0.1 | ms | Sample-clock pitch-drift smoothing time constant |

### Analysis

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Multi-Channel | Bool | On / Off | On | - | Analyze all channels together |

### Correction

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Confidence | Float | 0 .. 1 | 0.5 | - | Min detection confidence to apply |
| Reference Pitch | Float | 0 .. 20000 | 0 | Hz | Known pilot/note frequency for absolute correction; 0 uses change-only tracking |
| Formant Preservation | Bool | On / Off | Off | - | Preserve the broad spectral envelope during pitch correction |
| Formant Strength | Float | 0 .. 1 | 1 | - | Blend toward the transported spectral envelope |

:::note
**Structural parameters** (Analysis Window, Multi-Channel, Formant Preservation, Formant Strength) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
