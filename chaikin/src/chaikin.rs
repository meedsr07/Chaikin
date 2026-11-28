
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub fn chaikin(points: &[Point]) -> Vec<Point> {
    if points.len() < 2 {
        return points.to_vec();
    }

    let mut new_points = Vec::new();

    // the first and last points stay in place
    new_points.push(points[0]);

    // cut the corner around every point in the middle
    for i in 1..points.len() - 1 {
        let previous = points[i - 1];
        let current = points[i];
        let next = points[i + 1];

        // 75% of the way from previous to current
        let r = Point {
            x: 0.75 * current.x + 0.25 * previous.x,
            y: 0.75 * current.y + 0.25 * previous.y,
        };

        // 25% of the way from current to next
        let q = Point {
            x: 0.75 * current.x + 0.25 * next.x,
            y: 0.75 * current.y + 0.25 * next.y,
        };

        new_points.push(r);
        new_points.push(q);
    }

    new_points.push(points[points.len() - 1]);

    new_points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    #[test]
    fn test_one_iteration() {
        let points = vec![
            point(0.0, 0.0),
            point(100.0, 0.0),
            point(100.0, 100.0),
        ];

        let result = chaikin(&points);

        assert_eq!(result.len(), 4);
        assert_eq!(result[0], point(0.0, 0.0));
        assert_eq!(result[1], point(75.0, 0.0));
        assert_eq!(result[2], point(100.0, 25.0));
        assert_eq!(result[3], point(100.0, 100.0));
    }

    #[test]
    fn test_one_iteration_cuts_both_corners() {
        let points = vec![
            point(0.0, 0.0),
            point(100.0, 0.0),
            point(100.0, 100.0),
            point(0.0, 100.0),
        ];

        let result = chaikin(&points);

        assert_eq!(result.len(), 6);
        assert_eq!(result[0], point(0.0, 0.0));
        assert_eq!(result[1], point(75.0, 0.0));
        assert_eq!(result[2], point(100.0, 25.0));
        assert_eq!(result[3], point(100.0, 75.0));
        assert_eq!(result[4], point(75.0, 100.0));
        assert_eq!(result[5], point(0.0, 100.0));
    }

    #[test]
    fn test_point_count_grows() {
        for count in 2..=10 {
            let points: Vec<Point> = (0..count)
                .map(|i| point(i as f32 * 10.0, 0.0))
                .collect();

            assert_eq!(chaikin(&points).len(), 2 * count - 2);
        }
    }

    #[test]
    fn test_two_iterations() {
        let points = vec![
            point(0.0, 0.0),
            point(100.0, 100.0),
            point(200.0, 0.0),
        ];

        let first = chaikin(&points);
        let second = chaikin(&first);

        assert_eq!(first.len(), 4);
        assert_eq!(second.len(), 6);
    }

    #[test]
    fn test_empty_points() {
        assert!(chaikin(&[]).is_empty());
    }

    #[test]
    fn test_one_point() {
        let points = vec![point(10.0, 20.0)];

        assert_eq!(chaikin(&points), points);
    }

    #[test]
    fn test_two_points_stay_a_line() {
        let points = vec![
            point(0.0, 0.0),
            point(100.0, 0.0),
        ];

        assert_eq!(chaikin(&points), points);
    }
}
