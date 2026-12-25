//! Seating the superficial veins in the fat under the skin.
//!
//! The atlas draws these veins on a body of its own, without skin. Laid
//! under the skin this project builds, a stretch of one may stand outside it
//! and another run through muscle or bone. In 32 dissected limbs the main
//! superficial veins ran in the loose tissue between the superficial and the
//! deep fascia (`tourani2014`), which is the foot of the fat under the skin;
//! so each is moved straight in or out, across the limb, until it rests on
//! the deep fascia. The atlas draws them round; in a resting arm they are
//! flattened (`mukai2020`), so each is pressed flat along the way in and
//! widened across it, its section's area unchanged. Its course round and
//! along the limb and its calibre stay the atlas's. No measured depth goes
//! in, so that the depths measured on living people can check what comes
//! out.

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

/// A vein's centreline, the shift of each of its points, mm, and how it is
/// flattened there, in the atlas's frame.
#[derive(Debug, Clone)]
pub struct Seated {
    points: Vec<[f64; 3]>,
    presses: Vec<Press>,
}

/// What is done to a vein at one place of its centreline.
#[derive(Debug, Clone, Copy)]
struct Press {
    shift: [f64; 3],
    /// The way in from the skin, across the limb, of length one.
    inwards: [f64; 2],
    /// What the vein's thickness along `inwards` is multiplied by; its width
    /// is divided by the same.
    thinner: f64,
}

impl Press {
    /// Part `t` of the way from `self` to `other`.
    fn towards(&self, other: &Self, t: f64) -> Self {
        let mix = |a: f64, b: f64| a + t * (b - a);
        Self {
            shift: std::array::from_fn(|a| mix(self.shift[a], other.shift[a])),
            inwards: std::array::from_fn(|a| mix(self.inwards[a], other.inwards[a])),
            thinner: mix(self.thinner, other.thinner),
        }
    }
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

