//! World layer: parallax backgrounds, platforms, hazards and set pieces.

use super::*;
pub(super) fn draw_parallax_background(
    theme: StageTheme,
    origin: GameVec2,
    view_w: f32,
    time: f32,
) {
    if theme == StageTheme::CompostCellar {
        draw_cellar_background(origin, view_w, time);
        return;
    }
    let band_colors = match theme {
        StageTheme::Junkyard => [
            Color::from_rgba(32, 20, 48, 255),
            Color::from_rgba(58, 30, 68, 255),
            Color::from_rgba(98, 46, 72, 255),
            Color::from_rgba(148, 72, 60, 255),
            Color::from_rgba(182, 106, 64, 255),
        ],
        StageTheme::Hell => [
            Color::from_rgba(24, 8, 18, 255),
            Color::from_rgba(54, 14, 26, 255),
            Color::from_rgba(98, 22, 24, 255),
            Color::from_rgba(154, 42, 24, 255),
            Color::from_rgba(208, 76, 30, 255),
        ],
        StageTheme::Underwater => [
            Color::from_rgba(8, 24, 48, 255),
            Color::from_rgba(12, 42, 74, 255),
            Color::from_rgba(18, 66, 102, 255),
            Color::from_rgba(24, 92, 128, 255),
            Color::from_rgba(32, 118, 148, 255),
        ],
        StageTheme::Laboratory => [
            Color::from_rgba(18, 24, 34, 255),
            Color::from_rgba(26, 38, 52, 255),
            Color::from_rgba(34, 54, 68, 255),
            Color::from_rgba(44, 74, 82, 255),
            Color::from_rgba(52, 96, 92, 255),
        ],
        StageTheme::PlanetSurface => [
            Color::from_rgba(16, 14, 38, 255),
            Color::from_rgba(36, 26, 68, 255),
            Color::from_rgba(72, 44, 98, 255),
            Color::from_rgba(118, 66, 118, 255),
            Color::from_rgba(154, 88, 124, 255),
        ],
        StageTheme::Buttville => [
            Color::from_rgba(30, 12, 24, 255),
            Color::from_rgba(58, 22, 34, 255),
            Color::from_rgba(92, 36, 40, 255),
            Color::from_rgba(132, 58, 42, 255),
            Color::from_rgba(168, 88, 44, 255),
        ],
        StageTheme::CompostCellar => [
            Color::from_rgba(30, 22, 18, 255),
            Color::from_rgba(40, 30, 24, 255),
            Color::from_rgba(52, 38, 28, 255),
            Color::from_rgba(64, 46, 32, 255),
            Color::from_rgba(76, 56, 38, 255),
        ],
    };
    let band_h = VIRTUAL_HEIGHT / band_colors.len() as f32;
    for (i, &col) in band_colors.iter().enumerate() {
        draw_rectangle(
            origin.x - 10.0,
            origin.y + i as f32 * band_h,
            view_w + 20.0,
            band_h + 2.0,
            col,
        );
    }

    // Layer 1: Distant silhouettes (factories vs jagged obsidian spires & magma falls).
    let span = 220.0;
    let scroll1 = origin.x * 0.15;
    let first1 = ((origin.x - scroll1) / span).floor() as i32 - 1;
    for k in first1..(first1 + 8) {
        let bx = origin.x + (k as f32 * span - (scroll1 % span));
        let h = 95.0 + ((k * 37).abs() % 55) as f32;
        let by = origin.y + VIRTUAL_HEIGHT - h - 55.0;
        match theme {
            StageTheme::Junkyard => {
                draw_rectangle(bx, by, 140.0, h + 60.0, Color::from_rgba(44, 28, 52, 210));
                draw_rectangle(
                    bx + 24.0,
                    by - 36.0,
                    18.0,
                    38.0,
                    Color::from_rgba(38, 24, 46, 220),
                );
                let puff_x = bx + 32.0 + (time * 18.0 + k as f32 * 9.0).sin() * 10.0;
                draw_circle(puff_x, by - 48.0, 12.0, Color::from_rgba(120, 92, 110, 90));
            }
            StageTheme::Hell => {
                draw_triangle(
                    vec2(bx, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 130.0, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 65.0, by - 25.0),
                    Color::from_rgba(48, 14, 22, 225),
                );
                // Distant lava fall glow.
                draw_rectangle(
                    bx + 60.0,
                    by + 15.0,
                    10.0,
                    h + 45.0,
                    Color::from_rgba(245, 110, 35, 140),
                );
            }
            StageTheme::Underwater => {
                // Distant underwater glass tube arches & rising bubbles.
                draw_rectangle(
                    bx + 20.0,
                    origin.y,
                    18.0,
                    VIRTUAL_HEIGHT,
                    Color::from_rgba(26, 86, 122, 120),
                );
                let bub_y =
                    origin.y + VIRTUAL_HEIGHT - ((time * 32.0 + k as f32 * 47.0) % VIRTUAL_HEIGHT);
                draw_circle_lines(
                    bx + 90.0,
                    bub_y,
                    7.0,
                    1.5,
                    Color::from_rgba(155, 240, 255, 140),
                );
            }
            StageTheme::Laboratory => {
                draw_rectangle(
                    bx + 14.0,
                    by,
                    96.0,
                    h + 60.0,
                    Color::from_rgba(32, 52, 68, 210),
                );
                draw_rectangle(
                    bx + 36.0,
                    by + 18.0,
                    52.0,
                    22.0,
                    Color::from_rgba(90, 235, 150, 90),
                );
            }
            StageTheme::PlanetSurface => {
                draw_circle(
                    bx + 54.0,
                    origin.y + 62.0,
                    14.0,
                    Color::from_rgba(220, 175, 255, 75),
                );
                draw_triangle(
                    vec2(bx, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 140.0, origin.y + VIRTUAL_HEIGHT),
                    vec2(bx + 70.0, by - 18.0),
                    Color::from_rgba(48, 30, 68, 215),
                );
            }
            StageTheme::CompostCellar => {}
            StageTheme::Buttville => {
                draw_circle(
                    bx + 70.0,
                    by + 26.0,
                    32.0,
                    Color::from_rgba(116, 62, 34, 165),
                );
                draw_circle_lines(
                    bx + 70.0,
                    by + 26.0,
                    22.0,
                    2.0,
                    Color::from_rgba(220, 152, 64, 120),
                );
            }
        }
    }

    // Layer 2: Mid-ground silhouettes (parallax 0.35).
    let span2 = 260.0;
    let scroll2 = origin.x * 0.35;
    let first2 = ((origin.x - scroll2) / span2).floor() as i32 - 1;
    for k in first2..(first2 + 7) {
        let bx = origin.x + (k as f32 * span2 - (scroll2 % span2));
        let by = origin.y + VIRTUAL_HEIGHT - 85.0;
        let col = match theme {
            StageTheme::Junkyard => Color::from_rgba(62, 42, 46, 225),
            StageTheme::Hell => Color::from_rgba(72, 24, 26, 230),
            StageTheme::Underwater => Color::from_rgba(18, 62, 92, 200),
            StageTheme::Laboratory => Color::from_rgba(28, 46, 58, 220),
            StageTheme::PlanetSurface => Color::from_rgba(58, 36, 78, 220),
            StageTheme::Buttville => Color::from_rgba(76, 36, 30, 225),
            StageTheme::CompostCellar => Color::from_rgba(52, 38, 28, 225),
        };
        draw_rectangle(bx, by, 190.0, 90.0, col);
        draw_rectangle(bx + 18.0, by - 28.0, 74.0, 30.0, col);
    }
}

