mod board;
mod game;
mod save;

use board::{Dir, Tile};
use game::{Game, State};
use macroquad::prelude::*;

const BOARD_X: f32 = 40.0;
const BOARD_Y: f32 = 170.0;
const BOARD_PX: f32 = 480.0;
const GAP: f32 = 8.0;

const BACKGROUND: Color = Color::new(0.98, 0.97, 0.94, 1.0);
const DARK: Color = Color::new(0.47, 0.43, 0.40, 1.0);

fn conf() -> Conf {
    Conf {
        window_title: "Roguelike 2048".to_owned(),
        window_width: 560,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut game = Game::new();
    let mut best = save::load_best().unwrap_or(0);

    loop {
        handle_input(&mut game);

        if matches!(game.state, State::GameOver) && game.score > best {
            best = game.score;
            if let Err(err) = save::save_best(best) {
                eprintln!("Could not save the best score: {err}");
            }
        }

        draw(&game, best);
        next_frame().await;
    }
}

impl TryFrom<KeyCode> for Dir {
    type Error = ();

    fn try_from(key: KeyCode) -> Result<Self, Self::Error> {
        match key {
            KeyCode::Left | KeyCode::A => Ok(Dir::Left),
            KeyCode::Right | KeyCode::D => Ok(Dir::Right),
            KeyCode::Up | KeyCode::W => Ok(Dir::Up),
            KeyCode::Down | KeyCode::S => Ok(Dir::Down),
            _ => Err(()),
        }
    }
}

fn handle_input(game: &mut Game) {
    let click = is_mouse_button_pressed(MouseButton::Left);
    let mouse = Vec2::from(mouse_position());

    while let Some(ch) = get_char_pressed() {
        let index = match ch {
            '1' => 0,
            '2' => 1,
            '3' => 2,
            _ => continue,
        };
        game.choose(index);
    }

    if matches!(game.state, State::Choosing(_)) {
        for i in 0..3 {
            if click && card_rect(i).contains(mouse) {
                game.choose(i);
            }
        }
        return;
    }

    if matches!(game.state, State::GameOver) && is_key_pressed(KeyCode::R) {
        *game = Game::new();
        return;
    }

    if is_key_pressed(KeyCode::U) || is_key_pressed(KeyCode::Z) {
        game.undo();
    }
    if is_key_pressed(KeyCode::B) && game.can_bomb() {
        game.bomb_mode = !game.bomb_mode;
    }
    if is_key_pressed(KeyCode::Escape) {
        game.bomb_mode = false;
    }

    if game.bomb_mode {
        if click {
            for r in 0..game.board.size {
                for c in 0..game.board.size {
                    if cell_rect(game.board.size, r, c).contains(mouse) {
                        game.use_bomb(r, c);
                    }
                }
            }
        }
        return;
    }

    let dir = get_keys_pressed()
        .into_iter()
        .find_map(|key| Dir::try_from(key).ok());
    if let Some(dir) = dir {
        game.do_move(dir);
    }
}

fn cell_rect(size: usize, r: usize, c: usize) -> Rect {
    let cell = (BOARD_PX - GAP * (size as f32 + 1.0)) / size as f32;
    Rect::new(
        BOARD_X + GAP + c as f32 * (cell + GAP),
        BOARD_Y + GAP + r as f32 * (cell + GAP),
        cell,
        cell,
    )
}

fn card_rect(i: usize) -> Rect {
    Rect::new(BOARD_X, 260.0 + i as f32 * 130.0, BOARD_PX, 110.0)
}

fn draw_centered(text: &str, cx: f32, cy: f32, font_size: f32, color: Color) {
    let size = measure_text(text, None, font_size as u16, 1.0);
    draw_text(text, cx - size.width / 2.0, cy + size.offset_y / 2.0, font_size, color);
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn number_color(value: u32) -> Color {
    match value {
        2 => rgb(238, 228, 218),
        4 => rgb(237, 224, 200),
        8 => rgb(242, 177, 121),
        16 => rgb(245, 149, 99),
        32 => rgb(246, 124, 95),
        64 => rgb(246, 94, 59),
        128 => rgb(237, 207, 114),
        256 => rgb(237, 204, 97),
        512 => rgb(237, 200, 80),
        1024 => rgb(237, 197, 63),
        _ => rgb(237, 194, 46),
    }
}

fn draw_tile(tile: Tile, rect: Rect) {
    let (bg, fg, label) = match tile {
        Tile::Empty => (rgb(205, 193, 180), WHITE, String::new()),
        Tile::Num(v) => (number_color(v), if v <= 4 { DARK } else { WHITE }, v.to_string()),
        Tile::Wild => (rgb(150, 90, 210), WHITE, "WILD".to_string()),
        Tile::Stone(hits) => (rgb(100, 100, 105), WHITE, format!("STONE {hits}")),
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    if !label.is_empty() {
        let font = (rect.w * 0.45).min(rect.w * 1.5 / label.len() as f32);
        draw_centered(&label, rect.center().x, rect.center().y, font, fg);
    }
}

fn draw(game: &Game, best: u32) {
    clear_background(BACKGROUND);

    draw_text("ROGUELIKE 2048", BOARD_X, 55.0, 44.0, DARK);
    let best_text = format!("Best: {best}");
    let width = measure_text(&best_text, None, 26, 1.0).width;
    draw_text(&best_text, BOARD_X + BOARD_PX - width, 55.0, 26.0, DARK);
    draw_text(
        format!("Floor {}   Goal: make {}", game.floor, game.goal),
        BOARD_X,
        95.0,
        30.0,
        DARK,
    );
    draw_text(
        format!("Moves left: {}   Score: {}", game.moves_left, game.score),
        BOARD_X,
        125.0,
        26.0,
        DARK,
    );
    draw_text(
        format!(
            "Bombs: {}   Undos: {}/{}   Luck: {}",
            game.bombs, game.undos_left, game.undos_per_floor, game.luck
        ),
        BOARD_X,
        152.0,
        24.0,
        DARK,
    );

    draw_rectangle(BOARD_X, BOARD_Y, BOARD_PX, BOARD_PX, rgb(187, 173, 160));
    for r in 0..game.board.size {
        for c in 0..game.board.size {
            draw_tile(game.board.cells[r][c], cell_rect(game.board.size, r, c));
        }
    }

    let help = if game.bomb_mode {
        "Click a tile to blow it up (Esc to cancel)"
    } else {
        "Arrows/WASD: move    U: undo    B: bomb"
    };
    draw_centered(help, 280.0, 690.0, 24.0, DARK);

    match &game.state {
        State::Playing => {}
        State::Choosing(options) => {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.98, 0.97, 0.94, 0.9));
            draw_centered(&format!("Floor {} cleared!", game.floor), 280.0, 200.0, 40.0, DARK);
            draw_centered("Pick an upgrade (click or press 1-3)", 280.0, 235.0, 24.0, DARK);
            for (i, upgrade) in options.iter().enumerate() {
                let card = card_rect(i);
                draw_rectangle(card.x, card.y, card.w, card.h, rgb(237, 207, 114));
                draw_text(format!("{}. {}", i + 1, upgrade.name()), card.x + 20.0, card.y + 45.0, 34.0, WHITE);
                draw_text(upgrade.description(), card.x + 20.0, card.y + 85.0, 24.0, DARK);
            }
        }
        State::GameOver => {
            draw_rectangle(BOARD_X, BOARD_Y, BOARD_PX, BOARD_PX, Color::new(0.98, 0.97, 0.94, 0.75));
            draw_centered("RUN OVER", 280.0, 330.0, 56.0, DARK);
            draw_centered(
                &format!("Reached floor {} with {} points", game.floor, game.score),
                280.0,
                380.0,
                26.0,
                DARK,
            );
            let mut y = 430.0;
            if game.can_undo() {
                draw_centered("U: undo the last move", 280.0, y, 24.0, DARK);
                y += 30.0;
            }
            if game.can_bomb() {
                draw_centered("B: use a bomb", 280.0, y, 24.0, DARK);
                y += 30.0;
            }
            draw_centered("R: start a new run", 280.0, y, 24.0, DARK);
        }
    }
}
