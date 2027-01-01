#![feature(const_cmp, const_trait_impl)]
#![forbid(
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    clippy::missing_safety_doc
)]

use hedron::Hedron;
use input::Input;
use math::{cardinal::Cardinal, ivec2::IVec2, qturns::QTurns};
use raylib::prelude::*;
use std::sync::mpsc::{Sender, TryRecvError, channel};
use tile::{Tile, overlap_action::OverlapAction};
use world::World;

mod collections;
mod hedron;
mod input;
mod math;
mod tile;
mod world;

const TILE_WIDTH: i32 = 32;

const INPUT_ROTATE: Input = Input::R;
const INPUT_ROTATE_INVERT: Input = Input::Shift;
const INPUT_CONFIRM_PLACEMENT: Input = Input::Enter;

fn run_command(sndr: &Sender<Hedron>, command: &str) -> std::ops::ControlFlow<()> {
    use hedron::parse::{
        COORD_SEP, DENY_SYMBOL, HARD_SYMBOL, KILL_SYMBOL, MOVE_SYMBOL, NONE_SYMBOL, ORIGIN_SEP,
        ROW_SEP, SKIP_SYMBOL,
    };
    const RESET: &str = "\x1b[0m";
    const RESET_FOREGROUND: &str = "\x1b[39m";
    const LIGHT_BLACK: &str = "\x1b[90m";
    const CYAN: &str = "\x1b[96m";
    const BOLD_CYAN: &str = "\x1b[96;1m";
    const GREEN: &str = "\x1b[92m";
    const BOLD_GREEN: &str = "\x1b[92;1m";
    const BOLD_RED: &str = "\x1b[91;1m";
    const BOLD: &str = "\x1b[1m";
    const UNBOLD: &str = "\x1b[22m";
    const QUIT: &str = "quit";
    const HELP: &str = "help";
    match command {
        QUIT => return std::ops::ControlFlow::Break(()),

        HELP => {
            println!(
                "\
                hedrons use the format {CYAN}<origin>{RESET_FOREGROUND}{ORIGIN_SEP}{CYAN}<body>{RESET_FOREGROUND}, \
                where {CYAN}<origin>{RESET_FOREGROUND} is the format \
                    {CYAN}<x{GREEN}:int{CYAN}>{LIGHT_BLACK}[{RESET_FOREGROUND}.5{LIGHT_BLACK}]{RESET_FOREGROUND}{COORD_SEP}\
                    {CYAN}<y{GREEN}:int{CYAN}>{LIGHT_BLACK}[{RESET_FOREGROUND}.5{LIGHT_BLACK}]{RESET_FOREGROUND} \
                and {CYAN}<body>{RESET_FOREGROUND} is a string of the following characters:\
                \n {ROW_SEP:?}: row separator\
                \n {SKIP_SYMBOL:?}: no tile\
                \n {NONE_SYMBOL:?}: {BOLD}none{UNBOLD} - tiles are allowed to overlap this one.\
                \n {DENY_SYMBOL:?}: {BOLD}deny{UNBOLD} - tiles collide with this one and are not allowed to overlap.\
                \n {MOVE_SYMBOL:?}: {BOLD}move{UNBOLD} - if this tile is moving and would overlap another tile, that tile will move .\
                \n {KILL_SYMBOL:?}: {BOLD}kill{UNBOLD} - tiles are annihilated if this one overlaps them.\
                \n {HARD_SYMBOL:?}: {BOLD}hard{UNBOLD} - tiles are annihilated if this one overlaps them.\
                \n\
                \nother commands include:\
                \n {BOLD_CYAN}{QUIT}{RESET}: end the program (can be helpful if the stdin thread outlives the window)\
                \n {BOLD_CYAN}{HELP}{RESET}: show this information\
                \n\
                \ncontrols:\
                \n use arrow keys to move the active hedron around.\
                \n press {INPUT_ROTATE} to rotate the active hedron around.\
                \n  holding {INPUT_ROTATE_INVERT} makes the rotation counter-clockwise, instead of clockwise.\
                \n press {INPUT_CONFIRM_PLACEMENT} to confirm the hedron's placement.\
                \n"
            );
        }

        s => match s.parse::<Hedron>() {
            Ok(hedron) => {
                println!("{BOLD_GREEN}sending hedron{RESET}");
                if sndr.send(hedron).is_err() {
                    return std::ops::ControlFlow::Break(()); // disconnected
                }
            }
            Err(e) => {
                eprintln!("{BOLD_RED}failed to parse hedron:{RESET}");
                for (i, e) in e.errors().enumerate() {
                    eprintln!("{}. {e}", i + 1);
                }
            }
        },
    }
    std::ops::ControlFlow::Continue(())
}

