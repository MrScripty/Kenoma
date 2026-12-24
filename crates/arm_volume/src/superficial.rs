//! Seating the superficial veins in the fat under the skin.
//!
//! The atlas draws these veins on a body of its own, without skin. Laid
//! under the skin this project builds, a stretch of one may stand outside it
//! and another run through muscle or bone. The superficial veins lie
//! "immediately beneath the integument between the two layers of superficial
//! fascia" (`gray1918`), which is the fat under the skin; so each is moved
//! straight in or out, across the limb, to the middle of the fat over it. Its
//! course round and along the limb and its calibre stay the atlas's. No
//! measured depth goes in, so that the depths measured on living people can
//! check what comes out.

// Voxels and points are numbered by grids and lists built here.
#![allow(clippy::indexing_slicing)]

use crate::voxels::VoxelFile;
use crate::VolumeError;

/// How far from a vein the skin is looked for, mm.
const FARTHEST: f64 = 25.0;
/// Step of the look through the layers, mm.
const STEP: f64 = 0.25;
/// Length along the vein over which its shift is evened out, mm: the voxels
/// are 1 mm, and a vein does not follow their steps.
const EVEN: f64 = 6.0;
/// Length over which a vein passes from its deep course to the fat, mm.
const PASSAGE: f64 = 20.0;
/// Rounds of seating.
const ROUNDS: usize = 6;

/// A vein's centreline and the shift of each of its points, mm, in the
/// atlas's frame.
#[derive(Debug, Clone)]
pub struct Seated {
    pub points: Vec<[f64; 3]>,
    pub shifts: Vec<[f64; 3]>,
}

/// The voxels, one label each.
pub struct Layers {
    origin: [f64; 3],
    voxel: f64,
    size: [usize; 3],
    of: Vec<Layer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    Outside,
    Skin,
    Fat,
    Under,
}

impl Layers {
    pub fn of(file: &VoxelFile) -> Result<Self, VolumeError> {
        let layer = |name: &str| match name {
            "outside" => Layer::Outside,
            "skin" => Layer::Skin,
            "subcutaneous_fat" => Layer::Fat,
            _ => Layer::Under,
        };
        let layers: Vec<Layer> = file.labels.iter().map(|l| layer(&l.name)).collect();
        for wanted in [Layer::Outside, Layer::Skin, Layer::Fat] {
            if !layers.contains(&wanted) {
                return Err(VolumeError::Input(format!("no {wanted:?} in the voxels")));
            }
        }
        let mut of = Vec::with_capacity(file.size.iter().product());
        for run in file.runs.chunks_exact(2) {
            of.resize(of.len() + run[1], layers[run[0]]);
        }
        Ok(Self {
            origin: file.origin_mm,
            voxel: file.voxel_mm,
            size: file.size,
            of,
        })
    }

    fn at(&self, x: f64, y: f64, z: f64) -> Layer {
        let mut at = [0; 3];
        for (axis, p) in [x, y, z].into_iter().enumerate() {
            let cell = ((p - self.origin[axis]) / self.voxel).floor();
            if cell < 0.0 || cell >= self.size[axis] as f64 {
                return Layer::Outside;
            }
            at[axis] = cell as usize;
        }
        self.of[at[0] + self.size[0] * (at[1] + self.size[1] * at[2])]
    }

    /// The nearest place across the limb from `p` where the skin's outside
    /// is, and the direction inwards from there.
    fn skin(&self, p: [f64; 3]) -> Option<([f64; 2], [f64; 2])> {
        let outside = self.at(p[0], p[1], p[2]) == Layer::Outside;
        let rings = (FARTHEST / STEP) as usize;
        for ring in 1..=rings {
            let radius = ring as f64 * STEP;
            let around = (std::f64::consts::TAU * radius / STEP).ceil() as usize;
            for k in 0..around {
                let (sin, cos) = (std::f64::consts::TAU * k as f64 / around as f64).sin_cos();
                let at = [p[0] + radius * cos, p[1] + radius * sin];
                if (self.at(at[0], at[1], p[2]) == Layer::Outside) != outside {
                    let sign = if outside { 1.0 } else { -1.0 };
                    return Some((at, [sign * cos, sign * sin]));
                }
            }
        }
        None
    }

    /// The depth of `p` under the skin's outside across the limb, mm; less
    /// than nothing outside it.
    pub fn depth(&self, p: [f64; 3]) -> Option<f64> {
        let (at, _) = self.skin(p)?;
        let off = (p[0] - at[0]).hypot(p[1] - at[1]);
        let outside = self.at(p[0], p[1], p[2]) == Layer::Outside;
        Some(if outside { -off } else { off })
    }

    /// Where a vein of radius `radius` at `p` belongs: in the middle of the
    /// fat, or, where the fat is thinner than the vein, just under the skin.
    fn seat(&self, p: [f64; 3], radius: f64) -> Option<[f64; 3]> {
        let (skin, inwards) = self.skin(p)?;
        let at = |depth: f64| {
            let place = [skin[0] + depth * inwards[0], skin[1] + depth * inwards[1]];
            self.at(place[0], place[1], p[2])
        };
        let depths = || (0..=(FARTHEST / STEP) as usize).map(|k| k as f64 * STEP);
        let top = depths().find(|d| at(*d) == Layer::Fat)?;
        let foot = depths().find(|d| *d > top && at(*d) != Layer::Fat)?;
        let depth = (0.5 * (top + foot)).max(top + radius);
        Some([
            skin[0] + depth * inwards[0],
            skin[1] + depth * inwards[1],
            p[2],
        ])
    }

