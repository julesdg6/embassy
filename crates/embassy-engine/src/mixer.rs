//! Mixer: multi-track mixing with volume, pan, mute, solo.

use embassy_model::Track;

/// A simple stereo mixer.
pub struct Mixer {
    tracks: Vec<MixerTrack>,
}

/// Per-track mixer state (runtime, not serialised).
struct MixerTrack {
    id: String,
    volume: f32,
    pan: f32,
    muted: bool,
    solo: bool,
}

impl Mixer {
    /// Create a mixer from project tracks.
    pub fn from_tracks(tracks: &[Track]) -> Self {
        let mixer_tracks = tracks
            .iter()
            .map(|t| MixerTrack {
                id: t.id.clone(),
                volume: t.volume,
                pan: t.pan,
                muted: t.muted,
                solo: t.solo,
            })
            .collect();

        Self { tracks: mixer_tracks }
    }

    /// Process a stereo buffer in-place.
    ///
    /// `input` is interleaved stereo [L, R, L, R, ...].
    /// Each track's contribution should already be summed into `input` by the caller;
    /// this applies per-track gain/pan if you call `apply_track_gain` per track buffer.
    ///
    /// For simplicity, this version applies master gain and returns the buffer.
    pub fn process(&self, buffer: &mut [f32]) {
        // Master pass-through for now. Per-track processing happens in the engine.
        let _ = buffer;
    }

    /// Apply gain and pan to a stereo buffer for one track.
    pub fn apply_track_gain(&self, track_id: &str, buffer: &mut [f32], any_solo_active: bool) {
        let Some(track) = self.tracks.iter().find(|t| t.id == track_id) else {
            return;
        };

        if track.muted || (any_solo_active && !track.solo) {
            // Mute: zero out the buffer.
            for sample in buffer.iter_mut() {
                *sample = 0.0;
            }
            return;
        }

        let gain = track.volume;
        let l_gain = if track.pan < 0.0 {
            gain
        } else {
            gain * (1.0 - track.pan)
        };
        let r_gain = if track.pan > 0.0 {
            gain
        } else {
            gain * (1.0 + track.pan)
        };

        for chunk in buffer.chunks_exact_mut(2) {
            chunk[0] *= l_gain;
            chunk[1] *= r_gain;
        }
    }

    /// Update a track's mixer state.
    pub fn update_track(&mut self, track_id: &str, volume: f32, pan: f32, muted: bool, solo: bool) {
        if let Some(track) = self.tracks.iter_mut().find(|t| t.id == track_id) {
            track.volume = volume.clamp(0.0, 1.0);
            track.pan = pan.clamp(-1.0, 1.0);
            track.muted = muted;
            track.solo = solo;
        }
    }

    /// Check if any track is soloed.
    pub fn any_solo_active(&self) -> bool {
        self.tracks.iter().any(|t| t.solo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embassy_model::Track;

    #[test]
    fn mixer_from_tracks() {
        let tracks = vec![
            Track::new("t1", "Drums"),
            Track::new("t2", "Bass"),
        ];
        let mixer = Mixer::from_tracks(&tracks);
        assert!(!mixer.any_solo_active());
    }

    #[test]
    fn apply_gain_mutes() {
        let tracks = vec![Track::new("t1", "Drums")];
        let mut mixer = Mixer::from_tracks(&tracks);
        mixer.update_track("t1", 0.8, 0.0, true, false);

        let mut buffer = vec![1.0, 1.0, 1.0, 1.0];
        mixer.apply_track_gain("t1", &mut buffer, false);
        assert!(buffer.iter().all(|&s| s == 0.0));
    }
}
