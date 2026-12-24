//! World layer: hazards and set pieces.

use super::*;
use crate::assets::sheets::{Pose, Sheet};
use crate::game::constants::HOMECOMING_SPLASH;
use crate::game::entities::PeterPuppy;

/// Anchors of the frames in `Sheet::Special`.
pub(super) const CENTER: Vec2 = Vec2::new(48.0, 48.0);
pub(super) const FEET: Vec2 = Vec2::new(48.0, 90.0);

pub(super) fn draw_special(assets: &AssetManager, frame: u32, at: Vec2, anchor: Vec2, pose: Pose) {
    assets.sheets.draw(Sheet::Special, frame, at, anchor, pose);
}

pub(super) fn draw_hazards(state: &GameState, assets: &AssetManager, cam_x: f32, view_w: f32) {
    for haz in &state.level.hazards {
        if haz.rect.right() < cam_x - 30.0 || haz.rect.x > cam_x + view_w + 30.0 {
            continue;
        }
        let r = haz.rect;
        match haz.kind {
            HazardKind::ElectricScrap => scenery::draw_live_scrap(assets, r, state.sim_time),
            HazardKind::UnderwaterMine => scenery::draw_mines(state, assets, r),
            // Pits follow later, see `draw_pits`.
            _ => {}
        }
    }
}

/// Liquids and teeth stand in front of the figures, so that whoever falls in sinks in.
pub(super) fn draw_pits(state: &GameState, assets: &AssetManager, cam_x: f32, view_w: f32) {
    for haz in &state.level.hazards {
        let r = haz.rect;
        if r.right() < cam_x - 30.0 || r.x > cam_x + view_w + 30.0 {
            continue;
        }
        match haz.kind {
            HazardKind::ToxicOil
            | HazardKind::Lava
            | HazardKind::AcidVat
            | HazardKind::RotSludge => scenery::draw_pool(assets, haz.kind, r, state.sim_time),
            HazardKind::MeteorCrater | HazardKind::HiveThorns => {
                scenery::draw_teeth_pit(assets, r, state.sim_time)
            }
            HazardKind::ElectricScrap | HazardKind::UnderwaterMine => {}
        }
    }
}

