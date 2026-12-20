---
title: "Dither"
description: "Adds dither noise for bit-depth reduction, minimizing quantization distortion."
---

Adds dither noise for bit-depth reduction, minimizing quantization distortion.

## Parameters


### Dither

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Bit Depth | Choice (16, 20, 24) | 3 options | 16 | - | Target bit depth for quantization |
| Noise Shaping | Bool | On / Off | On | - | F-weighted noise shaping (Wannamaker 1992) |
| Dither Type | Choice (TPDF, None (round), Truncate) | 3 options | TPDF | - | TPDF with rounding, round-only passthrough, or truncated quantization |

### Reproducibility

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Seed | Int | 0 .. 2147483647 | 0 | - | 0 selects a fresh construction seed; save the resolved positive seed to reproduce renders. Seed 1 preserves the legacy sequence |

:::note
**Structural parameters** (Seed) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
