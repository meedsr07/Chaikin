use macroquad::prelude::*;
use crate::chaikin::Point;

pub fn draw_canvas(points: &[Point]) {
    clear_background(WHITE);

    // draw control points
    for point in points {
        draw_circle(
            point.x,
            point.y,
            5.0,
            RED,
        );
    }

    // draw lines between control points
    for i in 0..points.len().saturating_sub(1) {
        let p1 = points[i];
        let p2 = points[i + 1];

        draw_line(
            p1.x,
            p1.y,
            p2.x,
            p2.y,
            2.0,
            BLACK,
        );
    }
}

pub fn handle_mouse(points: &mut Vec<Point>) {
    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = mouse_position();

        points.push(Point { x, y });
    }
}