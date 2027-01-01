//! Embassy App: main egui application for the groove production station.

use eframe::egui;
use embassy_model::Project;
use embassy_engine::{Engine, EngineCommand};
use std::sync::Arc;
use std::sync::Mutex;

/// Main application state.
pub struct EmbassyApp {
    project: Project,
    /// Current view/tab.
    current_view: View,
    /// Engine command sender (cloned from main engine).
    command_sender: Option<crossbeam::channel::Sender<EngineCommand>>,
}

#[derive(PartialEq, Clone, Copy)]
enum View {
    Sequencer,
    Mixer,
    Sampler,
    Effects,
}

impl EmbassyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Create a default project with some starter patterns and tracks.
        let mut project = Project::new("New Project");
        
        // Add a few starter patterns
        let kick_pattern = embassy_model::Pattern::new("pat-1", "Kick Pattern", 16);
        let snare_pattern = embassy_model::Pattern::new("pat-2", "Snare Pattern", 16);
        let hihat_pattern = embassy_model::Pattern::new("pat-3", "HiHat Pattern", 16);
        
        project.add_pattern(kick_pattern);
        project.add_pattern(snare_pattern);
        project.add_pattern(hihat_pattern);
        
        // Add some starter tracks (replace the default track)
        project.tracks.clear();
        let kick_track = embassy_model::Track {
            id: "track-1".to_string(),
            name: "Kick Drum".to_string(),
            volume: 0.8,
            pan: 0.0,
            muted: false,
            solo: false,
            fx_sends: vec![0.0; 4],
            clips: Vec::new(),
        };
        
        let snare_track = embassy_model::Track {
            id: "track-2".to_string(),
            name: "Snare Drum".to_string(),
            volume: 0.7,
            pan: 0.0,
            muted: false,
            solo: false,
            fx_sends: vec![0.0; 4],
            clips: Vec::new(),
        };
        
        let hihat_track = embassy_model::Track {
            id: "track-3".to_string(),
            name: "Hi-Hat".to_string(),
            volume: 0.6,
            pan: 0.0,
            muted: false,
            solo: false,
            fx_sends: vec![0.0; 4],
            clips: Vec::new(),
        };
        
        project.tracks.push(kick_track);
        project.tracks.push(snare_track);
        project.tracks.push(hihat_track);

        Self {
            project,
            current_view: View::Sequencer,
            command_sender: None,
        }
    }

    /// Set the engine command sender (called from main after engine starts).
    pub fn set_command_sender(&mut self, sender: crossbeam::channel::Sender<EngineCommand>) {
        self.command_sender = Some(sender);
    }
}

impl eframe::App for EmbassyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top bar: transport controls.
        egui::TopBottomPanel::top("transport").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("▶ Play").clicked() {
                    if let Some(ref sender) = self.command_sender {
                        let _ = sender.send(EngineCommand::Play);
                    }
                }
                if ui.button("⏹ Stop").clicked() {
                    if let Some(ref sender) = self.command_sender {
                        let _ = sender.send(EngineCommand::Stop);
                    }
                }
                if ui.button("⏺ Rec").clicked() {
                    if let Some(ref sender) = self.command_sender {
                        let _ = sender.send(EngineCommand::Record);
                    }
                }

                ui.separator();

                ui.label(format!("BPM: {:.1}", self.project.master_tempo));
                let mut tempo = self.project.master_tempo;
                if ui.add(egui::DragValue::new(&mut tempo).range(60.0..=200.0)).changed() {
                    self.project.master_tempo = tempo;
                    if let Some(ref sender) = self.command_sender {
                        let _ = sender.send(EngineCommand::SetTempo(tempo));
                    }
                }

                ui.separator();

                ui.selectable_value(&mut self.current_view, View::Sequencer, "Sequencer");
                ui.selectable_value(&mut self.current_view, View::Mixer, "Mixer");
                ui.selectable_value(&mut self.current_view, View::Sampler, "Sampler");
                ui.selectable_value(&mut self.current_view, View::Effects, "Effects");
            });
        });

        // Central panel: current view.
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_view {
                View::Sequencer => self.draw_sequencer(ui),
                View::Mixer => self.draw_mixer(ui),
                View::Sampler => self.draw_sampler(ui),
                View::Effects => self.draw_effects(ui),
            }
        });
    }
}

impl EmbassyApp {
    fn draw_sequencer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Step Sequencer");

        // Draw pattern selector
        ui.horizontal(|ui| {
            if ui.button("+ New Pattern").clicked() {
                let id = format!("pat-{}", self.project.patterns.len() + 1);
                self.project.add_pattern(embassy_model::Pattern::new(id, "New Pattern", 16));
            }
        });

        ui.separator();

        // Draw each pattern's step grid
        let mut remove_idx = None;
        let mut toggle_step: Option<(usize, u16)> = None;
        
