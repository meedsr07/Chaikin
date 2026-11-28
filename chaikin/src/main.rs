
mod chaikin;
mod canvas;

use macroquad::prelude::*;
use chaikin::{Point, chaikin};

const STEPS: usize = 7;
const ANIMATION_SPEED: f32 = 0.5;

#[macroquad::main("Chaikin Algorithm")]
async fn main() {
    let mut points: Vec<Point> = Vec::new();

    let mut steps: Vec<Vec<Point>> = Vec::new();

    let mut current_step: usize = 0;

    let mut animation_started = false;

    let mut timer = 0.0;

    // Lines stay hidden until the user presses ENTER.
    let mut show_lines = false;

    let mut dragged: Option<usize> = None;

    let mut message: Option<String> = None;

    let mut message_timer = 0.0;

    loop {
        let delta = get_frame_time();

        // quit
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // clear canvas
        if is_key_pressed(KeyCode::C) {
            points.clear();
            steps.clear();
            current_step = 0;
            animation_started = false;
            timer = 0.0;
            show_lines = false;
            dragged = None;
            message = None;
            message_timer = 0.0;
        }

        // hide the message after a short time
        if message_timer > 0.0 {
            message_timer -= delta;

            if message_timer <= 0.0 {
                message = None;
            }
        }

        // add points before the animation, and drag them at any time
        let moved = canvas::handle_mouse(&mut points, &mut dragged, !animation_started);

        // dragging a control point rebuilds the curve in real time
        if moved && animation_started {
            steps = build_steps(&points);
        }

        // start animation
        if is_key_pressed(KeyCode::Enter) && !animation_started {
            if points.is_empty() {
                message = Some("Add some points first!".to_string());
                message_timer = 2.0;
            } else {
                show_lines = true;

                if points.len() >= 3 {
                    steps = build_steps(&points);
                    current_step = 0;
                    animation_started = true;
                    timer = 0.0;
                }
            }
        }

        // animation
        if animation_started {
            timer += delta;

            if timer >= ANIMATION_SPEED {
                timer = 0.0;

                current_step += 1;

                if current_step >= steps.len() {
                    current_step = 0;
                }
            }
        }

        // select points to display
        let curve = if animation_started {
            &steps[current_step]
        } else {
            &points
        };

        // draw
        canvas::draw_canvas(
            &points,
            curve,
            current_step,
            animation_started,
            show_lines,
            message.as_deref(),
        );

        next_frame().await;
    }
}

fn build_steps(points: &[Point]) -> Vec<Vec<Point>> {
    let mut steps = vec![points.to_vec()];

    let mut current_points = points.to_vec();

    for _ in 0..STEPS {
        current_points = chaikin(&current_points);
        steps.push(current_points.clone());
    }

    steps
}
