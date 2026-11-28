
use macroquad::prelude::*;
use crate::chaikin::Point;

const POINT_RADIUS: f32 = 2.0;
const DRAG_DISTANCE: f32 = 12.0;
const TOTAL_STEPS: usize = 7;

const POINT_COLOR: Color = YELLOW;
const CURVE_COLOR: Color = SKYBLUE;

pub fn draw_canvas(control_points: &[Point], curve: &[Point], step: usize, animating: bool, message: Option<&str>) {
    clear_background(BLACK);

    if animating && step > 0 {
        draw_curve(curve);
    } else {
        draw_curve(control_points);
    }

    draw_control_points(control_points);
    draw_status(step, animating, message);
}

fn draw_control_points(points: &[Point]) {
    for point in points {
        draw_circle_lines(point.x, point.y, POINT_RADIUS, 1.5, POINT_COLOR);
    }
}

fn draw_curve(points: &[Point]) {
    for pair in points.windows(2) {
        draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, 1.5, CURVE_COLOR);
    }
}

fn draw_status(step: usize, animating: bool, message: Option<&str>) {
    if animating {
        let label = if step == 0 {
            "Original".to_string()
        } else {
            format!("Step: {}/{}", step, TOTAL_STEPS)
        };

        draw_text(&label, 20.0, 30.0, 22.0, WHITE);
    }

    draw_text("ENTER: Start | C: Clear | ESC: Quit | Drag points", 20.0, screen_height() - 20.0, 18.0, WHITE);

    if let Some(text) = message {
        draw_text(text, 20.0, 60.0, 20.0, RED);
    }
}

pub fn handle_mouse(points: &mut Vec<Point>, dragged: &mut Option<usize>, allow_add: bool) -> bool {
    let (mouse_x, mouse_y) = mouse_position();

    if is_mouse_button_pressed(MouseButton::Left) {
        if let Some(index) = find_point(points, mouse_x, mouse_y) {
            *dragged = Some(index);
        } else if allow_add {
            points.push(Point {
                x: mouse_x,
                y: mouse_y,
            });
        }
    }

    if is_mouse_button_down(MouseButton::Left) {
        if let Some(index) = *dragged {
            points[index] = Point {
                x: mouse_x,
                y: mouse_y,
            };

            return true;
        }
    } else {
        *dragged = None;
    }

    false
}

fn find_point(points: &[Point], x: f32, y: f32) -> Option<usize> {
    points.iter().position(|point| {
        let dx = point.x - x;
        let dy = point.y - y;

        dx * dx + dy * dy <= DRAG_DISTANCE * DRAG_DISTANCE
    })
}