        for (idx, pattern) in self.project.patterns.iter().enumerate() {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(&pattern.name);
                    ui.label(format!("({} steps)", pattern.step_count));
                    
                    if ui.button("🗑").clicked() {
                        remove_idx = Some(idx);
                    }
                });

                // Draw 4x4 step grid (or adapt to step_count)
                let cols = 4;
                let rows = (pattern.step_count as usize + cols - 1) / cols;

                egui::Grid::new(format!("grid-{}", pattern.id))
                    .num_columns(cols)
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        for row in 0..rows {
                            for col in 0..cols {
                                let step_idx = (row * cols + col) as u16;
                                if step_idx >= pattern.step_count {
                                    break;
                                }

                                // Check if this step has any events
                                let has_event = !pattern.steps[step_idx as usize].is_empty();

                                // Draw pad button
                                let button_text = if has_event { "●" } else { "○" };
                                let button_color = if has_event {
                                    egui::Color32::from_rgb(100, 200, 100)
                                } else {
                                    egui::Color32::from_gray(60)
                                };

                                let response = ui.add(
                                    egui::Button::new(button_text)
                                        .fill(button_color)
                                        .min_size(egui::vec2(50.0, 50.0))
                                );

                                // Toggle event on click
                                if response.clicked() {
                                    toggle_step = Some((idx, step_idx));
                                }

                                // Show step number
                                ui.label(format!("{}", step_idx + 1));
                            }
                            ui.end_row();
                        }
                    });
            });
        }

        if self.project.patterns.is_empty() {
            ui.label("No patterns yet. Click '+ New Pattern' to create one.");
        }

        // Handle deferred actions after loop to avoid borrow issues.
        if let Some((pattern_idx, step_idx)) = toggle_step {
            if let Some(pattern) = self.project.patterns.get_mut(pattern_idx) {
                pattern.toggle_event(step_idx, 36, 100); // note 36 = kick drum
            }

            // Send command to engine to trigger sample
            if let Some(ref sender) = self.command_sender {
                let _ = sender.send(EngineCommand::TriggerSample {
                    id: format!("pad-{}", step_idx + 1),
                    velocity: 0.8,
                });
            }

            tracing::info!("Toggled step {}", step_idx);
        }

        if let Some(idx) = remove_idx {
            self.project.patterns.remove(idx);
        }
    }

    fn draw_mixer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Mixer");

        if self.project.tracks.is_empty() {
            ui.label("No tracks loaded yet.");
            return;
        }

        for track_idx in 0..self.project.tracks.len() {
            let track = &mut self.project.tracks[track_idx];
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(&track.name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("🗑").clicked() {
                            // TODO: remove track
                        }
                    });
                });

                ui.add(egui::Slider::new(&mut track.volume, 0.0..=1.0).text("Volume"));
                ui.add(egui::Slider::new(&mut track.pan, -1.0..=1.0).text("Pan"));
                
                ui.horizontal(|ui| {
                    ui.checkbox(&mut track.muted, "Mute");
                    ui.checkbox(&mut track.solo, "Solo");
                });
            });
        }
    }

    fn draw_sampler(&mut self, ui: &mut egui::Ui) {
        ui.heading("Sample Browser");

        ui.horizontal(|ui| {
            if ui.button("📁 Load Sample").clicked() {
                // For now, load a test sample from a known path.
                // In a real implementation, this would open a file dialog.
                let test_path = "/home/julesd/test-kick.wav";
                if let Some(ref sender) = self.command_sender {
                    let _ = sender.send(EngineCommand::LoadSample {
                        path: test_path.to_string(),
                        id: "test-kick".to_string(),
                    });
                }
            }
            if ui.button("🔄 Refresh").clicked() {
                tracing::info!("Refresh clicked");
            }
        });

        ui.separator();

        // Display loaded samples
        if self.project.tracks.is_empty() {
            ui.label("No samples loaded. Click 'Load Sample' to add WAV files.");
        } else {
            for track in &self.project.tracks {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(&track.name);
                        if ui.button("▶ Preview").clicked() {
                            if let Some(ref sender) = self.command_sender {
                                let _ = sender.send(EngineCommand::TriggerSample {
                                    id: track.id.clone(),
                                    velocity: 0.8,
                                });
                            }
                        }
                    });
                });
            }
        }

        ui.separator();

        ui.group(|ui| {
            ui.heading("Sample Settings");
            ui.label("Sample rate conversion: Auto");
            ui.label("Pitch shift: 0 semitones");
            ui.label("Time stretch: 1.0x");
        });
    }

    fn draw_effects(&mut self, ui: &mut egui::Ui) {
        ui.heading("Effects");
        
        ui.group(|ui| {
            ui.heading("Master Effects");
            let mut reverb = 0.0;
            let mut delay = 0.0;
            let mut distortion = 0.0;
            
            ui.add(egui::Slider::new(&mut reverb, 0.0..=1.0).text("Reverb"));
            ui.add(egui::Slider::new(&mut delay, 0.0..=1.0).text("Delay"));
            ui.add(egui::Slider::new(&mut distortion, 0.0..=1.0).text("Distortion"));
        });

        ui.separator();
        
        ui.label("Per-track effects coming soon...");
    }
}
