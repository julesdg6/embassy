//! Sampler: sample loading and playback with time-stretching.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::Path;

/// A loaded sample (mono or stereo).
#[derive(Debug, Clone)]
pub struct Sample {
    /// Unique identifier (usually the file path or name).
    pub id: String,
    /// Sample data (interleaved if stereo).
    pub data: Vec<f32>,
    /// Sample rate.
    pub sample_rate: u32,
    /// Number of channels (1 = mono, 2 = stereo).
    pub channels: u16,
    /// Loop start point (in samples). None = no loop.
    pub loop_start: Option<u32>,
    /// Loop end point (in samples).
    pub loop_end: Option<u32>,
}

impl Sample {
    /// Length in samples.
    pub fn length_samples(&self) -> u32 {
        (self.data.len() / self.channels as usize) as u32
    }

    /// Length in seconds.
    pub fn duration_secs(&self) -> f32 {
        self.length_samples() as f32 / self.sample_rate as f32
    }
}

/// Sampler engine: holds loaded samples and triggers playback.
pub struct Sampler {
    samples: HashMap<String, Sample>,
    /// Active voice for each playing sample.
    voices: HashMap<String, Voice>,
}

/// A single playing voice (sample instance).
#[derive(Debug)]
struct Voice {
    sample_id: String,
    position: usize,
    velocity: f32,
    active: bool,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            samples: HashMap::new(),
            voices: HashMap::new(),
        }
    }

    /// Load a sample from a WAV file.
    pub fn load_wav(&mut self, path: &Path) -> Result<()> {
        tracing::info!("Loading sample: {:?}", path);

        let reader = hound::WavReader::open(path)
            .context(format!("Failed to open WAV file: {:?}", path))?;

        let spec = reader.spec();
        let channels = spec.channels as u16;
        let sample_rate = spec.sample_rate;

        // Read all samples and convert to f32.
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Int => {
                let max_val = (1u32 << (spec.bits_per_sample - 1)) as f32;
                reader
                    .into_samples::<i32>()
                    .filter_map(|s| s.ok())
                    .map(|s| s as f32 / max_val)
                    .collect()
            }
            hound::SampleFormat::Float => {
                reader
                    .into_samples::<f32>()
                    .filter_map(|s| s.ok())
                    .collect()
            }
        };

        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("Invalid file name")?
            .to_string();

        let sample = Sample {
            id: id.clone(),
            data: samples,
            sample_rate,
            channels,
            loop_start: None,
            loop_end: None,
        };

        tracing::info!(
            "Loaded sample '{}' ({} Hz, {} ch, {:.2}s)",
            id,
            sample_rate,
            channels,
            sample.duration_secs()
        );

        self.samples.insert(id, sample);
        Ok(())
    }

    /// Add a sample directly (for testing or programmatic loading).
    pub fn add_sample(&mut self, sample: Sample) {
        self.samples.insert(sample.id.clone(), sample);
    }

    /// Get a sample by id.
    pub fn get(&self, id: &str) -> Option<&Sample> {
        self.samples.get(id)
    }

    /// List all loaded sample ids.
    pub fn list_samples(&self) -> Vec<&str> {
        self.samples.keys().map(|s| s.as_str()).collect()
    }

    /// Unload a sample.
    pub fn unload(&mut self, id: &str) -> Option<Sample> {
        self.samples.remove(id)
    }

    /// Trigger a sample by id at a given velocity.
    pub fn trigger(&mut self, id: &str, velocity: f32) {
        if let Some(_sample) = self.samples.get(id) {
            tracing::debug!("Triggering sample '{}' at velocity {}", id, velocity);
            
            // Stop any existing voice for this sample.
            self.voices.insert(id.to_string(), Voice {
                sample_id: id.to_string(),
                position: 0,
                velocity,
                active: true,
            });
        } else {
            tracing::warn!("Sample '{}' not found", id);
        }
    }

    /// Process one frame of audio (returns stereo output).
    pub fn process_frame(&mut self) -> [f32; 2] {
        let mut output = [0.0, 0.0];
        
        for voice in self.voices.values_mut() {
            if !voice.active {
                continue;
            }
            
            if let Some(sample) = self.samples.get(&voice.sample_id) {
                if voice.position < sample.data.len() {
                    // Get sample data (handle mono/stereo).
                    let idx = voice.position * sample.channels as usize;
                    
                    if sample.channels == 1 {
                        // Mono: duplicate to both channels.
                        let s = sample.data[idx] * voice.velocity;
                        output[0] += s;
                        output[1] += s;
                    } else {
                        // Stereo: use as-is.
                        output[0] += sample.data[idx] * voice.velocity;
                        if idx + 1 < sample.data.len() {
                            output[1] += sample.data[idx + 1] * voice.velocity;
                        }
                    }
                    
                    voice.position += 1;
                } else {
                    // Sample finished.
                    voice.active = false;
                }
            }
        }
        
        // Clean up inactive voices.
        self.voices.retain(|_, v| v.active);
        
        output
    }
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampler_add_and_get() {
        let mut sampler = Sampler::new();
        let sample = Sample {
            id: "test".to_string(),
            data: vec![0.0; 48000], // 1 second at 48kHz
            sample_rate: 48000,
            channels: 1,
            loop_start: None,
            loop_end: None,
        };
        sampler.add_sample(sample);

        assert!(sampler.get("test").is_some());
        assert_eq!(sampler.list_samples(), vec!["test"]);
    }

    #[test]
    fn sample_duration() {
        let sample = Sample {
            id: "test".to_string(),
            data: vec![0.0; 96000], // 2 seconds at 48kHz, stereo
            sample_rate: 48000,
            channels: 2,
            loop_start: None,
            loop_end: None,
        };
        assert_eq!(sample.length_samples(), 48000);
        assert!((sample.duration_secs() - 1.0).abs() < 0.001);
    }
}
