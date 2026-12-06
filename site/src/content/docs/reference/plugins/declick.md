---
title: "Declick"
description: "Removes clicks, pops, and short transient defects from audio (vinyl restoration, recording artifacts)."
---

Removes clicks, pops, and short transient defects from audio (vinyl restoration, recording artifacts).

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Enabled | Bool | On / Off | On | - | Enable time-domain click repair |
| Sensitivity | Float | 1 .. 100 | 10 | - | Click detection sensitivity; lower values detect more clicks |
| Link Channels | Bool | On / Off | On | - | Link click decisions in adjacent channel pairs to preserve spatial coherence |
| Mode | Choice (Random, Periodic) | 2 options | Random | - | Click family: random isolated clicks, or periodic repetition with phase prediction |
| Repair Width | Int | 0 .. 8 | 0 | samples | Symmetric repair extension in samples; adds equal latency on new-mode paths |

### Multiband

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Bands | Choice (Fullband, 2-band, 3-band) | 3 options | Fullband | - | Detection banding; fullband preserves the legacy single-stream behavior |
| Crossover | Float | 80 .. 12000 | 4000 | Hz | Band split frequency: the 2-band edge, or the 3-band geometric center |
| Frequency Skew | Float | -1 .. 1 | 0 | - | Bias detection toward high (+) or low (-) bands; 0 is neutral |

### Monitor

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Audition Residual | Bool | On / Off | Off | - | Output the aligned residual (removed clicks) instead of repaired audio |

:::note
**Structural parameters** (Mode, Bands, Crossover, Repair Width) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
