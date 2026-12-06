---
title: "Downmix"
description: "Surround to stereo downmixing with configurable channel contributions."
---

Surround to stereo downmixing with configurable channel contributions.

## Parameters


### Gains

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Center Gain | Float | -12 .. 0 | -3 | dB | Center channel fold-down level |
| Surround Gain | Float | -12 .. 0 | -3 | dB | Surround channels fold-down level |
| Height Gain | Float | -60 .. 0 | -6 | dB | Height channels fold-down level |
| LFE Gain | Float | -60 .. 0 | -10 | dB | LFE channel fold-down level |

### Phase

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Phase Coherence | Bool | On / Off | On | - | Phase-align channels before mix |
| Blend Low | Float | 100 .. 1000 | 500 | Hz | Phase correction low crossover |
| Blend High | Float | 1000 .. 5000 | 2000 | Hz | Phase correction high crossover |

### Mode

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| ITU BS.775 | Bool | On / Off | Off | - | Use ITU standard downmix coeffs |
| Matrix Lt/Rt | Bool | On / Off | Off | - | Encode surrounds with a quadrature Lt/Rt matrix |

:::note
**Structural parameters** (Phase Coherence, Matrix Lt/Rt) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
