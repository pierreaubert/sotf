---
title: Plugin Reference
description: Complete reference for all SotF audio plugins.
---

SotF includes 44 audio processing plugins. Click any plugin for its full parameter reference.

## All Plugins

| Plugin | Description |
|--------|-------------|
| [Parametric EQ](/audio-plugins/reference/eq/) | Biquad-based parametric equalizer with peak, shelf, and pass filters. Supports multiple filter bands for precise frequency response shaping. |
| [Gain](/audio-plugins/reference/gain/) | Simple volume control with smooth gain ramping to prevent clicks. |
| [Compressor](/audio-plugins/reference/compressor/) | Dynamic range compression with configurable threshold, ratio, attack, release, and makeup gain. |
| [Expander](/audio-plugins/reference/expander/) | Dynamic range expansion with configurable threshold, ratio, attack, release, and range. Opens up dynamics below the threshold. |
| [Multiband Compressor](/audio-plugins/reference/multiband-compressor/) | Per-band dynamic range compression with 2-5 frequency bands and independent compressor settings per band. |
| [Multiband Expander](/audio-plugins/reference/multiband-expander/) | Per-band dynamic range expansion with 2-5 frequency bands and independent expander settings per band. |
| [Gate](/audio-plugins/reference/gate/) | Noise gate that silences audio below a configurable threshold. |
| [HAL Input](/audio-plugins/reference/hal-input/) | Reads audio from a system HAL device into the engine. Used by the macOS system-wide daemon. |
| [HAL Output](/audio-plugins/reference/hal-output/) | Writes audio from the engine to a system HAL device. Pair with HAL Input to route system audio through a plugin chain. |
| [Limiter](/audio-plugins/reference/limiter/) | Peak limiter to prevent clipping. Ensures output never exceeds the ceiling level. |
| [Delay](/audio-plugins/reference/delay/) | Audio delay with configurable delay time per channel. |
| [Convolution](/audio-plugins/reference/convolution/) | FFT-based convolution engine for applying impulse responses (room correction, cabinet simulation, reverb). |
| [Matrix Mixer](/audio-plugins/reference/matrix/) | Channel matrix mixing with per-routing gain control. Route any input channel to any output channel. |
| [Channel Mute/Solo](/audio-plugins/reference/channel-mute-solo/) | Per-channel mute, solo, and dim controls with smooth fade transitions. |
| [Upmixer](/audio-plugins/reference/upmixer/) | Stereo to surround upmixing (2ch to 5.0/5.1/7.1) using FFT-based spatial decomposition and VBAP panning. |
| [Downmix](/audio-plugins/reference/downmix/) | Surround to stereo downmixing with configurable channel contributions. |
| [Binaural Renderer](/audio-plugins/reference/binaural/) | HRTF-based 3D spatial audio rendering. Converts multichannel audio to binaural headphone output using SOFA files. |
| [Crossfeed](/audio-plugins/reference/crossfeed/) | Headphone crossfeed with Bauer, Meier, multiband, and compact HRTF algorithms. |
| [Crossover](/audio-plugins/reference/crossover/) | N-way crossover with selectable filter family (LR24 or linear-phase FIR) and per-channel configuration. |
| [Crosstalk Cancellation (XTC)](/audio-plugins/reference/xtc/) | Crosstalk cancellation for speaker playback. Creates a wider stereo image by cancelling inter-speaker interference. |
| [Perceptual Noise Diffusion](/audio-plugins/reference/pnd/) | Perceptual noise diffusion (PND) for improving perceived audio quality through controlled noise shaping. |
| [Resampler](/audio-plugins/reference/resampler/) | High-quality sample-rate converter using sinc interpolation. Supports fixed and dynamic resampling ratios. |
| [Loudness Compensation](/audio-plugins/reference/loudness-compensation/) | Equal-loudness contour compensation (Fletcher-Munson). Adjusts frequency response based on playback volume to maintain perceived tonal balance. |
| [Mono to Stereo](/audio-plugins/reference/mono-to-stereo/) | Converts mono signals to stereo output. |
| [Denoiser](/audio-plugins/reference/denoiser/) | Audio denoising using MCRA (Minima Controlled Recursive Averaging) and Wiener filtering. |
| [A/B Compare](/audio-plugins/reference/ab-compare/) | Side-by-side A/B comparison. Instantly toggle between processed and bypass to evaluate your plugin chain. |
| [Band Split](/audio-plugins/reference/band-split/) | Splits the audio signal into separate frequency bands for independent processing. |
| [Band Merge](/audio-plugins/reference/band-merge/) | Merges previously split frequency bands back into a single signal. |
| [Acoustic Echo Cancellation](/audio-plugins/reference/aec/) | Cancels acoustic echoes from microphone input using reference signal correlation. |
| [Beamformer](/audio-plugins/reference/beamformer/) | Microphone array beamforming for directional audio capture. |
| [De-Esser](/audio-plugins/reference/de-esser/) | Sibilance reduction targeting harsh high-frequency content (s, t, sh sounds). |
| [Dither](/audio-plugins/reference/dither/) | Adds dither noise for bit-depth reduction, minimizing quantization distortion. |
| [Dynamic EQ](/audio-plugins/reference/dynamic-eq/) | Frequency-dependent dynamic equalizer that adjusts filter gain based on signal level. |
| [FIR EQ](/audio-plugins/reference/linear-phase-eq/) | Parametric FIR equalizer with selectable linear or minimum phase and FFT convolution. |
| [Saturation](/audio-plugins/reference/saturation/) | Harmonic saturation and soft clipping for adding warmth and character. |
| [Spectral Compressor](/audio-plugins/reference/spectral-compressor/) | Frequency-dependent compression operating in the spectral domain for transparent dynamic control. |
| [Stereo Imager](/audio-plugins/reference/stereo-imager/) | Controls stereo width from mono to extra-wide, using mid/side processing. |
| [Transient Shaper](/audio-plugins/reference/transient-shaper/) | Shapes attack and sustain characteristics of audio transients. |
| [Ambisonics](/audio-plugins/reference/ambisonics/) | Ambisonics encoding and decoding for immersive spatial audio. |
| [Spectrum Analyzer](/audio-plugins/reference/spectrum-analyzer/) | FFT-based spectrum analysis with configurable bin count, frequency range, smoothing, and tilt correction. |
| [Active Acoustic Enhancement](/audio-plugins/reference/aae/) | Active acoustic enhancement using psychoacoustic processing to improve perceived clarity, presence, and depth. |
| [Declick](/audio-plugins/reference/declick/) | Removes clicks, pops, and short transient defects from audio (vinyl restoration, recording artifacts). |
| [Hiss Reducer](/audio-plugins/reference/hiss-reducer/) | Reduces high-frequency hiss and tape noise while preserving program content. |
| [Speech Denoiser](/audio-plugins/reference/speech-denoiser/) | Neural speech-focused denoiser (RNNoise-derived) optimized for voice and dialogue cleanup. |
