//! Embassy DSP — effects processing and time-stretching.
//!
//! This crate provides the effects chain (reverb, delay, filter, distortion)
//! and sample manipulation (time-stretch, pitch-shift).

pub mod effects;
pub mod timeshift;

pub use effects::EffectsChain;
pub use timeshift::TimeStretch;
