//! Embassy Engine — real-time audio engine for the groove production station.
//!
//! This crate owns the audio callback, clock/transport, mixer, and sample
//! playback. It is designed to run lock-free on the audio thread with
//! commands queued from the UI/MIDI threads.

pub mod audio;
pub mod clock;
pub mod mixer;
pub mod sampler;
pub mod looper;
pub mod engine;

pub use audio::AudioBackend;
pub use audio::AudioConfig;
pub use clock::Clock;
pub use mixer::Mixer;
pub use sampler::Sampler;
pub use looper::LiveLooper;
pub use engine::Engine;
pub use engine::EngineCommand;
