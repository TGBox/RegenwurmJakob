//! Speedrun ghost: records the player's path through a stage and replays the best run.
//!
//! Samples are taken at a fixed rate in simulation time, so a recording replays identically
//! regardless of render frame rate. Positions are stored as whole pixels and serialized with
//! delta encoding to keep save files (and browser `localStorage`) small.

use super::math::Vec2;

/// Samples per second of simulation time.
pub const GHOST_SAMPLE_RATE: f32 = 20.0;
/// Upper bound on stored samples (~15 minutes) to cap save-file size.
pub const GHOST_MAX_SAMPLES: usize = 18_000;

#[derive(Debug, Clone, PartialEq)]
pub struct GhostTrack {
    /// Total run time in seconds when the recording was finished.
    pub run_time: f32,
    /// Player positions (top-left of the hitbox) sampled at `GHOST_SAMPLE_RATE`.
    pub samples: Vec<(i32, i32)>,
}

impl GhostTrack {
    /// Interpolated ghost position at `time` seconds into the run, or `None` once finished.
    pub fn position_at(&self, time: f32) -> Option<Vec2> {
        if self.samples.is_empty() || time < 0.0 {
            return None;
        }
        let t = time * GHOST_SAMPLE_RATE;
        let i = t.floor() as usize;
        if i + 1 >= self.samples.len() {
            return None;
        }
        let frac = t - i as f32;
        let (ax, ay) = self.samples[i];
        let (bx, by) = self.samples[i + 1];
        Some(Vec2::new(
            ax as f32 + (bx - ax) as f32 * frac,
            ay as f32 + (by - ay) as f32 * frac,
        ))
    }

    /// Encodes samples as `x:y` for the first point followed by `dx:dy` deltas, joined by `;`.
    pub fn encode_samples(&self) -> String {
        let mut out = String::with_capacity(self.samples.len() * 6);
        let mut prev = (0, 0);
        for (i, &(x, y)) in self.samples.iter().enumerate() {
            if i > 0 {
                out.push(';');
            }
            let (dx, dy) = (x - prev.0, y - prev.1);
            if dx == 0 && dy == 0 && i > 0 {
                // Empty entry means "did not move" and keeps idle stretches tiny.
            } else {
                out.push_str(&format!("{dx}:{dy}"));
            }
            prev = (x, y);
        }
        out
    }

    /// Decodes the format produced by [`GhostTrack::encode_samples`]. Returns `None` on corrupt data.
    pub fn decode_samples(encoded: &str) -> Option<Vec<(i32, i32)>> {
        if encoded.is_empty() {
            return Some(Vec::new());
        }
        let mut samples = Vec::new();
        let mut cur = (0i32, 0i32);
        for (i, part) in encoded.split(';').enumerate() {
            if i >= GHOST_MAX_SAMPLES {
                break;
            }
            if part.is_empty() {
                if i == 0 {
                    return None;
                }
            } else {
                let (dx, dy) = part.split_once(':')?;
                cur.0 = cur.0.checked_add(dx.parse().ok()?)?;
                cur.1 = cur.1.checked_add(dy.parse().ok()?)?;
            }
            samples.push(cur);
        }
        Some(samples)
    }
}

/// Collects samples while a stage is being played.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GhostRecorder {
    samples: Vec<(i32, i32)>,
    next_sample_time: f32,
}

impl GhostRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records the position if a new sample is due at `run_time`.
    pub fn record(&mut self, run_time: f32, pos: Vec2) {
        while run_time >= self.next_sample_time && self.samples.len() < GHOST_MAX_SAMPLES {
            self.samples
                .push((pos.x.round() as i32, pos.y.round() as i32));
            self.next_sample_time = self.samples.len() as f32 / GHOST_SAMPLE_RATE;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Finishes the recording and turns it into a replayable track.
    pub fn finish(&self, run_time: f32) -> GhostTrack {
        GhostTrack {
            run_time,
            samples: self.samples.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recorder_samples_at_fixed_rate_and_interpolates() {
        let mut rec = GhostRecorder::new();
        let dt = 1.0 / 120.0;
        for step in 0..=240 {
            let t = step as f32 * dt;
            rec.record(t, Vec2::new(t * 100.0, 50.0));
        }
        // 2 seconds at 20 Hz -> 41 samples (t = 0.00 .. 2.00 inclusive).
        let track = rec.finish(2.0);
        assert_eq!(track.samples.len(), 41);
        let mid = track.position_at(1.025).unwrap();
        assert!((mid.x - 102.5).abs() < 1.0, "{mid:?}");
        assert!(track.position_at(5.0).is_none());
    }

    #[test]
    fn test_encoding_round_trips_including_idle_runs() {
        let track = GhostTrack {
            run_time: 3.0,
            samples: vec![(100, 400), (100, 400), (100, 400), (104, 398), (-20, 0)],
        };
        let enc = track.encode_samples();
        assert_eq!(enc, "100:400;;;4:-2;-124:-398");
        assert_eq!(GhostTrack::decode_samples(&enc).unwrap(), track.samples);
    }

    #[test]
    fn test_decoding_rejects_garbage() {
        assert!(GhostTrack::decode_samples("1:2;x:3").is_none());
        assert!(GhostTrack::decode_samples(";1:2").is_none());
        assert!(GhostTrack::decode_samples("12").is_none());
    }
}
