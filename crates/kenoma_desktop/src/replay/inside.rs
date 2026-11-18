//! The stress inside the bodies (stress file version 3, round P17): each
//! body's lattice, frame by frame, with the recovered stress at its nodes
//! and the raw stress of each brick, and how a point of a cut face finds its
//! value.
//!
//! A point on a cut face lies inside the body's surface, so inside one of
//! the lattice's bricks in the frame's deformed shape (the surface is
//! embedded in the bricks). The brick is found among those whose bounding
//! box holds the point, on a grid of the frame's boxes, and the point's
//! place in it by Newton's method on the trilinear map. There the recovered
//! value is the trilinear blend of the brick's corner values, the raw value
//! the brick's own: the two the player shows side by side.

use biomech_arm::tissue_stress::StressRecording;
use glam::{DMat3, DVec3, UVec3, Vec3};

/// Which value a cut face shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Inside {
    /// The recovered stress at the nodes, blended trilinearly.
    #[default]
    Recovered,
    /// Each brick's own value, constant over the brick.
    Raw,
}

impl Inside {
    pub const ALL: [(Self, &'static str); 2] = [
        (Self::Recovered, "recovered (at the nodes, blended)"),
        (Self::Raw, "raw (each brick's own)"),
    ];
}

/// One body's lattice in one frame.
#[derive(Debug)]
struct BodyFrame {
    positions: Vec<[f32; 3]>,
    /// `nodal[channel][node]`, pascals.
    nodal: Vec<Vec<f32>>,
    /// `raw[channel][brick]`, pascals.
    raw: Vec<Vec<f32>>,
}

/// The lattice stress of a run.
#[derive(Debug)]
pub struct VolumeTrack {
    /// The keys of the volume channels (the first channels of the surface).
    pub channels: Vec<String>,
    /// How the nodal and the raw values were made, in a sentence each.
    pub nodal: String,
    pub raw: String,
    bricks: Vec<Vec<[u32; 8]>>,
    /// `frames[frame][body]`.
    frames: Vec<Vec<BodyFrame>>,
}

impl VolumeTrack {
    /// The lattice of `file`, or `None` when it has none (versions 1 and 2).
    pub fn of(file: &StressRecording) -> Option<Self> {
        let header = file.header.volume.as_ref()?;
        let lattices = file.lattices.as_ref()?;
        let frames = file
            .frames
            .iter()
            .map(|frame| {
                frame
                    .iter()
                    .map(|body| {
                        let volume = body.volume.as_ref();
                        let floats = |list: &[Vec<f64>]| -> Vec<Vec<f32>> {
                            list.iter()
                                .map(|values| values.iter().map(|&v| v as f32).collect())
                                .collect()
                        };
                        BodyFrame {
                            positions: volume.map_or_else(Vec::new, |v| {
                                v.positions.iter().map(|p| p.map(|x| x as f32)).collect()
                            }),
                            nodal: volume.map_or_else(Vec::new, |v| floats(&v.nodal)),
                            raw: volume.map_or_else(Vec::new, |v| floats(&v.raw)),
                        }
                    })
                    .collect()
            })
            .collect();
        Some(Self {
            channels: header.channels.clone(),
            nodal: header.nodal.clone(),
            raw: header.raw.clone(),
            bricks: lattices.iter().map(|l| l.bricks.clone()).collect(),
            frames,
        })
    }

    /// The volume channel of the surface channel `key`, if it has one (the
    /// contact pressures have none).
    pub fn channel_of(&self, key: &str) -> Option<usize> {
        self.channels.iter().position(|c| c == key)
    }

    /// The finder of points in `body`'s bricks in `frame`.
    pub fn locator(&self, frame: usize, body: usize) -> Option<Locator<'_>> {
        let data = self.frames.get(frame)?.get(body)?;
        let bricks = self.bricks.get(body)?;
        if data.positions.is_empty() || bricks.is_empty() {
            return None;
        }
        Some(Locator::new(&data.positions, bricks, data))
    }
}

/// Edge of the grid of brick boxes, in metres.
const GRID: f32 = 0.008;

/// Most grid cells along an axis.
const MOST_CELLS: u32 = 512;

/// Where points lie among one body's bricks in one frame.
pub struct Locator<'a> {
    positions: &'a [[f32; 3]],
    bricks: &'a [[u32; 8]],
    data: &'a BodyFrame,
    low: Vec3,
    cells: UVec3,
    /// The bricks whose box meets each grid cell.
    grid: Vec<Vec<u32>>,
}

/// A point's place in a brick: the brick and its local coordinates (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub brick: usize,
    pub local: DVec3,
}

/// The box of `points`: its lowest and highest corner.
fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(low, high), p| (low.min(p), high.max(p)),
    )
}

