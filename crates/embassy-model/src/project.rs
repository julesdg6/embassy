//! Project: top-level container for patterns, clips, tracks, and settings.

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{Pattern, Track};

/// Schema version for forward-compatible loading.
pub const SCHEMA_VERSION: u32 = 1;

/// A complete Embassy project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    /// File format schema version.
    pub schema_version: u32,
    /// Project name.
    pub name: String,
    /// Master tempo (BPM). Patterns may override.
    pub master_tempo: f32,
    /// Pattern library (id -> pattern).
    pub patterns: Vec<Pattern>,
    /// Tracks (mixer channels + clip hosts).
    pub tracks: Vec<Track>,
    /// Current scene/slot being played (session view).
    pub current_scene: u16,
    /// Metadata for the UI (colors, notes, etc.).
    #[serde(default)]
    pub metadata: serde_json::Value,
}

impl Project {
    /// Create a new empty project.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            name: name.into(),
            master_tempo: 120.0,
            patterns: Vec::new(),
            tracks: vec![Track::new("track-1", "Track 1")],
            current_scene: 0,
            metadata: serde_json::Value::Null,
        }
    }

    /// Find a pattern by id.
    pub fn find_pattern(&self, id: &str) -> Option<&Pattern> {
        self.patterns.iter().find(|p| p.id == id)
    }

    /// Find a mutable pattern by id.
    pub fn find_pattern_mut(&mut self, id: &str) -> Option<&mut Pattern> {
        self.patterns.iter_mut().find(|p| p.id == id)
    }

    /// Add a pattern to the library.
    pub fn add_pattern(&mut self, pattern: Pattern) {
        self.patterns.push(pattern);
    }

    /// Save the project to a JSON file (atomic write via temp file).
    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Load a project from a JSON file.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let json = std::fs::read_to_string(path)?;
        let project: Project = serde_json::from_str(&json)?;
        if project.schema_version > SCHEMA_VERSION {
            tracing::warn!(
                "Project schema {} is newer than supported {}",
                project.schema_version,
                SCHEMA_VERSION
            );
        }
        Ok(project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pattern;

    #[test]
    fn new_project_has_one_track() {
        let p = Project::new("Test");
        assert_eq!(p.tracks.len(), 1);
        assert_eq!(p.master_tempo, 120.0);
    }

    #[test]
    fn add_and_find_pattern() {
        let mut p = Project::new("Test");
        p.add_pattern(Pattern::new("pat-1", "Drums", 16));
        assert!(p.find_pattern("pat-1").is_some());
        assert!(p.find_pattern("nope").is_none());
    }

    #[test]
    fn save_load_roundtrip() {
        let dir = std::env::temp_dir().join("embassy-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test-project.json");

        let mut p = Project::new("Roundtrip");
        p.add_pattern(Pattern::new("pat-1", "Kick", 8));
        p.save(&path).unwrap();

        let loaded = Project::load(&path).unwrap();
        assert_eq!(loaded.name, "Roundtrip");
        assert_eq!(loaded.patterns.len(), 1);
        assert_eq!(loaded.patterns[0].name, "Kick");

        std::fs::remove_file(&path).ok();
    }
}
