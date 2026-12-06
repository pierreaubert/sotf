---
title: "Gate"
description: "Noise gate that silences audio below a configurable threshold."
---

Noise gate that silences audio below a configurable threshold.

## Parameters


### Dynamics

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Threshold | Float | -80 .. 0 | -40 | dB | Center of the gate's attenuation knee |
| Ratio | Float | 1 .. 100 | 10 | :1 | Effect slope R-1 per detector dB outside the knee; expansion output ratio R:1 |
| Range | Float | 0 .. 120 | 80 | dB | Maximum downward/duck attenuation; zero uses the finite 240 dB ceiling |
| Hysteresis | Float | 0 .. 12 | 4 | dB | Open/close threshold difference |
| Knee | Float | 0 .. 20 | 0 | dB | Centered transition width; downward opens at upper edge, upward/duck at lower edge |
| Mode | Choice (Downward, Upward, Duck) | 3 options | Downward | - | Downward gate, upward expansion, or above-threshold ducking |
| Max Boost | Float | 0 .. 24 | 12 | dB | Maximum gain increase in upward mode; zero disables boost |

### Timing

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Attack | Float | 0.1 .. 50 | 1 | ms | Time constant for opening the downward gate or increasing upward/duck effect |
| Hold | Float | 0 .. 1000 | 10 | ms | Minimum open time after trigger |
| Release | Float | 10 .. 2000 | 100 | ms | Time constant for closing the downward gate or reducing upward/duck effect |
| Lookahead | Float | 0 .. 20 | 0 | ms | Pre-delay for transient catching |

### Output

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Mix | Float | 0 .. 1 | 1 | % | Dry/wet blend |

### Channels

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Link Channels | Bool | On / Off | Linked | - | Stereo-link detector for L/R |

### Sidechain

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Sidechain HPF | Float | 0 .. 200 | 0 | Hz | High-pass on detector input |
| HPF Order | Choice (2nd, 4th) | 2 options | 2nd | - | Sidechain HPF filter order |
| Detection | Choice (Peak, RMS) | 2 options | Peak | - | Level detection mode |
| Ext Sidechain | Bool | On / Off | Off | - | Use external sidechain input |

:::note
**Structural parameters** (Link Channels, Sidechain HPF, HPF Order, Detection, Ext Sidechain, Lookahead, Mode) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
