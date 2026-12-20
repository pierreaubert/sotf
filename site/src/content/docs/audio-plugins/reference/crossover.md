---
title: "Crossover"
description: "N-way crossover with selectable filter family (LR24 or linear-phase FIR) and per-channel configuration."
---

N-way crossover with selectable filter family (LR24 or linear-phase FIR) and per-channel configuration.

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Type | Choice (LR24, LinearPhase, LR12, LR48, BW6, BW12, BW18, BW24, BW30, BW36, BW42, BW48, Bessel12) | 13 options | LR24 | - | Crossover family: LR12/24/48, Butterworth 6–48 dB/octave, Bessel12, or linear-phase FIR. LR12 high output is polarity-inverted. |
| Frequency | Float | 20 .. 20000 | 1000 | Hz | Primary crossover frequency |
| Mode | Choice (Lowpass, Highpass, Both) | 3 options | Lowpass | - | Output mode for the primary crossover; Both changes output channel width |
| FIR Taps | Int | 31 .. 16385 | 1025 | - | FIR length for linear-phase mode (odd values are rounded up) |
| Topology | Choice (Bands, Per Channel) | 2 options | Bands | - | Selects multi-band cutoffs or independent per-channel crossovers |
| Band Count | Choice (2, 3, 4) | 3 options | 2 | - | Number of output bands when topology is Bands |
| Frequency 2 | Float | 20 .. 20000 | 3000 | Hz | Second ordered crossover cutoff for 3-way or 4-way mode |
| Frequency 3 | Float | 20 .. 20000 | 8000 | Hz | Third ordered crossover cutoff for 4-way mode |

:::note
**Structural parameters** (Type, Mode, FIR Taps, Topology, Band Count, Frequency 2, Frequency 3) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
