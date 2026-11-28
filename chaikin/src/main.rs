mod chaikin;
mod canvas;

use macroquad::prelude::*;
use chaikin::Point;

#[macroquad::main("Chaikin")]
async fn main() {
    let mut points: Vec<Point> = Vec::new();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        canvas::handle_mouse(&mut points);

        canvas::draw_canvas(&points);

        next_frame().await;
    }
}