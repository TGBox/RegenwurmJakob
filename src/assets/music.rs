//! Original level music: a small synthesizer band that plays 16-bar songs from short motifs.
//!
//! Every note is mixed into a circular buffer, so tails wrap around and the loops have no seam.

use std::f32::consts::TAU;

const STEPS_PER_BAR: usize = 16;
const BARS: usize = 16;
/// Rest inside a motif.
const R: i32 = i32::MIN;

const HARMONIC_MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 11];
const PHRYGIAN_DOMINANT: [i32; 7] = [0, 1, 4, 5, 7, 8, 10];
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const LYDIAN: [i32; 7] = [0, 2, 4, 6, 7, 9, 11];
const MIXOLYDIAN: [i32; 7] = [0, 2, 4, 5, 7, 9, 10];
const DORIAN: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Voice {
    Reed,
    Buzz,
    Flute,
    /// Glides between notes with a wide wobble.
    Theremin,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Groove {
    /// Bass on the beat, chords in between.
    Polka,
    Drive,
    Tango,
    Shuffle,
    Disco,
}

/// Notes are scale degrees relative to the current chord, so every motif fits the harmony.
struct Song {
    bpm: f32,
    /// Midi note of the lowest scale degree used by the bass.
    root: i32,
    scale: [i32; 7],
    chords: [i32; 8],
    bridge: [i32; 4],
    motif: [i32; 16],
    answer: [i32; 16],
    voice: Voice,
    groove: Groove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tune {
    Schrottopia,
    Rallye,
    Amt,
    Rohrbruch,
    Schnodder,
    Suppenlabor,
    Knoedel,
    Ohrwurmhausen,
    Kompostkeller,
    Garten,
    Boss,
}

impl Tune {
    #[cfg(test)]
    const ALL: [Tune; 11] = [
        Tune::Schrottopia,
        Tune::Rallye,
        Tune::Amt,
        Tune::Rohrbruch,
        Tune::Schnodder,
        Tune::Suppenlabor,
        Tune::Knoedel,
        Tune::Ohrwurmhausen,
        Tune::Kompostkeller,
        Tune::Garten,
        Tune::Boss,
    ];

    fn song(self) -> Song {
        match self {
            // Drunken scrapyard polka.
            Tune::Schrottopia => Song {
                bpm: 142.0,
                root: 38,
                scale: HARMONIC_MINOR,
                chords: [0, 0, 3, 4, 0, 5, 4, 0],
                bridge: [2, 6, 5, 4],
                motif: [4, R, 4, 5, 4, 2, 0, R, 2, 2, R, 1, 0, R, -3, R],
                answer: [0, 2, 4, 7, R, 6, 7, R, 4, R, 5, 4, 2, 1, 0, R],
                voice: Voice::Reed,
                groove: Groove::Polka,
            },
            Tune::Rallye => Song {
                bpm: 168.0,
                root: 40,
                scale: MIXOLYDIAN,
                chords: [0, 0, 6, 3, 0, 0, 6, 4],
                bridge: [3, 3, 1, 4],
                motif: [0, 2, 4, R, 7, R, 4, 2, 5, R, 4, R, 2, 4, 1, R],
                answer: [7, R, 7, 6, R, 4, 6, R, 7, 8, 9, R, 7, 4, 2, R],
                voice: Voice::Buzz,
                groove: Groove::Drive,
            },
            // Tango of the waiting room.
            Tune::Amt => Song {
                bpm: 118.0,
                root: 40,
                scale: PHRYGIAN_DOMINANT,
                chords: [0, 0, 1, 0, 3, 0, 1, 0],
                bridge: [5, 3, 1, 1],
                motif: [0, R, R, 1, 2, R, 1, 0, 4, R, R, 3, 2, 1, 0, R],
                answer: [7, R, 6, 5, 4, R, R, 5, 4, 3, 2, R, 1, R, 0, R],
                voice: Voice::Reed,
                groove: Groove::Tango,
            },
            Tune::Rohrbruch => Song {
                bpm: 112.0,
                root: 41,
                scale: LYDIAN,
                chords: [0, 1, 0, 4, 5, 1, 4, 0],
                bridge: [2, 5, 1, 4],
                motif: [4, R, 6, R, 7, 6, 4, R, 3, R, 4, R, 2, R, R, R],
                answer: [0, 2, 4, 6, 8, R, 7, R, 6, 4, R, 3, 4, R, R, R],
                voice: Voice::Flute,
                groove: Groove::Shuffle,
            },
            Tune::Schnodder => Song {
                bpm: 136.0,
                root: 43,
                scale: DORIAN,
                chords: [0, 3, 0, 3, 0, 3, 6, 0],
                bridge: [2, 3, 5, 6],
                motif: [0, R, 0, 2, R, 3, 2, 0, R, 0, 4, R, 3, 2, R, R],
                answer: [7, 6, R, 4, 6, R, 4, 3, R, 2, 3, 2, 0, R, -2, R],
                voice: Voice::Theremin,
                groove: Groove::Shuffle,
            },
            // Mad science for wobbling soup.
            Tune::Suppenlabor => Song {
                bpm: 124.0,
                root: 45,
                scale: HARMONIC_MINOR,
                chords: [0, 4, 0, 5, 3, 0, 4, 0],
                bridge: [5, 2, 3, 4],
                motif: [0, R, 4, R, 6, R, 7, R, 5, R, 4, R, 1, 2, R, R],
                answer: [2, 4, R, 7, R, 6, R, 5, 4, R, R, 2, 1, R, 0, R],
                voice: Voice::Theremin,
                groove: Groove::Tango,
            },
            // A walk with a nervous dumpling.
            Tune::Knoedel => Song {
                bpm: 128.0,
                root: 43,
                scale: MAJOR,
                chords: [0, 5, 3, 4, 0, 5, 1, 4],
                bridge: [3, 2, 1, 4],
                motif: [4, 2, R, 0, 2, R, 4, R, 5, 4, R, 2, 1, R, 2, R],
                answer: [0, R, 1, 2, R, 4, 7, R, 6, R, 4, 5, 4, R, 2, R],
                voice: Voice::Flute,
                groove: Groove::Polka,
            },
            Tune::Ohrwurmhausen => Song {
                bpm: 126.0,
                root: 45,
                scale: HARMONIC_MINOR,
                chords: [0, 0, 5, 4, 0, 0, 3, 4],
                bridge: [5, 6, 0, 4],
                motif: [0, 0, R, 2, 0, R, 4, R, 0, 0, R, 2, 4, 3, 2, R],
                answer: [4, 4, R, 5, 4, R, 2, R, 3, 3, R, 4, 2, 1, 0, R],
                voice: Voice::Buzz,
                groove: Groove::Disco,
            },
            Tune::Kompostkeller => Song {
                bpm: 98.0,
                root: 38,
                scale: DORIAN,
                chords: [0, 0, 6, 0, 3, 0, 4, 0],
                bridge: [5, 3, 6, 4],
                motif: [0, R, R, 2, 3, R, 2, R, 0, R, -1, R, 0, R, R, R],
                answer: [4, R, 3, R, 2, 3, R, 0, R, R, 1, R, -3, R, R, R],
                voice: Voice::Reed,
                groove: Groove::Shuffle,
            },
            // Tiptoeing between the hedges, slow enough to think.
            Tune::Garten => Song {
                bpm: 100.0,
                root: 43,
                scale: MIXOLYDIAN,
                chords: [0, 3, 0, 6, 5, 3, 4, 0],
                bridge: [3, 1, 6, 4],
                motif: [2, R, 4, R, R, 3, 2, R, 0, R, 1, 2, R, R, -1, R],
                answer: [4, R, R, 6, 5, R, 4, 2, R, R, 3, R, 1, 0, R, R],
                voice: Voice::Flute,
                groove: Groove::Tango,
            },
            Tune::Boss => Song {
                bpm: 160.0,
                root: 36,
                scale: PHRYGIAN_DOMINANT,
                chords: [0, 0, 1, 1, 0, 0, 3, 1],
                bridge: [5, 5, 6, 1],
                motif: [0, 0, 7, 0, R, 6, 5, 4, 0, 0, 5, 0, R, 4, 2, 1],
                answer: [7, R, 8, 7, 5, R, 4, R, 7, 8, 9, 8, 7, 5, 4, 1],
                voice: Voice::Buzz,
                groove: Groove::Drive,
            },
        }
    }
}

struct Mixer {
    rate: f32,
    out: Vec<f32>,
    noise: u32,
}

impl Mixer {
    fn add(&mut self, index: usize, value: f32) {
        let len = self.out.len();
        self.out[index % len] += value;
    }

    fn next_noise(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        (self.noise >> 16) as f32 / 32768.0 - 1.0
    }

    /// Plays one tone; `from_hz` starts a glide. `wave` maps a phase in turns to -1..1.
    fn tone(
        &mut self,
        start: f32,
        secs: f32,
        (from_hz, hz): (f32, f32),
        amp: f32,
        vibrato: f32,
        wave: fn(f32) -> f32,
    ) {
        const ATTACK: f32 = 0.006;
        const RELEASE: f32 = 0.05;
        let first = (start * self.rate) as usize;
        let count = ((secs + RELEASE) * self.rate) as usize;
        let mut phase = 0.0_f32;
        for i in 0..count {
            let t = i as f32 / self.rate;
            let glide = (t / 0.09).min(1.0);
            let wobble = 1.0 + vibrato * (t * TAU * 6.0).sin() * (t * 5.0).min(1.0);
            phase = (phase + (from_hz + (hz - from_hz) * glide) * wobble / self.rate).fract();
            let release = ((secs + RELEASE - t) / RELEASE).clamp(0.0, 1.0);
            let env = (t / ATTACK).min(1.0) * release * (1.0 - 0.45 * (t / secs).min(1.0));
            self.add(first + i, wave(phase) * amp * env);
        }
    }

    fn kick(&mut self, start: f32) {
        let first = (start * self.rate) as usize;
        let mut phase = 0.0_f32;
        for i in 0..(0.16 * self.rate) as usize {
            let t = i as f32 / self.rate;
            phase += (48.0 + 120.0 * (-t * 40.0).exp()) / self.rate;
            let env = (-t * 20.0).exp() * (1.0 - t / 0.16);
            self.add(first + i, (phase * TAU).sin() * 0.42 * env);
        }
    }

    fn hit(&mut self, start: f32, secs: f32, amp: f32, body_hz: f32) {
        let first = (start * self.rate) as usize;
        let mut last = 0.0;
        for i in 0..(secs * self.rate) as usize {
            let t = i as f32 / self.rate;
            let env = (1.0 - t / secs).powi(3) * (t / 0.001).min(1.0);
            let n = self.next_noise();
            // Difference of neighbours is a cheap high-pass: hats get crisp instead of rumbling.
            let bright = (n - last) * 0.5;
            last = n;
            let body = (t * body_hz * TAU).sin() * 0.7;
            let tone = if body_hz > 0.0 { body } else { 0.0 };
            self.add(first + i, (bright + tone) * amp * env);
        }
    }
}

fn reed(p: f32) -> f32 {
    let s = (p * TAU).sin();
    (s + 0.5 * (p * 2.0 * TAU).sin() + 0.35 * (p * 3.0 * TAU).sin()) * 0.6
}

fn buzz(p: f32) -> f32 {
    ((p * TAU).sin() + (p * 3.0 * TAU).sin() / 3.0 + (p * 5.0 * TAU).sin() / 5.0) * 0.8
}

fn flute(p: f32) -> f32 {
    (p * TAU).sin() * 0.9 + (p * 2.0 * TAU).sin() * 0.12
}

fn tuba(p: f32) -> f32 {
    ((p * TAU).sin() + 0.45 * (p * 2.0 * TAU).sin() + 0.2 * (p * 3.0 * TAU).sin()) * 0.65
}

/// Frequency of a scale degree; degrees may leave the octave in both directions.
fn degree_hz(song: &Song, degree: i32, octave: i32) -> f32 {
    let midi = song.root
        + song.scale[degree.rem_euclid(7) as usize]
        + 12 * (degree.div_euclid(7) + octave);
    440.0 * 2.0_f32.powf((midi - 69) as f32 / 12.0)
}

impl Song {
    fn chord(&self, bar: usize) -> i32 {
        match bar {
            8..=11 => self.bridge[bar - 8],
            _ => self.chords[bar % 8],
        }
    }

    fn swing(&self) -> f32 {
        match self.groove {
            Groove::Shuffle => 0.30,
            Groove::Polka => 0.08,
            _ => 0.0,
        }
    }
}

struct Band<'a> {
    song: &'a Song,
    step: f32,
    mix: Mixer,
}

impl Band<'_> {
    /// Start time of a sixteenth; swing delays the second eighth of each beat.
    fn at(&self, bar: usize, step: usize) -> f32 {
        let late = if step % 4 >= 2 {
            self.song.swing()
        } else {
            0.0
        };
        ((bar * STEPS_PER_BAR + step) as f32 + late) * self.step
    }

    fn bass(&mut self, bar: usize) {
        let chord = self.song.chord(bar);
        // (step, degree above the chord root, length in steps)
        let notes: &[(usize, i32, f32)] = match self.song.groove {
            Groove::Polka => &[(0, 0, 2.5), (8, 4, 2.5), (14, 4, 1.5)],
            Groove::Drive => &[
                (0, 0, 1.6),
                (2, 0, 1.2),
                (4, 7, 1.6),
                (6, 0, 1.2),
                (8, 0, 1.6),
                (10, 4, 1.2),
                (12, 7, 1.6),
                (14, 4, 1.2),
            ],
            Groove::Tango => &[(0, 0, 4.0), (6, 4, 1.6), (8, 7, 3.0), (12, 4, 3.0)],
            Groove::Shuffle => &[
                (0, 0, 3.0),
                (4, 2, 2.6),
                (8, 4, 3.0),
                (12, 5, 1.6),
                (14, 4, 1.4),
            ],
            Groove::Disco => &[
                (0, 0, 1.4),
                (2, 7, 1.0),
                (4, 0, 1.4),
                (6, 7, 1.0),
                (8, 0, 1.4),
                (10, 7, 1.0),
                (12, 4, 1.4),
                (14, 7, 1.0),
            ],
        };
        for &(step, degree, len) in notes {
            let hz = degree_hz(self.song, chord + degree, 0);
            let start = self.at(bar, step);
            self.mix
                .tone(start, len * self.step, (hz, hz), 0.24, 0.0, tuba);
        }
    }

    fn chords(&mut self, bar: usize) {
        let steps: &[usize] = match self.song.groove {
            Groove::Polka => &[4, 12],
            Groove::Drive | Groove::Disco => &[2, 6, 10, 14],
            Groove::Tango => &[3, 6, 12],
            Groove::Shuffle => &[6, 14],
        };
        for &step in steps {
            for third in [0, 2, 4] {
                let hz = degree_hz(self.song, self.song.chord(bar) + third, 1);
                let start = self.at(bar, step);
                self.mix
                    .tone(start, 1.1 * self.step, (hz, hz), 0.055, 0.0, reed);
            }
        }
    }

    /// Two bars of melody in eighths. The last round climbs an octave and gets a second voice.
    fn melody(&mut self, bar: usize) {
        let phrase = bar / 2;
        let bridge = (8..12).contains(&bar);
        let notes = if bridge || phrase % 2 == 1 {
            self.song.answer
        } else {
            self.song.motif
        };
        let (wave, vibrato): (fn(f32) -> f32, f32) = match self.song.voice {
            Voice::Reed => (reed, 0.006),
            Voice::Buzz => (buzz, 0.004),
            Voice::Flute => (flute, 0.008),
            Voice::Theremin => (flute, 0.022),
        };
        let mut previous: Option<f32> = None;
        for (i, &note) in notes.iter().enumerate() {
            if note == R {
                continue;
            }
            let (b, step) = (bar + i / 8, i % 8 * 2);
            let held = notes[i + 1..].iter().take_while(|&&n| n == R).count();
            let len = (2 * (held.min(2) + 1)) as f32 * self.step * 0.9;
            let hz = degree_hz(self.song, self.song.chord(b) + note, 2);
            let from = match previous {
                Some(p) if self.song.voice == Voice::Theremin => p,
                // A little scoop on accented notes keeps it cheeky.
                _ if i % 8 == 0 => hz * 0.92,
                _ => hz,
            };
            previous = Some(hz);
            let start = self.at(b, step);
            self.mix.tone(start, len, (from, hz), 0.15, vibrato, wave);
            if bar >= 12 {
                let second = degree_hz(self.song, self.song.chord(b) + note + 2, 2);
                self.mix
                    .tone(start, len, (second, second), 0.06, vibrato, flute);
            }
        }
    }

    fn drums(&mut self, bar: usize) {
        let (kicks, snares, hats): (&[usize], &[usize], &[usize]) = match self.song.groove {
            Groove::Polka => (&[0, 8], &[4, 12], &[2, 6, 10, 14]),
            Groove::Drive => (&[0, 6, 8], &[4, 12], &[0, 2, 4, 6, 8, 10, 12, 14]),
            Groove::Tango => (&[0, 6, 8, 12], &[14], &[0, 1, 2, 3, 6, 7, 8, 10, 11, 12]),
            Groove::Shuffle => (&[0, 8, 10], &[4, 12], &[0, 4, 6, 8, 12, 14]),
            Groove::Disco => (&[0, 4, 8, 12], &[4, 12], &[2, 6, 10, 14, 15]),
        };
        for &s in kicks {
            let start = self.at(bar, s);
            self.mix.kick(start);
        }
        for &s in snares {
            let start = self.at(bar, s);
            self.mix.hit(start, 0.13, 0.24, 190.0);
        }
        for &s in hats {
            let start = self.at(bar, s);
            self.mix.hit(start, 0.045, 0.13, 0.0);
        }
        if bar % 4 == 3 {
            // Fill: clattering pots and a slide whistle.
            for (k, hz) in [620.0, 780.0, 540.0, 910.0].into_iter().enumerate() {
                let start = self.at(bar, 12 + k);
                self.mix.hit(start, 0.09, 0.15, hz);
            }
            let up = bar % 8 == 3;
            let range = if up { (420.0, 1500.0) } else { (1300.0, 330.0) };
            let start = self.at(bar, 13);
            self.slide(start, 3.0 * self.step, range);
        }
    }

    fn slide(&mut self, start: f32, secs: f32, (from, to): (f32, f32)) {
        let first = (start * self.mix.rate) as usize;
        let count = (secs * self.mix.rate) as usize;
        let mut phase = 0.0_f32;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase = (phase + (from + (to - from) * t) / self.mix.rate).fract();
            let env = (t * std::f32::consts::PI).sin();
            self.mix.add(first + i, flute(phase) * 0.07 * env);
        }
    }
}

