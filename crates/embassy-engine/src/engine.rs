//! Engine: top-level audio engine that ties together clock, mixer, sampler, looper, and output.

use anyhow::Result;
use crossbeam::channel::{unbounded, Receiver, Sender};

use crate::{AudioBackend, Clock, Mixer, Sampler};
use crate::audio::AudioConfig;
use crate::looper::LiveLooper;

/// Commands sent from UI/MIDI threads to the audio thread.
#[derive(Debug, Clone)]
pub enum EngineCommand {
    /// Start playback.
    Play,
    /// Stop playback.
    Stop,
    /// Start recording.
    Record,
    /// Set tempo.
    SetTempo(f32),
    /// Trigger a sample by id at a given velocity.
    TriggerSample { id: String, velocity: f32 },
    /// Update a track's mixer state.
    UpdateTrack {
        id: String,
        volume: f32,
        pan: f32,
        muted: bool,
        solo: bool,
    },
    /// Load a sample from disk.
    LoadSample { path: String, id: String },
    /// Start looper recording on a layer.
    LooperRecord { layer: usize },
    /// Stop looper recording on a layer.
    LooperStopRecording { layer: usize },
    /// Start looper playback on a layer.
    LooperPlay { layer: usize },
    /// Stop looper playback on a layer.
    LooperStop { layer: usize },
    /// Clear a looper layer.
    LooperClear { layer: usize },
}

/// The main audio engine.
pub struct Engine {
    clock: Clock,
    mixer: Mixer,
    sampler: Sampler,
    looper: LiveLooper,
    pub command_tx: Sender<EngineCommand>,
    command_rx: Receiver<EngineCommand>,
}

impl Engine {
    /// Create a new engine with the given audio config.
    pub fn new(config: AudioConfig) -> Result<Self> {
        let clock = Clock::new(config.sample_rate);
        let mixer = Mixer::from_tracks(&[]); // TODO: load from project
        let sampler = Sampler::new();
        let looper = LiveLooper::new(config.sample_rate, 4, 30.0); // 4 layers, max 30s each

        let (command_tx, command_rx) = unbounded();

        Ok(Self {
            clock,
            mixer,
            sampler,
            looper,
            command_tx: command_tx.clone(),
            command_rx,
        })
    }

    /// Get a clone of the command sender for passing to UI/MIDI threads.
    pub fn command_sender(&self) -> Sender<EngineCommand> {
        self.command_tx.clone()
    }

    /// Start the audio stream. This blocks until the stream is dropped.
    pub fn start(mut self) -> Result<()> {
        let mut clock = self.clock;
        let mut mixer = self.mixer;
        let mut sampler = self.sampler;
        let mut looper = self.looper;
        let command_rx = self.command_rx;

        let config = AudioConfig::default();

        let _backend = AudioBackend::start(config, move |buffer| {
            // Drain commands (non-blocking).
            while let Ok(cmd) = command_rx.try_recv() {
                match cmd {
                    EngineCommand::Play => clock.play(),
                    EngineCommand::Stop => clock.stop(),
                    EngineCommand::Record => clock.record(),
                    EngineCommand::SetTempo(bpm) => clock.set_tempo(bpm),
                    EngineCommand::TriggerSample { id, velocity } => {
                        sampler.trigger(&id, velocity);
                    }
                    EngineCommand::UpdateTrack { id, volume, pan, muted, solo } => {
                        mixer.update_track(&id, volume, pan, muted, solo);
                    }
                    EngineCommand::LoadSample { path, id } => {
                        // Load sample from disk.
                        let path = std::path::Path::new(&path);
                        match sampler.load_wav(path) {
                            Ok(()) => {
                                tracing::info!("Loaded sample '{}' from {}", id, path.display());
                            }
                            Err(e) => {
                                tracing::error!("Failed to load sample {}: {}", id, e);
                            }
                        }
                    }
                    EngineCommand::LooperRecord { layer } => {
                        looper.record();
                        tracing::debug!("Looper record on layer {}", layer);
                    }
                    EngineCommand::LooperStopRecording { layer } => {
                        looper.stop_recording(layer);
                        tracing::debug!("Looper stop recording on layer {}", layer);
                    }
                    EngineCommand::LooperPlay { layer } => {
                        looper.play(layer);
                        tracing::debug!("Looper play on layer {}", layer);
                    }
                    EngineCommand::LooperStop { layer } => {
                        looper.stop(layer);
                        tracing::debug!("Looper stop on layer {}", layer);
                    }
                    EngineCommand::LooperClear { layer } => {
                        looper.clear(layer);
                        tracing::debug!("Looper clear on layer {}", layer);
                    }
                }
            }

            // Advance clock.
            let frames = buffer.len() as u64 / 2; // stereo
            clock.tick(frames);

            // Process looper (for each frame).
            for chunk in buffer.chunks_exact_mut(2) {
                let input = [chunk[0], chunk[1]];
                let mut output = [0.0, 0.0];
                looper.process_frame(&input, &mut output);
                
                // Mix in sampler output.
                let sampler_output = sampler.process_frame();
                output[0] += sampler_output[0];
                output[1] += sampler_output[1];
                
                chunk[0] = output[0];
                chunk[1] = output[1];
            }

            // Clear buffer (silence for now if no looper activity).
            // TODO: mix in sample playback and effects.
        })?;

        // Keep the backend alive.
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    /// Send a command to the audio thread.
    pub fn send_command(&self, cmd: EngineCommand) {
        if let Err(e) = self.command_tx.send(cmd) {
            tracing::error!("Failed to send command to engine: {:?}", e);
        }
    }
}
