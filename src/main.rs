#![feature(mpsc_is_disconnected)]

use crate::ivec2::{IVec2, IhVec2};
use raylib::prelude::*;
use std::sync::mpsc::{Sender, TryRecvError, channel};

mod ivec2;
mod parse;

const TILE_WIDTH: i32 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Cardinal {
    Up,
    Right,
    #[default]
    Down,
    Left,
}

impl Cardinal {
    pub const fn to_delta(self) -> IVec2 {
        match self {
            Self::Up => IVec2 { x: 0, y: -1 },
            Self::Right => IVec2 { x: 1, y: 0 },
            Self::Down => IVec2 { x: 0, y: 1 },
            Self::Left => IVec2 { x: -1, y: 0 },
        }
    }
}

impl From<Cardinal> for IVec2 {
    fn from(value: Cardinal) -> Self {
        value.to_delta()
    }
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
    /// Reject attempts to overlap
    Deny = 1,
    /// Allow intersection
    #[default]
    None = 0,
    /// Shove the overlapped tile and tiles behind it, if there's space
    Move = 2,
    /// Destroy the overlapped tile
    Kill,
    /// Reject attempts to overlap and cannot be pushed
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Tile {
    pub pos: IVec2,
    pub on_overlap: OverlapAction,
}

impl PartialOrd for Tile {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tile {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.pos.y.cmp(&other.pos.y) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        match self.pos.x.cmp(&other.pos.x) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        self.on_overlap.cmp(&other.on_overlap)
    }
}

/// A shape made up of tiles
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Hedron {
    /// Origin in units of half-tilelength units
    pub origin: IhVec2,
    pub tiles: Vec<Tile>,
}

impl Hedron {
    pub fn new(origin: IhVec2, tiles: Vec<Tile>) -> Self {
        Self { origin, tiles }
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
    ///
    /// NOTE: Does not apply overlap rules, Only performs transformation!
    pub fn translate(&mut self, delta: IVec2) {
        self.origin += delta;
        for Tile { pos, .. } in &mut self.tiles {
            pos.x += delta.x;
            pos.y += delta.y;
        }
    }

    /// Update the positions of every [`Tile`] in `self` according to a counter-clockwise rotation about the origin
    ///
    /// NOTE: Does not apply overlap rules, Only performs transformation!
    pub fn rotate(&mut self, qturns: QTurns) {
        fn rot_pi_2_rad(p: IVec2, hu_origin: IhVec2) -> IVec2 {
            IVec2 {
                x: (hu_origin.x2 + (2 * p.y + 1 - hu_origin.y2)) / 2,
                y: (hu_origin.y2 - (2 * p.x + 1 - hu_origin.x2)) / 2,
            }
        }

        /// reflection across the x-axis and y-axis separately
        fn rot_pi_rad(_p: IVec2, _hu_origin: IhVec2) -> IVec2 {
            todo!("will implement when an implementation is needed")
        }

        fn rot_3pi_2_rad(p: IVec2, hu_origin: IhVec2) -> IVec2 {
            IVec2 {
                x: (hu_origin.x2 - (2 * p.y + 1 - hu_origin.y2)) / 2,
                y: (hu_origin.y2 + (2 * p.x + 1 - hu_origin.x2)) / 2,
            }
        }

        let rot = match qturns {
            QTurns::N0 => return, // no change
            QTurns::N1 => rot_pi_2_rad,
            QTurns::N2 => rot_pi_rad,
            QTurns::N3 => rot_3pi_2_rad,
        };
        let hu_origin = self.origin;
        for Tile { pos, .. } in &mut self.tiles {
            *pos = rot(*pos, hu_origin);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct World {
    tiles: Vec<Tile>,
}

impl Extend<Tile> for World {
    fn extend<I: IntoIterator<Item = Tile>>(&mut self, iter: I) {
        self.tiles.extend(iter);
        // equal `Tile`s are identical
        self.tiles.sort_unstable();
    }
}

impl World {
    pub const fn new() -> Self {
        Self { tiles: Vec::new() }
    }

    pub fn insert(&mut self, value: Tile) {
        let (Ok(index) | Err(index)) = self.tiles.binary_search(&value);
        self.tiles.insert(index, value);
    }

    pub fn get(&self, pos: IVec2) -> Option<&[Tile]> {
        match self.tiles.binary_search_by_key(&pos, |tile| tile.pos) {
            Ok(i) => {
                let start = self.tiles[..i].partition_point(|tile| tile.pos == pos);
                let tail = &self.tiles[start..];
                let end = tail.partition_point(|tile| tile.pos == pos);
                Some(&tail[..end])
            }
            Err(_) => None,
        }
    }

    pub fn get_mut(&mut self, pos: IVec2) -> Option<&mut [Tile]> {
        match self.tiles.binary_search_by_key(&pos, |tile| tile.pos) {
            Ok(i) => {
                let start = self.tiles[..i].partition_point(|tile| tile.pos == pos);
                let tail = &mut self.tiles[start..];
                let end = tail.partition_point(|tile| tile.pos == pos);
                Some(&mut tail[..end])
            }
            Err(_) => None,
        }
    }

    pub fn can_move(&self, from: IVec2, dir: Cardinal) -> bool {
        self.get(from).is_none_or(|tiles| {
            tiles
                .iter()
                .all(|tile| matches!(tile.on_overlap, OverlapAction::None))
                || self.can_move(from + dir.to_delta(), dir)
        })
    }
}

fn run_command(sndr: &Sender<Hedron>, command: &str) -> std::ops::ControlFlow<()> {
    match command {
        "quit" => return std::ops::ControlFlow::Break(()),

        "help" => {
            // yes, i am "raw-dogging" the ANSI escapes. i see no reason why this needs to involve runtime allocations or operations.
            // is it hard to read? also yes.
            println!(
                "\
                hedrons use the format \x1b[96m<origin>\x1b[39m:\x1b[96m<body>\x1b[39m, \
                where \x1b[96m<origin>\x1b[39m is the format \
                    \x1b[96m<x\x1b[92m:int\x1b[96m>\x1b[90m[\x1b[39m.5\x1b[90m]\x1b[39m/\x1b[96m<y\x1b[92m:int\x1b[96m>\x1b[90m[\x1b[39m.5\x1b[90m]\x1b[39m \
                and \x1b[96m<body>\x1b[39m is a string of the following characters:\
                \n '\\': row separator\
                \n ' ': no tile\
                \n '*': \x1b[1mnone\x1b[22m - tiles are allowed to overlap this one.\
                \n '#': \x1b[1mdeny\x1b[22m - tiles collide with this one and are not allowed to overlap.\
                \n '+': \x1b[1mmove\x1b[22m - if this tile is moving and would overlap another tile, that tile will move .\
                \n '@': \x1b[1mkill\x1b[22m - tiles are annihilated if this one overlaps them.\
                \n\
                \nother commands include:\
                \n \x1b[96;1mhelp\x1b[0m: show this information\
                \n \x1b[96;1mquit\x1b[0m: end the program (can be helpful if the stdin thread outlives the window)\
                \n\
                \ncontrols:\
                \n use arrow keys to move the active hedron around.\
                \n press the `r`-key to rotate the active hedron around.\
                \n  holding shift makes the rotation counter-clockwise, instead of clockwise.\
                \n press enter/return to confirm the hedron's placement.\
                \n"
            );
        }

        s => match s.parse::<Hedron>() {
            Ok(hedron) => {
                println!("\x1b[92;1msending hedron\x1b[0m");
                if sndr.send(hedron).is_err() {
                    return std::ops::ControlFlow::Break(()); // disconnected
                }
            }
            Err(e) => {
                eprintln!("\x1b[91;1mfailed to parse hedron:\x1b[0m");
                for (i, e) in e.errors().enumerate() {
                    eprintln!("{}. {e}", i + 1);
                }
            }
        },
    }
    std::ops::ControlFlow::Continue(())
}

fn stdin_handler(sndr: Sender<Hedron>) {
    use std::io::Read;
    let mut buf = Vec::with_capacity(4);
    let mut used;
    'outer: loop {
        used = 0;
        buf.resize(buf.capacity(), 0);
        println!("input a hedron or command:");
        loop {
            if sndr.is_disconnected() {
                return;
            }
            match std::io::stdin().read(&mut buf[used..]) {
                Ok(n) => {
                    used += n;
                    if n > 0 && used == buf.len() {
                        buf.resize(buf.len() * 2, 0);
                        continue;
                    }
                    let used_buf = &buf[..used];
                    let s = str::from_utf8(used_buf)
                        .unwrap_or_else(|e| str::from_utf8(&buf[..e.valid_up_to()]).unwrap());
                    for line in s.split_inclusive('\n') {
                        if let Some(line) = line.strip_suffix('\n').map(|s| s.trim_suffix('\r')) {
                            println!("running command: {line:?}");
                            if run_command(&sndr, line).is_break() {
                                return;
                            }
                        }
                    }
                    if let Some(next_start @ 1..) = s.rfind('\n').map(|n| n + '\n'.len_utf8()) {
                        buf.copy_within(next_start.., 0);
                        used -= next_start;
                        buf.truncate(used);
                    }
                }
                Err(e) => {
                    eprintln!("\x1b[91mfailed to read input\x1b[0m: {e}");
                    continue 'outer;
                }
            }
        }
    }
}

fn main() {
    std::thread::scope(|s| {
        let (mut rl, thread) = init().log_level(TraceLogLevel::LOG_WARNING).build();

        rl.set_target_fps(60);

        // does not include tiles in `hedron`
        let mut world = World::new();
        let mut hedron = None;

        let (sndr, recv) = channel();
        s.spawn(move || stdin_handler(sndr));

        while !rl.window_should_close() {
            // receive hedron from input
            match recv.try_recv() {
                // always replace the current one
                Ok(x) => hedron = Some(x),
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
                    // counterclockwise
                    let is_shifting = rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT)
                        || rl.is_key_down(KeyboardKey::KEY_RIGHT_SHIFT);
                    hedron.rotate(QTurns::from(if is_shifting { 1 } else { -1 }));
                }
            }

            // confirm placement
            if rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                && let Some(hedron) = std::mem::take(&mut hedron)
            {
                world.extend(hedron.into_tiles());
            }

            // draw
            let mut d = rl.begin_drawing(&thread);
            d.clear_background(Color::BLACK);

            fn draw_tile(d: &mut impl RaylibDraw, tile: &Tile) {
                let (color, text) = match tile.on_overlap {
                    OverlapAction::None => (Color::LIGHTBLUE, "NO\nNE"),
                    OverlapAction::Deny => (Color::GRAY, "DE\nNY"),
                    OverlapAction::Move => (Color::MAGENTA, "MO\nVE"),
                    OverlapAction::Kill => (Color::RED, "KI\nLL"),
                    OverlapAction::Hard => (Color::new(16, 16, 16, 255), "HA\nRD"),
                };
                d.draw_rectangle_rec(
                    Rectangle {
                        x: tile.pos.x as f32 * TILE_WIDTH as f32,
                        y: tile.pos.y as f32 * TILE_WIDTH as f32,
                        width: TILE_WIDTH as f32,
                        height: TILE_WIDTH as f32,
                    },
                    color,
                );
                d.draw_text(
                    text,
                    tile.pos.x * TILE_WIDTH + 7,
                    tile.pos.y * TILE_WIDTH + 5,
                    10,
                    Color::BLACK,
                );
            }

            for chunk in world.tiles.chunk_by(|a, b| a.pos == b.pos) {
                // each on_overlap is only drawn once, even if there are multiple of the same kind occupying a position
                for chunk in chunk.chunk_by(|a, b| a.on_overlap == b.on_overlap) {
                    let first = chunk
                        .first()
                        .expect("chunk_by should not produce empty chunks");

                    if cfg!(debug_assertions)
                        && matches!(first.on_overlap, OverlapAction::Deny | OverlapAction::Hard)
                    {
                        debug_assert_eq!(
                            chunk,
                            &[*first],
                            "{:?} should not be overlapping other tiles",
                            first.on_overlap
                        );
                    }

                    draw_tile(&mut d, first);
                }
            }

            if let Some(hedron) = &hedron {
                for tile in &hedron.tiles {
                    draw_tile(&mut d, tile);

                    d.draw_rectangle_lines_ex(
                        Rectangle {
                            x: tile.pos.x as f32 * TILE_WIDTH as f32,
                            y: tile.pos.y as f32 * TILE_WIDTH as f32,
                            width: TILE_WIDTH as f32,
                            height: TILE_WIDTH as f32,
                        },
                        1.0,
                        Color::WHITE,
                    );
                }

                d.draw_circle_v(
                    Vector2::from(hedron.origin) * TILE_WIDTH as f32,
                    3.0,
                    Color::YELLOW,
                );
            }
        }
    });
}
