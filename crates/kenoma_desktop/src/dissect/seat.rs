//! Carries the hand's soft tissue with its bones.
//!
//! The model seats the bones of the wrist and hand in their joints, a few
//! millimetres from where the atlas has them (`models/arm/build-report.md`).
//! The atlas's muscles, tendons and vessels, and the skin, fat and fascia
//! built round them, are still where the atlas's hand was. Here each of
//! their points takes the move of the bones it lies among: a mean over the
//! forearm and everything above it, which stays, the hand, which moves with
//! the capitate, and the thumb, weighted by how near each is. So a tendon is
//! moved whole beside a finger, not at all beside the radius, and by degrees
//! across the wrist, as the builder does for the muscles' lines
//! (`arm_builder`'s `hand_seat`). How soft tissue follows a re-seated hand
//! is not measured; this is a judgement, like the builder's.

// Points are looked up by numbers the search gave out.
#![allow(clippy::indexing_slicing)]

use glam::{Mat3, Vec3};

use super::near::Near;

/// Bones nearer than this are as good as touching, metres.
const TOUCHING: f32 = 0.008;

/// Bones that move as one: their points where the atlas has them, and what
/// takes them to where the model has them.
struct Moved {
    points: Near,
    turn: Mat3,
    shift: Vec3,
}

/// How far the soft tissue at any place is carried.
pub struct Seat {
    groups: Vec<Moved>,
}

impl Seat {
    /// From each group's points where the atlas has them, and its placement.
    pub fn new(groups: impl IntoIterator<Item = (Vec<Vec3>, Mat3, Vec3)>) -> Self {
        let groups = groups
            .into_iter()
            .map(|(points, turn, shift)| Moved {
                points: Near::new(points),
                turn,
                shift,
            })
            .collect();
        Self { groups }
    }

    /// Where the soft tissue the atlas has at `at` goes.
    pub fn carried(&self, at: Vec3) -> Vec3 {
        let (mut sum, mut whole) = (Vec3::ZERO, 0.0);
        for group in &self.groups {
            if let Some((_, square)) = group.points.nearest(at) {
                let share = (square + TOUCHING * TOUCHING).recip().powi(2);
                sum += share * (group.turn * at + group.shift - at);
                whole += share;
            }
        }
        if whole > 0.0 {
            at + sum / whole
        } else {
            at
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beside the bone that stays nothing moves, beside the one that moves
    /// all of it does, and half way between, half.
    #[test]
    fn soft_tissue_goes_with_the_bones_it_lies_beside() {
        let shift = Vec3::new(0.005, 0.0, 0.0);
        let still = (vec![Vec3::ZERO], Mat3::IDENTITY, Vec3::ZERO);
        let far = Vec3::new(0.0, -0.2, 0.0);
        let seat = Seat::new([still, (vec![far], Mat3::IDENTITY, shift)]);
        let moved = |at: Vec3| (seat.carried(at) - at).x / shift.x;
        assert!(moved(Vec3::new(0.0, 0.002, 0.0)) < 1e-3);
        assert!(moved(far) > 0.999);
        assert!((moved(0.5 * far) - 0.5).abs() < 1e-3);
    }
}
