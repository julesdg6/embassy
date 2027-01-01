//! Clip: a playable unit that references a pattern or sample and lives on a track.

use serde::{Deserialize, Serialize};

/// How a clip produces sound.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClipSource {
    /// Play a named pattern from the project's pattern library.
    Pattern(String),
    /// Play a sample file (path relative to project or absolute).
    Sample(String),
    /// Live-recorded loop buffer (filled at runtime, not serialised).
    #[serde(skip)]
    LoopBuffer(Vec<f32>),
}

/// A clip placed on a track at a scene/slot position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    /// Unique identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// What the clip plays.
    pub source: ClipSource,
    /// Track this clip belongs to.
    pub track_id: String,
    /// Scene/slot index (Ableton-style session view row).
    pub scene: u16,
    /// Length in bars (for looping).
    pub length_bars: f32,
    /// Muted state.
    pub muted: bool,
    /// Volume override (None = use track volume).
    pub volume: Option<f32>,
}

impl Clip {
    pub fn new(id: impl Into<String>, name: impl Into<String>, track_id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            source: ClipSource::Pattern(String::new()),
            track_id: track_id.into(),
            scene: 0,
            length_bars: 1.0,
            muted: false,
            volume: None,
        }
    }
}
