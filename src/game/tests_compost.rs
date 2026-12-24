//! Tests for the original "Kompostkeller" bonus stage, its enemies and the tuber king boss.

use super::boss::{BossAction, BossKind, BossPhase};
use super::constants::FIXED_DT;
use super::entities::{Enemy, EnemyKind, ProjectileKind};
use super::level::{HazardKind, LevelData, StageId};
use super::math::Vec2;
use super::save::SaveData;
use super::{GameScreen, GameState, InputState};

fn idle() -> InputState {
    InputState::default()
}

#[test]
fn test_compost_cellar_layout_is_complete_and_standalone() {
    let lvl = LevelData::build_compost_cellar();
    assert_eq!(lvl.checkpoints.len(), 3);
    assert!(lvl.whip_hooks.len() >= 2);
    assert!(lvl.hazards.iter().all(|h| h.kind == HazardKind::RotSludge));
    assert!(lvl.enemies.iter().any(|e| e.kind == EnemyKind::MoldSpore));
    assert!(lvl.enemies.iter().any(|e| e.kind == EnemyKind::Woodlouse));
    assert_eq!(lvl.initial_boss.kind, BossKind::TuberKing);
    assert!(lvl.boss_trigger_x < lvl.width);
    // Bonus stage is not part of the campaign chain.
    assert_eq!(StageId::CompostCellar.next(), None);
    assert_eq!(StageId::Buttville.next(), None);
    assert_eq!(StageId::ALL.len(), 10);
    assert_eq!(StageId::CompostCellar.index(), 8);
}

#[test]
fn test_woodlouse_curls_after_hit_and_shell_blocks_damage() {
    let mut louse = Enemy::new(1, EnemyKind::Woodlouse, Vec2::new(0.0, 0.0), 0.0, 200.0);
    let hp = louse.hp;
    assert!(!louse.damage(1));
    assert_eq!(louse.hp, hp - 1);
    assert!(louse.is_curled());
    // Curled shell ignores further hits.
    assert!(!louse.damage(5));
    assert_eq!(louse.hp, hp - 1);
}

#[test]
fn test_woodlouse_uncurls_after_rolling_for_a_while() {
    let mut state = GameState::new();
    state.start_stage(StageId::CompostCellar, false);
    let idx = state
        .level
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Woodlouse)
        .unwrap();
    state.level.enemies[idx].damage(1);
    assert!(state.level.enemies[idx].is_curled());
    for _ in 0..(2.0 / FIXED_DT) as usize {
        state.step_fixed(FIXED_DT, &idle());
    }
    assert!(!state.level.enemies[idx].is_curled());
}

#[test]
fn test_mold_spore_puffs_spore_ring_when_player_is_near() {
    let mut state = GameState::new();
    state.start_stage(StageId::CompostCellar, false);
    let spore = state
        .level
        .enemies
        .iter()
        .find(|e| e.kind == EnemyKind::MoldSpore)
        .unwrap()
        .clone();
    state.level.enemies = vec![spore.clone()];
    state.level.enemies[0].attack_cooldown = 0.0;
    state.player.pos = spore.pos + Vec2::new(-60.0, 0.0);
    state.player.invuln_timer = 10.0;
    state.step_fixed(FIXED_DT, &idle());
    let spores = state
        .projectiles
        .iter()
        .filter(|p| p.kind == ProjectileKind::Spore)
        .count();
    assert_eq!(spores, 6);
}

fn tuber_fight() -> GameState {
    let mut state = GameState::new();
    state.start_stage(StageId::CompostCellar, false);
    state.level.enemies.clear();
    let arena_x = state.level.boss_trigger_x + 20.0;
    state.player.pos = Vec2::new(arena_x, state.boss.floor_y - 44.0);
    state.player.invuln_timer = 1000.0;
    state.step_fixed(FIXED_DT, &idle());
    assert!(state.boss.active);
    state.boss_entrance = Some(0.0);
    state
}

