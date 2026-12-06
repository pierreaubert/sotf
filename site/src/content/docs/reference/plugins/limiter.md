---
title: "Limiter"
description: "Peak limiter to prevent clipping. Ensures output never exceeds the ceiling level."
---

Peak limiter to prevent clipping. Ensures output never exceeds the ceiling level.

## Parameters


### Dynamics

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Threshold | Float | -20 .. 0 | -0.1 | dB | Ceiling level (max output) |
| Soft Knee | Bool | On / Off | Hard | - | One-dB gain-computer knee vs hard limiting onset |

### Timing

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Release | Float | 10 .. 1000 | 50 | ms | Time to return to unity gain |
| Lookahead | Float | 0 .. 20 | 5 | ms | Graph latency / pre-delay for predictive peak catching |
| Dual Release | Bool | On / Off | Off | - | Fast+slow release envelopes |

### Detection

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| True Peak | Bool | On / Off | Off | - | Rate-appropriate ITU-R BS.1770-compatible inter-sample peak detection |
| ISP Limit | Bool | On / Off | Off | - | Predictive output ISP correction adds rate-dependent latency; requires hard mode, 100% wet, and enough input lookahead to cover the detector delay |
| Link | Float | 0 .. 1 | 1 | % | Channel linking: 0%=independent, 100%=linked (all channels see max peak) |
| Feed Forward | Bool | On / Off | Off | - | Compatibility control; nonzero lookahead is always predictive |

### Output

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Mix | Float | 0 .. 1 | 1 | % | Dry/wet blend |

### Quality

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Oversampling | Choice (1x, 2x, 4x) | 3 options | 1x | - | Prepared audio-rate oversampling with native output protection; changes latency |

:::note
**Structural parameters** (Lookahead, ISP Limit, Oversampling) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