impl<'a> Locator<'a> {
    fn new(positions: &'a [[f32; 3]], bricks: &'a [[u32; 8]], data: &'a BodyFrame) -> Self {
        let (low, high) = bounds(positions.iter().map(|p| Vec3::from_array(*p)));
        let cells =
            (((high - low) / GRID).floor().as_uvec3() + UVec3::ONE).min(UVec3::splat(MOST_CELLS));
        let mut grid = vec![Vec::new(); (cells.x * cells.y * cells.z) as usize];
        let cell_of = |p: Vec3| -> UVec3 {
            ((p - low) / GRID)
                .floor()
                .max(Vec3::ZERO)
                .as_uvec3()
                .min(cells - UVec3::ONE)
        };
        for (index, brick) in bricks.iter().enumerate() {
            let corners = brick
                .iter()
                .filter_map(|&node| positions.get(node as usize))
                .map(|p| Vec3::from_array(*p));
            let (lo, hi) = bounds(corners);
            let (from, to) = (cell_of(lo), cell_of(hi));
            for k in from.z..=to.z {
                for j in from.y..=to.y {
                    for i in from.x..=to.x {
                        if let Some(list) = grid.get_mut(((k * cells.y + j) * cells.x + i) as usize)
                        {
                            list.push(index as u32);
                        }
                    }
                }
            }
        }
        Self {
            positions,
            bricks,
            data,
            low,
            cells,
            grid,
        }
    }

    fn corners(&self, brick: usize) -> Option<[DVec3; 8]> {
        let nodes = self.bricks.get(brick)?;
        let mut out = [DVec3::ZERO; 8];
        for (slot, &node) in out.iter_mut().zip(nodes) {
            *slot = Vec3::from_array(*self.positions.get(node as usize)?).as_dvec3();
        }
        Some(out)
    }

    /// The brick that holds `point` and the point's place in it; `None`
    /// when no brick does (within a hundredth of a brick).
    pub fn find(&self, point: [f32; 3]) -> Option<Place> {
        let point = Vec3::from_array(point);
        let cell = ((point - self.low) / GRID).floor();
        if cell.min_element() < 0.0 {
            return None;
        }
        let cell = cell.as_uvec3();
        if cell.cmpge(self.cells).any() {
            return None;
        }
        let candidates = self
            .grid
            .get(((cell.z * self.cells.y + cell.y) * self.cells.x + cell.x) as usize)?;
        let target = point.as_dvec3();
        let mut best: Option<(f64, Place)> = None;
        for &brick in candidates {
            let brick = brick as usize;
            let Some(corners) = self.corners(brick) else {
                continue;
            };
            let Some(local) = inverse_trilinear(&corners, target) else {
                continue;
            };
            // How far outside the unit cube the place lies (0 inside).
            let outside = (-local)
                .max(local - DVec3::ONE)
                .max(DVec3::ZERO)
                .max_element();
            if best.as_ref().is_none_or(|(b, _)| outside < *b) {
                best = Some((outside, Place { brick, local }));
            }
            if outside == 0.0 {
                break;
            }
        }
        best.filter(|(outside, _)| *outside < 0.01)
            .map(|(_, place)| Place {
                local: place.local.clamp(DVec3::ZERO, DVec3::ONE),
                ..place
            })
    }

    /// The value of volume channel `channel` at `place`, as `inside` shows
    /// it, in pascals.
    pub fn value(&self, place: Place, channel: usize, inside: Inside) -> Option<f32> {
        match inside {
            Inside::Raw => self.data.raw.get(channel)?.get(place.brick).copied(),
            Inside::Recovered => {
                let values = self.data.nodal.get(channel)?;
                let nodes = self.bricks.get(place.brick)?;
                let mut sum = 0.0;
                for (&node, w) in nodes.iter().zip(trilinear(place.local)) {
                    sum += f64::from(*values.get(node as usize)?) * w;
                }
                Some(sum as f32)
            }
        }
    }
}

/// Along axis `axis` of corner `corner` (numbered by its bits, x then y
/// then z, as the lattice numbers corners): `u` when the bit is set, `1 − u`
/// otherwise.
fn along(corner: usize, axis: u32, u: f64) -> f64 {
    if (corner >> axis) & 1 == 1 {
        u
    } else {
        1.0 - u
    }
}

/// Trilinear weights at `local`, ordered by the bits of the corner number.
fn trilinear(local: DVec3) -> [f64; 8] {
    std::array::from_fn(|corner| {
        along(corner, 0, local.x) * along(corner, 1, local.y) * along(corner, 2, local.z)
    })
}

/// The derivatives of the trilinear weights at `local` along x, y and z.
fn trilinear_gradients(local: DVec3) -> [DVec3; 8] {
    std::array::from_fn(|corner| {
        let sign = |axis: u32| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
        let (x, y, z) = (
            along(corner, 0, local.x),
            along(corner, 1, local.y),
            along(corner, 2, local.z),
        );
        DVec3::new(sign(0) * y * z, x * sign(1) * z, x * y * sign(2))
    })
}

