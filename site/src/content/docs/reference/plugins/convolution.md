---
title: "Convolution"
description: "FFT-based convolution engine for applying impulse responses (room correction, cabinet simulation, reverb)."
---

FFT-based convolution engine for applying impulse responses (room correction, cabinet simulation, reverb).

## Parameters


### General

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| IR File | File Path | - | - | - | Impulse response WAV file path |
| Mix | Float | 0 .. 1 | 1 | % | Dry/wet blend |
| Gain | Float | -20 .. 20 | 0 | dB | Output level trim |
| Use NUPC | Bool | On / Off | On | - | Non-uniform partitioned convolution |

### Quality

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Zero-Latency Head | Bool | On / Off | Off | - | Time-domain processing of first IR taps for zero additional latency |
| Head Taps | Int | 32 .. 512 | 128 | - | Number of IR taps processed in time domain (32-512) |
| True Stereo IR | Bool | On / Off | Off | - | Interpret a four-channel IR as LL/LR/RL/RR for stereo input |

:::note
**Structural parameters** (IR File, Use NUPC, Zero-Latency Head, Head Taps, True Stereo IR) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
