//! Pattern: a step-sequenced rhythmic pattern.
//!
//! Patterns hold per-step note events with velocity, mirroring the MPC
//! step-sequencer model (16 steps default, adjustable 4–16).

use serde::{Deserialize, Serialize};

/// A single event within a pattern step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepEvent {
    /// MIDI note number (0–127). For drum kits this maps to a pad/slot.
    pub note: u8,
    /// Velocity 0–127.
    pub velocity: u8,
    /// Optional micro-timing offset in samples (signed, for swing/humanise).
    pub offset_samples: i32,
}

/// A step-sequenced pattern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pattern {
    /// Unique identifier within a project.
    pub id: String,
    /// Human-readable name shown in the UI.
    pub name: String,
    /// Number of steps (4–16 in GroovDeck terms; we allow more for later).
    pub step_count: u16,
    /// Steps per bar denominator (e.g. 4 = quarter-note steps, 8 = eighth).
    pub steps_per_bar: u16,
    /// Events keyed by step index.
    pub steps: Vec<Vec<StepEvent>>,
    /// Global tempo in BPM (60–200 per GroovDeck; we allow wider).
    pub tempo_bpm: f32,
    /// Swing amount 0.0–1.0 applied to odd steps.
    pub swing: f32,
}

impl Pattern {
    /// Create an empty pattern with the given step count.
    pub fn new(id: impl Into<String>, name: impl Into<String>, step_count: u16) -> Self {
        let steps = vec![Vec::new(); step_count as usize];
        Self {
            id: id.into(),
            name: name.into(),
            step_count,
            steps_per_bar: 4,
            steps,
            tempo_bpm: 120.0,
            swing: 0.0,
        }
    }

    /// Add an event to a step (step index wraps within step_count).
    pub fn add_event(&mut self, step: u16, event: StepEvent) {
        let idx = (step % self.step_count) as usize;
        if idx < self.steps.len() {
            self.steps[idx].push(event);
        }
    }

    /// Remove all events at a step.
    pub fn clear_step(&mut self, step: u16) {
        let idx = (step % self.step_count) as usize;
        if idx < self.steps.len() {
            self.steps[idx].clear();
        }
    }

    /// Toggle an event on/off at a step (for pad-style editing).
    pub fn toggle_event(&mut self, step: u16, note: u8, velocity: u8) -> bool {
        let idx = (step % self.step_count) as usize;
        if idx >= self.steps.len() {
            return false;
        }
        if let Some(pos) = self.steps[idx].iter().position(|e| e.note == note) {
            self.steps[idx].remove(pos);
            false
        } else {
            self.steps[idx].push(StepEvent {
                note,
                velocity,
                offset_samples: 0,
            });
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_pattern_is_empty() {
        let p = Pattern::new("p1", "Kick", 16);
        assert_eq!(p.step_count, 16);
        assert!(p.steps.iter().all(|s| s.is_empty()));
    }

    #[test]
    fn toggle_adds_and_removes() {
        let mut p = Pattern::new("p1", "Test", 4);
        assert!(p.toggle_event(0, 36, 100));
        assert_eq!(p.steps[0].len(), 1);
        assert!(!p.toggle_event(0, 36, 100));
        assert!(p.steps[0].is_empty());
    }

    #[test]
    fn step_wraps() {
        let mut p = Pattern::new("p1", "Test", 4);
        p.add_event(4, StepEvent { note: 38, velocity: 90, offset_samples: 0 });
        assert_eq!(p.steps[0].len(), 1);
    }
}