#[test]
fn test_tuber_king_burrow_is_invulnerable_and_erupts_sprouts() {
    let mut state = tuber_fight();
    state.boss.action = BossAction::Burrow;
    state.boss.action_timer = 2.1;
    state.boss.shots_remaining = 1;
    let mut saw_buried = false;
    let mut saw_sprouts = false;
    for _ in 0..(2.2 / FIXED_DT) as usize {
        state.step_fixed(FIXED_DT, &idle());
        if state.boss.is_burrowed() {
            saw_buried = true;
            let hp = state.boss.hp;
            assert!(!state.boss.take_damage(10));
            assert_eq!(state.boss.hp, hp);
        }
        saw_sprouts |= state
            .projectiles
            .iter()
            .any(|p| p.kind == ProjectileKind::Sprout);
    }
    assert!(saw_buried);
    assert!(saw_sprouts);
    assert_eq!(state.boss.burrow_depth, 0.0);
    assert_ne!(state.boss.action, BossAction::Burrow);
}

#[test]
fn test_tuber_king_defeat_clears_stage_without_cow_finale() {
    let mut state = tuber_fight();
    state.boss.burrow_depth = 0.0;
    state.boss.action = BossAction::Recover;
    assert!(state.boss.take_damage(10_000));
    assert_eq!(state.boss.phase, BossPhase::Defeated);
    for _ in 0..(3.0 / FIXED_DT) as usize {
        state.step_fixed(FIXED_DT, &idle());
        if state.screen != GameScreen::Playing {
            break;
        }
    }
    assert_eq!(state.screen, GameScreen::LevelClear);
    assert!(!state.cow_finale.active);
    assert!(state.save_data.completed_stages[StageId::CompostCellar.index()]);
}

#[test]
fn test_old_eight_stage_save_files_still_load() {
    let old = "settings,1,80,50,0\nstage,7,1,12345,99.50\nscore,500,7,99.50,0\n";
    let data = SaveData::deserialize(old);
    assert!(data.completed_stages[7]);
    assert!(!data.completed_stages[8]);
    assert_eq!(data.best_stage_scores[7], 12345);
}

#[test]
fn test_every_sludge_pool_can_be_climbed_out_of() {
    use super::constants::JUMP_HEIGHT;
    let lvl = LevelData::build_compost_cellar();
    for haz in &lvl.hazards {
        let bed_y = haz.rect.bottom();
        // Highest solid surface touching the pool on each side.
        for edge_x in [haz.rect.x - 1.0, haz.rect.right() + 1.0] {
            let side = lvl
                .platforms
                .iter()
                .filter(|p| p.rect.x <= edge_x && edge_x <= p.rect.right())
                .map(|p| p.rect.y)
                .fold(f32::INFINITY, f32::min);
            assert!(
                bed_y - side < JUMP_HEIGHT - 10.0,
                "pool at x={} too deep: {}",
                haz.rect.x,
                bed_y - side
            );
        }
    }
}

#[test]
fn test_cabbage_leaf_sinks_under_jakob_and_comes_up_without_him() {
    let mut state = GameState::new();
    state.start_stage(StageId::CompostCellar, false);
    state.level.enemies.clear();
    let leaf = state.level.moving_platforms[0].clone();
    assert!(leaf.sinks);
    state.player.pos = Vec2::new(leaf.pos.x + 39.0, leaf.pos.y - 46.0);
    let idle = InputState::default();
    // Enough time to move on, then the sludge gets him.
    for _ in 0..80 {
        state.step_fixed(FIXED_DT, &idle);
    }
    assert_eq!(state.player.health, 100);
    assert!(state.level.moving_platforms[0].pos.y > leaf.pos.y + 8.0);
    for _ in 0..120 {
        state.step_fixed(FIXED_DT, &idle);
    }
    assert!(state.player.health < 100);
    state.player.pos = Vec2::new(200.0, 700.0);
    for _ in 0..240 {
        state.step_fixed(FIXED_DT, &idle);
    }
    assert_eq!(state.level.moving_platforms[0].pos.y, leaf.pos.y);
}
