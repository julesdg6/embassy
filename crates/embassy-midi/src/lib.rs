//! Embassy MIDI — MIDI input/output and BeatBox control mapping.
//!
//! This crate handles ALSA rawmidi port discovery, MIDI message parsing,
//! hotplug tracking, and mapping BeatBox controls to engine commands.

pub mod midi;
pub mod beatbox;

pub use midi::MidiBackend;
pub use midi::MidiMessage;
pub use beatbox::BeatBoxMapper;
