//! BeatBox mapper: translate BeatBox MIDI controls to Embassy engine commands.
//!
//! The Rhythmo BeatBox sends standard MIDI notes and CCs. This module maps
//! those to Embassy actions (trigger samples, adjust parameters, transport).

use embassy_engine::EngineCommand;
use crate::MidiMessage;

/// Mapping configuration for the BeatBox.
#[derive(Debug, Clone)]
pub struct BeatBoxMapper {
    /// Map of MIDI note -> sample id.
    note_to_sample: std::collections::HashMap<u8, String>,
    /// Map of MIDI CC -> parameter name.
    cc_to_param: std::collections::HashMap<u8, String>,
}

impl BeatBoxMapper {
    /// Create a new mapper with default BeatBox mappings.
    pub fn new() -> Self {
        let mut note_to_sample = std::collections::HashMap::new();

        // Default: 16 pads map to notes 36–51 (GM drum kit range).
        for i in 0..16 {
            note_to_sample.insert(36 + i, format!("pad-{}", i + 1));
        }

        let mut cc_to_param = std::collections::HashMap::new();

        // Default: 4 knobs map to CC 16–19 (common for encoders).
        cc_to_param.insert(16, "knob-1".to_string());
        cc_to_param.insert(17, "knob-2".to_string());
        cc_to_param.insert(18, "knob-3".to_string());
        cc_to_param.insert(19, "knob-4".to_string());

        Self {
            note_to_sample,
            cc_to_param,
        }
    }

    /// Map a MIDI message to an engine command.
    pub fn map(&self, msg: MidiMessage) -> Option<EngineCommand> {
        match msg {
            MidiMessage::NoteOn { note, velocity, .. } => {
                let sample_id = self.note_to_sample.get(&note)?;
                Some(EngineCommand::TriggerSample {
                    id: sample_id.clone(),
                    velocity: velocity as f32 / 127.0,
                })
            }
            MidiMessage::ControlChange { controller, value, .. } => {
                let param = self.cc_to_param.get(&controller)?;
                // TODO: map CC to specific parameter updates.
                // For now, we'll just log it.
                tracing::debug!("BeatBox CC {} -> {} = {}", controller, param, value);
                None
            }
            _ => None,
        }
    }

    /// Remap a note to a different sample.
    pub fn remap_note(&mut self, note: u8, sample_id: String) {
        self.note_to_sample.insert(note, sample_id);
    }

    /// Remap a CC to a different parameter.
    pub fn remap_cc(&mut self, controller: u8, param_name: String) {
        self.cc_to_param.insert(controller, param_name);
    }
}

impl Default for BeatBoxMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_note_on_to_sample() {
        let mapper = BeatBoxMapper::new();
        let msg = MidiMessage::NoteOn { channel: 0, note: 36, velocity: 100 };
        let cmd = mapper.map(msg);
        assert!(matches!(cmd, Some(EngineCommand::TriggerSample { id, .. }) if id == "pad-1"));
    }

    #[test]
    fn remap_note() {
        let mut mapper = BeatBoxMapper::new();
        mapper.remap_note(36, "kick".to_string());
        let msg = MidiMessage::NoteOn { channel: 0, note: 36, velocity: 100 };
        let cmd = mapper.map(msg);
        assert!(matches!(cmd, Some(EngineCommand::TriggerSample { id, .. }) if id == "kick"));
    }
}