/// The local coordinates of `target` in the trilinear brick `corners`, by
/// Newton's method from the brick's centre; `None` when it does not
/// converge (a badly distorted brick).
fn inverse_trilinear(corners: &[DVec3; 8], target: DVec3) -> Option<DVec3> {
    let mut u = DVec3::splat(0.5);
    for _ in 0..20 {
        let place: DVec3 = corners.iter().zip(trilinear(u)).map(|(c, w)| *c * w).sum();
        // The Jacobian dx/du, column by column.
        let gradients = trilinear_gradients(u);
        let column = |pick: fn(DVec3) -> f64| -> DVec3 {
            corners
                .iter()
                .zip(&gradients)
                .map(|(c, g)| *c * pick(*g))
                .sum()
        };
        let jacobian = DMat3::from_cols(column(|g| g.x), column(|g| g.y), column(|g| g.z));
        let det = jacobian.determinant();
        if !(det.is_finite() && det.abs() > 1e-30) {
            return None;
        }
        let step = jacobian.inverse() * (target - place);
        u += step;
        if !u.is_finite() || u.abs().max_element() > 10.0 {
            return None;
        }
        if step.abs().max_element() < 1e-9 {
            return Some(u);
        }
    }
    Some(u)
}

/// The triangles `triangles` of `positions` split in four, again and again,
/// until no edge is longer than `edge` (at most `levels` times): a cut face
/// with points inside it to carry values, not only on its outline.
pub fn subdivide(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    edge: f32,
    levels: usize,
) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let mut points: Vec<Vec3> = positions.iter().map(|p| Vec3::from_array(*p)).collect();
    let mut list = triangles.to_vec();
    let at = |points: &[Vec3], index: u32| points.get(index as usize).copied();
    for _ in 0..levels {
        let long = list.iter().any(|&[a, b, c]| {
            [(a, b), (b, c), (c, a)].iter().any(|&(p, q)| {
                at(&points, p)
                    .zip(at(&points, q))
                    .is_some_and(|(p, q)| p.distance(q) > edge)
            })
        });
        if !long {
            break;
        }
        let mut middles = std::collections::HashMap::new();
        let mut middle = |a: u32, b: u32, points: &mut Vec<Vec3>| -> u32 {
            let key = (a.min(b), a.max(b));
            *middles.entry(key).or_insert_with(|| {
                let mid = at(points, a)
                    .zip(at(points, b))
                    .map_or(Vec3::NAN, |(p, q)| 0.5 * (p + q));
                points.push(mid);
                (points.len() - 1) as u32
            })
        };
        let mut next = Vec::with_capacity(4 * list.len());
        for [a, b, c] in list {
            let ab = middle(a, b, &mut points);
            let bc = middle(b, c, &mut points);
            let ca = middle(c, a, &mut points);
            next.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
        list = next;
    }
    (points.iter().map(Vec3::to_array).collect(), list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> BodyFrame {
        // Two bricks along x (12 nodes), sheared a little.
        let positions: Vec<[f32; 3]> = (0..12)
            .map(|n| {
                let (i, j, k) = (n % 3, (n / 3) % 2, n / 6);
                [
                    0.008 * i as f32 + 0.001 * j as f32,
                    0.008 * j as f32,
                    0.008 * k as f32,
                ]
            })
            .collect();
        BodyFrame {
            // A field linear in x: 1000 Pa per mm.
            nodal: vec![positions.iter().map(|p| 1.0e6 * p[0]).collect()],
            raw: vec![vec![-1.0, 2.0]],
            positions,
        }
    }

    #[test]
    fn a_point_finds_its_brick_and_its_value() {
        let data = frame();
        let bricks = [[0, 1, 3, 4, 6, 7, 9, 10], [1, 2, 4, 5, 7, 8, 10, 11]];
        let locator = Locator::new(&data.positions, &bricks, &data);
        let point = [0.0125_f32, 0.004, 0.003];
        let Some(place) = locator.find(point) else {
            panic!("the point is in the second brick");
        };
        assert_eq!(place.brick, 1);
        // Recovered: the linear field exactly; raw: the brick's own.
        let recovered = locator.value(place, 0, Inside::Recovered);
        assert!(
            recovered.is_some_and(|v| (v - 12_500.0).abs() < 1.0),
            "{recovered:?}"
        );
        assert_eq!(locator.value(place, 0, Inside::Raw), Some(2.0));
        assert_eq!(locator.find([0.1, 0.0, 0.0]), None);
    }

    #[test]
    fn subdividing_keeps_the_face_and_shortens_its_edges() {
        let positions = [[0.0, 0.0, 0.0], [0.02, 0.0, 0.0], [0.0, 0.02, 0.0]];
        let (points, triangles) = subdivide(&positions, &[[0, 1, 2]], 0.006, 6);
        assert_eq!(triangles.len(), 64);
        let point = |i: u32| Vec3::from_array(points.get(i as usize).copied().unwrap_or_default());
        let area = |&[a, b, c]: &[u32; 3]| {
            let (a, b, c) = (point(a), point(b), point(c));
            0.5 * (b - a).cross(c - a).z
        };
        let total: f32 = triangles.iter().map(area).sum();
        assert!((total - 2.0e-4).abs() < 1e-9, "{total}");
    }
}