fn stdin_handler(sndr: Sender<Hedron>) {
    let mut buf = String::with_capacity(4);
    loop {
        buf.clear();
        println!("input a hedron or command:");
        if let Err(e) = std::io::stdin().read_line(&mut buf) {
            eprintln!("failed to read input: {e}");
            continue;
        }
        if run_command(&sndr, buf.trim_suffix('\n').trim_suffix('\r')).is_break() {
            return;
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

            if let Some(ref mut hdrn) = hedron {
                // rotate
                if rl.is_key_pressed(KeyboardKey::KEY_R) {
                    // counterclockwise
                    let is_shifting = rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT)
                        || rl.is_key_down(KeyboardKey::KEY_RIGHT_SHIFT);
                    hdrn.rotate(QTurns::from(if is_shifting { 1 } else { -1 }));
                }

                // translate
                let x = rl.is_key_pressed(KeyboardKey::KEY_RIGHT) as i32
                    - rl.is_key_pressed(KeyboardKey::KEY_LEFT) as i32;
                let y = rl.is_key_pressed(KeyboardKey::KEY_DOWN) as i32
                    - rl.is_key_pressed(KeyboardKey::KEY_UP) as i32;
                if x != 0 || y != 0 {
                    hdrn.translate(IVec2 { x, y });
                }

                // confirm placement
                if rl.is_key_pressed(KeyboardKey::KEY_ENTER) {
                    if world.can_insert_hedron(hdrn, Cardinal::Down) {
                        world.insert_hedron(hedron.take().unwrap());
                    } else {
                        println!("can't insert");
                    }
                }
            }

            // draw
            let mut d = rl.begin_drawing(&thread);
            d.clear_background(Color::BLACK);

            fn draw_tile(d: &mut impl RaylibDraw, tile: &Tile) {
                let (mut color, text) = match tile.on_overlap {
                    OverlapAction::None => (Color::LIGHTBLUE, "NO\nNE"),
                    OverlapAction::Deny => (Color::GRAY, "DE\nNY"),
                    OverlapAction::Move => (Color::MAGENTA, "MO\nVE"),
                    OverlapAction::Kill => (Color::RED, "KI\nLL"),
                    OverlapAction::Hard => (Color::new(16, 16, 16, 255), "HA\nRD"),
                };
                if tile.on_overlap.is_transparent() {
                    color.a = 63;
                }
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
                    Color::WHITE,
                );
            }

            for chunk in world.tiles().chunk_by(|a, b| a.pos == b.pos) {
                if cfg!(debug_assertions) {
                    let non_transparent = chunk
                        .iter()
                        .filter(|x| !x.on_overlap.is_transparent())
                        .count();
                    debug_assert!(
                        non_transparent <= 1,
                        "at most 1 colliding tile should occupy a single space\
                        \n  left: {non_transparent}\
                        \n right: 0..=1"
                    );
                }
                // each on_overlap is only drawn once, even if there are multiple of the same kind occupying a position
                for chunk in chunk.chunk_by(|a, b| a.on_overlap == b.on_overlap) {
                    draw_tile(
                        &mut d,
                        chunk
                            .first()
                            .expect("chunk_by should not produce empty chunks"),
                    );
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
