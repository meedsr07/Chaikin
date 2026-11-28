#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    let mut new_points = Vec::new();

    for i in 0..points.len().saturating_sub(1) {
        let p1 = &points[i];
        let p2 = &points[i + 1];

        let q = Point {
            x: 0.75 * p1.x + 0.25 * p2.x,
            y: 0.75 * p1.y + 0.25 * p2.y,
        };

        let r = Point {
            x: 0.25 * p1.x + 0.75 * p2.x,
            y: 0.25 * p1.y + 0.75 * p2.y,
        };

        new_points.push(q);
        new_points.push(r);
    }

    new_points
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_iteration() {
        let points = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 100.0, y: 100.0 },
        ];

        let result = chaikin(&points);

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].x, 25.0);
        assert_eq!(result[0].y, 25.0);
        assert_eq!(result[1].x, 75.0);
        assert_eq!(result[1].y, 75.0);
    }

    #[test]
    fn test_empty_points() {
        let points = vec![];
        let result = chaikin(&points);

        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_one_point() {
        let points = vec![Point { x: 10.0, y: 20.0 }];
        let result = chaikin(&points);

        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_point_count() {
        let points = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 100.0, y: 100.0 },
            Point { x: 200.0, y: 0.0 },
        ];

        let result = chaikin(&points);

        assert_eq!(result.len(), 4);
    }
}