---
title: "Band Split"
description: "Splits the audio signal into separate frequency bands for independent processing."
---

Splits the audio signal into separate frequency bands for independent processing.

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Frequency | Float | 20 .. 20000 | 300 | Hz | Log-smoothed crossover frequency with bounded-rate coefficient updates |
| Type | Choice (LR24, LR48) | 2 options | LR24 | - | Filter slope (24 or 48 dB/oct) |
| Recombination | Choice (Legacy Cascade, Phase Compensated) | 2 options | Phase Compensated | - | Phase-compensated routing matches later crossover delays; legacy mode preserves prior cascades |

### Routing

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Bands | Choice (2 Bands, 3 Bands, 4 Bands) | 3 options | 2 Bands | - | Number of independently routed output bands |
| Frequency 2 | Float | 20 .. 20000 | 1200 | Hz | Second cutoff; available in three- and four-band routing |
| Frequency 3 | Float | 20 .. 20000 | 4800 | Hz | Third cutoff; shown when four bands are selected |

:::note
**Structural parameters** (Type, Recombination, Bands) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
