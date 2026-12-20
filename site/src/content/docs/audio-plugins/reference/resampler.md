---
title: "Resampler"
description: "High-quality sample-rate converter using sinc interpolation. Supports fixed and dynamic resampling ratios."
---

High-quality sample-rate converter using sinc interpolation. Supports fixed and dynamic resampling ratios.

## Parameters


### Quality

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Quality | Choice (Fast, Medium, High) | 3 options | Medium | - | Resampling quality: fast (64-tap), medium (128-tap), high (256-tap) sinc filter |

### Ratio

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Dynamic Ratio | Bool | On / Off | Off | - | Enable ratio updates. Equal-rate mode changes require a fresh or reset stream; the runtime descriptor is structural for equal-rate instances and realtime otherwise. |
| Ratio | Float | 0.25 .. 4 | 1 | - | Current resampling ratio (only adjustable when Dynamic Ratio is enabled) |
| Cutoff Smoothing | Bool | On / Off | Off | - | Smooth upward cutoff-table widening at most one prepared table per selection call (control call plus once per backend chunk); downward narrowing stays immediate for alias safety. Default off preserves legacy audio. |

:::note
**Structural parameters** (Quality) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