pub(super) fn draw_platforms(state: &GameState, cam_x: f32, view_w: f32) {
    let hell = state.level.theme == StageTheme::Hell;
    for plat in &state.level.platforms {
        if plat.rect.right() < cam_x - 40.0 || plat.rect.x > cam_x + view_w + 40.0 {
            continue;
        }
        let r = plat.rect;
        match plat.style {
            PlatformStyle::ScrapGround | PlatformStyle::BossFloor => {
                let base = if hell {
                    Color::from_rgba(52, 28, 36, 255)
                } else {
                    Color::from_rgba(74, 58, 52, 255)
                };
                let cap = if hell {
                    Color::from_rgba(116, 44, 48, 255)
                } else {
                    Color::from_rgba(124, 96, 76, 255)
                };
                let rim = if hell {
                    Color::from_rgba(218, 92, 56, 255)
                } else {
                    Color::from_rgba(178, 146, 108, 255)
                };
                draw_rectangle(r.x, r.y, r.w, r.h, base);
                draw_rectangle(r.x, r.y, r.w, 12.0, cap);
                draw_line(r.x, r.y, r.right(), r.y, 2.0, rim);
            }
            PlatformStyle::CarPile => {
                let body = if hell {
                    Color::from_rgba(78, 34, 40, 255)
                } else {
                    Color::from_rgba(92, 66, 62, 255)
                };
                let top = if hell {
                    Color::from_rgba(176, 64, 46, 255)
                } else {
                    Color::from_rgba(164, 82, 68, 255)
                };
                draw_rectangle(r.x, r.y, r.w, r.h, body);
                draw_rectangle(r.x + 6.0, r.y + 6.0, r.w - 12.0, 14.0, top);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(32, 18, 22, 255));
            }
            PlatformStyle::SteelGirder => {
                let col = match (hell, plat.kind) {
                    (true, PlatformKind::OneWay) => Color::from_rgba(205, 95, 42, 255),
                    (true, PlatformKind::Solid) => Color::from_rgba(86, 48, 62, 255),
                    (false, PlatformKind::OneWay) => Color::from_rgba(178, 134, 48, 255),
                    (false, PlatformKind::Solid) => Color::from_rgba(94, 106, 122, 255),
                };
                draw_rectangle(r.x, r.y, r.w, r.h, col);
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, Color::from_rgba(28, 30, 38, 255));
                let mut gx = r.x + 12.0;
                while gx < r.right() - 8.0 {
                    draw_line(
                        gx,
                        r.y + 2.0,
                        gx + 10.0,
                        r.bottom() - 2.0,
                        1.5,
                        Color::from_rgba(52, 40, 36, 180),
                    );
                    gx += 24.0;
                }
            }
            PlatformStyle::Conveyor => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(62, 68, 80, 255));
                draw_rectangle(r.x, r.y, r.w, 10.0, Color::from_rgba(104, 114, 132, 255));
            }
        }
    }
}