    /// Seats the vein with the centreline `points` and `radii` in the fat
    /// wherever it lies below the height `below` (mm; `None` for all of it).
    pub fn seated(&self, points: &[[f64; 3]], radii: &[f64], below: Option<f64>) -> Seated {
        let mut along = vec![0.0];
        for pair in points.windows(2) {
            let step: f64 = (0..3).map(|a| (pair[1][a] - pair[0][a]).powi(2)).sum();
            along.push(along[along.len() - 1] + step.sqrt());
        }
        let shares: Vec<f64> = points
            .iter()
            .map(|p| below.map_or(1.0, |z| ((z - p[2]) / PASSAGE).clamp(0.0, 1.0)))
            .collect();
        // A vein over a fold of the skin has two sides to go to, and evened
        // out it goes to neither at once; from where each round leaves it,
        // the next goes on.
        let mut places = points.to_vec();
        for _ in 0..ROUNDS {
            let raw: Vec<[f64; 3]> = places
                .iter()
                .zip(radii)
                .zip(&shares)
                .map(|((p, radius), share)| {
                    let seat = (*share > 0.0).then(|| self.seat(*p, *radius)).flatten();
                    seat.map_or([0.0; 3], |to| {
                        std::array::from_fn(|axis| to[axis] - p[axis])
                    })
                })
                .collect();
            for (place, here) in places.iter_mut().zip(&along) {
                let (mut sum, mut whole) = ([0.0; 3], 0.0);
                for (there, shift) in along.iter().zip(&raw) {
                    let near = (-0.5 * ((there - here) / EVEN).powi(2)).exp();
                    if near > 1e-3 {
                        whole += near;
                        for axis in 0..3 {
                            sum[axis] += near * shift[axis];
                        }
                    }
                }
                for axis in 0..3 {
                    place[axis] += sum[axis] / whole;
                }
            }
        }
        let shift = |((to, from), share): ((&[f64; 3], &[f64; 3]), &f64)| {
            std::array::from_fn(|a| share * (to[a] - from[a]))
        };
        Seated {
            shifts: places.iter().zip(points).zip(&shares).map(shift).collect(),
            points: points.to_vec(),
        }
    }
}

impl Seated {
    /// Where a point of the vein's wall goes: with the nearest place on its
    /// centreline.
    pub fn moved(&self, p: [f64; 3]) -> [f64; 3] {
        let mut best = (f64::INFINITY, [0.0; 3]);
        for (ends, shifts) in self.points.windows(2).zip(self.shifts.windows(2)) {
            let along: [f64; 3] = std::array::from_fn(|a| ends[1][a] - ends[0][a]);
            let length: f64 = along.iter().map(|x| x * x).sum();
            let reach: f64 = (0..3).map(|a| (p[a] - ends[0][a]) * along[a]).sum();
            let t = if length > 0.0 {
                (reach / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let square: f64 = (0..3)
                .map(|a| (p[a] - ends[0][a] - t * along[a]).powi(2))
                .sum();
            if square < best.0 {
                best = (
                    square,
                    std::array::from_fn(|a| shifts[0][a] + t * (shifts[1][a] - shifts[0][a])),
                );
            }
        }
        std::array::from_fn(|axis| p[axis] + best.1[axis])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A limb of 20 mm radius: 2 mm of skin, 4 mm of fat, then muscle.
    fn limb() -> Layers {
        let size = [60, 60, 40];
        let mut of = Vec::new();
        for _ in 0..size[2] {
            for j in 0..size[1] {
                for i in 0..size[0] {
                    let depth = 20.0 - (i as f64 - 29.5).hypot(j as f64 - 29.5);
                    of.push(match depth {
                        d if d < 0.0 => Layer::Outside,
                        d if d < 2.0 => Layer::Skin,
                        d if d < 6.0 => Layer::Fat,
                        _ => Layer::Under,
                    });
                }
            }
        }
        Layers {
            origin: [-30.0, -30.0, 0.0],
            voxel: 1.0,
            size,
            of,
        }
    }

    #[test]
    fn a_vein_outside_the_skin_and_one_in_the_muscle_both_go_to_the_fat() {
        let limb = limb();
        for start in [22.0, 9.0, 17.0] {
            let points: Vec<[f64; 3]> = (0..38).map(|k| [start, 1.0, 1.0 + k as f64]).collect();
            let seated = limb.seated(&points, &[1.0; 38], None);
            let [x, y, _] = seated.moved([start, 1.0, 20.0]);
            assert!((x.hypot(y) - 16.0).abs() < 1.0, "{start}: {x} {y}");
        }
    }

    #[test]
    fn a_wide_vein_stays_under_the_skin_and_a_deep_stretch_stays_where_it_is() {
        let limb = limb();
        let points: Vec<[f64; 3]> = (0..38).map(|k| [9.0, 0.0, 1.0 + k as f64]).collect();
        let wide = limb
            .seated(&points, &[3.0; 38], None)
            .moved([9.0, 0.0, 20.0]);
        assert!(20.0 - wide[0] - 3.0 > 1.0, "{wide:?}");
        let deep = limb.seated(&points, &[1.0; 38], Some(-30.0));
        assert_eq!(deep.moved([9.0, 0.0, 20.0]), [9.0, 0.0, 20.0]);
    }
}
