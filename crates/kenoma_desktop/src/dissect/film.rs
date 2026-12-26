//! Coverings drawn out between an arm and a chest that part.
//!
//! With the arm hanging, the skins of arm and chest lie on each other below
//! the armpit, and only a band a centimetre wide at its dome goes from one to
//! the other. When the arm is raised that band has to span the whole
//! opened armpit. Each of its points going with what lies under it, it comes
//! out in long flutes with slits between them. Real skin is drawn in from the
//! arm and the chest round about and hangs smooth between them. So where a
//! covering is stretched many times over, it settles here as a soap film
//! does: every point goes to the middle of those round it, and only the rest
//! of the covering holds the edge. Round the film the covering slides towards
//! it, but never sinks towards the muscles it lies on. The film has no stiffness, so nothing here
//! is a measured property of skin.

// Points are numbered by lists built here.
#![allow(clippy::indexing_slicing)]

use glam::Vec3;

use super::motion::{each, fade};

/// How many times longer than in the atlas's pose a side of a triangle is
/// where the covering begins to be film, and where it is all film. Skin over
/// a bent elbow stays below the first.
const DRAWN_OUT: [f32; 2] = [2.0, 3.0];
/// A side shorter than this, metres, says nothing about how far the covering
/// is stretched: some are slivers.
const SHORT: f32 = 5e-4;
/// How many points round about such a place go with it.
const ROUND: usize = 12;
/// How many of them may sink towards what they lie on.
const FREE: usize = 3;
/// A covering lifted this far, metres, sinks no more.
const PRESSED: f32 = 4e-3;
/// How often a film settles, there and back, and how far past the middle of
/// its neighbours a point goes each time: until its flutes are gone.
const SETTLED: usize = 40;
const PAST: f32 = 1.5;

/// What a covering's points hang together by.
pub(super) struct Film {
    /// Where each point's neighbours start in `beside`; one more at the end.
    starts: Vec<u32>,
    /// The neighbours of every point, and how far off each is in the
    /// atlas's pose.
    beside: Vec<(u32, f32)>,
}

