use raylib::prelude::*;
use std::sync::mpsc::{TryRecvError, channel};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct IVec2 {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
enum Direction {
    #[default]
    Up,
    Right,
    Down,
    Left,
}

/// Quarter Turns
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
enum QTurns {
    #[default]
    N0 = 0,
    N1 = 1,
    N2 = 2,
    N3 = 3,
}

macro_rules! define_qturns_from {
    ($($T:ty),* $(,)?) => {$(
        impl From<$T> for QTurns {
            #[inline]
            fn from(value: $T) -> Self {
                // bitmasking the 2 least significant bits
                // happens to match modular arithmetic perfectly,
                // regardless of signedness.
                match value & 0b11 {
                    0 => Self::N0,
                    1 => Self::N1,
                    2 => Self::N2,
                    3 => Self::N3,
                    // SAFETY: guaranteed by bitmask
                    _ => unsafe { std::hint::unreachable_unchecked() },
                }
            }
        }
    )*};
}

macro_rules! define_qturns_from_signed {
    ($($T:ty),* $(,)?) => {$(
        impl From<$T> for QTurns {
            #[inline]
            fn from(value: $T) -> Self {
                // only the 2 least significant bits matter,
                // regardless of sign.
                Self::from(value.cast_unsigned())
            }
        }
    )*};
}

define_qturns_from! { u8, u16, u32, u64, u128, usize }
define_qturns_from_signed! { i8, i16, i32, i64, i128, isize }

#[test]
fn test_qturns() {
    assert_eq!(QTurns::from(0), QTurns::N0);
    assert_eq!(QTurns::from(1), QTurns::N1);
    assert_eq!(QTurns::from(2), QTurns::N2);
    assert_eq!(QTurns::from(3), QTurns::N3);
    assert_eq!(QTurns::from(4), QTurns::N0);
    assert_eq!(QTurns::from(5), QTurns::N1);
    assert_eq!(QTurns::from(6), QTurns::N2);
    assert_eq!(QTurns::from(7), QTurns::N3);
    assert_eq!(QTurns::from(-1), QTurns::N3);
    assert_eq!(QTurns::from(-2), QTurns::N2);
    assert_eq!(QTurns::from(-3), QTurns::N1);
    assert_eq!(QTurns::from(-4), QTurns::N0);
    assert_eq!(QTurns::from(-5), QTurns::N3);
    assert_eq!(QTurns::from(-6), QTurns::N2);
    assert_eq!(QTurns::from(-7), QTurns::N1);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
enum OverlapAction {
    /// Allow intersection
    #[default]
    None,
    /// Reject attempts to overlap
    Deny,
    /// Shove the overlapped tile and tiles behind it, if there's space
    Move,
    /// Destroy the overlapped tile
    Kill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Tile {
    pub pos: IVec2,
    pub on_overlap: OverlapAction,
}

/// A shape made up of tiles
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Hedron {
    /// Index into [`Self::tiles`] of the tile around which this hedron will rotate.
    /// During rotations, this tile **will not change**.
    origin: usize,
    tiles: Vec<Tile>,
}

impl Hedron {
    pub fn new(origin: usize, tiles: Vec<Tile>) -> Option<Self> {
        if origin < tiles.len() {
            Some(Self { origin, tiles })
        } else {
            None
        }
    }

    pub fn origin(&self) -> &Tile {
        debug_assert!(
            self.origin < self.tiles.len(),
            "origin should be a valid tile index"
        );
        &self.tiles[self.origin]
    }

    pub fn origin_mut(&mut self) -> &mut Tile {
        debug_assert!(
            self.origin < self.tiles.len(),
            "origin should be a valid tile index"
        );
        &mut self.tiles[self.origin]
    }

    pub const fn tiles(&self) -> &[Tile] {
        self.tiles.as_slice()
    }

    pub const fn tiles_mut(&mut self) -> &mut [Tile] {
        self.tiles.as_mut_slice()
    }

    pub fn into_tiles(self) -> Vec<Tile> {
        self.tiles
    }

    /// Update the positions of every [`Tile`] in `self` according to a translation
    pub fn translate(&mut self, delta: IVec2) {
        for tile in &mut self.tiles {
            tile.pos.x += delta.x;
            tile.pos.y += delta.y;
        }
    }

    /// Update the positions of every [`Tile`] in `self` according to a rotation about the origin
    pub fn rotate(&mut self, qturns: QTurns) {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseHedronError {
    MissingOriginSep,
    OnlySep,
    MissingOrigin,
    MissingBody,
    ParseOrigin(std::num::ParseIntError),
    OriginOob(usize, usize),
    Unknown(char),
}

impl std::fmt::Display for ParseHedronError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingOriginSep => f.write_str("missing colon between origin and body"),
            Self::OnlySep => f.write_str("only found a colon"),
            Self::MissingOrigin => f.write_str("missing origin"),
            Self::MissingBody => f.write_str("missing body"),
            Self::ParseOrigin(_) => f.write_str("invalid origin: expected an index"),
            Self::OriginOob(i, n) => {
                write!(f, "invalid origin: out of bounds: {i}, expected: [0, {n})")
            }
            Self::Unknown(c) => write!(f, "unknown tile type: {c:?}"),
        }
    }
}

impl std::str::FromStr for Hedron {
    type Err = ParseHedronError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (origin, body) = s
            .split_once(':')
            .ok_or(ParseHedronError::MissingOriginSep)?;
        'errs: {
            return Err(match (origin.is_empty(), body.is_empty()) {
                (true, true) => ParseHedronError::OnlySep,
                (true, false) => ParseHedronError::MissingOrigin,
                (false, true) => ParseHedronError::MissingBody,
                (false, false) => break 'errs,
            });
        }
        let origin = origin.parse().map_err(ParseHedronError::ParseOrigin)?;
        let len = body.len() - body.matches(['\\', ' ']).count();
        let mut tiles = Vec::with_capacity(len);
        for (y, row) in body.split('\\').enumerate().map(|(i, x)| (i as i32, x)) {
            for (x, tile) in row.chars().enumerate().map(|(i, x)| (i as i32, x)) {
                if tile == ' ' {
                    continue;
                }
                let on_overlap = match tile {
                    '*' => OverlapAction::None,
                    '#' => OverlapAction::Deny,
                    '+' => OverlapAction::Move,
                    '@' => OverlapAction::Kill,
                    _ => return Err(ParseHedronError::Unknown(tile)),
                };
                tiles.push(Tile {
                    pos: IVec2 { x, y },
                    on_overlap,
                });
            }
        }
        debug_assert_eq!(tiles.len(), len);
        debug_assert_eq!(tiles.len(), tiles.capacity());
        Self::new(origin, tiles).ok_or(ParseHedronError::OriginOob(origin, len))
    }
}

