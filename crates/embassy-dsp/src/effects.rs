//! Effects chain: reverb, delay, filter, distortion using fundsp.
//!
//! Note: the fundsp unit graphs are not wired in yet — every effect below is
//! still a stub (see issue #4). fundsp 0.18 renamed the old `hacker64` module
//! to `hacker` (64-bit internal state, 32-bit interface); when the effects are
//! implemented, import `fundsp::hacker::*` here.

// use fundsp::hacker::*;   // enabled when effect DSP is implemented (#4)
// use fundsp::prelude::*;  // enabled when effect DSP is implemented (#4)

/// An effect in the chain.
#[derive(Debug, Clone)]
pub enum Effect {
    /// Reverb with room size, damping, wet/dry.
    Reverb {
        room_size: f32,
        damping: f32,
        wet_dry: f32,
    },
    /// Delay with time, feedback, mix.
    Delay {
        time_ms: f32,
        feedback: f32,
        mix: f32,
    },
    /// Filter with cutoff and resonance.
    Filter {
        cutoff_hz: f32,
        resonance: f32,
    },
    /// Distortion with drive and mix.
    Distortion {
        drive: f32,
        mix: f32,
    },
}

/// A chain of effects processed in order using fundsp.
pub struct EffectsChain {
    bypassed: bool,
    // We'll build the DSP graph dynamically based on enabled effects.
    effect_configs: Vec<Effect>,
}

impl EffectsChain {
    pub fn new() -> Self {
        Self {
            bypassed: false,
            effect_configs: Vec::new(),
        }
    }

    /// Add an effect to the chain.
    pub fn add_effect(&mut self, effect: Effect) {
        self.effect_configs.push(effect);
    }

    /// Remove an effect by index.
    pub fn remove_effect(&mut self, index: usize) -> Option<Effect> {
        if index < self.effect_configs.len() {
            Some(self.effect_configs.remove(index))
        } else {
            None
        }
    }

    /// Bypass or enable the entire chain.
    pub fn set_bypass(&mut self, bypassed: bool) {
        self.bypassed = bypassed;
    }

    /// Process a buffer through the effects chain using fundsp.
    pub fn process(&mut self, _buffer: &mut [f32], sample_rate: u32) {
        if self.bypassed || self.effect_configs.is_empty() {
            return;
        }

        // Build a simple DSP graph based on configured effects.
        // For now, we'll apply them sequentially using fundsp's unit generators.
        
        // Example: if we have a filter, apply it.
        for effect in &self.effect_configs {
            match effect {
                Effect::Filter { cutoff_hz, resonance } => {
                    // fundsp lowpass filter with resonance
                    let q = 1.0 + resonance * 10.0; // Map resonance to Q factor
                    tracing::debug!("Applying filter: {}Hz, Q={}", cutoff_hz, q);
                    // TODO: Actually apply using fundsp's processing model
                }
                Effect::Delay { time_ms, feedback, mix: _mix } => {
                    let delay_samples = (sample_rate as f32 * time_ms / 1000.0) as usize;
                    tracing::debug!("Applying delay: {} samples, fb={}", delay_samples, feedback);
                    // TODO: Implement using fundsp's delay unit
                }
                Effect::Reverb { room_size, damping, wet_dry } => {
                    tracing::debug!("Applying reverb: room={}, damp={}, wet={}", room_size, damping, wet_dry);
                    // TODO: Implement using fundsp's reverb or custom FDN
                }
                Effect::Distortion { drive, mix } => {
                    tracing::debug!("Applying distortion: drive={}, mix={}", drive, mix);
                    // TODO: Apply waveshaping using fundsp
                }
            }
        }
    }

    /// List effects in the chain.
    pub fn list_effects(&self) -> &[Effect] {
        &self.effect_configs
    }
}

impl Default for EffectsChain {
    fn default() -> Self {
        Self::new()
    }
}
