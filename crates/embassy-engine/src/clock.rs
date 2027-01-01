//! Clock: transport state and sample-accurate timing.

use std::time::{Duration, Instant};

/// Transport states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportState {
    Stopped,
    Playing,
    Recording,
}

/// Sample-accurate clock for the audio engine.
pub struct Clock {
    /// Current transport state.
    state: TransportState,
    /// Tempo in BPM.
    tempo_bpm: f32,
    /// Sample rate (set at init).
    sample_rate: u32,
    /// Current playback position in samples.
    position_samples: u64,
    /// When playback started (for wall-clock sync).
    start_instant: Option<Instant>,
    /// Position at start_instant.
    start_position: u64,
}

impl Clock {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            state: TransportState::Stopped,
            tempo_bpm: 120.0,
            sample_rate,
            position_samples: 0,
            start_instant: None,
            start_position: 0,
        }
    }

    /// Start or resume playback.
    pub fn play(&mut self) {
        if self.state == TransportState::Stopped {
            self.start_instant = Some(Instant::now());
            self.start_position = self.position_samples;
        }
        self.state = TransportState::Playing;
    }

    /// Stop playback and reset position to zero.
    pub fn stop(&mut self) {
        self.state = TransportState::Stopped;
        self.position_samples = 0;
        self.start_instant = None;
    }

    /// Start recording (plays + records).
    pub fn record(&mut self) {
        if self.state == TransportState::Stopped {
            self.start_instant = Some(Instant::now());
            self.start_position = self.position_samples;
        }
        self.state = TransportState::Recording;
    }

    /// Advance the clock by `frames` samples. Called from the audio callback.
    pub fn tick(&mut self, frames: u64) {
        if self.state == TransportState::Playing || self.state == TransportState::Recording {
            self.position_samples += frames;
        }
    }

    /// Current position in samples.
    pub fn position_samples(&self) -> u64 {
        self.position_samples
    }

    /// Current position in bars/beats/ticks (assuming 4/4 time).
    pub fn position_bbt(&self) -> (u32, u32, u32) {
        let beats_per_minute = self.tempo_bpm as f64;
        let samples_per_beat = (self.sample_rate as f64 * 60.0) / beats_per_minute;
        let total_beats = self.position_samples as f64 / samples_per_beat;

        let bars = (total_beats / 4.0) as u32;
        let beats = (total_beats % 4.0) as u32;
        let ticks = ((total_beats % 1.0) * 480.0) as u32; // 480 ticks per beat (MIDI standard)

        (bars, beats, ticks)
    }

    /// Set tempo.
    pub fn set_tempo(&mut self, bpm: f32) {
        self.tempo_bpm = bpm.clamp(20.0, 300.0);
    }

    /// Get current tempo.
    pub fn tempo(&self) -> f32 {
        self.tempo_bpm
    }

    /// Get transport state.
    pub fn state(&self) -> TransportState {
        self.state
    }

    /// Check if currently playing or recording.
    pub fn is_running(&self) -> bool {
        matches!(self.state, TransportState::Playing | TransportState::Recording)
    }

    /// Reset position to zero without stopping.
    pub fn rewind(&mut self) {
        self.position_samples = 0;
        self.start_instant = None;
        self.start_position = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_starts_stopped() {
        let clock = Clock::new(48000);
        assert_eq!(clock.state(), TransportState::Stopped);
        assert!(!clock.is_running());
    }

    #[test]
    fn play_advances_position() {
        let mut clock = Clock::new(48000);
        clock.play();
        clock.tick(480); // 10ms at 48kHz
        assert_eq!(clock.position_samples(), 480);
    }

    #[test]
    fn stop_resets_position() {
        let mut clock = Clock::new(48000);
        clock.play();
        clock.tick(1000);
        clock.stop();
        assert_eq!(clock.position_samples(), 0);
        assert!(!clock.is_running());
    }

    #[test]
    fn tempo_clamps() {
        let mut clock = Clock::new(48000);
        clock.set_tempo(10.0);
        assert_eq!(clock.tempo(), 20.0);
        clock.set_tempo(500.0);
        assert_eq!(clock.tempo(), 300.0);
    }
}
