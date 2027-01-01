//! Embassy: a Rust-based groove production station inspired by the Akai MPC One.
//!
//! This is the main binary that ties together the engine, MIDI, DSP, and UI.

use anyhow::Result;
use embassy_engine::{AudioConfig, Engine};
use embassy_midi::{BeatBoxMapper, MidiBackend, MidiMessage};
use embassy_ui::EmbassyApp;

fn main() -> Result<()> {
    // Initialise logging.
    tracing_subscriber::fmt::init();

    tracing::info!("Embassy — Rust groove production station");

    // Create the audio engine.
    let config = AudioConfig::default();
    let engine = Engine::new(config)?;

    // Get the command sender to pass to the UI.
    let command_sender = engine.command_sender();

    // TODO: start MIDI input and map BeatBox controls.
    // For now, we'll just log available ports.
    match embassy_midi::MidiBackend::list_input_ports() {
        Ok(ports) => {
            tracing::info!("Available MIDI input ports: {:?}", ports);
        }
        Err(e) => {
            tracing::warn!("Failed to list MIDI input ports: {}", e);
        }
    }

    // Start the audio engine on a dedicated thread.
    std::thread::spawn(move || {
        if let Err(e) = engine.start() {
            tracing::error!("Audio engine failed: {}", e);
        }
    });

    // Start the UI on the main thread (required for winit/egui).
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_resizable(true),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Embassy",
        native_options,
        Box::new(move |cc| {
            let mut app = EmbassyApp::new(cc);
            app.set_command_sender(command_sender);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    );

    // Note: Engine would normally run in a separate thread, but for now
    // we'll just keep the UI running. In a production version, you'd spawn
    // the audio engine on a dedicated thread with proper real-time priority.

    Ok(())
}
