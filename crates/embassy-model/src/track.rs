//! Track: a mixer channel that hosts clips and has volume/pan/mute/solo.

use serde::{Deserialize, Serialize};

/// A track in the project (mixer channel + clip host).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Track {
    /// Unique identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Volume 0.0–1.0 (linear; UI may show dB).
    pub volume: f32,
    /// Pan -1.0 (left) to 1.0 (right).
    pub pan: f32,
    /// Muted state.
    pub muted: bool,
    /// Solo state (mutes all other tracks).
    pub solo: bool,
    /// Effect send levels (index = effect slot in the chain).
    pub fx_sends: Vec<f32>,
    /// Clips on this track, keyed by scene.
    pub clips: Vec<super::Clip>,
}

impl Track {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            volume: 0.8,
            pan: 0.0,
            muted: false,
            solo: false,
            fx_sends: vec![0.0; 4],
            clips: Vec::new(),
        }
    }

    /// Effective gain considering mute and solo state.
    pub fn effective_gain(&self, any_solo_active: bool) -> f32 {
        if self.muted {
            0.0
        } else if any_solo_active && !self.solo {
            0.0
        } else {
            self.volume
        }
    }
}
