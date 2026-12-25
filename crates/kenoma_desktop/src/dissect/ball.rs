//! The ball of a joint, seen from its middle.
//!
//! The capsule of the shoulder lies on the head of the humerus. When the arm
//! moves, a point of the capsule is turned part of the way with the bone, and
//! so comes over another part of it, which may stand out further. The ball
//! knows how far the bone reaches in every direction, so that such a point
//! can be laid on it.

// The triangles index the positions they came with, and the rows and columns
// are bounded by the table's own size.
#![allow(clippy::indexing_slicing)]

use std::f32::consts::{PI, TAU};

use glam::Vec3;

/// Rows from pole to pole; there are twice as many columns.
const ROWS: usize = 60;
/// Bone further from the middle than this (m) is not the ball's.
const REACH: f32 = 0.045;

/// How far a bone reaches from a point inside it, by direction.
#[derive(Clone, Debug)]
pub(super) struct Ball {
    pub middle: Vec3,
    /// By row and then column (m), at the rows' and columns' corners.
    far: Vec<f32>,
}

impl Ball {
    pub fn new(middle: Vec3, positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Self {
        let faces: Vec<[Vec3; 3]> = triangles
            .iter()
            .map(|t| t.map(|k| Vec3::from_array(positions[k as usize]) - middle))
            .filter(|t| t.iter().any(|p| p.length() < REACH))
            .collect();
        let mut far = Vec::with_capacity((ROWS + 1) * 2 * ROWS);
        for row in 0..=ROWS {
            for column in 0..2 * ROWS {
                let (tilt, turn) = (
                    PI * row as f32 / ROWS as f32,
                    TAU * column as f32 / (2 * ROWS) as f32,
                );
                let way = Vec3::new(tilt.sin() * turn.cos(), tilt.cos(), tilt.sin() * turn.sin());
                let hits = faces.iter().filter_map(|face| hit(face, way));
                far.push(hits.fold(0.0, f32::max).min(REACH));
            }
        }
        Self { middle, far }
    }

    /// How far the bone reaches from the middle towards `way`.
    pub fn reach(&self, way: Vec3) -> f32 {
        let Some(way) = way.try_normalize() else {
            return 0.0;
        };
        let row = way.y.clamp(-1.0, 1.0).acos() / PI * ROWS as f32;
        let column = way.z.atan2(way.x).rem_euclid(TAU) / TAU * (2 * ROWS) as f32;
        let (low, left) = ((row as usize).min(ROWS - 1), column as usize);
        let at = |r: usize, c: usize| self.far[r * 2 * ROWS + c % (2 * ROWS)];
        let across = |r: usize| {
            let share = column - left as f32;
            at(r, left) * (1.0 - share) + at(r, left + 1) * share
        };
        let share = row - low as f32;
        across(low) * (1.0 - share) + across(low + 1) * share
    }
}

/// How far along `way` from the origin a face is met.
fn hit([a, b, c]: &[Vec3; 3], way: Vec3) -> Option<f32> {
    let (one, two) = (*b - *a, *c - *a);
    let across = way.cross(two);
    let whole = one.dot(across);
    if whole.abs() < 1e-14 {
        return None;
    }
    let u = -a.dot(across) / whole;
    let other = (-*a).cross(one);
    let v = way.dot(other) / whole;
    let far = two.dot(other) / whole;
    (u >= -1e-4 && v >= -1e-4 && u + v <= 1.0002 && far > 0.0).then_some(far)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_reaches_as_far_as_its_sides_and_corners() {
        let side = 0.02_f32;
        let positions: Vec<[f32; 3]> = (0..8)
            .map(|k| [1, 2, 4].map(|bit| if k & bit == 0 { -side } else { side }))
            .collect();
        let quads: [[u32; 4]; 6] = [
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ];
        let triangles: Vec<[u32; 3]> = quads
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
            .collect();
        let ball = Ball::new(Vec3::ZERO, &positions, &triangles);
        for way in [Vec3::X, Vec3::Y, Vec3::NEG_Z] {
            assert!((ball.reach(way) - side).abs() < 1e-5);
        }
        let corner = ball.reach(Vec3::ONE);
        assert!((corner - side * 3.0_f32.sqrt()).abs() < 1e-3, "{corner}");
    }
}
