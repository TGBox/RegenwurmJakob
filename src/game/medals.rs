//! Medals for fast times: lids of tins made of rust, tin and gold.

use super::level::StageId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lid {
    Rust,
    Tin,
    Gold,
}

impl Lid {
    pub const ALL: [Self; 3] = [Self::Rust, Self::Tin, Self::Gold];

    pub fn title_de(self) -> &'static str {
        match self {
            Self::Rust => "ROSTDECKEL",
            Self::Tin => "BLECHDECKEL",
            Self::Gold => "GOLDDECKEL",
        }
    }

    /// Seconds in which a stage has to be finished for this lid, if the stage has any.
    /// A bot that makes no mistakes needs about half the time for gold.
    pub fn limit(self, stage: StageId) -> Option<f32> {
        let limits = match stage {
            StageId::NewJunkCity | StageId::WhatTheHeck | StageId::DownTheTubes => {
                [250.0, 170.0, 120.0]
            }
            StageId::LevelFive => [250.0, 165.0, 110.0],
            StageId::Buttville => [270.0, 185.0, 130.0],
            // The dumpling sets the pace: it needs almost a minute for its way.
            StageId::ForPetesSake => [140.0, 100.0, 75.0],
            StageId::CompostCellar => [215.0, 145.0, 100.0],
            StageId::AndyAsteroids | StageId::SnotAProblem | StageId::Garden => return None,
        };
        Some(limits[self as usize])
    }

    /// Best lid for this time.
    pub fn earned(stage: StageId, seconds: f32) -> Option<Self> {
        let fast_enough = |lid: &Self| lid.limit(stage).is_some_and(|limit| seconds <= limit);
        Self::ALL.into_iter().rev().find(fast_enough)
    }

    /// Next better lid after the one for this time.
    pub fn next(stage: StageId, seconds: f32) -> Option<Self> {
        let earned = Self::earned(stage, seconds);
        Self::ALL
            .into_iter()
            .find(|lid| Some(*lid) > earned && lid.limit(stage).is_some())
    }
}

#[test]
fn test_lids_get_harder_and_match_the_time() {
    for stage in StageId::ALL {
        let limits: Vec<_> = Lid::ALL.iter().filter_map(|lid| lid.limit(stage)).collect();
        assert!(limits.is_empty() || limits.len() == 3);
        assert!(limits.windows(2).all(|pair| pair[0] > pair[1]));
    }
    let stage = StageId::NewJunkCity;
    let at = |seconds| (Lid::earned(stage, seconds), Lid::next(stage, seconds));
    assert_eq!(at(400.0), (None, Some(Lid::Rust)));
    assert_eq!(at(240.5), (Some(Lid::Rust), Some(Lid::Tin)));
    assert_eq!(at(120.0), (Some(Lid::Gold), None));
    assert_eq!(Lid::next(StageId::Garden, 10.0), None);
}