pub(super) fn draw_hazards(state: &GameState, cam_x: f32, view_w: f32) {
    for haz in &state.level.hazards {
        if haz.rect.right() < cam_x - 30.0 || haz.rect.x > cam_x + view_w + 30.0 {
            continue;
        }
        let r = haz.rect;
        match haz.kind {
            HazardKind::RotSludge => draw_rot_sludge(r, state.sim_time),
            HazardKind::ElectricScrap => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(40, 88, 122, 220));
                let mut x = r.x;
                while x < r.right() - 12.0 {
                    let wave = ((state.sim_time * 16.0 + x * 0.1).sin()) * 5.0;
                    draw_line(
                        x,
                        r.y + 8.0 + wave,
                        x + 14.0,
                        r.y + 8.0 - wave,
                        2.0,
                        Color::from_rgba(120, 245, 255, 255),
                    );
                    x += 18.0;
                }
            }
            HazardKind::ToxicOil => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(58, 96, 36, 235));
                let mut x = r.x + 16.0;
                while x < r.right() - 12.0 {
                    let r_bub = 3.0 + ((state.sim_time * 4.0 + x).sin().abs()) * 4.0;
                    draw_circle(x, r.y + 6.0, r_bub, Color::from_rgba(155, 235, 70, 210));
                    x += 42.0;
                }
            }
            HazardKind::Lava => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(210, 58, 22, 240));
                let mut x = r.x + 14.0;
                while x < r.right() - 12.0 {
                    let r_bub = 3.5 + ((state.sim_time * 5.2 + x * 0.2).sin().abs()) * 4.5;
                    draw_circle(x, r.y + 6.0, r_bub, Color::from_rgba(255, 205, 65, 230));
                    x += 36.0;
                }
            }
            HazardKind::UnderwaterMine => {
                let mut x = r.x + 22.0;
                while x < r.right() - 12.0 {
                    let bob = (state.sim_time * 3.0 + x * 0.05).sin() * 4.0;
                    draw_circle(x, r.y + 12.0 + bob, 9.0, Color::from_rgba(52, 58, 72, 255));
                    draw_circle(
                        x - 3.0,
                        r.y + 9.0 + bob,
                        2.5,
                        Color::from_rgba(255, 85, 85, 255),
                    );
                    x += 48.0;
                }
            }
            HazardKind::AcidVat => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(68, 196, 48, 235));
                let mut x = r.x + 14.0;
                while x < r.right() - 12.0 {
                    let r_bub = 3.5 + ((state.sim_time * 5.0 + x * 0.15).sin().abs()) * 4.0;
                    draw_circle(x, r.y + 6.0, r_bub, Color::from_rgba(195, 255, 110, 235));
                    x += 34.0;
                }
            }
            HazardKind::MeteorCrater => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(95, 36, 78, 235));
                let mut x = r.x + 10.0;
                while x < r.right() - 10.0 {
                    draw_triangle(
                        vec2(x, r.y + 8.0),
                        vec2(x + 12.0, r.y + 8.0),
                        vec2(x + 6.0, r.y - 6.0),
                        Color::from_rgba(255, 118, 92, 240),
                    );
                    x += 22.0;
                }
            }
            HazardKind::HiveThorns => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(128, 76, 32, 240));
                let mut x = r.x + 8.0;
                while x < r.right() - 10.0 {
                    draw_triangle(
                        vec2(x, r.y + 10.0),
                        vec2(x + 12.0, r.y + 10.0),
                        vec2(x + 6.0, r.y - 8.0),
                        Color::from_rgba(235, 185, 62, 255),
                    );
                    x += 18.0;
                }
            }
        }
    }
}

