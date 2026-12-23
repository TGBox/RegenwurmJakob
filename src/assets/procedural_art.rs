//! Procedural 16-bit pixel-art sprite fallbacks and an 8x8 German-capable bitmap PixelFont.

use std::collections::HashMap;

use macroquad::prelude::*;

use super::atlas::SpriteKey;

pub struct PixelCanvas {
    pub width: u16,
    pub height: u16,
    pub data: Vec<u8>,
}

impl PixelCanvas {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            data: vec![0; width as usize * height as usize * 4],
        }
    }

    pub fn set_px(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = (y as usize * self.width as usize + x as usize) * 4;
        self.data[idx..idx + 4].copy_from_slice(&rgba);
    }

    pub fn get_alpha(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return 0;
        }
        let idx = (y as usize * self.width as usize + x as usize) * 4;
        self.data[idx + 3]
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for py in y..(y + h) {
            for px in x..(x + w) {
                self.set_px(px, py, rgba);
            }
        }
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, rgba: [u8; 4]) {
        let r2 = r * r;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r2 {
                    self.set_px(cx + dx, cy + dy, rgba);
                }
            }
        }
    }

    /// Adds a crisp 1px dark comic outline around opaque pixels for 16-bit SNES contrast.
    pub fn add_outline(&mut self, outline_rgba: [u8; 4]) {
        let w = self.width as i32;
        let h = self.height as i32;
        let mut to_outline = Vec::new();
        for y in 0..h {
            for x in 0..w {
                if self.get_alpha(x, y) == 0 {
                    let touches = self.get_alpha(x - 1, y) > 0
                        || self.get_alpha(x + 1, y) > 0
                        || self.get_alpha(x, y - 1) > 0
                        || self.get_alpha(x, y + 1) > 0;
                    if touches {
                        to_outline.push((x, y));
                    }
                }
            }
        }
        for (x, y) in to_outline {
            self.set_px(x, y, outline_rgba);
        }
    }

    pub fn to_texture_nearest(&self) -> Texture2D {
        let tex = Texture2D::from_rgba8(self.width, self.height, &self.data);
        tex.set_filter(FilterMode::Nearest);
        tex
    }
}

const OUTLINE: [u8; 4] = [20, 16, 30, 255];
const SUIT_WHITE: [u8; 4] = [242, 240, 232, 255];
const SUIT_SHADE: [u8; 4] = [176, 188, 214, 255];
const SUIT_RED: [u8; 4] = [224, 48, 56, 255];
const SUIT_DARK_RED: [u8; 4] = [148, 24, 34, 255];
const WORM_PINK: [u8; 4] = [250, 152, 178, 255];
const WORM_SHADE: [u8; 4] = [212, 96, 134, 255];
const EYE_WHITE: [u8; 4] = [255, 255, 255, 255];
const EYE_PUPIL: [u8; 4] = [18, 20, 32, 255];
const BLASTER_ORANGE: [u8; 4] = [255, 136, 40, 255];
const BLASTER_CYAN: [u8; 4] = [90, 238, 255, 255];

fn draw_jim_base(
    c: &mut PixelCanvas,
    leg_offset_l: i32,
    leg_offset_r: i32,
    crouch: bool,
    hurt: bool,
    heli_frame: Option<u8>,
    whip_pose: bool,
) {
    let body_y = if crouch { 16 } else { 10 };
    let suit_main = if hurt {
        [255, 120, 120, 255]
    } else {
        SUIT_WHITE
    };

    // Red backpack & collar.
    c.fill_rect(8, body_y + 10, 6, 12, SUIT_DARK_RED);
    c.fill_rect(10, body_y + 8, 13, 4, SUIT_RED);

    // Torso super-suit.
    c.fill_rect(11, body_y + 11, 11, if crouch { 11 } else { 15 }, suit_main);
    c.fill_rect(11, body_y + 11, 3, if crouch { 11 } else { 15 }, SUIT_SHADE);

    // Belt buckle.
    c.fill_rect(11, body_y + if crouch { 18 } else { 22 }, 11, 2, SUIT_RED);

    // Legs & red boots.
    let hip_y = body_y + if crouch { 20 } else { 25 };
    c.fill_rect(11 + leg_offset_l, hip_y, 4, 8, suit_main);
    c.fill_rect(10 + leg_offset_l, hip_y + 6, 6, 4, SUIT_RED);
    c.fill_rect(17 + leg_offset_r, hip_y, 4, 8, suit_main);
    c.fill_rect(17 + leg_offset_r, hip_y + 6, 6, 4, SUIT_RED);

    // Blaster arm.
    let arm_y = body_y + 13;
    if whip_pose {
        c.fill_rect(18, arm_y, 9, 4, suit_main);
        c.fill_rect(25, arm_y - 1, 5, 5, SUIT_RED);
    } else {
        c.fill_rect(18, arm_y, 7, 4, suit_main);
        c.fill_rect(22, arm_y - 1, 4, 5, SUIT_RED);
        c.fill_rect(25, arm_y - 1, 6, 4, BLASTER_ORANGE);
        c.fill_rect(29, arm_y, 2, 2, BLASTER_CYAN);
    }

    // Worm neck & expressive head (or spinning helicopter blades!).
    if let Some(frame) = heli_frame {
        let span = if frame == 0 { 13 } else { 7 };
        c.fill_rect(16 - span, body_y - 2, span * 2, 4, WORM_PINK);
        c.fill_rect(14, body_y + 2, 5, 7, WORM_SHADE);
        c.fill_rect(13, body_y + 4, 6, 3, EYE_WHITE);
    } else if whip_pose {
        // Neck leaning back while whipping forward!
        c.fill_rect(13, body_y + 2, 5, 7, WORM_PINK);
        c.fill_rect(11, body_y - 4, 8, 7, WORM_PINK);
        c.fill_rect(16, body_y - 3, 3, 4, EYE_WHITE);
        c.set_px(18, body_y - 1, EYE_PUPIL);
    } else {
        c.fill_rect(14, body_y + 3, 5, 6, WORM_SHADE);
        c.fill_rect(13, body_y - 5, 9, 9, WORM_PINK);
        c.fill_rect(12, body_y - 4, 3, 6, WORM_SHADE);
        // Bulging eyes.
        c.fill_rect(16, body_y - 4, 3, 4, EYE_WHITE);
        c.fill_rect(20, body_y - 4, 3, 4, EYE_WHITE);
        c.set_px(18, body_y - 2, EYE_PUPIL);
        c.set_px(22, body_y - 2, EYE_PUPIL);
    }

    c.add_outline(OUTLINE);
}

