//! Persistent highscore leaderboard and per-stage completion records (`save_data.cfg`).

use super::garden::room::ROOM_COUNT;
use super::ghost::GhostTrack;
use super::level::StageId;

pub const STAGE_COUNT: usize = 10;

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

    /// Speed of chasing enemies and bosses, and how soon shooters fire again.
    pub fn enemy_pace(self) -> f32 {
        match self {
            Difficulty::Easy => 1.0,
            Difficulty::Normal => 1.15,
            Difficulty::Hard => 1.3,
        }
    }

    /// How much of its full health a boss has.
    pub fn boss_health_share(self) -> f32 {
        match self {
            Difficulty::Easy => 0.75,
            Difficulty::Normal => 1.15,
            Difficulty::Hard => 1.3,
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
    /// Whether the gamepad shakes along.
    pub rumble: bool,
    /// Giant head for Jakob, once enough golden gnomes are found.
    pub big_head: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Normal,
            sfx_volume: 80,
            bgm_volume: 50,
            control_scheme: ControlScheme::Standard,
            rumble: true,
            big_head: false,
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

/// Where to go on with the campaign after a cleared level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CampaignProgress {
    /// Index of the next stage; never the first one.
    pub stage: usize,
    pub lives: i32,
    pub mega: u32,
    pub score: u32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SaveData {
    pub campaign: Option<CampaignProgress>,
    pub high_scores: Vec<HighScoreEntry>,
    pub best_stage_scores: [u32; STAGE_COUNT],
    pub best_stage_times: [Option<f32>; STAGE_COUNT],
    pub completed_stages: [bool; STAGE_COUNT],
    pub settings: GameSettings,
    /// Golden gnomes found per stage, one bit each.
    pub gnomes: [u8; STAGE_COUNT],
    /// Best-time speedrun ghost per stage (platformer stages only).
    pub ghosts: [Option<GhostTrack>; STAGE_COUNT],
    /// Furthest room reached in "Jakobs Garten" (index).
    pub garden_room: usize,
    /// Garden room to offer on the title page (index), never beyond `garden_room`.
    pub garden_last: usize,
    /// Best time in seconds per difficulty (by index) and garden room.
    pub garden_best: [[Option<f32>; ROOM_COUNT]; 3],
    /// Most dewdrops carried out of each garden room in one go.
    pub garden_dew: [usize; ROOM_COUNT],
}

impl SaveData {
    /// Remembers the dewdrops of a cleared room; returns whether it is a new maximum.
    pub fn record_garden_dew(&mut self, room: usize, found: usize) -> bool {
        match self.garden_dew.get_mut(room) {
            Some(most) if found > *most => {
                *most = found;
                true
            }
            _ => false,
        }
    }

    /// Stores the time if it beats the room record; returns whether it did.
    pub fn record_garden_room(&mut self, level: Difficulty, room: usize, time: f32) -> bool {
        match self.garden_best[level.index() as usize].get_mut(room) {
            Some(best) if best.is_none_or(|old| time < old) => {
                *best = Some(time);
                true
            }
            _ => false,
        }
    }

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
        out.push_str(&format!("rumble,{}\n", self.settings.rumble as u8));
        out.push_str(&format!("big_head,{}\n", self.settings.big_head as u8));
        for (i, found) in self.gnomes.iter().enumerate().filter(|(_, n)| **n > 0) {
            out.push_str(&format!("gnomes,{i},{found}\n"));
        }
        if let Some(c) = &self.campaign {
            out.push_str(&format!(
                "campaign,{},{},{},{}\n",
                c.stage, c.lives, c.mega, c.score
            ));
        }
        out.push_str("garden_order,2\n");
        out.push_str(&format!("garden,{}\n", self.garden_room));
        out.push_str(&format!("garden_last,{}\n", self.garden_last));
        for (i, found) in self.garden_dew.iter().enumerate().filter(|(_, n)| **n > 0) {
            out.push_str(&format!("garden_dew,{i},{found}\n"));
        }
        for (level, rooms) in self.garden_best.iter().enumerate() {
            for (i, best) in rooms.iter().enumerate() {
                if let Some(time) = best {
                    out.push_str(&format!("garden_best,{i},{time:.2},{level}\n"));
                }
            }
        }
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
        let mut old_garden_order = true;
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
                            ..data.settings
                        };
                    }
                }
                ["rumble", on] => data.settings.rumble = *on != "0",
                ["big_head", on] => data.settings.big_head = *on == "1",
                ["gnomes", idx_s, found_s] => {
                    if let (Ok(idx), Ok(found)) = (idx_s.parse::<usize>(), found_s.parse::<u8>()) {
                        if idx < STAGE_COUNT {
                            // Three bits, one for each gnome.
                            data.gnomes[idx] = found & 0b111;
                        }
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
                ["campaign", stage_s, lives_s, mega_s, score_s] => {
                    if let (Ok(stage), Ok(lives), Ok(mega), Ok(score)) = (
                        stage_s.parse::<usize>(),
                        lives_s.parse::<i32>(),
                        mega_s.parse::<u32>(),
                        score_s.parse::<u32>(),
                    ) {
                        if (1..=StageId::Buttville.index()).contains(&stage) {
                            data.campaign = Some(CampaignProgress {
                                stage,
                                lives: lives.clamp(1, 99),
                                mega: mega.min(99),
                                score,
                            });
                        }
                    }
                }
                ["garden_order", "2"] => old_garden_order = false,
                ["garden", room_s] => {
                    if let Ok(room) = room_s.parse::<usize>() {
                        data.garden_room = room.min(ROOM_COUNT - 1);
                    }
                }
                ["garden_last", room_s] => {
                    if let Ok(room) = room_s.parse::<usize>() {
                        data.garden_last = room;
                    }
                }
                ["garden_dew", room_s, found_s] => {
                    if let (Ok(room), Ok(found)) =
                        (room_s.parse::<usize>(), found_s.parse::<usize>())
                    {
                        if room < ROOM_COUNT {
                            data.garden_dew[room] = found;
                        }
                    }
                }
                ["garden_best", room_s, time_s, rest @ ..] => {
                    // Files without a difficulty column hold times from "Normal".
                    let level = match rest {
                        [] => Some(Difficulty::Normal.index() as usize),
                        [level_s] => level_s.parse::<usize>().ok(),
                        _ => None,
                    };
                    if let (Ok(room), Ok(time), Some(level)) =
                        (room_s.parse::<usize>(), time_s.parse::<f32>(), level)
                    {
                        if room < ROOM_COUNT && level < 3 && time.is_finite() && time > 0.0 {
                            data.garden_best[level][room] = Some(time);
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
        if old_garden_order {
            // The second and the third room have changed places since this file was written.
            data.garden_dew.swap(1, 2);
            for rooms in &mut data.garden_best {
                rooms.swap(1, 2);
            }
        }
        // Rooms added later open up for those who have solved everything before them.
        let solved = |room: &usize| data.garden_best.iter().any(|best| best[*room].is_some());
        if let Some(room) = (0..ROOM_COUNT).rev().find(solved) {
            data.garden_room = data.garden_room.max((room + 1).min(ROOM_COUNT - 1));
        }
        data.garden_last = data.garden_last.min(data.garden_room);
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
                rumble: false,
                big_head: true,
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

    /// The browser build reads at most 16 KiB; long ghosts may be cut, progress must not.
    #[test]
    fn test_new_garden_rooms_open_after_the_old_last_one() {
        let old = "garden_order,2\ngarden,8\ngarden_best,8,29.11,1\n";
        assert_eq!(SaveData::deserialize(old).garden_room, 9);
        let unfinished = "garden_order,2\ngarden,8\ngarden_best,7,30.74,1\n";
        assert_eq!(SaveData::deserialize(unfinished).garden_room, 8);
    }

    #[test]
    fn test_old_garden_records_move_along_with_their_rooms() {
        let old = "garden,4\ngarden_dew,1,2\ngarden_dew,2,1\ngarden_best,1,63.07,1\n";
        let loaded = SaveData::deserialize(old);
        assert_eq!((loaded.garden_dew[1], loaded.garden_dew[2]), (1, 2));
        assert_eq!(loaded.garden_best[1][1], None);
        assert_eq!(loaded.garden_best[1][2], Some(63.07));
        // Once saved they stay where they are.
        assert_eq!(SaveData::deserialize(&loaded.serialize()), loaded);
    }

    #[test]
    fn test_garden_progress_survives_a_truncated_browser_save() {
        const BROWSER_READ_LIMIT: usize = 16_384;
        let mut save = SaveData {
            garden_room: ROOM_COUNT - 1,
            garden_last: 4,
            garden_dew: [2; ROOM_COUNT],
            garden_best: [[Some(123.45); ROOM_COUNT]; 3],
            ..Default::default()
        };
        for i in 0..STAGE_COUNT {
            save.record_run(i, 999_999, 599.99, true, true);
        }
        let mut text = save.serialize();
        assert!(text.len() < BROWSER_READ_LIMIT / 4, "{} bytes", text.len());
        text.push_str(&format!("ghost,0,99.00,{}\n", "a".repeat(20_000)));
        text.truncate(BROWSER_READ_LIMIT);

        let loaded = SaveData::deserialize(&text);
        assert_eq!(loaded.garden_room, save.garden_room);
        assert_eq!(loaded.garden_last, save.garden_last);
        assert_eq!(loaded.garden_dew, save.garden_dew);
        assert_eq!(loaded.garden_best, save.garden_best);
        assert_eq!(loaded.best_stage_times, save.best_stage_times);
    }
}