fn main() {
    std::thread::scope(|s| {
        let (sndr, recv) = channel();
        s.spawn(move || {
            let mut buf = String::new();
            loop {
                buf.clear();
                std::io::stdin()
                    .read_line(&mut buf)
                    .expect("failed to read line");
                let s = buf.trim_end();
                if s == "quit" {
                    break;
                }
                match s.parse::<Hedron>() {
                    Ok(hedron) => sndr.send(hedron).expect("failed to send"),
                    Err(e) => eprintln!("failed to parse hedron: {e}"),
                }
            }
        });

        let (mut rl, thread) = init().build();

        rl.set_target_fps(60);

        // does not include tiles in `hedron`
        let mut tiles: Vec<Tile> = Vec::new();

        let mut hedron: Option<Hedron> = None;

        while !rl.window_should_close() {
            // receive hedron from input
            match recv.try_recv() {
                Ok(x) => {
                    // always replace the current one
                    hedron = Some(x);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => break,
            }

            if let Some(ref mut hedron) = hedron {
                // translate
                let x = rl.is_key_pressed(KeyboardKey::KEY_RIGHT) as i32
                    - rl.is_key_pressed(KeyboardKey::KEY_LEFT) as i32;
                let y = rl.is_key_pressed(KeyboardKey::KEY_DOWN) as i32
                    - rl.is_key_pressed(KeyboardKey::KEY_UP) as i32;
                if x != 0 || y != 0 {
                    hedron.translate(IVec2 { x, y });
                }

                // rotate
                if rl.is_key_pressed(KeyboardKey::KEY_R) {
                    let is_shifting = rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT)
                        || rl.is_key_down(KeyboardKey::KEY_RIGHT_SHIFT);
                    let dir = QTurns::from(if is_shifting { -1 } else { 1 });
                    hedron.rotate(dir);
                }
            }

            // confirm placement
            if rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                && let Some(hedron) = std::mem::take(&mut hedron)
            {
                tiles.append(&mut hedron.into_tiles().to_vec());
            }

            // draw
            let mut d = rl.begin_drawing(&thread);
            d.clear_background(Color::BLACK);

            for &tile in tiles.iter().chain(hedron.iter().flat_map(|x| x.tiles())) {
                const TILE_WIDTH: f32 = 16.0;
                let Tile { pos, on_overlap } = tile;
                d.draw_rectangle_rec(
                    Rectangle {
                        x: pos.x as f32 * TILE_WIDTH,
                        y: pos.y as f32 * TILE_WIDTH,
                        width: TILE_WIDTH,
                        height: TILE_WIDTH,
                    },
                    match on_overlap {
                        OverlapAction::None => Color::LIGHTBLUE,
                        OverlapAction::Deny => Color::GRAY,
                        OverlapAction::Move => Color::MAGENTA,
                        OverlapAction::Kill => Color::RED,
                    },
                );
            }
        }
    });
}