pub fn generate_procedural_sprite(key: SpriteKey) -> Texture2D {
    let c = match key {
        SpriteKey::JimIdle => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, 0, 0, false, false, None, false);
            c
        }
        SpriteKey::JimRun1 => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, -3, 3, false, false, None, false);
            c
        }
        SpriteKey::JimRun2 => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, 3, -3, false, false, None, false);
            c
        }
        SpriteKey::JimJump => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, -2, 2, false, false, None, false);
            c
        }
        SpriteKey::JimFall => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, 2, -2, false, false, None, false);
            c
        }
        SpriteKey::JimHeli1 => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, -1, 1, false, false, Some(0), false);
            c
        }
        SpriteKey::JimHeli2 => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, 1, -1, false, false, Some(1), false);
            c
        }
        SpriteKey::JimCrouch => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, -1, 1, true, false, None, false);
            c
        }
        SpriteKey::JimWhip => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, -2, 3, false, false, None, true);
            c
        }
        SpriteKey::JimHurt => {
            let mut c = PixelCanvas::new(34, 48);
            draw_jim_base(&mut c, -2, 2, false, true, None, false);
            c
        }
        SpriteKey::Crow1 | SpriteKey::Crow2 => {
            let mut c = PixelCanvas::new(34, 28);
            let wing_up = key == SpriteKey::Crow1;
            let body = [78, 46, 118, 255];
            let wing = [48, 28, 76, 255];
            let beak = [255, 200, 48, 255];
            c.fill_circle(16, 15, 7, body);
            c.fill_circle(21, 11, 5, body);
            // Yellow beak pointing right.
            c.fill_rect(25, 10, 6, 3, beak);
            c.fill_rect(26, 13, 3, 2, beak);
            // Angry eye.
            c.fill_rect(21, 9, 3, 3, EYE_WHITE);
            c.set_px(23, 10, SUIT_RED);
            // Flapping wings.
            if wing_up {
                c.fill_rect(8, 3, 11, 7, wing);
                c.fill_rect(5, 5, 5, 5, body);
            } else {
                c.fill_rect(8, 17, 11, 7, wing);
                c.fill_rect(5, 19, 5, 5, body);
            }
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Dog1 | SpriteKey::Dog2 => {
            let mut c = PixelCanvas::new(40, 30);
            let fur = [178, 112, 62, 255];
            let dark_fur = [126, 74, 38, 255];
            let stride = if key == SpriteKey::Dog1 { 2 } else { -2 };
            c.fill_rect(8, 11, 18, 11, fur);
            c.fill_rect(22, 6, 11, 10, fur);
            // Snarl snout & fangs.
            c.fill_rect(31, 9, 6, 6, dark_fur);
            c.fill_rect(32, 13, 2, 2, EYE_WHITE);
            c.fill_rect(35, 13, 2, 2, EYE_WHITE);
            // Red spiked collar.
            c.fill_rect(20, 10, 4, 9, SUIT_RED);
            c.fill_rect(25, 8, 3, 3, EYE_WHITE);
            c.set_px(27, 9, SUIT_RED);
            // Legs.
            c.fill_rect(9 + stride, 21, 4, 7, dark_fur);
            c.fill_rect(21 - stride, 21, 4, 7, fur);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Tire => {
            let mut c = PixelCanvas::new(30, 30);
            c.fill_circle(15, 15, 12, [44, 46, 56, 255]);
            c.fill_circle(15, 15, 6, [150, 158, 174, 255]);
            c.fill_circle(15, 15, 3, [66, 72, 86, 255]);
            for i in [5, 15, 25] {
                c.set_px(i, 7, [82, 88, 104, 255]);
                c.set_px(i, 23, [82, 88, 104, 255]);
            }
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::ChuckIdle | SpriteKey::ChuckMouth | SpriteKey::ChuckSlam => {
            let mut c = PixelCanvas::new(76, 84);
            let metal = [104, 126, 74, 255];
            let rust = [152, 82, 46, 255];
            let dark = [64, 78, 48, 255];
            let y_shift = if key == SpriteKey::ChuckSlam { 6 } else { 0 };
            // Hulking scrap-can body.
            c.fill_rect(12, 18 + y_shift, 52, 54, metal);
            c.fill_rect(12, 18 + y_shift, 12, 54, dark);
            c.fill_rect(10, 14 + y_shift, 56, 8, rust);
            // Glowing angry eyes.
            c.fill_rect(22, 26 + y_shift, 10, 8, [255, 240, 70, 255]);
            c.fill_rect(44, 26 + y_shift, 10, 8, [255, 240, 70, 255]);
            c.fill_rect(26, 29 + y_shift, 4, 4, SUIT_RED);
            c.fill_rect(48, 29 + y_shift, 4, 4, SUIT_RED);
            // Big jagged mouth (wide open on ChuckMouth!).
            let mouth_h = if key == SpriteKey::ChuckMouth { 20 } else { 10 };
            c.fill_rect(20, 44 + y_shift, 36, mouth_h, [36, 16, 24, 255]);
            for tx in (22..54).step_by(6) {
                c.fill_rect(tx, 44 + y_shift, 3, 4, EYE_WHITE);
                c.fill_rect(tx + 2, 44 + y_shift + mouth_h - 4, 3, 4, EYE_WHITE);
            }
            // Heavy fists & boots.
            c.fill_rect(4, 34 + y_shift, 10, 20, rust);
            c.fill_rect(62, 34 + y_shift, 10, 20, rust);
            c.fill_rect(16, 70, 16, 12, dark);
            c.fill_rect(44, 70, 16, 12, dark);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Cow => {
            let mut c = PixelCanvas::new(48, 36);
            c.fill_rect(10, 10, 26, 15, EYE_WHITE);
            c.fill_rect(15, 12, 7, 7, [38, 38, 46, 255]);
            c.fill_rect(26, 16, 6, 6, [38, 38, 46, 255]);
            // Udder & legs.
            c.fill_rect(18, 24, 8, 4, WORM_PINK);
            c.fill_rect(11, 25, 4, 9, EYE_WHITE);
            c.fill_rect(31, 25, 4, 9, EYE_WHITE);
            // Cow head.
            c.fill_rect(33, 6, 11, 11, EYE_WHITE);
            c.fill_rect(39, 12, 6, 5, WORM_PINK);
            c.set_px(37, 9, EYE_PUPIL);
            c.fill_rect(34, 3, 3, 3, [220, 200, 150, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Fridge => {
            let mut c = PixelCanvas::new(32, 42);
            c.fill_rect(4, 3, 24, 36, [175, 232, 224, 255]);
            c.fill_rect(4, 3, 5, 36, [122, 186, 180, 255]);
            c.fill_rect(5, 15, 22, 2, [96, 142, 140, 255]);
            c.fill_rect(22, 8, 3, 5, [225, 235, 240, 255]);
            c.fill_rect(22, 20, 3, 8, [225, 235, 240, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Hook => {
            let mut c = PixelCanvas::new(24, 28);
            c.fill_rect(9, 2, 6, 8, [245, 195, 45, 255]);
            c.fill_rect(10, 10, 4, 7, [190, 198, 210, 255]);
            c.fill_rect(6, 17, 12, 4, [190, 198, 210, 255]);
            c.fill_rect(14, 21, 4, 5, [190, 198, 210, 255]);
            c.fill_rect(6, 22, 10, 4, [190, 198, 210, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Atom | SpriteKey::SuperAtom => {
            let mut c = PixelCanvas::new(22, 22);
            let core = if key == SpriteKey::SuperAtom {
                [255, 110, 240, 255]
            } else {
                [90, 245, 150, 255]
            };
            let ring = if key == SpriteKey::SuperAtom {
                [255, 235, 90, 255]
            } else {
                [100, 220, 255, 255]
            };
            c.fill_circle(11, 11, 8, ring);
            c.fill_circle(11, 11, 5, core);
            c.set_px(9, 9, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::PlasmaCell => {
            let mut c = PixelCanvas::new(20, 24);
            c.fill_rect(5, 3, 10, 18, [70, 210, 255, 255]);
            c.fill_rect(4, 3, 12, 4, [210, 220, 235, 255]);
            c.fill_rect(4, 17, 12, 4, [210, 220, 235, 255]);
            c.fill_rect(8, 8, 4, 8, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::MegaPack => {
            let mut c = PixelCanvas::new(22, 22);
            c.fill_rect(3, 4, 16, 14, [255, 140, 35, 255]);
            c.fill_rect(6, 7, 10, 8, [255, 235, 90, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::ExtraLife => {
            let mut c = PixelCanvas::new(22, 24);
            c.fill_rect(6, 5, 10, 14, WORM_PINK);
            c.fill_rect(7, 7, 4, 5, EYE_WHITE);
            c.fill_rect(12, 7, 4, 5, EYE_WHITE);
            c.set_px(9, 9, EYE_PUPIL);
            c.set_px(14, 9, EYE_PUPIL);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::CheckpointOff | SpriteKey::CheckpointOn => {
            let mut c = PixelCanvas::new(30, 46);
            let active = key == SpriteKey::CheckpointOn;
            c.fill_rect(13, 16, 4, 28, [160, 170, 185, 255]);
            let sign_col = if active {
                [80, 245, 140, 255]
            } else {
                [180, 70, 75, 255]
            };
            c.fill_rect(5, 4, 20, 14, sign_col);
            c.fill_rect(
                10,
                7,
                10,
                8,
                if active {
                    WORM_PINK
                } else {
                    [90, 95, 110, 255]
                },
            );
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Snowman => {
            let mut c = PixelCanvas::new(34, 42);
            let snow = [242, 246, 252, 255];
            let shade = [188, 206, 228, 255];
            // Top hat & flaming brimstone eyes.
            c.fill_rect(10, 2, 14, 7, [36, 36, 46, 255]);
            c.fill_rect(7, 8, 20, 3, [54, 42, 62, 255]);
            c.fill_circle(17, 17, 7, snow);
            c.fill_circle(15, 19, 4, shade);
            c.fill_circle(17, 30, 10, snow);
            c.fill_circle(14, 33, 6, shade);
            // Fiery eyes + carrot nose + red scarf.
            c.fill_rect(14, 15, 2, 3, [255, 110, 35, 255]);
            c.fill_rect(19, 15, 2, 3, [255, 110, 35, 255]);
            c.fill_rect(21, 18, 6, 2, [255, 145, 30, 255]);
            c.fill_rect(11, 22, 12, 3, SUIT_RED);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::DemonImp1 | SpriteKey::DemonImp2 => {
            let mut c = PixelCanvas::new(34, 28);
            let skin = [208, 42, 56, 255];
            let wing = [118, 24, 44, 255];
            let horn = [255, 215, 75, 255];
            let wing_up = key == SpriteKey::DemonImp1;
            c.fill_circle(16, 15, 7, skin);
            c.fill_circle(21, 11, 5, skin);
            c.fill_rect(19, 4, 2, 4, horn);
            c.fill_rect(23, 4, 2, 4, horn);
            c.fill_rect(22, 9, 3, 3, [255, 240, 90, 255]);
            if wing_up {
                c.fill_rect(6, 3, 10, 7, wing);
            } else {
                c.fill_rect(6, 17, 10, 7, wing);
            }
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::EvilCatIdle | SpriteKey::EvilCatAttack | SpriteKey::EvilCatLeap => {
            let mut c = PixelCanvas::new(74, 82);
            let fur = [108, 52, 134, 255];
            let dark_fur = [72, 32, 94, 255];
            let belly = [178, 122, 198, 255];
            let y_shift = if key == SpriteKey::EvilCatLeap { -4 } else { 0 };
            // Pointy ears & cat head.
            c.fill_rect(18, 6 + y_shift, 8, 12, fur);
            c.fill_rect(48, 6 + y_shift, 8, 12, fur);
            c.fill_rect(20, 10 + y_shift, 4, 6, WORM_PINK);
            c.fill_rect(50, 10 + y_shift, 4, 6, WORM_PINK);
            c.fill_rect(18, 16 + y_shift, 38, 26, fur);
            // Torso & spiked red collar.
            c.fill_rect(14, 40 + y_shift, 46, 30, dark_fur);
            c.fill_rect(24, 44 + y_shift, 26, 22, belly);
            c.fill_rect(16, 38 + y_shift, 42, 5, SUIT_RED);
            // Glowing yellow eyes.
            c.fill_rect(24, 22 + y_shift, 8, 6, [255, 235, 65, 255]);
            c.fill_rect(42, 22 + y_shift, 8, 6, [255, 235, 65, 255]);
            c.fill_rect(27, 23 + y_shift, 2, 4, EYE_PUPIL);
            c.fill_rect(45, 23 + y_shift, 2, 4, EYE_PUPIL);
            // Fangs / open mouth on attack.
            let mh = if key == SpriteKey::EvilCatAttack {
                12
            } else {
                6
            };
            c.fill_rect(26, 31 + y_shift, 22, mh, [42, 12, 24, 255]);
            c.fill_rect(28, 31 + y_shift, 3, 4, EYE_WHITE);
            c.fill_rect(43, 31 + y_shift, 3, 4, EYE_WHITE);
            // Claws & feet.
            c.fill_rect(6, 42 + y_shift, 10, 16, fur);
            c.fill_rect(58, 42 + y_shift, 10, 16, fur);
            c.fill_rect(16, 68, 15, 11, fur);
            c.fill_rect(43, 68, 15, 11, fur);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::RocketJim => {
            let mut c = PixelCanvas::new(48, 48);
            // Pocket Rocket rear 3/4 view + Jim riding it!
            c.fill_rect(12, 22, 24, 16, SUIT_RED);
            c.fill_rect(16, 20, 16, 8, [220, 226, 238, 255]);
            c.fill_rect(8, 30, 8, 8, SUIT_DARK_RED);
            c.fill_rect(32, 30, 8, 8, SUIT_DARK_RED);
            c.fill_circle(24, 34, 6, [255, 195, 55, 255]);
            // Jim torso & pink head leaning forward.
            c.fill_rect(18, 12, 12, 12, SUIT_WHITE);
            c.fill_rect(19, 5, 10, 9, WORM_PINK);
            c.fill_rect(20, 7, 3, 3, EYE_WHITE);
            c.fill_rect(25, 7, 3, 3, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::PsyCrowShip => {
            let mut c = PixelCanvas::new(48, 48);
            c.fill_rect(10, 20, 28, 14, [38, 38, 52, 255]);
            c.fill_rect(14, 18, 20, 6, [245, 195, 45, 255]);
            c.fill_circle(24, 14, 7, [78, 46, 118, 255]);
            c.fill_rect(22, 13, 6, 3, [255, 75, 75, 255]);
            c.fill_circle(24, 32, 5, [120, 240, 255, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Asteroid => {
            let mut c = PixelCanvas::new(40, 40);
            c.fill_circle(20, 20, 16, [132, 118, 108, 255]);
            c.fill_circle(15, 15, 5, [92, 80, 74, 255]);
            c.fill_circle(26, 24, 4, [92, 80, 74, 255]);
            c.fill_circle(25, 13, 3, [168, 154, 142, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::BoostRing => {
            let mut c = PixelCanvas::new(32, 32);
            c.fill_circle(16, 16, 12, [70, 225, 255, 255]);
            c.fill_circle(16, 16, 8, [255, 235, 90, 255]);
            c.fill_circle(16, 16, 4, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::HellBell => {
            let mut c = PixelCanvas::new(32, 42);
            c.fill_rect(10, 6, 12, 10, [198, 148, 56, 255]);
            c.fill_rect(6, 16, 20, 18, [224, 174, 68, 255]);
            c.fill_rect(4, 32, 24, 5, [162, 116, 42, 255]);
            c.fill_circle(16, 37, 3, [96, 68, 32, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Submarine => {
            let mut c = PixelCanvas::new(48, 44);
            // Yellow Bathysphere dome + Jim visible inside glass canopy.
            c.fill_circle(24, 24, 17, [238, 192, 42, 255]);
            c.fill_circle(24, 24, 11, [110, 215, 245, 255]);
            c.fill_rect(20, 17, 8, 10, WORM_PINK);
            c.fill_rect(23, 19, 3, 3, EYE_WHITE);
            c.fill_rect(4, 18, 6, 12, [145, 152, 166, 255]);
            c.fill_rect(38, 22, 7, 5, [255, 245, 140, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::TubeFish1 | SpriteKey::TubeFish2 => {
            let mut c = PixelCanvas::new(34, 26);
            let fin_y = if key == SpriteKey::TubeFish1 { 4 } else { 8 };
            c.fill_circle(18, 13, 8, [58, 188, 218, 255]);
            c.fill_rect(5, fin_y, 7, 10, [255, 140, 55, 255]);
            c.fill_rect(20, 9, 4, 4, EYE_WHITE);
            c.set_px(22, 10, SUIT_RED);
            c.fill_rect(24, 14, 4, 2, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::MechaCatIdle | SpriteKey::MechaCatAttack => {
            let mut c = PixelCanvas::new(78, 86);
            let steel = [132, 144, 166, 255];
            let dark = [72, 82, 104, 255];
            // Steel feline robot body + glowing red visor eyes.
            c.fill_rect(18, 6, 9, 12, steel);
            c.fill_rect(51, 6, 9, 12, steel);
            c.fill_rect(16, 16, 46, 26, steel);
            c.fill_rect(22, 24, 34, 7, [255, 65, 55, 255]);
            c.fill_rect(14, 42, 50, 30, dark);
            c.fill_rect(24, 46, 30, 18, [96, 195, 220, 255]);
            if key == SpriteKey::MechaCatAttack {
                c.fill_rect(4, 38, 14, 14, [255, 155, 45, 255]);
                c.fill_rect(60, 38, 14, 14, [255, 155, 45, 255]);
            }
            c.fill_rect(18, 72, 16, 11, steel);
            c.fill_rect(44, 72, 16, 11, steel);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::GoldfishBob => {
            let mut c = PixelCanvas::new(34, 34);
            c.fill_circle(17, 17, 13, [145, 232, 252, 255]);
            c.fill_circle(17, 18, 7, [255, 135, 32, 255]);
            c.fill_rect(19, 15, 3, 3, EYE_WHITE);
            c.set_px(21, 16, EYE_PUPIL);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::AirStation => {
            let mut c = PixelCanvas::new(42, 56);
            c.fill_rect(6, 4, 30, 48, [160, 178, 196, 255]);
            c.fill_rect(10, 10, 22, 32, [95, 235, 255, 255]);
            c.fill_circle(18, 22, 3, EYE_WHITE);
            c.fill_circle(24, 30, 2, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::MajorMucus => {
            let mut c = PixelCanvas::new(46, 52);
            let slime = [108, 224, 72, 255];
            let dark_slime = [64, 162, 46, 255];
            c.fill_circle(23, 28, 15, slime);
            c.fill_circle(23, 15, 11, slime);
            c.fill_rect(12, 34, 22, 10, dark_slime);
            c.fill_rect(16, 11, 5, 5, EYE_WHITE);
            c.fill_rect(25, 11, 5, 5, EYE_WHITE);
            c.set_px(18, 13, SUIT_RED);
            c.set_px(27, 13, SUIT_RED);
            c.fill_rect(17, 20, 12, 4, [38, 56, 26, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::SlimeMonster => {
            let mut c = PixelCanvas::new(96, 44);
            let green = [78, 186, 58, 255];
            c.fill_rect(4, 14, 88, 28, green);
            c.fill_rect(16, 4, 16, 12, green);
            c.fill_rect(64, 4, 16, 12, green);
            c.fill_rect(20, 7, 6, 5, [255, 235, 70, 255]);
            c.fill_rect(68, 7, 6, 5, [255, 235, 70, 255]);
            for tx in (18..78).step_by(10) {
                c.fill_rect(tx, 16, 5, 8, EYE_WHITE);
            }
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::HamsterMount => {
            let mut c = PixelCanvas::new(48, 36);
            let fur = [228, 168, 86, 255];
            let belly = [248, 224, 178, 255];
            c.fill_circle(22, 20, 13, fur);
            c.fill_circle(34, 15, 8, fur);
            c.fill_rect(14, 22, 16, 10, belly);
            c.fill_rect(35, 11, 3, 3, OUTLINE);
            c.fill_rect(41, 16, 3, 3, WORM_PINK);
            c.fill_rect(29, 7, 4, 4, WORM_PINK);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::LabMutant => {
            let mut c = PixelCanvas::new(34, 40);
            let coat = [228, 236, 245, 255];
            let skin = [110, 228, 92, 255];
            c.fill_rect(8, 16, 18, 20, coat);
            c.fill_circle(17, 10, 8, skin);
            c.fill_rect(12, 7, 4, 4, [255, 75, 75, 255]);
            c.fill_rect(19, 7, 4, 4, [255, 235, 75, 255]);
            c.fill_rect(13, 13, 8, 3, OUTLINE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::Eyeball => {
            let mut c = PixelCanvas::new(30, 30);
            c.fill_circle(15, 15, 12, EYE_WHITE);
            c.fill_circle(16, 15, 6, [110, 175, 255, 255]);
            c.fill_circle(17, 15, 3, OUTLINE);
            c.set_px(7, 10, SUIT_RED);
            c.set_px(8, 19, SUIT_RED);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::ProfessorChicken => {
            let mut c = PixelCanvas::new(80, 86);
            let feather = [245, 236, 210, 255];
            let comb = [235, 58, 52, 255];
            let metal = [120, 145, 175, 255];
            c.fill_rect(18, 36, 44, 40, metal);
            c.fill_circle(40, 26, 16, feather);
            c.fill_rect(34, 6, 12, 8, comb);
            c.fill_rect(22, 24, 10, 6, [255, 205, 50, 255]);
            c.fill_rect(36, 18, 6, 6, OUTLINE);
            c.fill_rect(46, 18, 6, 6, OUTLINE);
            c.fill_rect(22, 74, 12, 10, [255, 185, 45, 255]);
            c.fill_rect(46, 74, 12, 10, [255, 185, 45, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::PeterPuppy => {
            let mut c = PixelCanvas::new(32, 28);
            let fur = [212, 148, 86, 255];
            c.fill_rect(6, 12, 16, 10, fur);
            c.fill_circle(22, 11, 7, fur);
            c.fill_rect(18, 4, 4, 8, [145, 88, 42, 255]);
            c.fill_rect(24, 9, 3, 3, EYE_WHITE);
            c.set_px(26, 10, OUTLINE);
            c.fill_rect(8, 22, 3, 5, fur);
            c.fill_rect(18, 22, 3, 5, fur);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::PeterMonster => {
            let mut c = PixelCanvas::new(40, 36);
            let fur = [148, 56, 162, 255];
            c.fill_circle(20, 18, 14, fur);
            c.fill_rect(11, 10, 5, 5, [255, 235, 65, 255]);
            c.fill_rect(24, 10, 5, 5, [255, 235, 65, 255]);
            c.fill_rect(11, 21, 18, 6, [40, 10, 20, 255]);
            for tx in (12..28).step_by(4) {
                c.fill_rect(tx, 21, 2, 4, EYE_WHITE);
            }
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::DogHouse => {
            let mut c = PixelCanvas::new(56, 52);
            let wood = [175, 102, 54, 255];
            let roof = [210, 64, 58, 255];
            c.fill_rect(8, 20, 40, 30, wood);
            c.fill_rect(4, 14, 48, 8, roof);
            c.fill_rect(12, 6, 32, 8, roof);
            c.fill_rect(20, 28, 16, 22, [28, 20, 24, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::HiveWasp => {
            let mut c = PixelCanvas::new(34, 26);
            c.fill_rect(6, 10, 18, 10, [255, 212, 52, 255]);
            c.fill_rect(11, 10, 3, 10, OUTLINE);
            c.fill_rect(17, 10, 3, 10, OUTLINE);
            c.fill_rect(10, 4, 12, 6, [205, 235, 255, 255]);
            c.fill_rect(24, 11, 6, 7, [255, 72, 72, 255]);
            c.fill_rect(3, 13, 4, 3, OUTLINE);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::QueenSlug => {
            let mut c = PixelCanvas::new(86, 92);
            let slug = [156, 78, 188, 255];
            let crown = [255, 218, 62, 255];
            let hive = [216, 138, 64, 255];
            c.fill_rect(12, 46, 62, 40, hive);
            c.fill_circle(43, 36, 22, slug);
            c.fill_rect(26, 6, 34, 10, crown);
            c.fill_rect(30, 26, 7, 7, [255, 240, 75, 255]);
            c.fill_rect(48, 26, 7, 7, [255, 240, 75, 255]);
            c.fill_rect(33, 29, 3, 3, SUIT_RED);
            c.fill_rect(51, 29, 3, 3, SUIT_RED);
            c.fill_rect(30, 42, 26, 8, [45, 16, 38, 255]);
            c.add_outline(OUTLINE);
            c
        }
        SpriteKey::PrincessWhatsHerName => {
            let mut c = PixelCanvas::new(38, 48);
            let dress = [245, 132, 198, 255];
            let gold = [255, 218, 68, 255];
            c.fill_circle(19, 14, 7, WORM_PINK);
            c.fill_rect(13, 3, 12, 5, gold);
            c.fill_rect(11, 21, 16, 23, dress);
            c.fill_rect(15, 12, 3, 3, EYE_WHITE);
            c.fill_rect(21, 12, 3, 3, EYE_WHITE);
            c.add_outline(OUTLINE);
            c
        }
    };
    c.to_texture_nearest()
}

/// 8x8 bitmap pixel font supporting full ASCII plus German umlauts (`ÄÖÜäöüß`), em-dash, and bullet.
pub struct PixelFont {
    atlas: Texture2D,
    glyph_map: HashMap<char, (f32, f32)>,
}

const GLYPH_CELL: u16 = 8;
const ATLAS_COLS: u16 = 16;

impl PixelFont {
    pub fn build() -> Self {
        let mut chars: Vec<char> = (' '..='~').collect();
        chars.extend(['Ä', 'Ö', 'Ü', 'ä', 'ö', 'ü', 'ß', '—', '•']);

        let rows = (chars.len() as u16).div_ceil(ATLAS_COLS);
        let width = ATLAS_COLS * GLYPH_CELL;
        let height = rows * GLYPH_CELL;
        let mut canvas = PixelCanvas::new(width, height);
        let mut glyph_map = HashMap::new();

        for (idx, &ch) in chars.iter().enumerate() {
            let col = (idx as u16) % ATLAS_COLS;
            let row = (idx as u16) / ATLAS_COLS;
            let ox = (col * GLYPH_CELL) as i32;
            let oy = (row * GLYPH_CELL) as i32;
            let bitmap = glyph_bitmap(ch);
            for (r, &bits) in bitmap.iter().enumerate() {
                for bit in 0..8 {
                    if (bits >> (7 - bit)) & 1 == 1 {
                        canvas.set_px(ox + bit, oy + r as i32, [255, 255, 255, 255]);
                    }
                }
            }
            glyph_map.insert(ch, (ox as f32, oy as f32));
        }

        Self {
            atlas: canvas.to_texture_nearest(),
            glyph_map,
        }
    }

    pub fn measure_width(&self, text: &str, scale: f32) -> f32 {
        text.chars().count() as f32 * 8.0 * scale
    }

    pub fn draw_text(&self, text: &str, x: f32, y: f32, scale: f32, color: Color) {
        let step = 8.0 * scale;
        for (i, ch) in text.chars().enumerate() {
            let (sx, sy) = self
                .glyph_map
                .get(&ch)
                .copied()
                .unwrap_or_else(|| self.glyph_map.get(&'?').copied().unwrap_or((0.0, 0.0)));
            draw_texture_ex(
                &self.atlas,
                x + i as f32 * step,
                y,
                color,
                DrawTextureParams {
                    dest_size: Some(vec2(step, step)),
                    source: Some(macroquad::prelude::Rect::new(sx, sy, 8.0, 8.0)),
                    ..Default::default()
                },
            );
        }
    }

    pub fn draw_text_shadow(&self, text: &str, x: f32, y: f32, scale: f32, color: Color) {
        let offset = (scale * 0.8).max(1.0);
        self.draw_text(
            text,
            x + offset,
            y + offset,
            scale,
            Color::from_rgba(12, 12, 20, 220),
        );
        self.draw_text(text, x, y, scale, color);
    }

    pub fn draw_centered_shadow(
        &self,
        text: &str,
        center_x: f32,
        y: f32,
        scale: f32,
        color: Color,
    ) {
        let w = self.measure_width(text, scale);
        self.draw_text_shadow(text, center_x - w * 0.5, y, scale, color);
    }
}

/// Crisp 8x8 monochrome bitmap glyphs (`bit 7` = leftmost pixel).
fn glyph_bitmap(ch: char) -> [u8; 8] {
    match ch {
        ' ' => [0x00; 8],
        '!' => [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00],
        '"' => [0x66, 0x66, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00],
        '#' => [0x24, 0x7E, 0x24, 0x24, 0x7E, 0x24, 0x00, 0x00],
        '%' => [0x62, 0x64, 0x08, 0x10, 0x26, 0x46, 0x00, 0x00],
        '&' => [0x30, 0x48, 0x30, 0x4A, 0x44, 0x3A, 0x00, 0x00],
        '\'' => [0x18, 0x18, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00],
        '(' => [0x0C, 0x18, 0x30, 0x30, 0x30, 0x18, 0x0C, 0x00],
        ')' => [0x30, 0x18, 0x0C, 0x0C, 0x0C, 0x18, 0x30, 0x00],
        '[' => [0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00],
        ']' => [0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7E, 0x00],
        '+' => [0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x30, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00],
        '/' => [0x04, 0x08, 0x10, 0x20, 0x40, 0x00, 0x00, 0x00],
        '0' => [0x3C, 0x66, 0x6E, 0x76, 0x66, 0x66, 0x3C, 0x00],
        '1' => [0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00],
        '2' => [0x3C, 0x66, 0x06, 0x1C, 0x30, 0x60, 0x7E, 0x00],
        '3' => [0x3C, 0x66, 0x06, 0x1C, 0x06, 0x66, 0x3C, 0x00],
        '4' => [0x0C, 0x1C, 0x3C, 0x6C, 0x7E, 0x0C, 0x0C, 0x00],
        '5' => [0x7E, 0x60, 0x7C, 0x06, 0x06, 0x66, 0x3C, 0x00],
        '6' => [0x1C, 0x30, 0x60, 0x7C, 0x66, 0x66, 0x3C, 0x00],
        '7' => [0x7E, 0x66, 0x0C, 0x18, 0x18, 0x18, 0x18, 0x00],
        '8' => [0x3C, 0x66, 0x66, 0x3C, 0x66, 0x66, 0x3C, 0x00],
        '9' => [0x3C, 0x66, 0x66, 0x3E, 0x06, 0x0C, 0x38, 0x00],
        ':' => [0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x00, 0x00],
        ';' => [0x00, 0x18, 0x18, 0x00, 0x18, 0x18, 0x30, 0x00],
        '=' => [0x00, 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00],
        '?' => [0x3C, 0x66, 0x06, 0x1C, 0x18, 0x00, 0x18, 0x00],
        'A' => [0x18, 0x3C, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x00],
        'B' => [0x7C, 0x66, 0x66, 0x7C, 0x66, 0x66, 0x7C, 0x00],
        'C' => [0x3C, 0x66, 0x60, 0x60, 0x60, 0x66, 0x3C, 0x00],
        'D' => [0x78, 0x6C, 0x66, 0x66, 0x66, 0x6C, 0x78, 0x00],
        'E' => [0x7E, 0x60, 0x60, 0x78, 0x60, 0x60, 0x7E, 0x00],
        'F' => [0x7E, 0x60, 0x60, 0x78, 0x60, 0x60, 0x60, 0x00],
        'G' => [0x3C, 0x66, 0x60, 0x6E, 0x66, 0x66, 0x3E, 0x00],
        'H' => [0x66, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x00],
        'I' => [0x3C, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00],
        'J' => [0x1E, 0x0C, 0x0C, 0x0C, 0x6C, 0x6C, 0x38, 0x00],
        'K' => [0x66, 0x6C, 0x78, 0x70, 0x78, 0x6C, 0x66, 0x00],
        'L' => [0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x7E, 0x00],
        'M' => [0x63, 0x77, 0x7F, 0x6B, 0x63, 0x63, 0x63, 0x00],
        'N' => [0x66, 0x76, 0x7E, 0x7E, 0x6E, 0x66, 0x66, 0x00],
        'O' => [0x3C, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'P' => [0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60, 0x60, 0x00],
        'Q' => [0x3C, 0x66, 0x66, 0x66, 0x6A, 0x6C, 0x36, 0x00],
        'R' => [0x7C, 0x66, 0x66, 0x7C, 0x6C, 0x66, 0x66, 0x00],
        'S' => [0x3C, 0x66, 0x60, 0x3C, 0x06, 0x66, 0x3C, 0x00],
        'T' => [0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00],
        'U' => [0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'V' => [0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x18, 0x00],
        'W' => [0x63, 0x63, 0x63, 0x6B, 0x7F, 0x77, 0x63, 0x00],
        'X' => [0x66, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x66, 0x00],
        'Y' => [0x66, 0x66, 0x66, 0x3C, 0x18, 0x18, 0x18, 0x00],
        'Z' => [0x7E, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x7E, 0x00],
        'a' => [0x00, 0x00, 0x3C, 0x06, 0x3E, 0x66, 0x3E, 0x00],
        'b' => [0x60, 0x60, 0x7C, 0x66, 0x66, 0x66, 0x7C, 0x00],
        'c' => [0x00, 0x00, 0x3C, 0x60, 0x60, 0x60, 0x3C, 0x00],
        'd' => [0x06, 0x06, 0x3E, 0x66, 0x66, 0x66, 0x3E, 0x00],
        'e' => [0x00, 0x00, 0x3C, 0x66, 0x7E, 0x60, 0x3C, 0x00],
        'f' => [0x1C, 0x30, 0x7C, 0x30, 0x30, 0x30, 0x30, 0x00],
        'g' => [0x00, 0x00, 0x3E, 0x66, 0x66, 0x3E, 0x06, 0x3C],
        'h' => [0x60, 0x60, 0x7C, 0x66, 0x66, 0x66, 0x66, 0x00],
        'i' => [0x18, 0x00, 0x38, 0x18, 0x18, 0x18, 0x3C, 0x00],
        'j' => [0x0C, 0x00, 0x1C, 0x0C, 0x0C, 0x6C, 0x38, 0x00],
        'k' => [0x60, 0x60, 0x66, 0x6C, 0x78, 0x6C, 0x66, 0x00],
        'l' => [0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00],
        'm' => [0x00, 0x00, 0x66, 0x7F, 0x6B, 0x63, 0x63, 0x00],
        'n' => [0x00, 0x00, 0x7C, 0x66, 0x66, 0x66, 0x66, 0x00],
        'o' => [0x00, 0x00, 0x3C, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'p' => [0x00, 0x00, 0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60],
        'q' => [0x00, 0x00, 0x3E, 0x66, 0x66, 0x3E, 0x06, 0x06],
        'r' => [0x00, 0x00, 0x6E, 0x70, 0x60, 0x60, 0x60, 0x00],
        's' => [0x00, 0x00, 0x3E, 0x60, 0x3C, 0x06, 0x7C, 0x00],
        't' => [0x30, 0x30, 0x7C, 0x30, 0x30, 0x30, 0x1C, 0x00],
        'u' => [0x00, 0x00, 0x66, 0x66, 0x66, 0x66, 0x3E, 0x00],
        'v' => [0x00, 0x00, 0x66, 0x66, 0x66, 0x3C, 0x18, 0x00],
        'w' => [0x00, 0x00, 0x63, 0x63, 0x6B, 0x7F, 0x36, 0x00],
        'x' => [0x00, 0x00, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x00],
        'y' => [0x00, 0x00, 0x66, 0x66, 0x3E, 0x06, 0x3C, 0x00],
        'z' => [0x00, 0x00, 0x7E, 0x0C, 0x18, 0x30, 0x7E, 0x00],
        'Ä' => [0x66, 0x18, 0x3C, 0x66, 0x7E, 0x66, 0x66, 0x00],
        'Ö' => [0x66, 0x3C, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'Ü' => [0x66, 0x00, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'ä' => [0x24, 0x00, 0x3C, 0x06, 0x3E, 0x66, 0x3E, 0x00],
        'ö' => [0x24, 0x00, 0x3C, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'ü' => [0x24, 0x00, 0x66, 0x66, 0x66, 0x66, 0x3E, 0x00],
        'ß' => [0x3C, 0x66, 0x66, 0x7C, 0x66, 0x66, 0x6C, 0x60],
        '—' => [0x00, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00],
        '•' => [0x00, 0x00, 0x18, 0x3C, 0x3C, 0x18, 0x00, 0x00],
        '>' => [0x30, 0x18, 0x0C, 0x06, 0x0C, 0x18, 0x30, 0x00],
        '<' => [0x0C, 0x18, 0x30, 0x60, 0x30, 0x18, 0x0C, 0x00],
        '|' => [0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00],
        _ => [0x3C, 0x66, 0x06, 0x1C, 0x18, 0x00, 0x18, 0x00],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Characters that appear in file names, map errors and menus must not fall back to '?'.
    #[test]
    fn test_font_covers_the_characters_used_in_messages() {
        for ch in "_[]().,:;!-+/%<>'0123456789ÄÖÜäöüß".chars() {
            assert_ne!(glyph_bitmap(ch), glyph_bitmap('?'), "missing glyph {ch}");
        }
    }
}
