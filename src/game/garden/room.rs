//! Room data for "Jakobs Garten", parsed from the plain-text maps in `rooms/`.
//!
//! Map legend: `#` soil, `:` loose soil (diggable), `^` thorns, `S` spawn, `X` exit burrow, `c` checkpoint mushroom,
//! `o` dewdrop, `k` beetle, `M` mole chase, `a`/`b` pressure pebbles, `A`/`B` matching root gates, `.` air.

use thiserror::Error;

use super::super::math::{Rect, Vec2};

pub const TILE: f32 = 16.0;
pub const ROOM_ROWS: usize = 22;
/// Height of a pressure pebble above the floor.
const PLATE_HEIGHT: f32 = 4.0;

/// Folder of the editable maps, relative to the project root (used for live reloading).
pub const ROOM_DIR: &str = "src/game/garden/rooms";

/// Built-in rooms in play order: file name and embedded map.
const ROOM_SOURCES: [(&str, &str); 9] = [
    ("1_schalter.txt", include_str!("rooms/1_schalter.txt")),
    ("2_koeder.txt", include_str!("rooms/2_koeder.txt")),
    ("3_trittstufe.txt", include_str!("rooms/3_trittstufe.txt")),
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
    pub dewdrops: Vec<Dewdrop>,
    pub beetle_spawns: Vec<Vec2>,
    pub hints: Vec<Hint>,
    /// Whether a mole hunts Jakob through this room.
    pub has_mole: bool,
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
            dewdrops: Vec::new(),
            beetle_spawns: Vec::new(),
            hints: Vec::new(),
            has_mole: false,
        }
    }

    pub fn parse(source: &str) -> Result<Self, RoomError> {
        let mut title = None;
        let mut hints = Vec::new();
        let mut rows: Vec<Vec<char>> = Vec::new();
        let mut in_map = false;
        for line in source.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
            if in_map {
                rows.push(line.chars().collect());
            } else if line == "map:" {
                in_map = true;
            } else if let Some(text) = line.strip_prefix("title:") {
                title = Some(text.trim().to_owned());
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
            dewdrops,
            beetle_spawns,
            hints,
            has_mole,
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
        let mut dug = Vec::new();
        for (i, tile) in self.tiles.iter_mut().enumerate() {
            let (x, y) = ((i % self.cols) as f32 * TILE, (i / self.cols) as f32 * TILE);
            if *tile == Tile::Loose && Rect::new(x, y, TILE, TILE).intersects(rect) {
                *tile = Tile::Air;
                dug.push(Vec2::new(x + TILE * 0.5, y + TILE * 0.5));
            }
        }
        dug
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
