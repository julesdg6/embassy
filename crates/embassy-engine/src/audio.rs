//! Audio backend: CPAL-based output device management.

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use std::sync::Arc;

/// Configuration for the audio output stream.
#[derive(Debug, Clone)]
pub struct AudioConfig {
    /// Sample rate in Hz (e.g. 48000).
    pub sample_rate: u32,
    /// Buffer size in frames (e.g. 256). Lower = lower latency, higher CPU.
    pub buffer_size: u32,
    /// Number of output channels (2 = stereo).
    pub channels: u16,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48000,
            buffer_size: 256,
            channels: 2,
        }
    }
}

/// Manages the CPAL audio output stream.
pub struct AudioBackend {
    config: AudioConfig,
    _stream: cpal::Stream,
}

impl AudioBackend {
    /// Open the default output device and start a stream.
    ///
    /// `callback` is invoked with interleaved f32 samples on the audio thread.
    /// It must not allocate, lock, or block.
    pub fn start<F>(config: AudioConfig, mut callback: F) -> Result<Self>
    where
        F: FnMut(&mut [f32]) + Send + 'static,
    {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .context("No audio output device found")?;

        let supported = device
            .default_output_config()
            .context("Failed to get default output config")?;

        tracing::info!(
            "Audio device: {} ({} Hz, {} ch, {:?})",
            device.name()?,
            supported.sample_rate().0,
            supported.channels(),
            supported.sample_format()
        );

        let stream_config = StreamConfig {
            channels: config.channels,
            sample_rate: cpal::SampleRate(config.sample_rate),
            buffer_size: cpal::BufferSize::Fixed(config.buffer_size),
        };

        // We output f32 samples. CPAL will convert if the device needs otherwise.
        let err_callback = |e: cpal::StreamError| {
            tracing::error!("Audio stream error: {:?}", e);
        };

        let stream = device
            .build_output_stream(
                &stream_config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    callback(data);
                },
                err_callback,
                None,
            )
            .context("Failed to build output stream")?;

        stream.play().context("Failed to start audio stream")?;

        Ok(Self {
            config,
            _stream: stream,
        })
    }

    /// Get the current audio configuration.
    pub fn config(&self) -> &AudioConfig {
        &self.config
    }
}
