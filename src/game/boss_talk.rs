//! What the bosses say: a line for every phase, one for a hit on Jakob and their last words.

use super::boss::{BossAction, BossKind, BossPhase, ChuckBoss};

/// How long a line stays on the screen.
pub const LINE_SECS: f32 = 2.6;
/// Sepp at the start of each round; the monster has eaten the one before.
pub const SEPP_ROUNDS: [&str; 3] = [
    "HÄNG NICHT SO RUM!",
    "DAS WAR MEIN BRUDER!",
    "WIR SIND DRILLINGE!",
];
pub const SEPP_WINS: &str = "MAHLZEIT!";
pub const TOASTER_START: &str = "TOAST ODER TOT!";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BossTalk {
    pub line: &'static str,
    /// Seconds the line stays on the screen.
    pub left: f32,
    /// Phase it has already commented on.
    phase: Option<BossPhase>,
}

/// Lines for the three phases, the defeat and a hit on Jakob.
pub fn lines(kind: BossKind) -> [&'static str; 5] {
    match kind {
        BossKind::Chuck => [
            "HEUTE WIRD GESCHLEUDERT!",
            "SCHONGANG IST VORBEI!",
            "95 GRAD! BUNT UND WEISS!",
            "GARANTIE... ABGELAUFEN...",
            "EINE SOCKE FEHLT IMMER!",
        ],
        BossKind::EvilTheCat => [
            "HABEN SIE EINEN TERMIN?",
            "FORMULAR 7B FEHLT!",
            "ICH LOCHE SIE DOPPELT!",
            "ICH GEHE... IN PENSION...",
            "ABGEHEFTET!",
        ],
        BossKind::MechaFeline => [
            "ALLE MANN IN DIE WANNE!",
            "WASSER MARSCH!",
            "JETZT WIRD GETAUCHT!",
            "WER ZOG... DEN STÖPSEL?",
            "HINTER DEN OHREN WASCHEN!",
        ],
        BossKind::ProfessorChicken => [
            "DIE SUPPE BRAUCHT WURM!",
            "ES KOCHT ÜBER!",
            "WISSENSCHAFT TUT WEH!",
            "VERSALZEN...",
            "NOCH ETWAS SALZ!",
        ],
        BossKind::QueenSlugForAButt => [
            "KNIE NIEDER, WÜRSTCHEN!",
            "BIENEN? NEIN. WESPEN!",
            "JETZT GIBT ES OHRFEIGEN!",
            "ICH HÖRE... GLOCKEN...",
            "WIE BITTE? LAUTER JAMMERN!",
        ],
        BossKind::TuberKing => [
            "ICH MACH DICH ZU PÜREE!",
            "ICH KEIME VOR WUT!",
            "JETZT GEHT ES UNTER TAGE!",
            "SALZKARTOFFEL... AUS MIR...",
            "POMMES KRIEGST DU NICHT!",
        ],
    }
}

impl BossTalk {
    pub fn update(&mut self, dt: f32, boss: &ChuckBoss) {
        self.left = (self.left - dt).max(0.0);
        if !boss.active || boss.action == BossAction::Intro || self.phase == Some(boss.phase) {
            return;
        }
        self.phase = Some(boss.phase);
        let [first, second, third, last, _] = lines(boss.kind);
        self.say(match boss.phase {
            BossPhase::Phase1 => first,
            BossPhase::Phase2 => second,
            BossPhase::Phase3 => third,
            BossPhase::Defeated => last,
        });
    }

    /// Mocks Jakob after a hit, unless it is just saying something else.
    pub fn gloat(&mut self, boss: &ChuckBoss) {
        if boss.active && boss.phase != BossPhase::Defeated && self.left <= 0.0 {
            self.say(lines(boss.kind)[4]);
        }
    }

    /// Seconds since it began to speak.
    pub fn age(&self) -> f32 {
        LINE_SECS - self.left
    }

    fn say(&mut self, line: &'static str) {
        self.line = line;
        self.left = LINE_SECS;
    }
}
