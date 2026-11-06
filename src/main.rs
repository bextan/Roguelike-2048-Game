use macroquad::prelude::*;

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
    loop {
        clear_background(Color::new(0.98, 0.97, 0.94, 1.0));
        draw_text("ROGUELIKE 2048", 40.0, 55.0, 44.0, DARKGRAY);
        next_frame().await;
    }
}