impl Film {
    pub fn of(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Self {
        let mut sides: Vec<[u32; 2]> = triangles
            .iter()
            .flat_map(|&[a, b, c]| [[a, b], [b, a], [b, c], [c, b], [c, a], [a, c]])
            .collect();
        sides.sort_unstable();
        sides.dedup();
        let mut starts = vec![0; positions.len() + 1];
        for side in &sides {
            starts[side[0] as usize + 1] += 1;
        }
        for k in 1..starts.len() {
            starts[k] += starts[k - 1];
        }
        let at = |k: u32| Vec3::from_array(positions[k as usize]);
        let beside = sides.iter().map(|&[a, b]| (b, at(a).distance(at(b))));
        Self {
            starts,
            beside: beside.collect(),
        }
    }

    fn round(&self, k: usize) -> &[(u32, f32)] {
        &self.beside[self.starts[k] as usize..self.starts[k + 1] as usize]
    }

    /// Lets the covering settle where it is drawn out; `out` is the way out
    /// of the body at each of its points, and `pressed` how far a muscle or
    /// bone has lifted it there, which it then does not sink back into.
    pub fn settle(
        &self,
        positions: &mut [[f32; 3]],
        out: impl Fn(usize) -> Vec3,
        pressed: impl Fn(usize) -> f32,
    ) {
        let at = |k: usize| Vec3::from_array(positions[k]);
        let mut film = each(positions.len(), |k| {
            let longest = self.round(k).iter().fold(0.0_f32, |most, &(other, rest)| {
                let times = at(k).distance(at(other as usize)) / rest.max(SHORT);
                most.max(times)
            });
            1.0 - fade(longest, DRAWN_OUT[0], DRAWN_OUT[1])
        });
        let drawn: Vec<usize> = (0..film.len()).filter(|k| film[*k] > 0.0).collect();
        if drawn.is_empty() {
            return;
        }
        // Only what is drawn out itself, and the next few points, sinks.
        let mut free = film.clone();
        self.reach(&mut free, &drawn, FREE);
        // The film reaches into the covering round it and ends there by
        // degrees.
        let points = self.reach(&mut film, &drawn, ROUND);
        for &k in &points {
            free[k] *= fade(pressed(k), 0.0, PRESSED);
        }
        // By number, neighbours lie near each other in memory too.
        let mut held: Vec<(usize, Vec3, Vec3)> =
            points.iter().map(|&k| (k, at(k), out(k))).collect();
        held.sort_unstable_by_key(|held| held.0);
        for _ in 0..SETTLED {
            // Each takes up what those before it have just come to, one way
            // and then the other, so that no side is favoured.
            for &(k, from, up) in &held {
                positions[k] = self.middle(positions, k, film[k], free[k], from, up);
            }
            for &(k, from, up) in held.iter().rev() {
                positions[k] = self.middle(positions, k, film[k], free[k], from, up);
            }
        }
    }

    /// Where a point goes for the middle of those round it, which are at
    /// `positions`: past it by as much as makes the whole settle soonest, and
    /// not in from where it started at `from` unless it is `free` to.
    fn middle(
        &self,
        positions: &[[f32; 3]],
        k: usize,
        film: f32,
        free: f32,
        from: Vec3,
        up: Vec3,
    ) -> [f32; 3] {
        let round = self.round(k);
        let own = Vec3::from_array(positions[k]);
        let beside = round
            .iter()
            .map(|s| Vec3::from_array(positions[s.0 as usize]));
        let middle = beside.sum::<Vec3>() / round.len().max(1) as f32;
        let to = own + (middle - own) * (PAST * film);
        (to - up * (to - from).dot(up).min(0.0) * (1.0 - free)).to_array()
    }

    /// Spreads the `shares` of the points `from` over `rings` rings of
    /// points round them, less with each ring; and all points that have one
    /// then.
    fn reach(&self, shares: &mut [f32], from: &[usize], rings: usize) -> Vec<usize> {
        let mut all = from.to_vec();
        let mut edge = from.to_vec();
        for ring in 0..rings {
            let whole = 1.0 - ring as f32 / rings as f32;
            let mut next = Vec::new();
            for &k in &edge {
                let share = shares[k].min(whole);
                for &(other, _) in self.round(k) {
                    let other = other as usize;
                    if shares[other] < share {
                        if shares[other] == 0.0 {
                            all.push(other);
                        }
                        shares[other] = share;
                        next.push(other);
                    }
                }
            }
            edge = next;
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A strip 40 points long and 5 wide, 1 mm apart.
    fn strip() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let points = (0..200).map(|k| [(k / 5) as f32 * 1e-3, (k % 5) as f32 * 1e-3, 0.0]);
        let corners = (0..39).flat_map(|x| (0..4).map(move |y| x * 5 + y));
        let triangles = corners.flat_map(|k| [[k, k + 5, k + 1], [k + 1, k + 5, k + 6]]);
        (points.collect(), triangles.collect())
    }

    #[test]
    fn what_is_drawn_out_hangs_smooth_and_the_rest_stays() {
        let (rest, triangles) = strip();
        let film = Film::of(&rest, &triangles);
        // The middle four rows of sides are drawn out tenfold, and every
        // other line of points between them lies 5 mm lower: a flute.
        let mut moved = rest.clone();
        for (k, point) in moved.iter_mut().enumerate() {
            let row = k / 5;
            point[0] += 9e-3 * row.clamp(18, 22).saturating_sub(18) as f32;
            if (19..22).contains(&row) && k % 2 == 0 {
                point[2] -= 5e-3;
            }
        }
        let before = moved.clone();
        film.settle(&mut moved, |_| Vec3::Z, |_| 0.0);
        for (k, (was, is)) in before.iter().zip(&moved).enumerate() {
            let row = k / 5;
            assert!(is[2].abs() < 1e-3, "{k}: {is:?}");
            if !(5..36).contains(&row) {
                assert_eq!(was, is, "{k}");
            }
        }
    }

    #[test]
    fn what_is_not_drawn_out_stays() {
        let (rest, triangles) = strip();
        let film = Film::of(&rest, &triangles);
        let mut moved: Vec<[f32; 3]> = rest.iter().map(|p| [1.8 * p[0], p[1], p[2]]).collect();
        let before = moved.clone();
        film.settle(&mut moved, |_| Vec3::Z, |_| 0.0);
        assert_eq!(before, moved);
    }
}