pub(super) fn draw_set_pieces(state: &GameState, assets: &AssetManager) {
    let hell = state.level.theme == StageTheme::Hell;

    for tire in &state.level.tire_stacks {
        let squash = tire.compression * 10.0;
        let r = tire.rect;
        let h = r.h - squash;
        let y = r.y + squash;
        for layer in 0..3 {
            let ly = y + (layer as f32) * (h / 3.0);
            let fill = if hell {
                Color::from_rgba(110, 42, 32, 255)
            } else {
                Color::from_rgba(38, 40, 48, 255)
            };
            let border = if hell {
                Color::from_rgba(235, 130, 55, 255)
            } else {
                Color::from_rgba(110, 118, 134, 255)
            };
            draw_rectangle(
                r.x + (layer as f32 % 2.0) * 2.0,
                ly,
                r.w - 4.0,
                (h / 3.0) - 2.0,
                fill,
            );
            draw_rectangle_lines(
                r.x + (layer as f32 % 2.0) * 2.0,
                ly,
                r.w - 4.0,
                (h / 3.0) - 2.0,
                1.5,
                border,
            );
        }
    }

    for hook in &state.level.whip_hooks {
        draw_line(
            hook.pos.x,
            hook.pos.y - 110.0,
            hook.pos.x,
            hook.pos.y,
            2.5,
            Color::from_rgba(120, 130, 145, 255),
        );
        if hook.active_highlight > 0.0 {
            draw_circle_lines(
                hook.pos.x,
                hook.pos.y + 6.0,
                18.0 + (state.sim_time * 8.0).sin() * 2.0,
                2.0,
                Color::from_rgba(255, 145, 210, (hook.active_highlight * 230.0) as u8),
            );
            if state.player.swing.is_none() {
                assets.font.draw_centered_shadow(
                    "E",
                    hook.pos.x,
                    hook.pos.y - 20.0,
                    1.1,
                    Color::from_rgba(255, 235, 110, 255),
                );
            }
        }
        assets.draw_sprite(
            SpriteKey::Hook,
            hook.pos.x - 12.0,
            hook.pos.y - 6.0,
            24.0,
            28.0,
            false,
            WHITE,
        );
    }

    for comp in &state.level.compactors {
        let head = comp.current_head_rect();
        let shaft_h = (head.y - (comp.base_rect.y - 26.0)).max(8.0);
        draw_rectangle(
            head.x + head.w * 0.35,
            comp.base_rect.y - 26.0,
            head.w * 0.3,
            shaft_h,
            Color::from_rgba(125, 132, 144, 255),
        );
        let head_col = if comp.state == CompactorState::Telegraph {
            Color::from_rgba(235, 175, 55, 255)
        } else {
            Color::from_rgba(148, 86, 62, 255)
        };
        draw_rectangle(head.x, head.y, head.w, head.h, head_col);
        draw_rectangle_lines(head.x, head.y, head.w, head.h, 2.0, BLACK);
        draw_rectangle(
            head.x + 4.0,
            head.bottom() - 10.0,
            head.w - 8.0,
            8.0,
            YELLOW,
        );
    }

    for mp in &state.level.moving_platforms {
        let r = mp.rect();
        draw_line(
            r.center().x,
            r.y - 160.0,
            r.center().x,
            r.y,
            2.0,
            Color::from_rgba(130, 140, 155, 220),
        );
        draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(210, 150, 50, 255));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(32, 24, 18, 255));
    }

    for cp in &state.level.checkpoints {
        let key = if cp.activated {
            SpriteKey::CheckpointOn
        } else {
            SpriteKey::CheckpointOff
        };
        assets.draw_sprite(key, cp.pos.x, cp.pos.y, 32.0, 48.0, false, WHITE);
    }

    for dock in &state.level.submarine_docks {
        let col = if dock.enter {
            Color::from_rgba(235, 195, 55, 220)
        } else {
            Color::from_rgba(95, 240, 155, 220)
        };
        draw_rectangle_lines(dock.rect.x, dock.rect.y, dock.rect.w, dock.rect.h, 2.5, col);
        assets.draw_sprite(
            SpriteKey::Submarine,
            dock.rect.x + 6.0,
            dock.rect.y + 12.0,
            44.0,
            40.0,
            false,
            if dock.used {
                Color::from_rgba(120, 120, 120, 150)
            } else {
                WHITE
            },
        );
    }

    for st in &state.level.air_stations {
        assets.draw_sprite(
            SpriteKey::AirStation,
            st.rect.x,
            st.rect.y,
            st.rect.w,
            st.rect.h,
            false,
            WHITE,
        );
    }

    for dock in &state.level.hamster_mounts {
        assets.draw_sprite(
            SpriteKey::HamsterMount,
            dock.rect.x,
            dock.rect.y + 6.0,
            48.0,
            36.0,
            false,
            if dock.used {
                Color::from_rgba(120, 120, 120, 140)
            } else {
                WHITE
            },
        );
    }

    if let Some((_, house_x)) = state.level.peter_spawn {
        assets.draw_sprite(
            SpriteKey::DogHouse,
            house_x,
            860.0 - 52.0,
            56.0,
            52.0,
            false,
            WHITE,
        );
    }

    if let Some(peter) = &state.peter_puppy {
        let key = if peter.monster_timer > 0.0 {
            SpriteKey::PeterMonster
        } else {
            SpriteKey::PeterPuppy
        };
        let (pw, ph) = if peter.monster_timer > 0.0 {
            (40.0, 36.0)
        } else {
            (32.0, 28.0)
        };
        assets.draw_sprite(
            key,
            peter.pos.x,
            peter.pos.y + (peter.size.y - ph),
            pw,
            ph,
            peter.vel.x < 0.0,
            WHITE,
        );
    }

    // Cow & Fridge (or Hell-Bell in Level 2) Catapult!
    let cat = &state.level.cow_catapult;
    let tilt = if cat.state == CatapultState::Ready {
        0.0
    } else {
        -12.0
    };
    draw_line(
        cat.seesaw_pos.x - 16.0,
        cat.seesaw_pos.y + tilt,
        cat.seesaw_pos.x + 112.0,
        cat.seesaw_pos.y - tilt,
        7.0,
        Color::from_rgba(168, 108, 56, 255),
    );
    draw_triangle(
        vec2(cat.seesaw_pos.x + 36.0, cat.seesaw_pos.y + 18.0),
        vec2(cat.seesaw_pos.x + 58.0, cat.seesaw_pos.y + 18.0),
        vec2(cat.seesaw_pos.x + 47.0, cat.seesaw_pos.y),
        Color::from_rgba(120, 74, 40, 255),
    );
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
    draw_circle(
        cat.pulley_rect.center().x,
        cat.pulley_rect.center().y,
        14.0,
        if cat.state == CatapultState::Ready {
            Color::from_rgba(245, 195, 55, 255)
        } else {
            Color::from_rgba(120, 120, 130, 255)
        },
    );
    let weight_key = if hell {
        SpriteKey::HellBell
    } else {
        SpriteKey::Fridge
    };
    assets.draw_sprite(
        weight_key,
        cat.fridge_pos.x,
        cat.fridge_pos.y,
        32.0,
        42.0,
        false,
        WHITE,
    );
    if cat.state != CatapultState::CowInOrbit {
        if let Some(drawable) = assets.sprites.get(&SpriteKey::Cow) {
            draw_texture_ex(
                &drawable.texture,
                cat.cow_pos.x,
                cat.cow_pos.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(48.0, 36.0)),
                    source: drawable.source,
                    rotation: cat.cow_angle,
                    ..Default::default()
                },
            );
        }
    }
}
