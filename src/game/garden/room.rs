//! Room data for "Jakobs Garten", parsed from the plain-text maps in `rooms/`.
//!
//! Map legend: `#` soil, `:` loose soil (diggable), `^` thorns, `S` spawn, `X` exit burrow, `c` checkpoint mushroom,
//! `o` dewdrop, `k` beetle, `p` trampoline, `w` blowing flower, `=` crust, `~` water, `M` mole chase, `a`/`b` pressure pebbles, `A`/`B` matching root gates, `.` air.

use thiserror::Error;

use super::super::math::{Rect, Vec2};

pub const TILE: f32 = 16.0;
pub const ROOM_ROWS: usize = 22;
/// How many tiles a blowing flower's wind reaches upwards, its own included.
const WIND_ROWS: i32 = 10;
/// Height of a pressure pebble above the floor.
const PLATE_HEIGHT: f32 = 4.0;

/// Folder of the editable maps, relative to the project root (used for live reloading).
pub const ROOM_DIR: &str = "src/game/garden/rooms";

/// Built-in rooms in play order: file name and embedded map.
const ROOM_SOURCES: [(&str, &str); 25] = [
    ("1_schalter.txt", include_str!("rooms/1_schalter.txt")),
    ("2_trittstufe.txt", include_str!("rooms/2_trittstufe.txt")),
    ("3_koeder.txt", include_str!("rooms/3_koeder.txt")),
    (
        "4_alles_zusammen.txt",
        include_str!("rooms/4_alles_zusammen.txt"),
    ),
    (
        "5_lockere_erde.txt",
        include_str!("rooms/5_lockere_erde.txt"),
    ),
    ("6_kompostberg.txt", include_str!("rooms/6_kompostberg.txt")),
    ("7_fenster.txt", include_str!("rooms/7_fenster.txt")),
    ("8_schacht.txt", include_str!("rooms/8_schacht.txt")),
    ("9_maulwurf.txt", include_str!("rooms/9_maulwurf.txt")),
    ("10_huepfpilz.txt", include_str!("rooms/10_huepfpilz.txt")),
    ("11_kruste.txt", include_str!("rooms/11_kruste.txt")),
    ("12_floss.txt", include_str!("rooms/12_floss.txt")),
    ("13_pilzturm.txt", include_str!("rooms/13_pilzturm.txt")),
    (
        "14_duenner_boden.txt",
        include_str!("rooms/14_duenner_boden.txt"),
    ),
    (
        "15_langer_fluss.txt",
        include_str!("rooms/15_langer_fluss.txt"),
    ),
    (
        "16_maulwurf_zurueck.txt",
        include_str!("rooms/16_maulwurf_zurueck.txt"),
    ),
    ("17_pusteblume.txt", include_str!("rooms/17_pusteblume.txt")),
    (
        "18_windbruecke.txt",
        include_str!("rooms/18_windbruecke.txt"),
    ),
    (
        "19_fliegender_koeder.txt",
        include_str!("rooms/19_fliegender_koeder.txt"),
    ),
    (
        "20_luft_wasser_erde.txt",
        include_str!("rooms/20_luft_wasser_erde.txt"),
    ),
    ("21_dachboden.txt", include_str!("rooms/21_dachboden.txt")),
    ("22_schleuse.txt", include_str!("rooms/22_schleuse.txt")),
    (
        "23_maulwurf_fliegt.txt",
        include_str!("rooms/23_maulwurf_fliegt.txt"),
    ),
    (
        "24_nur_geliehen.txt",
        include_str!("rooms/24_nur_geliehen.txt"),
    ),
    (
        "25_langer_atem.txt",
        include_str!("rooms/25_langer_atem.txt"),
    ),
];

