//! Live looper: real-time loop recording and playback.

/// A single loop layer.
#[derive(Debug, Clone)]
pub struct LoopLayer {
    /// Recorded audio data (interleaved stereo).
    pub buffer: Vec<f32>,
    /// Loop length in samples.
    pub length_samples: u32,
    /// Current playback position (in samples).
    pub position: u32,
    /// Whether the loop is currently recording.
    pub recording: bool,
    /// Whether the loop is currently playing.
    pub playing: bool,
    /// Volume (0.0–1.0).
    pub volume: f32,
    /// Muted state.
    pub muted: bool,
}

impl LoopLayer {
    pub fn new(max_length_samples: u32) -> Self {
        Self {
            buffer: vec![0.0; max_length_samples as usize * 2], // stereo
            length_samples: 0,
            position: 0,
            recording: false,
            playing: false,
            volume: 0.8,
            muted: false,
        }
    }

    /// Start recording into this layer.
    pub fn start_recording(&mut self) {
        self.recording = true;
        self.playing = false;
        self.position = 0;
        self.length_samples = 0;
        // Clear buffer
        for sample in self.buffer.iter_mut() {
            *sample = 0.0;
        }
    }

    /// Stop recording and start playback.
    pub fn stop_recording(&mut self) {
        self.recording = false;
        self.playing = true;
        self.position = 0;
    }

    /// Start playback (if already recorded).
    pub fn start_playback(&mut self) {
        if self.length_samples > 0 {
            self.playing = true;
            self.position = 0;
        }
    }

    /// Stop playback.
    pub fn stop_playback(&mut self) {
        self.playing = false;
        self.position = 0;
    }

    /// Clear the loop.
    pub fn clear(&mut self) {
        self.buffer.iter_mut().for_each(|s| *s = 0.0);
        self.length_samples = 0;
        self.position = 0;
        self.recording = false;
        self.playing = false;
    }

    /// Process one frame of audio (called from audio thread).
    ///
    /// `input` is the incoming stereo audio [L, R].
    /// Returns the output stereo audio [L, R] to mix with other sources.
    pub fn process_frame(&mut self, input: &[f32], output: &mut [f32]) {
        if self.muted {
            return;
        }

        if self.recording {
            // Record incoming audio.
            let write_pos = (self.length_samples as usize) * 2;
            if write_pos + 1 < self.buffer.len() {
                self.buffer[write_pos] = input[0];
                self.buffer[write_pos + 1] = input[1];
                self.length_samples += 1;
            } else {
                // Loop full, stop recording.
                self.recording = false;
                self.playing = true;
                self.position = 0;
            }
        }

        if self.playing && self.length_samples > 0 {
            // Play back recorded audio.
            let read_pos = (self.position as usize) * 2;
            if read_pos + 1 < self.buffer.len() {
                output[0] += self.buffer[read_pos] * self.volume;
                output[1] += self.buffer[read_pos + 1] * self.volume;
            }

            // Advance position (loop).
            self.position = (self.position + 1) % self.length_samples;
        }
    }
}

/// Multi-layer live looper.
#[allow(dead_code)] // Fields reserved for future looper work (see issue #5).
pub struct LiveLooper {
    layers: Vec<LoopLayer>,
    max_layers: usize,
    sample_rate: u32,
    max_loop_length_secs: f32,
}

impl LiveLooper {
    pub fn new(sample_rate: u32, max_layers: usize, max_loop_length_secs: f32) -> Self {
        let max_samples = (sample_rate as f32 * max_loop_length_secs) as u32;
        let layers = (0..max_layers)
            .map(|_| LoopLayer::new(max_samples))
            .collect();

        Self {
            layers,
            max_layers,
            sample_rate,
            max_loop_length_secs,
        }
    }

    /// Start recording on the first available layer (or overdub on existing).
    pub fn record(&mut self) -> Option<usize> {
        // Find first empty layer, or use layer 0 for overdub.
        if let Some(layer_idx) = self.layers.iter().position(|l| !l.recording && !l.playing) {
            self.layers[layer_idx].start_recording();
            return Some(layer_idx);
        }
        None
    }

    /// Stop recording on a specific layer.
    pub fn stop_recording(&mut self, layer_idx: usize) {
        if let Some(layer) = self.layers.get_mut(layer_idx) {
            layer.stop_recording();
        }
    }

    /// Start playback on a layer.
    pub fn play(&mut self, layer_idx: usize) {
        if let Some(layer) = self.layers.get_mut(layer_idx) {
            layer.start_playback();
        }
    }

    /// Stop playback on a layer.
    pub fn stop(&mut self, layer_idx: usize) {
        if let Some(layer) = self.layers.get_mut(layer_idx) {
            layer.stop_playback();
        }
    }

    /// Clear a layer.
    pub fn clear(&mut self, layer_idx: usize) {
        if let Some(layer) = self.layers.get_mut(layer_idx) {
            layer.clear();
        }
    }

    /// Process one frame through all layers.
    ///
    /// `input` is the incoming stereo audio [L, R].
    /// `output` is the mixed output [L, R] (accumulates loop contributions).
    pub fn process_frame(&mut self, input: &[f32], output: &mut [f32]) {
        for layer in &mut self.layers {
            layer.process_frame(input, output);
        }
    }

    /// Get the number of active layers.
    pub fn active_layer_count(&self) -> usize {
        self.layers.iter().filter(|l| l.playing || l.recording).count()
    }

    /// Get layer state (for UI).
    pub fn layer_state(&self, layer_idx: usize) -> Option<&LoopLayer> {
        self.layers.get(layer_idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looper_records_and_plays() {
        let mut looper = LiveLooper::new(48000, 4, 10.0);

        // Start recording.
        let layer_idx = looper.record().unwrap();
        assert_eq!(layer_idx, 0);

        // Record some frames.
        let input = [0.5, 0.5];
        let mut output = [0.0, 0.0];
        for _ in 0..100 {
            looper.process_frame(&input, &mut output);
            output = [0.0, 0.0];
        }

        // Stop recording.
        looper.stop_recording(layer_idx);

        // Check that we recorded something.
        let layer = looper.layer_state(layer_idx).unwrap();
        assert_eq!(layer.length_samples, 100);
        assert!(layer.playing);

        // Play back and check output.
        let mut output = [0.0, 0.0];
        looper.process_frame(&[0.0, 0.0], &mut output);
        assert!(output[0] != 0.0 || output[1] != 0.0);
    }

    #[test]
    fn looper_clears_layer() {
        let mut looper = LiveLooper::new(48000, 4, 10.0);
        looper.record();
        looper.stop_recording(0);
        looper.clear(0);

        let layer = looper.layer_state(0).unwrap();
        assert_eq!(layer.length_samples, 0);
        assert!(!layer.playing);
    }
}
