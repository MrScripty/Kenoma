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

/// Where points lie among one body's bricks in one frame.
pub struct Locator<'a> {
    positions: &'a [[f32; 3]],
    bricks: &'a [[u32; 8]],
    data: &'a BodyFrame,
    low: [f32; 3],
    cells: [usize; 3],
    /// The bricks whose box meets each grid cell.
    grid: Vec<Vec<u32>>,
}

/// A point's place in a brick: the brick and its local coordinates (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub brick: usize,
    pub local: [f64; 3],
}

impl<'a> Locator<'a> {
    fn new(positions: &'a [[f32; 3]], bricks: &'a [[u32; 8]], data: &'a BodyFrame) -> Self {
        let mut low = [f32::INFINITY; 3];
        let mut high = [f32::NEG_INFINITY; 3];
        for p in positions {
            for a in 0..3 {
                low[a] = low[a].min(p[a]);
                high[a] = high[a].max(p[a]);
            }
        }
        let cells =
            std::array::from_fn(|a| (((high[a] - low[a]) / GRID).floor() as usize + 1).min(512));
        let mut grid = vec![Vec::new(); cells[0] * cells[1] * cells[2]];
        for (index, brick) in bricks.iter().enumerate() {
            let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
            for &node in brick {
                let Some(p) = positions.get(node as usize) else {
                    continue;
                };
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
            let cell = |v: f32, a: usize| {
                (((v - low[a]) / GRID).floor().max(0.0) as usize).min(cells[a] - 1)
            };
            for i in cell(lo[0], 0)..=cell(hi[0], 0) {
                for j in cell(lo[1], 1)..=cell(hi[1], 1) {
                    for k in cell(lo[2], 2)..=cell(hi[2], 2) {
                        grid[(k * cells[1] + j) * cells[0] + i].push(index as u32);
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

    fn corners(&self, brick: usize) -> Option<[[f64; 3]; 8]> {
        let nodes = self.bricks.get(brick)?;
        let mut out = [[0.0; 3]; 8];
        for (slot, &node) in out.iter_mut().zip(nodes) {
            *slot = self.positions.get(node as usize)?.map(f64::from);
        }
        Some(out)
    }

    /// The brick that holds `point` and the point's place in it; `None`
    /// when no brick does (within a hundredth of a brick).
    pub fn find(&self, point: [f32; 3]) -> Option<Place> {
        let cell: [usize; 3] =
            std::array::from_fn(|a| ((point[a] - self.low[a]) / GRID).floor().max(0.0) as usize);
        if (0..3).any(|a| cell[a] >= self.cells[a]) {
            return None;
        }
        let candidates = &self.grid[(cell[2] * self.cells[1] + cell[1]) * self.cells[0] + cell[0]];
        let target = point.map(f64::from);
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
            let outside = local
                .iter()
                .map(|&u| (-u).max(u - 1.0).max(0.0))
                .fold(0.0, f64::max);
            if best.as_ref().is_none_or(|(b, _)| outside < *b) {
                best = Some((outside, Place { brick, local }));
            }
            if outside == 0.0 {
                break;
            }
        }
        best.filter(|(outside, _)| *outside < 0.01)
            .map(|(_, mut place)| {
                place.local = place.local.map(|u| u.clamp(0.0, 1.0));
                place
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
                let weights = trilinear(place.local);
                let mut sum = 0.0;
                for (&node, w) in nodes.iter().zip(weights) {
                    sum += f64::from(*values.get(node as usize)?) * w;
                }
                Some(sum as f32)
            }
        }
    }
}

/// Trilinear weights at `local`, ordered by the bits of the corner number
/// (x, then y, then z), as the lattice numbers corners.
fn trilinear(local: [f64; 3]) -> [f64; 8] {
    std::array::from_fn(|corner| {
        (0..3)
            .map(|a| {
                if (corner >> a) & 1 == 1 {
                    local[a]
                } else {
                    1.0 - local[a]
                }
            })
            .product()
    })
}

/// The local coordinates of `target` in the trilinear brick `corners`, by
/// Newton's method from the brick's centre; `None` when it does not
/// converge (a badly distorted brick).
fn inverse_trilinear(corners: &[[f64; 3]; 8], target: [f64; 3]) -> Option<[f64; 3]> {
    let mut u = [0.5; 3];
    for _ in 0..20 {
        let w = trilinear(u);
        let mut x = [0.0; 3];
        for (c, weight) in corners.iter().zip(w) {
            for a in 0..3 {
                x[a] += c[a] * weight;
            }
        }
        let r: [f64; 3] = std::array::from_fn(|a| target[a] - x[a]);
        // The Jacobian dx/du.
        let mut j = [[0.0; 3]; 3];
        for (corner, c) in corners.iter().enumerate() {
            for d in 0..3 {
                let mut dw = 1.0;
                for a in 0..3 {
                    let bit = (corner >> a) & 1 == 1;
                    dw *= if a == d {
                        if bit {
                            1.0
                        } else {
                            -1.0
                        }
                    } else if bit {
                        u[a]
                    } else {
                        1.0 - u[a]
                    };
                }
                for (row, value) in j.iter_mut().zip(c) {
                    row[d] += value * dw;
                }
            }
        }
        let du = solve3(&j, r)?;
        for a in 0..3 {
            u[a] += du[a];
        }
        if du.iter().map(|v| v.abs()).fold(0.0, f64::max) < 1e-9 {
            return Some(u);
        }
        if u.iter().any(|v| !v.is_finite() || v.abs() > 10.0) {
            return None;
        }
    }
    Some(u)
}

/// `m x = b` by Cramer's rule; `None` for a singular `m`.
fn solve3(m: &[[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let det = |m: &[[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let d = det(m);
    if d.abs() < 1e-30 || !d.is_finite() {
        return None;
    }
    Some(std::array::from_fn(|column| {
        let mut replaced = *m;
        for (row, value) in replaced.iter_mut().zip(b) {
            row[column] = value;
        }
        det(&replaced) / d
    }))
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
    let mut points = positions.to_vec();
    let mut list = triangles.to_vec();
    let length = |a: [f32; 3], b: [f32; 3]| {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    for _ in 0..levels {
        let long = list.iter().any(|t| {
            (0..3).any(|k| length(points[t[k] as usize], points[t[(k + 1) % 3] as usize]) > edge)
        });
        if !long {
            break;
        }
        let mut middles = std::collections::HashMap::new();
        let mut middle = |a: u32, b: u32, points: &mut Vec<[f32; 3]>| -> u32 {
            let key = (a.min(b), a.max(b));
            *middles.entry(key).or_insert_with(|| {
                let (p, q) = (points[a as usize], points[b as usize]);
                points.push(std::array::from_fn(|k| 0.5 * (p[k] + q[k])));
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
    (points, list)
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
        let area = |t: &[u32; 3]| {
            let (a, b, c) = (
                points[t[0] as usize],
                points[t[1] as usize],
                points[t[2] as usize],
            );
            0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
        };
        let total: f32 = triangles.iter().map(area).sum();
        assert!((total - 2.0e-4).abs() < 1e-9, "{total}");
    }
}
