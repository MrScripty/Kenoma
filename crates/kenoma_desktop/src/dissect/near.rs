//! Finds the points nearest to a place (a k-d tree).

// The tree is a permutation of its own points.
#![allow(clippy::indexing_slicing)]

use glam::Vec3;

/// Points in an order in which the middle one of every stretch divides the
/// rest of the stretch along one axis.
pub struct Near {
    points: Vec<(Vec3, u32)>,
}

impl Near {
    /// Each point with its number in the order given.
    pub fn new(points: impl IntoIterator<Item = Vec3>) -> Self {
        let mut points: Vec<(Vec3, u32)> = points.into_iter().zip(0..).collect();
        divide(&mut points, 0);
        Self { points }
    }

    /// The nearest point's number and the square of its distance.
    pub fn nearest(&self, to: Vec3) -> Option<(u32, f32)> {
        let mut best = None;
        search(&self.points, 0, to, f32::INFINITY, &mut |number, square| {
            best = Some((number, square));
            square
        });
        best
    }

    /// The nearest of the points that `may` be it, no further away than
    /// `limit` squared.
    pub fn nearest_that(
        &self,
        to: Vec3,
        limit: f32,
        may: impl Fn(u32) -> bool,
    ) -> Option<(u32, f32)> {
        let (mut best, mut limit) = (None, limit);
        search(&self.points, 0, to, limit, &mut |number, square| {
            if may(number) {
                best = Some((number, square));
                limit = square;
            }
            limit
        });
        best
    }

    /// Every point whose distance has a square below `limit`.
    pub fn within(&self, to: Vec3, limit: f32, mut found: impl FnMut(u32, f32)) {
        search(&self.points, 0, to, limit, &mut |number, square| {
            found(number, square);
            limit
        });
    }
}

fn divide(points: &mut [(Vec3, u32)], axis: usize) {
    if points.len() < 2 {
        return;
    }
    let middle = points.len() / 2;
    points.select_nth_unstable_by(middle, |a, b| a.0[axis].total_cmp(&b.0[axis]));
    let (before, after) = points.split_at_mut(middle);
    divide(before, (axis + 1) % 3);
    divide(&mut after[1..], (axis + 1) % 3);
}

/// Visits the points whose squared distance is below `limit`, which `visit`
/// may bring in. Returns the limit it ended with.
fn search(
    points: &[(Vec3, u32)],
    axis: usize,
    to: Vec3,
    mut limit: f32,
    visit: &mut impl FnMut(u32, f32) -> f32,
) -> f32 {
    if points.is_empty() {
        return limit;
    }
    let middle = points.len() / 2;
    let (at, number) = points[middle];
    let square = at.distance_squared(to);
    if square < limit {
        limit = visit(number, square);
    }
    let across = to[axis] - at[axis];
    let (before, after) = (&points[..middle], &points[middle + 1..]);
    let (near, far) = if across < 0.0 {
        (before, after)
    } else {
        (after, before)
    };
    let next = (axis + 1) % 3;
    limit = search(near, next, to, limit, visit);
    if across * across < limit {
        limit = search(far, next, to, limit, visit);
    }
    limit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_what_looking_at_every_point_finds() {
        // A sequence that fills the cube evenly.
        let place = |n: usize| {
            Vec3::from(
                [0.754_877_7, 0.569_840_3, 0.348_840_6].map(|step| (n as f32 * step).fract()),
            )
        };
        let points: Vec<Vec3> = (0..700).map(place).collect();
        let near = Near::new(points.iter().copied());
        for n in 0..60 {
            let to = place(1000 + n) * 1.4 - 0.2;
            let mut squares: Vec<(f32, u32)> = points
                .iter()
                .zip(0..)
                .map(|(p, k)| (p.distance_squared(to), k))
                .collect();
            squares.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(near.nearest(to), Some((squares[0].1, squares[0].0)));
            let mut found = Vec::new();
            near.within(to, 0.04, |number, _| found.push(number));
            found.sort_unstable();
            let mut wanted: Vec<u32> = squares
                .iter()
                .take_while(|s| s.0 < 0.04)
                .map(|s| s.1)
                .collect();
            wanted.sort_unstable();
            assert_eq!(found, wanted);
        }
        assert_eq!(Near::new([]).nearest(Vec3::ZERO), None);
    }
}
