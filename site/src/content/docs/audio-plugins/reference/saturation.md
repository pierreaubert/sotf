---
title: "Saturation"
description: "Harmonic saturation and soft clipping for adding warmth and character."
---

Harmonic saturation and soft clipping for adding warmth and character.

## Parameters


### Saturation

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Mode | Choice (Soft Clip, Tube, Tape, Exciter, Asymmetric) | 5 options | Soft Clip | - | Saturation algorithm |
| Drive | Float | 1 .. 20 | 2 | - | Saturation intensity |
| Tone | Float | 1 .. 3 | 1.5 | - | Static waveshaper knee/exponent or Asymmetric-mode bias |

### Exciter

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Exciter Freq | Float | 500 .. 10000 | 3000 | Hz | Crossover frequency for exciter mode |

### Quality

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Oversampling | Choice (Off, 2x, 4x) | 3 options | 2x | - | Oversampling factor for alias suppression |
| DC Block | Bool | On / Off | On | - | Remove DC offset from asymmetric saturation |
| ADAA | Bool | On / Off | On | - | Antiderivative anti-aliasing for the Soft Clip algorithm |

### Output

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Output | Float | -12 .. 12 | 0 | dB | Output gain compensation |
| Mix | Float | 0 .. 1 | 0.5 | % | Dry/wet blend |

### Dynamic

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Dynamic | Float | 0 .. 1 | 0 | % | Envelope-followed drive modulation depth |
| Dyn Attack | Float | 0.1 .. 100 | 5 | ms | Dynamic saturation envelope attack time |
| Dyn Release | Float | 1 .. 500 | 50 | ms | Dynamic saturation envelope release time |

:::note
**Structural parameters** (Mode, Exciter Freq, Oversampling, DC Block, ADAA) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
