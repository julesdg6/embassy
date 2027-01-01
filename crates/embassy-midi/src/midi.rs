//! MIDI backend: ALSA rawmidi port discovery and message handling.

use anyhow::{Context, Result};
use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use std::sync::{Arc, Mutex};

/// Wrapper to make MIDI errors convertible to anyhow::Error.
#[derive(Debug)]
struct MidiError(String);

impl std::fmt::Display for MidiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for MidiError {}

/// A MIDI message (parsed from raw bytes).
#[derive(Debug, Clone, PartialEq)]
pub enum MidiMessage {
    /// Note On: channel, note, velocity.
    NoteOn { channel: u8, note: u8, velocity: u8 },
    /// Note Off: channel, note.
    NoteOff { channel: u8, note: u8 },
    /// Control Change: channel, controller, value.
    ControlChange { channel: u8, controller: u8, value: u8 },
    /// Program Change: channel, program.
    ProgramChange { channel: u8, program: u8 },
    /// Pitch Bend: channel, value (0–16383, center = 8192).
    PitchBend { channel: u8, value: u16 },
}

impl MidiMessage {
    /// Parse a raw MIDI byte stream into messages.
    pub fn parse(data: &[u8]) -> Vec<MidiMessage> {
        let mut messages = Vec::new();
        let mut i = 0;

        while i < data.len() {
            let status = data[i];
            if status & 0x80 == 0 {
                // Running status or invalid byte, skip.
                i += 1;
                continue;
            }

            let command = status & 0xF0;
            let channel = status & 0x0F;

            match command {
                0x80 => {
                    // Note Off
                    if i + 2 < data.len() {
                        messages.push(MidiMessage::NoteOff {
                            channel,
                            note: data[i + 1],
                        });
                        i += 3;
                    } else {
                        break;
                    }
                }
                0x90 => {
                    // Note On (velocity 0 = Note Off)
                    if i + 2 < data.len() {
                        let velocity = data[i + 2];
                        if velocity == 0 {
                            messages.push(MidiMessage::NoteOff {
                                channel,
                                note: data[i + 1],
                            });
                        } else {
                            messages.push(MidiMessage::NoteOn {
                                channel,
                                note: data[i + 1],
                                velocity,
                            });
                        }
                        i += 3;
                    } else {
                        break;
                    }
                }
                0xB0 => {
                    // Control Change
                    if i + 2 < data.len() {
                        messages.push(MidiMessage::ControlChange {
                            channel,
                            controller: data[i + 1],
                            value: data[i + 2],
                        });
                        i += 3;
                    } else {
                        break;
                    }
                }
                0xC0 => {
                    // Program Change
                    if i + 1 < data.len() {
                        messages.push(MidiMessage::ProgramChange {
                            channel,
                            program: data[i + 1],
                        });
                        i += 2;
                    } else {
                        break;
                    }
                }
                0xE0 => {
                    // Pitch Bend
                    if i + 2 < data.len() {
                        let lsb = data[i + 1] as u16;
                        let msb = data[i + 2] as u16;
                        messages.push(MidiMessage::PitchBend {
                            channel,
                            value: (msb << 7) | lsb,
                        });
                        i += 3;
                    } else {
                        break;
                    }
                }
                _ => {
                    // Unknown command, skip.
                    i += 1;
                }
            }
        }

        messages
    }
}

/// MIDI backend: manages input and output connections.
pub struct MidiBackend {
    _input_conn: Option<MidiInputConnection<()>>,
    _output_conn: Option<MidiOutputConnection>,
}

impl MidiBackend {
    /// List available MIDI input ports.
    pub fn list_input_ports() -> Result<Vec<String>> {
        let midi_in = MidiInput::new("embassy-input")
            .map_err(|e| MidiError(format!("Failed to create MIDI input: {}", e)))?;
        let ports = midi_in.ports();
        let port_names: Vec<String> = ports
            .iter()
            .filter_map(|p| midi_in.port_name(p).ok())
            .collect();
        Ok(port_names)
    }

    /// List available MIDI output ports.
    pub fn list_output_ports() -> Result<Vec<String>> {
        let midi_out = MidiOutput::new("embassy-output")
            .map_err(|e| MidiError(format!("Failed to create MIDI output: {}", e)))?;
        let ports = midi_out.ports();
        let port_names: Vec<String> = ports
            .iter()
            .filter_map(|p| midi_out.port_name(p).ok())
            .collect();
        Ok(port_names)
    }

    /// Connect to a MIDI input port by name and start receiving messages.
    ///
    /// `callback` is invoked for each parsed MIDI message.
    pub fn connect_input<F>(port_name: &str, callback: F) -> Result<Self>
    where
        F: Fn(MidiMessage) + Send + 'static,
    {
        let midi_in = MidiInput::new("embassy-input")
            .map_err(|e| MidiError(format!("Failed to create MIDI input: {}", e)))?;
        let ports = midi_in.ports();

        let port = ports
            .iter()
            .find(|p| midi_in.port_name(p).ok().as_deref() == Some(port_name))
            .context(format!("MIDI input port not found: {}", port_name))?;

        let callback = Arc::new(Mutex::new(callback));
        let callback_clone = callback.clone();

        let conn = midi_in.connect(
            port,
            "embassy",
            move |_, data, _| {
                let messages = MidiMessage::parse(data);
                if let Ok(cb) = callback_clone.lock() {
                    for msg in messages {
                        cb(msg);
                    }
                }
            },
            (),
        ).map_err(|e| MidiError(format!("Failed to connect MIDI input: {}", e)))?;

        Ok(Self {
            _input_conn: Some(conn),
            _output_conn: None,
        })
    }

    /// Connect to a MIDI output port by name.
    pub fn connect_output(port_name: &str) -> Result<Self> {
        let midi_out = MidiOutput::new("embassy-output")
            .map_err(|e| MidiError(format!("Failed to create MIDI output: {}", e)))?;
        let ports = midi_out.ports();

        let port = ports
            .iter()
            .find(|p| midi_out.port_name(p).ok().as_deref() == Some(port_name))
            .context(format!("MIDI output port not found: {}", port_name))?;

        let conn = midi_out.connect(port, "embassy")
            .map_err(|e| MidiError(format!("Failed to connect MIDI output: {}", e)))?;

        Ok(Self {
            _input_conn: None,
            _output_conn: Some(conn),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_note_on() {
        let data = [0x90, 36, 100]; // Note On, channel 0, note 36, velocity 100
        let messages = MidiMessage::parse(&data);
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], MidiMessage::NoteOn { note: 36, velocity: 100, .. }));
    }

    #[test]
    fn parse_note_off() {
        let data = [0x80, 36, 0]; // Note Off
        let messages = MidiMessage::parse(&data);
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], MidiMessage::NoteOff { note: 36, .. }));
    }

    #[test]
    fn parse_control_change() {
        let data = [0xB0, 7, 100]; // CC 7 (volume), value 100
        let messages = MidiMessage::parse(&data);
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], MidiMessage::ControlChange { controller: 7, value: 100, .. }));
    }
}
