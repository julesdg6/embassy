# Embassy Audio Test

## Current Status

✅ **Audio Engine**: Running on dedicated thread with ALSA backend (44100 Hz, 2ch, F32)
✅ **Step Sequencer UI**: 3 patterns visible (Kick, Snare, HiHat) with 4x4 grids
✅ **Sample Loading**: WAV loader implemented with hound crate
✅ **Sample Playback**: Sampler engine with voice management
✅ **MIDI Detection**: Port detected ("Midi Through:Midi Through Port-0 14:0")

## What Works Now

1. **UI Controls**: Play/Stop/Rec buttons send commands to engine
2. **Step Sequencer**: Clicking pads toggles events and sends TriggerSample commands
3. **Audio Engine**: Processes commands in real-time audio callback
4. **Sample Loading**: "Load Sample" button loads /home/julesd/test-kick.wav
5. **Sample Playback**: Triggered samples play through the audio output

## Test Script

To test manually:

```bash
cd /home/julesd/embassy
cargo run --release
```

Then in the UI:
1. Go to "Sampler" tab
2. Click "📁 Load Sample" (loads test-kick.wav)
3. Go back to "Sequencer" tab
4. Click any pad in the Kick Pattern grid
5. You should hear the kick drum sample play

## Known Issues

- ALSA underruns occur when no samples are loaded (normal - buffer is empty)
- Step sequencer doesn't auto-play patterns yet (manual triggering only)
- BeatBox MIDI input not yet mapped to engine commands
- Mixer controls don't affect audio output yet

## Next Steps for Hardware Testing

1. Test on Raspberry Pi 4 with official 7" touchscreen
2. Connect BeatBox via USB and map MIDI controls
3. Implement pattern auto-playback (sequencer timing)
4. Wire up mixer volume/pan to audio engine
5. Add more sample loading options (file dialog)

