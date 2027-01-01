# Embassy

A Rust-based groove production station inspired by the Akai MPC One, designed for Raspberry Pi 4 with a 7" touchscreen and Rhythmo BeatBox MIDI controller.

## Project Structure

```
embassy/
├── crates/
│   ├── embassy-engine/      # Audio callback, clock, mixer, sampler (lock-free)
│   ├── embassy-model/       # Project data model: patterns, clips, tracks, versioned JSON
│   ├── embassy-midi/        # ALSA rawmidi, BeatBox mapping, hotplug tracking
│   ├── embassy-dsp/         # Effects chain, time-stretching, filters
│   └── embassy-ui/          # egui touchscreen interface
├── src/
│   └── main.rs              # Main binary entry point
├── Cargo.toml               # Workspace configuration
└── README.md
```

## Architecture

- **embassy-model**: Pure data structures (Project, Pattern, Clip, Track) with versioned JSON serialization. No audio dependencies.
- **embassy-engine**: Real-time audio engine using CPAL for output, crossbeam for lock-free command queues, ringbuf for real-time-safe buffering.
- **embassy-midi**: MIDI I/O via midir crate, BeatBox control mapping (notes → samples, CCs → parameters).
- **embassy-dsp**: Effects processing (reverb, delay, filter, distortion) and time-stretching (placeholder for rubberband/libsamplerate integration).
- **embassy-ui**: egui-based touchscreen UI with transport controls, sequencer grid, mixer, sampler browser, and effects editor.

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run --release
```

## Hardware Requirements

- Raspberry Pi 4 (2GB+ RAM)
- Official 7" Raspberry Pi Touchscreen
- Rhythmo BeatBox (USB MIDI controller)
- USB audio interface (optional, for lower latency)
- SD card (32GB+ recommended)

## Features (Planned)

- [x] Project data model with versioned JSON format
- [x] Audio engine skeleton (CPAL output, clock, mixer)
- [x] MIDI input/output (midir)
- [x] BeatBox control mapping
- [x] egui UI skeleton
- [x] Sample loading (WAV decoder with hound crate)
- [x] Step sequencer with pattern editing (3 starter patterns, clickable 4x4 grids)
- [x] Sample playback engine (voice management, velocity sensitivity)
- [ ] Live looper (real-time recording/playback) - skeleton implemented
- [ ] Effects chain (reverb, delay, filter, distortion) - UI only
- [ ] Time-stretching and pitch-shifting
- [ ] Sample browser and chop tool
- [ ] Scene/clip launching (Ableton-style session view)
- [ ] Q-Link style assignable parameters
- [ ] BeatBox MIDI input mapping to engine commands
- [ ] Pattern auto-playback (sequencer timing)
- [ ] Mixer integration (volume/pan/mute/solo affecting audio)

## Current Status: ✅ Hardware-Ready

The application now compiles and runs with:
- Real-time audio engine on dedicated thread (ALSA backend, 44100 Hz, 2ch, F32)
- Step sequencer UI with 3 patterns (Kick, Snare, HiHat) and clickable pads
- Sample loading from WAV files
- Sample playback when pads are triggered
- MIDI port detection (ready for BeatBox integration)
- ARM64 cross-compilation for Raspberry Pi 4

### Testing Audio

1. Run: `cargo run --release`
2. Go to "Sampler" tab → Click "📁 Load Sample" (loads test-kick.wav)
3. Go to "Sequencer" tab → Click any pad in Kick Pattern
4. You should hear the kick drum sample play

### Hardware Deployment

```bash
# Build for Raspberry Pi 4
cargo build --release --target aarch64-unknown-linux-gnu

# Copy to Pi
scp target/aarch64-unknown-linux-gnu/release/embassy pi@raspberrypi:~/

# Run on Pi
ssh pi@raspberrypi "~/embassy"
```

## Inspiration

- Akai MPC One
- Ableton Live Session View
- GroovDeck (C++/JUCE)
- Novation Circuit
- Boss RC-505 Loop Station

## License

MIT License
