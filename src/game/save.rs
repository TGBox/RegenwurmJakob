//! Persistent highscore leaderboard and per-stage completion records (`save_data.cfg`).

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
    pub best_stage_scores: [u32; 3],
    pub best_stage_times: [Option<f32>; 3],
    pub completed_stages: [bool; 3],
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
                stage_index: stage_index.min(2),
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

        if stage_index < 3 {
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
        for i in 0..3 {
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
        out
    }

    /// Parses save data defensively, skipping malformed lines without panicking.
    pub fn deserialize(content: &str) -> Self {
        let mut data = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(|p| p.trim()).collect();
            match parts.as_slice() {
                ["stage", idx_s, done_s, score_s, time_s] => {
                    if let (Ok(idx), Ok(done), Ok(best_score)) = (
                        idx_s.parse::<usize>(),
                        done_s.parse::<u8>(),
                        score_s.parse::<u32>(),
                    ) {
                        if idx < 3 {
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
                                stage_index: stage_index.min(2),
                                elapsed_secs: elapsed_secs.max(0.0),
                                cow_launched: cow != 0,
                            });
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
        let mut save = SaveData::default();
        for (i, pts) in [1200_u32, 5400, 3100, 9200, 4100, 7500].iter().enumerate() {
            save.record_run(i % 3, *pts, 45.0 + i as f32, i % 2 == 0, true);
        }

        assert_eq!(save.high_scores.len(), 5);
        assert_eq!(save.high_scores[0].score, 9200);
        assert_eq!(save.high_scores[4].score, 3100);
        assert!(save.completed_stages[0]);
        assert_eq!(save.best_stage_scores[0], 9200);

        let encoded = save.serialize();
        let decoded = SaveData::deserialize(&encoded);
        assert_eq!(decoded, save);
    }

    #[test]
    fn test_save_deserialize_handles_corrupt_lines_gracefully() {
        let corrupt = "garbage\nstage,0,1,4200,not_a_float\nscore,999,0,12.5,1\nstage,99,1,1,1.0\n";
        let decoded = SaveData::deserialize(corrupt);
        assert!(decoded.completed_stages[0]);
        assert_eq!(decoded.best_stage_scores[0], 4200);
        assert_eq!(decoded.best_stage_times[0], None);
        assert_eq!(decoded.high_scores.len(), 1);
        assert_eq!(decoded.high_scores[0].score, 999);
    }
}