pub const ROOM_COUNT: usize = ROOM_SOURCES.len();

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RoomError {
    #[error("Raum {0} gibt es nicht")]
    UnknownRoom(usize),
    #[error("{0} Zeilen statt {ROOM_ROWS}")]
    RowCount(usize),
    #[error("Zeile {} ist anders breit", .0 + 1)]
    RowWidth(usize),
    #[error("Zeichen '{0}' in Zeile {line} unbekannt", line = .1 + 1)]
    UnknownTile(char, usize),
    #[error("{0} fehlt")]
    Missing(&'static str),
    #[error("Kopfzeile ungültig: {0}")]
    Header(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Air,
    Soil,
    /// Blocks like soil until Jakob's front half digs it away.
    Loose,
    Thorns,
    /// Carries Jakob's halves but breaks under the whole worm.
    Crust,
    /// Drowns Jakob; his rear half floats on it.
    Water,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    pub rect: Rect,
    pub channel: u8,
    pub pressed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    pub rect: Rect,
    pub channel: u8,
    /// `0.0` = closed, `1.0` = fully retracted.
    pub openness: f32,
}

impl Gate {
    pub fn is_solid(&self) -> bool {
        self.openness < 0.5
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mushroom {
    pub feet: Vec2,
    pub lit: bool,
}

/// Trampoline mushroom; whoever falls on it is thrown up again.
#[derive(Debug, Clone, PartialEq)]
pub struct Bouncer {
    pub rect: Rect,
    /// Compression after a landing (visual only).
    pub squash: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dewdrop {
    pub center: Vec2,
    pub taken: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hint {
    pub pos: Vec2,
    /// May contain `{T}` (split key), replaced by the renderer.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    pub title: String,
    pub cols: usize,
    tiles: Vec<Tile>,
    pub spawn: Vec2,
    pub exit: Rect,
    pub plates: Vec<Plate>,
    pub gates: Vec<Gate>,
    pub mushrooms: Vec<Mushroom>,
    pub bouncers: Vec<Bouncer>,
    /// Places of the blowing flowers.
    pub blowers: Vec<Rect>,
    pub dewdrops: Vec<Dewdrop>,
    pub beetle_spawns: Vec<Vec2>,
    pub hints: Vec<Hint>,
    /// Whether a mole hunts Jakob through this room.
    pub has_mole: bool,
    /// How much faster than usual this mole is.
    pub mole_pace: f32,
}

impl Room {
    pub fn load(index: usize) -> Result<Self, RoomError> {
        let (_, source) = ROOM_SOURCES
            .get(index)
            .ok_or(RoomError::UnknownRoom(index))?;
        Self::parse(source)
    }

    pub fn file_name(index: usize) -> Option<&'static str> {
        ROOM_SOURCES.get(index).map(|(name, _)| *name)
    }

    /// Flat emergency room used if a built-in map cannot be parsed.
    pub fn fallback() -> Self {
        let cols = 40;
        let mut tiles = vec![Tile::Air; cols * ROOM_ROWS];
        for (i, tile) in tiles.iter_mut().enumerate() {
            let (col, row) = (i % cols, i / cols);
            if !(2..18).contains(&row) || col == 0 || col == cols - 1 {
                *tile = Tile::Soil;
            }
        }
        Self {
            title: "LEERER RAUM".to_owned(),
            cols,
            tiles,
            spawn: Vec2::new(4.5 * TILE, 18.0 * TILE),
            exit: Rect::new(36.0 * TILE, 16.0 * TILE, TILE, 2.0 * TILE),
            plates: Vec::new(),
            gates: Vec::new(),
            mushrooms: Vec::new(),
            bouncers: Vec::new(),
            blowers: Vec::new(),
            dewdrops: Vec::new(),
            beetle_spawns: Vec::new(),
            hints: Vec::new(),
            has_mole: false,
            mole_pace: 1.0,
        }
    }

    pub fn parse(source: &str) -> Result<Self, RoomError> {
        let mut title = None;
        let mut hints = Vec::new();
        let mut mole_pace = 1.0;
        let mut rows: Vec<Vec<char>> = Vec::new();
        let mut in_map = false;
        for line in source.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
            if in_map {
                rows.push(line.chars().collect());
            } else if line == "map:" {
                in_map = true;
            } else if let Some(text) = line.strip_prefix("title:") {
                title = Some(text.trim().to_owned());
            } else if let Some(pace) = line.strip_prefix("mole:") {
                mole_pace = pace
                    .trim()
                    .parse()
                    .ok()
                    .filter(|pace| (0.1..=3.0).contains(pace))
                    .ok_or_else(|| RoomError::Header(line.to_owned()))?;
            } else if let Some(text) = line.strip_prefix("hint:") {
                hints.push(parse_hint(text).ok_or_else(|| RoomError::Header(line.to_owned()))?);
            } else {
                return Err(RoomError::Header(line.to_owned()));
            }
        }
        if rows.len() != ROOM_ROWS {
            return Err(RoomError::RowCount(rows.len()));
        }
        let cols = rows[0].len();

        let mut tiles = Vec::with_capacity(cols * ROOM_ROWS);
        let (mut spawn, mut exit) = (None, None);
        let mut has_mole = false;
        let mut plates: Vec<Plate> = Vec::new();
        let mut gates: Vec<Gate> = Vec::new();
        let (mut mushrooms, mut dewdrops, mut beetle_spawns) = (vec![], vec![], vec![]);
        let mut bouncers: Vec<Bouncer> = Vec::new();
        let mut blowers: Vec<Rect> = Vec::new();

        for (row, chars) in rows.iter().enumerate() {
            if chars.len() != cols {
                return Err(RoomError::RowWidth(row));
            }
            for (col, &ch) in chars.iter().enumerate() {
                let (x, y) = (col as f32 * TILE, row as f32 * TILE);
                let feet = Vec2::new(x + TILE * 0.5, y + TILE);
                let mut tile = Tile::Air;
                match ch {
                    '.' => {}
                    '#' => tile = Tile::Soil,
                    ':' => tile = Tile::Loose,
                    '^' => tile = Tile::Thorns,
                    '=' => tile = Tile::Crust,
                    '~' => tile = Tile::Water,
                    'p' => match bouncers
                        .iter_mut()
                        .find(|b| b.rect.y == y && b.rect.right() == x)
                    {
                        Some(bouncer) => bouncer.rect.w += TILE,
                        None => bouncers.push(Bouncer {
                            rect: Rect::new(x, y, TILE, TILE),
                            squash: 0.0,
                        }),
                    },
                    'w' => match blowers.iter_mut().find(|b| b.y == y && b.right() == x) {
                        Some(blower) => blower.w += TILE,
                        None => blowers.push(Rect::new(x, y, TILE, TILE)),
                    },
                    'S' => spawn = Some(feet),
                    'X' => exit = Some(Rect::new(x, y - TILE, TILE, 2.0 * TILE)),
                    'c' => mushrooms.push(Mushroom { feet, lit: false }),
                    'o' => dewdrops.push(Dewdrop {
                        center: Vec2::new(x + TILE * 0.5, y + TILE * 0.5),
                        taken: false,
                    }),
                    'M' => has_mole = true,
                    'k' => beetle_spawns.push(feet),
                    'a' | 'b' => {
                        let channel = ch as u8 - b'a';
                        let plate_y = y + TILE - PLATE_HEIGHT;
                        // Neighbouring pebbles of one channel form a single wide plate.
                        match plates.iter_mut().find(|p| {
                            p.channel == channel && p.rect.y == plate_y && p.rect.right() == x
                        }) {
                            Some(plate) => plate.rect.w += TILE,
                            None => plates.push(Plate {
                                rect: Rect::new(x, plate_y, TILE, PLATE_HEIGHT),
                                channel,
                                pressed: false,
                            }),
                        }
                    }
                    'A' | 'B' => {
                        let channel = ch as u8 - b'A';
                        match gates
                            .iter_mut()
                            .find(|g| g.channel == channel && g.rect.x == x && g.rect.bottom() == y)
                        {
                            Some(gate) => gate.rect.h += TILE,
                            None => gates.push(Gate {
                                rect: Rect::new(x, y, TILE, TILE),
                                channel,
                                openness: 0.0,
                            }),
                        }
                    }
                    other => return Err(RoomError::UnknownTile(other, row)),
                }
                tiles.push(tile);
            }
        }

        Ok(Self {
            title: title.ok_or(RoomError::Missing("title:"))?,
            cols,
            tiles,
            spawn: spawn.ok_or(RoomError::Missing("Start S"))?,
            exit: exit.ok_or(RoomError::Missing("Ausgang X"))?,
            plates,
            gates,
            mushrooms,
            bouncers,
            blowers,
            dewdrops,
            beetle_spawns,
            hints,
            has_mole,
            mole_pace,
        })
    }

    pub fn width(&self) -> f32 {
        self.cols as f32 * TILE
    }

    pub fn height(&self) -> f32 {
        ROOM_ROWS as f32 * TILE
    }

    /// Tile at a grid position; everything outside the map counts as soil.
    pub fn tile(&self, col: i32, row: i32) -> Tile {
        if col < 0 || row < 0 || col as usize >= self.cols || row as usize >= ROOM_ROWS {
            return Tile::Soil;
        }
        self.tiles[row as usize * self.cols + col as usize]
    }

    fn any_tile(&self, rect: Rect, wanted: Tile) -> bool {
        // The epsilon keeps a body resting exactly on a tile edge out of that tile.
        const EPS: f32 = 0.01;
        let first_col = ((rect.x + EPS) / TILE).floor() as i32;
        let last_col = ((rect.right() - EPS) / TILE).floor() as i32;
        let first_row = ((rect.y + EPS) / TILE).floor() as i32;
        let last_row = ((rect.bottom() - EPS) / TILE).floor() as i32;
        (first_row..=last_row)
            .any(|row| (first_col..=last_col).any(|col| self.tile(col, row) == wanted))
    }

    pub fn blocks(&self, rect: Rect) -> bool {
        self.any_tile(rect, Tile::Soil)
            || self.any_tile(rect, Tile::Loose)
            || self.any_tile(rect, Tile::Crust)
            || self
                .gates
                .iter()
                .any(|g| g.is_solid() && g.rect.intersects(rect))
    }

    /// Whether the rectangle touches loose soil that could be dug away.
    pub fn touches_loose(&self, rect: Rect) -> bool {
        self.any_tile(rect, Tile::Loose)
    }

    /// Removes all loose soil under the rectangle and returns the centers of the dug tiles.
    pub fn dig(&mut self, rect: Rect) -> Vec<Vec2> {
        self.clear(rect, Tile::Loose)
    }

    pub fn touches_crust(&self, rect: Rect) -> bool {
        self.any_tile(rect, Tile::Crust)
    }

    /// Breaks all crust under the rectangle and returns the centers of the broken tiles.
    pub fn break_crust(&mut self, rect: Rect) -> Vec<Vec2> {
        self.clear(rect, Tile::Crust)
    }

    /// Puts back the crust of the untouched map.
    pub fn mend_crust(&mut self, pristine: &Self) {
        for (tile, old) in self.tiles.iter_mut().zip(&pristine.tiles) {
            if *old == Tile::Crust {
                *tile = Tile::Crust;
            }
        }
    }

    fn clear(&mut self, rect: Rect, unwanted: Tile) -> Vec<Vec2> {
        let mut gone = Vec::new();
        for (i, tile) in self.tiles.iter_mut().enumerate() {
            let (x, y) = ((i % self.cols) as f32 * TILE, (i / self.cols) as f32 * TILE);
            if *tile == unwanted && Rect::new(x, y, TILE, TILE).intersects(rect) {
                *tile = Tile::Air;
                gone.push(Vec2::new(x + TILE * 0.5, y + TILE * 0.5));
            }
        }
        gone
    }

    /// Height of the water's surface at a point under water.
    pub fn water_surface(&self, at: Vec2) -> Option<f32> {
        let (col, mut row) = ((at.x / TILE).floor() as i32, (at.y / TILE).floor() as i32);
        if self.tile(col, row) != Tile::Water {
            return None;
        }
        while self.tile(col, row - 1) == Tile::Water {
            row -= 1;
        }
        Some(row as f32 * TILE)
    }

    pub fn touches_water(&self, rect: Rect) -> bool {
        // Wet feet do no harm.
        self.any_tile(
            Rect::new(rect.x + 3.0, rect.y, rect.w - 6.0, rect.h - 5.0),
            Tile::Water,
        )
    }

    /// Column of air above a flower, up to whatever blocks it.
    pub fn wind(&self, blower: Rect) -> Rect {
        let mut top = blower.y;
        for _ in 1..WIND_ROWS {
            if self.blocks(Rect::new(blower.x, top - TILE, blower.w, TILE)) {
                break;
            }
            top -= TILE;
        }
        Rect::new(blower.x, top, blower.w, blower.bottom() - top)
    }

    /// Upper end of the wind that blows at a body standing at this point.
    pub fn wind_top(&self, feet: Vec2) -> Option<f32> {
        self.blowers
            .iter()
            .filter(|b| (b.x..b.right()).contains(&feet.x) && feet.y <= b.bottom() + 1.0)
            .map(|&b| self.wind(b).y)
            .find(|top| feet.y > *top)
    }

    /// The trampoline a falling body has just landed on.
    pub fn bouncer_under(&mut self, body: Rect, prev_bottom: f32) -> Option<&mut Bouncer> {
        self.bouncers.iter_mut().find(|b| {
            let top = b.rect.y;
            body.right() > b.rect.x
                && body.x < b.rect.right()
                && prev_bottom <= top + 3.0
                && body.bottom() >= top
        })
    }

    pub fn touches_thorns(&self, rect: Rect) -> bool {
        // Thorns are forgiving: only their lower, inner part hurts.
        self.any_tile(
            Rect::new(rect.x + 3.0, rect.y, rect.w - 6.0, rect.h - 6.0),
            Tile::Thorns,
        )
    }
}

fn parse_hint(text: &str) -> Option<Hint> {
    let mut parts = text.splitn(3, ',');
    let col: f32 = parts.next()?.trim().parse().ok()?;
    let row: f32 = parts.next()?.trim().parse().ok()?;
    let text = parts.next()?.trim();
    (!text.is_empty()).then(|| Hint {
        pos: Vec2::new(col * TILE, row * TILE),
        text: text.to_owned(),
    })
}
