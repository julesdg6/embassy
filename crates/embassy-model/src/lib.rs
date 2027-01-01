//! Embassy Model — project data structures for the groove production station.
//!
//! This crate owns the *data* (patterns, clips, tracks, projects) and its
//! versioned JSON file format. It has no audio or MIDI dependencies so it can
//! be used by tests, tooling, and future headless modes.

pub mod project;
pub mod pattern;
pub mod clip;
pub mod track;

pub use project::Project;
pub use pattern::Pattern;
pub use clip::Clip;
pub use track::Track;
