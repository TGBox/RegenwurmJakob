//! Three golden gnomes hide in every platforming level; finding enough of them unlocks rewards.

use super::entities::{Pickup, PickupKind};
use super::save::SaveData;
use super::*;

pub const PER_STAGE: usize = 3;
/// All gnomes in the seven levels that have some.
pub const TOTAL: u32 = 21;
/// From this many on, Jakob may wear a giant head (see the settings).
pub const FOR_BIG_HEAD: u32 = 7;
/// Hiding places away from all other loot; the search bot in the tests reaches every one of them.
fn hiding_places(stage: StageId) -> &'static [(f32, f32); PER_STAGE] {
    match stage {
        StageId::WhatTheHeck => &[(1244.0, 442.0), (3294.0, 632.0), (7594.0, 632.0)],
        StageId::DownTheTubes => &[(804.0, 442.0), (4064.0, 742.0), (6330.0, 640.0)],
        StageId::LevelFive => &[(404.0, 630.0), (5354.0, 686.0), (6974.0, 742.0)],
        StageId::ForPetesSake => &[(1784.0, 742.0), (3884.0, 630.0), (6064.0, 742.0)],
        StageId::Buttville => &[(2304.0, 542.0), (5424.0, 542.0), (7064.0, 542.0)],
        StageId::CompostCellar => &[(224.0, 742.0), (2324.0, 672.0), (5044.0, 652.0)],
        _ => &[(1984.0, 678.0), (4454.0, 557.0), (6624.0, 622.0)],
    }
}

/// How far a gnome has come out (0 to 1) while Jakob is this far away.
pub fn peeks_out(distance: f32) -> f32 {
    ((150.0 - distance) / 70.0).clamp(0.0, 1.0)
}

/// Whether gnomes hide in this level.
pub fn live_in(stage: StageId) -> bool {
    !matches!(
        stage,
        StageId::AndyAsteroids | StageId::SnotAProblem | StageId::Garden
    )
}

impl SaveData {
    pub fn has_gnome(&self, stage: StageId, index: usize) -> bool {
        self.gnomes[stage.index()] >> index & 1 == 1
    }

    pub fn gnomes_in(&self, stage: StageId) -> u32 {
        self.gnomes[stage.index()].count_ones()
    }

    pub fn gnomes_found(&self) -> u32 {
        self.gnomes.iter().map(|found| found.count_ones()).sum()
    }

    pub fn wears_big_head(&self) -> bool {
        self.settings.big_head && self.gnomes_found() >= FOR_BIG_HEAD
    }

    /// The reward for all gnomes: special ammunition is not used up any more.
    pub fn has_endless_gadgets(&self) -> bool {
        self.gnomes_found() >= TOTAL
    }
}

impl LevelData {
    pub fn hide_gnomes(&mut self, stage: StageId) {
        for (index, &(x, y)) in hiding_places(stage).iter().enumerate() {
            let kind = PickupKind::Gnome(index);
            self.pickups.push(Pickup::new(Vec2::new(x, y), kind, 0.0));
        }
    }
}

impl GameState {
    /// Found gnomes stay found at once, even if the level is not finished.
    pub(super) fn collect_gnome(&mut self, index: usize, pos: Vec2) {
        if self.save_data.has_gnome(self.current_stage, index) {
            self.score += 100;
            self.effects
                .spawn_floating_text(pos, "SCHON WIEDER DU?", [255, 215, 90], 1.0);
            return;
        }
        self.save_data.gnomes[self.current_stage.index()] |= 1 << index;
        self.save_dirty = true;
        self.score += 1000;
        self.events.push(GameEvent::CowLaunched);
        self.effects
            .spawn_floating_text(pos, "GOLDZWERG!", [255, 225, 90], 1.4);
        let found = self.save_data.gnomes_found();
        if found == FOR_BIG_HEAD {
            self.save_data.settings.big_head = true;
        }
        let news = match found {
            FOR_BIG_HEAD => "WASSERKOPF FREI! (EINSTELLUNGEN)".to_owned(),
            TOTAL => "ALLE ZWERGE! ENDLOS GEBISSE UND SOCKEN!".to_owned(),
            _ => format!("GOLDZWERG {found}/{TOTAL}"),
        };
        self.show_toast(&news, 3.0);
    }
}