/// Renders a complete loop with an even loudness for all songs.
pub fn render_tune(tune: Tune, sample_rate: u32) -> Vec<i16> {
    const LOUDNESS: f32 = 0.10;
    let song = tune.song();
    let step = 60.0 / song.bpm / 4.0;
    let rate = sample_rate as f32;
    let total = ((BARS * STEPS_PER_BAR) as f32 * step * rate) as usize;
    let mut band = Band {
        song: &song,
        step,
        mix: Mixer {
            rate,
            out: vec![0.0; total],
            noise: 0x1234_5679,
        },
    };
    for bar in 0..BARS {
        band.bass(bar);
        band.chords(bar);
        band.drums(bar);
        if bar % 2 == 0 {
            band.melody(bar);
        }
    }
    let out = band.mix.out;
    let power = out.iter().map(|v| v * v).sum::<f32>() / total as f32;
    let gain = LOUDNESS / power.sqrt().max(1e-6);
    out.iter()
        .map(|v| ((v * gain).tanh() * 32_767.0) as i16)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tunes_are_long_loud_and_loop_without_a_seam() {
        for tune in Tune::ALL {
            let samples = render_tune(tune, 22_050);
            let secs = samples.len() as f32 / 22_050.0;
            assert!((20.0..45.0).contains(&secs), "{tune:?} {secs}");
            let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert!((6_000..32_000).contains(&peak), "{tune:?} peak {peak}");
            let seam = (samples[0] as i32 - samples[samples.len() - 1] as i32).abs();
            assert!(seam < 3_000, "{tune:?} seam {seam}");
        }
    }

    #[test]
    fn test_scale_degrees_leave_the_octave_correctly() {
        let song = Tune::Knoedel.song();
        let base = degree_hz(&song, 0, 0);
        assert!((degree_hz(&song, 7, 0) / base - 2.0).abs() < 1e-4);
        assert!((degree_hz(&song, -7, 0) / base - 0.5).abs() < 1e-4);
        assert!(degree_hz(&song, -1, 0) < base);
    }
}