pub(super) fn draw_set_pieces(state: &GameState, assets: &AssetManager) {
    let hell = state.level.theme == StageTheme::Hell;

    for tire in &state.level.tire_stacks {
        scenery::draw_jelly(assets, tire.rect, tire.compression);
    }

    for trumpet in &state.level.trumpets {
        if state.level.theme == StageTheme::PlanetSurface {
            scenery::draw_hydrant(assets, trumpet, state.sim_time);
        } else {
            scenery::draw_trumpet(assets, trumpet, state.sim_time);
        }
    }

    for hook in &state.level.whip_hooks {
        let at = vec2(hook.pos.x, hook.pos.y);
        scenery::draw_chain(assets, at - vec2(0.0, 110.0), at);
        if hook.active_highlight > 0.0 {
            draw_circle_lines(
                hook.pos.x,
                hook.pos.y + 6.0,
                18.0 + (state.sim_time * 8.0).sin() * 2.0,
                2.0,
                Color::from_rgba(255, 145, 210, (hook.active_highlight * 230.0) as u8),
            );
            if state.player.swing.is_none() {
                draw_key_prompt(
                    state,
                    assets,
                    KeyPrompt::Head,
                    hook.pos.x,
                    hook.pos.y + 44.0,
                );
            }
        }
        assets.sheets.draw(
            Sheet::Props,
            3,
            vec2(hook.pos.x, hook.pos.y + 8.0),
            vec2(32.0, 38.0),
            Pose::default(),
        );
    }

    for comp in &state.level.compactors {
        let head = comp.current_head_rect();
        let furious = comp.state == CompactorState::Telegraph;
        scenery::draw_mallet(assets, head, comp.base_rect.y - 26.0, furious);
    }

    for (i, pipe) in state.level.pipes.iter().enumerate() {
        let rider = state.player.pipe.filter(|ride| ride.index == i);
        scenery::draw_flush_pipe(assets, pipe, rider.map(|ride| ride.way));
        let bowl = pipe.bowl().center();
        let near = bowl.distance(state.player.center()) < 95.0;
        if near && state.player.on_ground && state.player.pipe.is_none() {
            let bob = (state.sim_time * 9.0).sin() * 3.0;
            draw_key_prompt(state, assets, KeyPrompt::Jump, bowl.x, bowl.y - 52.0 + bob);
        }
    }

    let lifts = &state.level.moving_platforms;
    for (i, mp) in lifts.iter().enumerate() {
        // The cabins of one paternoster follow each other; the first one brings the machinery.
        let first = i == 0 || lifts[i - 1].start != mp.start;
        if mp.circles && first {
            scenery::draw_paternoster_works(assets, mp, state.sim_time);
        }
        if mp.sinks {
            let sinking = mp.pos.y > mp.prev_pos.y;
            scenery::draw_leaf(assets, mp.rect(), sinking, state.sim_time);
        } else if !mp.circles {
            scenery::draw_ironing_board(assets, mp.rect(), state.sim_time);
        }
    }
    for cabin in lifts.iter().filter(|mp| mp.circles) {
        scenery::draw_cabin(assets, cabin.rect());
    }

    for cp in &state.level.checkpoints {
        assets.sheets.draw(
            Sheet::Props,
            4 + cp.activated as u32,
            vec2(cp.pos.x + 16.0, cp.pos.y + 48.0),
            vec2(32.0, 62.0),
            Pose::default(),
        );
    }

    for dock in &state.level.submarine_docks {
        draw_special(
            assets,
            0,
            vec2(dock.rect.x + 28.0, dock.rect.y + 32.0),
            CENTER,
            Pose {
                scale: (0.75, 0.75),
                tint: if dock.used {
                    Color::from_rgba(120, 120, 120, 150)
                } else {
                    WHITE
                },
                ..Default::default()
            },
        );
    }

    for st in &state.level.air_stations {
        draw_special(
            assets,
            2,
            vec2(st.rect.center().x, st.rect.bottom()),
            FEET,
            Pose {
                scale: (0.75, 0.75),
                ..Default::default()
            },
        );
    }

    for dock in &state.level.hamster_mounts {
        draw_special(
            assets,
            3,
            vec2(dock.rect.x + 24.0, dock.rect.y + 42.0),
            FEET,
            Pose {
                scale: (0.75, 0.75),
                tint: if dock.used {
                    Color::from_rgba(120, 120, 120, 150)
                } else {
                    WHITE
                },
                ..Default::default()
            },
        );
    }

    let splash_age = state.homecoming.map(|age| age - HOMECOMING_SPLASH);
    // After the splash the dumpling is in the pot.
    let outside = |_: &&PeterPuppy| splash_age.is_none_or(|age| age < 0.0);
    if let Some(peter) = state.peter_puppy.as_ref().filter(outside) {
        let jump = (state.homecoming.unwrap_or(0.0) / HOMECOMING_SPLASH).min(1.0);
        let up = (jump * std::f32::consts::PI).sin() * 74.0 + jump * 46.0;
        let ahead = jump * (peter.house_x + 28.0 - peter.center().x);
        let step = (state.sim_time * 10.0) as u32 % 4;
        let first = if peter.monster_timer > 0.0 { 10 } else { 6 };
        let moving = peter.vel.x.abs() > 1.0;
        draw_special(
            assets,
            first + if moving { step } else { 0 },
            vec2(peter.center().x + ahead, peter.bounds().bottom() - up),
            FEET,
            Pose {
                flip: peter.vel.x < 0.0,
                scale: (0.8, 0.8),
                rotation: jump * std::f32::consts::TAU,
                ..Default::default()
            },
        );
        if state.dumpling_wants_kick() {
            let bob = (state.sim_time * 9.0).sin() * 3.0;
            let x = peter.center().x;
            draw_key_prompt(state, assets, KeyPrompt::Head, x, peter.pos.y - 62.0 + bob);
        }
    }

    if let Some((_, house_x)) = state.level.peter_spawn {
        // The pot wobbles like jelly when something falls into it.
        let wobble = splash_age
            .filter(|age| *age >= 0.0)
            .map_or(0.0, |age| (age * 21.0).cos() * 0.24 * (-age * 2.6).exp());
        draw_special(
            assets,
            5,
            vec2(house_x + 28.0, 860.0),
            FEET,
            Pose {
                scale: (1.0 + wobble, 1.0 - wobble),
                rotation: wobble * 0.3,
                ..Default::default()
            },
        );
    }

    // Cow & Fridge (or Hell-Bell in Level 2) Catapult!
    let cat = &state.level.cow_catapult;
    let tilt = if cat.state == CatapultState::Ready {
        0.0
    } else {
        -12.0
    };
    scenery::draw_seesaw(assets, vec2(cat.seesaw_pos.x, cat.seesaw_pos.y), tilt);
    if cat.state == CatapultState::Ready {
        draw_line(
            cat.pulley_rect.center().x,
            cat.pulley_rect.center().y,
            cat.fridge_pos.x + 16.0,
            cat.fridge_pos.y,
            2.0,
            Color::from_rgba(210, 195, 155, 255),
        );
    }
    // Big red button that begs to be hit.
    draw_special(
        assets,
        28,
        vec2(cat.pulley_rect.center().x, cat.pulley_rect.center().y),
        CENTER,
        Pose {
            scale: (0.45, 0.45),
            tint: if cat.state == CatapultState::Ready {
                WHITE
            } else {
                Color::from_rgba(110, 110, 125, 255)
            },
            ..Default::default()
        },
    );
    if hell {
        draw_special(
            assets,
            26,
            vec2(cat.fridge_pos.x + 16.0, cat.fridge_pos.y + 42.0),
            vec2(48.0, 88.0),
            Pose {
                scale: (0.7, 0.7),
                ..Default::default()
            },
        );
    } else {
        assets.sheets.draw(
            Sheet::Props,
            2,
            vec2(cat.fridge_pos.x + 16.0, cat.fridge_pos.y + 42.0),
            vec2(32.0, 61.0),
            Pose::default(),
        );
    }
    if cat.state != CatapultState::CowInOrbit {
        // The garden gnome starts screaming as soon as the seesaw moves.
        assets.sheets.draw(
            Sheet::Props,
            (cat.state != CatapultState::Ready) as u32,
            vec2(cat.cow_pos.x + 24.0, cat.cow_pos.y + 8.0),
            vec2(32.0, 32.0),
            Pose {
                rotation: cat.cow_angle,
                ..Default::default()
            },
        );
    }
}
