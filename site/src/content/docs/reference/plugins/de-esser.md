---
title: "De-Esser"
description: "Sibilance reduction targeting harsh high-frequency content (s, t, sh sounds)."
---

Sibilance reduction targeting harsh high-frequency content (s, t, sh sounds).

## Parameters


### Detection

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Frequency | Float | 2000 .. 16000 | 7000 | Hz | Center frequency for sibilance detection |
| Q | Float | 0.5 .. 5 | 1.5 | - | Bandwidth of detection filter |
| Stereo Link | Float | 0 .. 1 | 0 | % | Link all channel gains to the strongest reduction to preserve the stereo image |
| Ext Sidechain | Bool | On / Off | Off | - | Use external key input for detection; input width doubles |

### Dynamics

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Threshold | Float | -60 .. 0 | -20 | dB | Sibilance detection threshold |
| Ratio | Float | 1 .. 20 | 4 | :1 | Compression ratio for sibilance |
| Attack | Float | 0.1 .. 10 | 0.5 | ms | Attack time |
| Release | Float | 5 .. 200 | 20 | ms | Release time |
| Range | Float | 0 .. 60 | 60 | dB | Maximum gain reduction; zero disables reduction |

### Mode

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Mode | Choice (Wideband, Split-Band) | 2 options | Split-Band | - | Wideband reduces full signal; Split-band only reduces HF |
| Split Topology | Choice (Minimum-Phase, Linear-Phase) | 2 options | Minimum-Phase | - | Split-band crossover: minimum-phase LR4 or linear-phase FIR with explicit delay |
| M/S Mode | Bool | On / Off | Off | - | Process Mid/Side instead of Left/Right on stereo instances |

### Output

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Mix | Float | 0 .. 1 | 1 | % | Dry/wet mix |

### Timing

| Parameter | Type | Range | Default | Unit | Description |
|-----------|------|-------|---------|------|-------------|
| Lookahead | Float | 0 .. 20 | 0 | ms | Delays program audio so gain reduction anticipates sibilance; adds latency |

:::note
**Structural parameters** (Frequency, Q, Mode, Lookahead, Split Topology, Ext Sidechain) require rebuilding the plugin when changed. Other parameters update in real-time with zero dropout.
:::