    /// Whether `p` lies under the skin and the fat.
    pub fn under(&self, p: [f64; 3]) -> bool {
        self.at(p[0], p[1], p[2]) == Layer::Under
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

    /// Where the middle of a vein at `p` belongs that reaches `half` of its
    /// thickness in and out: resting on the foot of the fat, or, where the
    /// fat is thinner than the vein, just under the skin. With it, the way in.
    fn seat(&self, p: [f64; 3], half: f64) -> Option<([f64; 3], [f64; 2])> {
        let (skin, inwards) = self.skin(p)?;
        let at = |depth: f64| {
            let place = [skin[0] + depth * inwards[0], skin[1] + depth * inwards[1]];
            self.at(place[0], place[1], p[2])
        };
        let depths = || (0..=(FARTHEST / STEP) as usize).map(|k| k as f64 * STEP);
        let top = depths().find(|d| at(*d) == Layer::Fat)?;
        let foot = depths().find(|d| *d > top && at(*d) != Layer::Fat)?;
        let depth = (foot - half).max(top + half);
        let place = [
            skin[0] + depth * inwards[0],
            skin[1] + depth * inwards[1],
            p[2],
        ];
        Some((place, inwards))
    }

    /// Seats the vein with the centreline `points` and `radii` in the fat
    /// wherever it lies below the height `below` (mm; `None` for all of it),
    /// `flatness` its thickness as a share of its width there.
    pub fn seated(
        &self,
        points: &[[f64; 3]],
        radii: &[f64],
        flatness: f64,
        below: Option<f64>,
    ) -> Seated {
        // Thinner by this and wider by as much, a circle becomes an ellipse
        // of the flatness asked for and the same area.
        let thinner = flatness.sqrt();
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
        let mut ways = vec![[0.0; 2]; points.len()];
        for _ in 0..ROUNDS {
            let raw: Vec<([f64; 3], [f64; 2])> = places
                .iter()
                .zip(radii)
                .zip(&shares)
                .map(|((p, radius), share)| {
                    let half = thinner * radius;
                    let seat = (*share > 0.0).then(|| self.seat(*p, half)).flatten();
                    seat.map_or(([0.0; 3], [0.0; 2]), |(to, inwards)| {
                        (std::array::from_fn(|axis| to[axis] - p[axis]), inwards)
                    })
                })
                .collect();
            for ((place, way), here) in places.iter_mut().zip(&mut ways).zip(&along) {
                let (mut sum, mut whole) = ([0.0; 3], 0.0);
                *way = [0.0; 2];
                for (there, (shift, inwards)) in along.iter().zip(&raw) {
                    let near = (-0.5 * ((there - here) / EVEN).powi(2)).exp();
                    if near > 1e-3 {
                        whole += near;
                        for axis in 0..3 {
                            sum[axis] += near * shift[axis];
                        }
                        way[0] += near * inwards[0];
                        way[1] += near * inwards[1];
                    }
                }
                for axis in 0..3 {
                    place[axis] += sum[axis] / whole;
                }
            }
        }
        let presses = places.iter().zip(points).zip(&ways).zip(&shares);
        let presses = presses.map(|(((to, from), way), share)| {
            let length = way[0].hypot(way[1]);
            // Where no way in was found, the vein is not flattened.
            let share = if length > 0.0 { *share } else { 0.0 };
            Press {
                shift: std::array::from_fn(|a| share * (to[a] - from[a])),
                inwards: way.map(|x| if length > 0.0 { x / length } else { 0.0 }),
                thinner: 1.0 + share * (thinner - 1.0),
            }
        });
        Seated {
            presses: presses.collect(),
            points: points.to_vec(),
        }
    }
}

impl Seated {
    /// Where a point of the vein's wall goes: with the nearest place on its
    /// centreline, and nearer to it or further from it as the vein is
    /// flattened there.
    pub fn moved(&self, p: [f64; 3]) -> [f64; 3] {
        let mut best = (f64::INFINITY, p);
        for (ends, presses) in self.points.windows(2).zip(self.presses.windows(2)) {
            let along: [f64; 3] = std::array::from_fn(|a| ends[1][a] - ends[0][a]);
            let length: f64 = along.iter().map(|x| x * x).sum();
            let reach: f64 = (0..3).map(|a| (p[a] - ends[0][a]) * along[a]).sum();
            let t = if length > 0.0 {
                (reach / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let off: [f64; 3] = std::array::from_fn(|a| p[a] - ends[0][a] - t * along[a]);
            let square = dot(off, off);
            if square < best.0 {
                let press = presses[0].towards(&presses[1], t);
                let flat = flattened(off, along, &press);
                best = (
                    square,
                    std::array::from_fn(|a| p[a] - off[a] + flat[a] + press.shift[a]),
                );
            }
        }
        best.1
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The offset `off` from a centreline running `along`, flattened by `press`
/// square to the centreline.
fn flattened(off: [f64; 3], along: [f64; 3], press: &Press) -> [f64; 3] {
    let inwards = [press.inwards[0], press.inwards[1], 0.0];
    let lean = dot(inwards, along) / dot(along, along).max(f64::MIN_POSITIVE);
    let square: [f64; 3] = std::array::from_fn(|a| inwards[a] - lean * along[a]);
    let length = dot(square, square).sqrt();
    // A vein running straight in has no thickness along the way in.
    if length < 1e-6 {
        return off;
    }
    let inwards = square.map(|x| x / length);
    let run = along.map(|x| x / dot(along, along).sqrt());
    let across = [
        run[1] * inwards[2] - run[2] * inwards[1],
        run[2] * inwards[0] - run[0] * inwards[2],
        run[0] * inwards[1] - run[1] * inwards[0],
    ];
    let (deep, wide) = (dot(off, inwards), dot(off, across));
    std::array::from_fn(|a| {
        off[a]
            + deep * (press.thinner - 1.0) * inwards[a]
            + wide * (1.0 / press.thinner - 1.0) * across[a]
    })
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
    fn a_vein_outside_the_skin_and_one_in_the_muscle_both_go_to_the_foot_of_the_fat() {
        let limb = limb();
        for start in [22.0, 9.0, 17.0] {
            let points: Vec<[f64; 3]> = (0..38).map(|k| [start, 1.0, 1.0 + k as f64]).collect();
            let seated = limb.seated(&points, &[1.0; 38], 1.0, None);
            let [x, y, _] = seated.moved([start, 1.0, 20.0]);
            assert!((x.hypot(y) - 15.0).abs() < 0.6, "{start}: {x} {y}");
        }
    }

    #[test]
    fn a_flattened_vein_is_thin_towards_the_skin_and_keeps_its_area() {
        let limb = limb();
        let points: Vec<[f64; 3]> = (0..38).map(|k| [15.0, 0.0, 1.0 + k as f64]).collect();
        let seated = limb.seated(&points, &[1.5; 38], 0.5, None);
        let span = |a: [f64; 3], b: [f64; 3]| {
            let (a, b) = (seated.moved(a), seated.moved(b));
            (a[0] - b[0]).hypot(a[1] - b[1])
        };
        let thick = span([16.5, 0.0, 20.0], [13.5, 0.0, 20.0]);
        let wide = span([15.0, 1.5, 20.0], [15.0, -1.5, 20.0]);
        assert!((thick / wide - 0.5).abs() < 0.02, "{thick} by {wide}");
        assert!((thick * wide - 9.0).abs() < 0.1, "{thick} by {wide}");
    }

    #[test]
    fn a_wide_vein_stays_under_the_skin_and_a_deep_stretch_stays_where_it_is() {
        let limb = limb();
        let points: Vec<[f64; 3]> = (0..38).map(|k| [9.0, 0.0, 1.0 + k as f64]).collect();
        let wide = limb
            .seated(&points, &[3.0; 38], 1.0, None)
            .moved([9.0, 0.0, 20.0]);
        assert!(20.0 - wide[0] - 3.0 > 1.0, "{wide:?}");
        let deep = limb.seated(&points, &[1.0; 38], 0.5, Some(-30.0));
        assert_eq!(deep.moved([9.0, 0.0, 20.0]), [9.0, 0.0, 20.0]);
    }
}
