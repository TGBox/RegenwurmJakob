//! Persistent highscore leaderboard and per-stage completion records (`save_data.cfg`).

use super::ghost::GhostTrack;

pub const STAGE_COUNT: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Difficulty {
    pub fn start_lives(self) -> i32 {
        match self {
            Difficulty::Easy => 5,
            Difficulty::Normal => 3,
            Difficulty::Hard => 2,
        }
    }

    pub fn damage_multiplier(self) -> f32 {
        match self {
            Difficulty::Easy => 0.7,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.4,
        }
    }

    /// Minimum suit health restored when a new checkpoint is reached.
    pub fn checkpoint_heal_floor(self) -> i32 {
        match self {
            Difficulty::Easy => 100,
            Difficulty::Normal => 60,
            Difficulty::Hard => 0,
        }
    }

    /// Damage taken when falling into a bottomless pit. `None` means instant death.
    pub fn pit_fall_damage(self) -> Option<i32> {
        match self {
            Difficulty::Easy => Some(20),
            Difficulty::Normal => Some(35),
            Difficulty::Hard => None,
        }
    }

    pub fn title_de(self) -> &'static str {
        match self {
            Difficulty::Easy => "LEICHT",
            Difficulty::Normal => "NORMAL",
            Difficulty::Hard => "SCHWER",
        }
    }

    pub fn index(self) -> u8 {
        match self {
            Difficulty::Easy => 0,
            Difficulty::Normal => 1,
            Difficulty::Hard => 2,
        }
    }

    pub fn from_index(idx: u8) -> Self {
        match idx {
            0 => Difficulty::Easy,
            2 => Difficulty::Hard,
            _ => Difficulty::Normal,
        }
    }

    pub fn cycle(self, delta: i8) -> Self {
        let next = (self.index() as i8 + delta).rem_euclid(3) as u8;
        Self::from_index(next)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlScheme {
    #[default]
    Standard,
    ClassicArrows,
    LeftHanded,
}

impl ControlScheme {
    pub fn title_de(self) -> &'static str {
        match self {
            ControlScheme::Standard => "STANDARD (WASD/PFEILE)",
            ControlScheme::ClassicArrows => "KLASSIK (PFEILE + Z/X/C)",
            ControlScheme::LeftHanded => "LINKSHÄNDER (IJKL + SPACE)",
        }
    }

    pub fn index(self) -> u8 {
        match self {
            ControlScheme::Standard => 0,
            ControlScheme::ClassicArrows => 1,
            ControlScheme::LeftHanded => 2,
        }
    }

    pub fn from_index(idx: u8) -> Self {
        match idx {
            1 => ControlScheme::ClassicArrows,
            2 => ControlScheme::LeftHanded,
            _ => ControlScheme::Standard,
        }
    }

    pub fn cycle(self, delta: i8) -> Self {
        let next = (self.index() as i8 + delta).rem_euclid(3) as u8;
        Self::from_index(next)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameSettings {
    pub difficulty: Difficulty,
    pub sfx_volume: u8,
    pub bgm_volume: u8,
    pub control_scheme: ControlScheme,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Normal,
            sfx_volume: 80,
            bgm_volume: 50,
            control_scheme: ControlScheme::Standard,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HighScoreEntry {
    pub score: u32,
    pub stage_index: usize,
    pub elapsed_secs: f32,
    pub cow_launched: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SaveData {
    pub high_scores: Vec<HighScoreEntry>,
    pub best_stage_scores: [u32; STAGE_COUNT],
    pub best_stage_times: [Option<f32>; STAGE_COUNT],
    pub completed_stages: [bool; STAGE_COUNT],
    pub settings: GameSettings,
    /// Best-time speedrun ghost per stage (platformer stages only).
    pub ghosts: [Option<GhostTrack>; STAGE_COUNT],
}

impl SaveData {
    /// Records a run into Top 5 highscores and updates per-stage best score/time if cleared.
    pub fn record_run(
        &mut self,
        stage_index: usize,
        score: u32,
        elapsed_secs: f32,
        cow_launched: bool,
        cleared: bool,
    ) {
        if score > 0 {
            self.high_scores.push(HighScoreEntry {
                score,
                stage_index: stage_index.min(STAGE_COUNT - 1),
                elapsed_secs: elapsed_secs.max(0.0),
                cow_launched,
            });
            self.high_scores.sort_by(|a, b| {
                b.score
                    .cmp(&a.score)
                    .then_with(|| a.elapsed_secs.total_cmp(&b.elapsed_secs))
            });
            self.high_scores.truncate(5);
        }

        if stage_index < STAGE_COUNT {
            if score > self.best_stage_scores[stage_index] {
                self.best_stage_scores[stage_index] = score;
            }
            if cleared {
                self.completed_stages[stage_index] = true;
                let replace_time = match self.best_stage_times[stage_index] {
                    None => true,
                    Some(prev) => elapsed_secs < prev,
                };
                if replace_time {
                    self.best_stage_times[stage_index] = Some(elapsed_secs.max(0.0));
                }
            }
        }
    }

    /// Serializes save data into a human-readable line-based format.
    pub fn serialize(&self) -> String {
        let mut out = String::from("# RegenwurmJakob Save Data\n");
        out.push_str(&format!(
            "settings,{},{},{},{}\n",
            self.settings.difficulty.index(),
            self.settings.sfx_volume.min(100),
            self.settings.bgm_volume.min(100),
            self.settings.control_scheme.index()
        ));
        for i in 0..STAGE_COUNT {
            let time_str = match self.best_stage_times[i] {
                Some(t) => format!("{t:.2}"),
                None => "-".to_owned(),
            };
            out.push_str(&format!(
                "stage,{i},{},{},{}\n",
                self.completed_stages[i] as u8, self.best_stage_scores[i], time_str
            ));
        }
        for entry in &self.high_scores {
            out.push_str(&format!(
                "score,{},{},{:.2},{}\n",
                entry.score, entry.stage_index, entry.elapsed_secs, entry.cow_launched as u8
            ));
        }
        for (i, ghost) in self.ghosts.iter().enumerate() {
            if let Some(ghost) = ghost {
                out.push_str(&format!(
                    "ghost,{i},{:.2},{}\n",
                    ghost.run_time,
                    ghost.encode_samples()
                ));
            }
        }
        out
    }

    /// Parses save data defensively (backwards-compatible with 3- and 5-stage files), skipping corrupt lines.
    pub fn deserialize(content: &str) -> Self {
        let mut data = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();
            match parts.as_slice() {
                ["settings", diff_s, sfx_s, bgm_s, scheme_s] => {
                    if let (Ok(diff), Ok(sfx), Ok(bgm), Ok(scheme)) = (
                        diff_s.parse::<u8>(),
                        sfx_s.parse::<u8>(),
                        bgm_s.parse::<u8>(),
                        scheme_s.parse::<u8>(),
                    ) {
                        data.settings = GameSettings {
                            difficulty: Difficulty::from_index(diff),
                            sfx_volume: sfx.min(100),
                            bgm_volume: bgm.min(100),
                            control_scheme: ControlScheme::from_index(scheme),
                        };
                    }
                }
                ["stage", idx_s, done_s, score_s, time_s] => {
                    if let (Ok(idx), Ok(done), Ok(best_score)) = (
                        idx_s.parse::<usize>(),
                        done_s.parse::<u8>(),
                        score_s.parse::<u32>(),
                    ) {
                        if idx < STAGE_COUNT {
                            data.completed_stages[idx] = done != 0;
                            data.best_stage_scores[idx] = best_score;
                            if *time_s != "-" {
                                if let Ok(t) = time_s.parse::<f32>() {
                                    if t.is_finite() && t >= 0.0 {
                                        data.best_stage_times[idx] = Some(t);
                                    }
                                }
                            }
                        }
                    }
                }
                ["score", score_s, stage_s, time_s, cow_s] => {
                    if let (Ok(score), Ok(stage_index), Ok(elapsed_secs), Ok(cow)) = (
                        score_s.parse::<u32>(),
                        stage_s.parse::<usize>(),
                        time_s.parse::<f32>(),
                        cow_s.parse::<u8>(),
                    ) {
                        if elapsed_secs.is_finite() {
                            data.high_scores.push(HighScoreEntry {
                                score,
                                stage_index: stage_index.min(STAGE_COUNT - 1),
                                elapsed_secs: elapsed_secs.max(0.0),
                                cow_launched: cow != 0,
                            });
                        }
                    }
                }
                ["ghost", idx_s, time_s, samples_s] => {
                    if let (Ok(idx), Ok(run_time), Some(samples)) = (
                        idx_s.parse::<usize>(),
                        time_s.parse::<f32>(),
                        GhostTrack::decode_samples(samples_s),
                    ) {
                        if idx < STAGE_COUNT && run_time.is_finite() && !samples.is_empty() {
                            data.ghosts[idx] = Some(GhostTrack { run_time, samples });
                        }
                    }
                }
                _ => {}
            }
        }
        data.high_scores.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| a.elapsed_secs.total_cmp(&b.elapsed_secs))
        });
        data.high_scores.truncate(5);
        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_roundtrip_and_top_five_sorting() {
        let mut save = SaveData {
            settings: GameSettings {
                difficulty: Difficulty::Hard,
                sfx_volume: 65,
                bgm_volume: 40,
                control_scheme: ControlScheme::LeftHanded,
            },
            ..Default::default()
        };
        for (i, pts) in [1200_u32, 5400, 3100, 9200, 4100, 7500, 8100, 9800]
            .iter()
            .enumerate()
        {
            save.record_run(i % STAGE_COUNT, *pts, 45.0 + i as f32, i % 2 == 0, true);
        }

        assert_eq!(save.high_scores.len(), 5);
        assert_eq!(save.high_scores[0].score, 9800);
        assert!(save.completed_stages[0]);
        assert!(save.completed_stages[7]);
        assert_eq!(save.best_stage_scores[7], 9800);

        let encoded = save.serialize();
        let decoded = SaveData::deserialize(&encoded);
        assert_eq!(decoded, save);
    }

    #[test]
    fn test_save_deserialize_handles_corrupt_and_legacy_three_stage_lines() {
        let corrupt = "garbage\nsettings,2,120,30,1\nstage,0,1,4200,not_a_float\nstage,2,1,7100,88.50\nscore,999,0,12.5,1\nstage,99,1,1,1.0\n";
        let decoded = SaveData::deserialize(corrupt);
        assert_eq!(decoded.settings.difficulty, Difficulty::Hard);
        assert_eq!(decoded.settings.sfx_volume, 100);
        assert_eq!(decoded.settings.bgm_volume, 30);
        assert_eq!(
            decoded.settings.control_scheme,
            ControlScheme::ClassicArrows
        );
        assert!(decoded.completed_stages[0]);
        assert_eq!(decoded.best_stage_scores[0], 4200);
        assert_eq!(decoded.best_stage_times[0], None);
        assert!(decoded.completed_stages[2]);
        assert_eq!(decoded.best_stage_scores[2], 7100);
        assert_eq!(decoded.best_stage_times[2], Some(88.5));
        assert!(!decoded.completed_stages[7]);
        assert_eq!(decoded.high_scores.len(), 1);
        assert_eq!(decoded.high_scores[0].score, 999);
    }
}
