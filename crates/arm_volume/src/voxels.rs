//! The labelled volume itself (`models/arm/volume/arm-voxels.json`): one
//! label for every 1 mm voxel, and smooth closed surfaces drawn from it.
//!
//! `arm-surfaces.json` holds only what the tissue builder reads: surfaces on
//! 2 mm cells, a cell going to the label with most of its voxels. A layer
//! thinner than a cell, as the skin and the deep fascia are, loses that vote
//! in patches and comes out full of holes. Here a layer is drawn instead as
//! what lies between two surfaces, one round everything up to its outer side
//! and one round everything up to its inner side ([`VoxelFile::between`]).
//! Each is a level of a share (how much of the space round a point is
//! inside), and the larger region's share is nowhere the smaller, so the two
//! keep their order and the layer is whole however thin it is.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::sources::atlas_to_world;
use crate::{file, Built, VolumeError};

pub const SCHEMA: u32 = 1;

/// Voxels along a side of the cells the surfaces are drawn on.
const FACTOR: usize = 2;
/// Standard deviation of the Gaussian the shares are averaged with, cells.
/// It takes off the steps of the voxels.
const SPREAD: f32 = 1.0;
/// How far the average reaches, cells; the rest of the Gaussian is 0.3 %.
const REACH: usize = 3;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct VoxelFile {
    pub schema: u32,
    pub frame: String,
    pub licence: String,
    /// The file of rules it was built by.
    pub rules: String,
    /// Lowest corner of the first voxel, mm.
    pub origin_mm: [f64; 3],
    pub voxel_mm: f64,
    pub size: [usize; 3],
    /// A voxel's label is an index into this list.
    pub labels: Vec<VoxelLabel>,
    /// The voxels, x fastest, then y, then z, as runs: a label, then how many
    /// voxels in a row carry it.
    pub runs: Vec<usize>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct VoxelLabel {
    pub name: String,
    pub kind: String,
    pub tissue: String,
    pub source: String,
}

/// A closed surface: vertices in the model's world frame (metres), and
/// triangles that face outwards.
pub type Surface = (Vec<[f64; 3]>, Vec<[u32; 3]>);

pub fn write(built: &Built) -> Result<String, VolumeError> {
    let volume = &built.volume;
    let file = VoxelFile {
        schema: SCHEMA,
        frame: "the atlas's, in mm: x to the subject's left, y back, z up".into(),
        licence: file::ATTRIBUTION.into(),
        rules: crate::RULES.into(),
        origin_mm: volume.grid.origin,
        voxel_mm: volume.grid.h,
        size: volume.grid.n,
        labels: volume
            .table
            .iter()
            .map(|label| VoxelLabel {
                name: label.name.clone(),
                kind: label.kind.name().into(),
                tissue: label.tissue.clone(),
                source: label.source.clone(),
            })
            .collect(),
        runs: volume
            .labels
            .chunk_by(|a, b| a == b)
            .flat_map(|run| [usize::from(run[0]), run.len()])
            .collect(),
    };
    let mut text = serde_json::to_string(&file)
        .map_err(|error| VolumeError::Input(format!("the voxel file: {error}")))?;
    text.push('\n');
    Ok(text)
}

/// The share of the space round each cell's centre that a region fills.
struct Shares {
    size: [usize; 3],
    values: Vec<f32>,
}

impl Shares {
    fn index(&self, at: [usize; 3]) -> usize {
        at[0] + self.size[0] * (at[1] + self.size[1] * at[2])
    }

    /// Averages with the neighbours along one axis.
    fn blur(&mut self, axis: usize) {
        let mut weights = [0.0_f32; REACH + 1];
        for (k, weight) in weights.iter_mut().enumerate() {
            *weight = (-0.5 * (k as f32 / SPREAD).powi(2)).exp();
        }
        let sum = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
        let step = [1, self.size[0], self.size[0] * self.size[1]][axis];
        let length = self.size[axis];
        let mut line = vec![0.0_f32; length + 2 * REACH];
        for start in 0..self.values.len() {
            if !(start / step).is_multiple_of(length) {
                continue;
            }
            let mut any = false;
            for k in 0..length {
                line[k + REACH] = self.values[start + k * step];
                any |= line[k + REACH] > 0.0;
            }
            if !any {
                continue;
            }
            for k in 0..length {
                let at = k + REACH;
                let mut total = weights[0] * line[at];
                for (d, weight) in weights.iter().enumerate().skip(1) {
                    total += weight * (line[at - d] + line[at + d]);
                }
                self.values[start + k * step] = total / sum;
            }
        }
    }
}

/// A vertex of a drawn surface: the cell it lies in, and where.
type Corner = (usize, [u32; 3]);

/// The six faces of a cell, each by its four corners in order round it. A
/// corner's number has a bit for each axis along which it is the farther.
const FACES: [[usize; 4]; 6] = [
    [0, 2, 6, 4],
    [1, 3, 7, 5],
    [0, 1, 5, 4],
    [2, 3, 7, 6],
    [0, 1, 3, 2],
    [4, 5, 7, 6],
];

/// A cell's edge between two of its corners: three numbers for each nearer
/// corner, one for each axis.
fn edge_between(a: usize, b: usize) -> usize {
    a.min(b) * 3 + (a ^ b).trailing_zeros() as usize
}

/// Where the surface passes through a cell whose corners have the shares
/// `values` (less one half): for each edge it crosses, the middle of the
/// sheet that crosses it there. Two sheets may pass through one cell, and
/// each has a middle of its own, or they would be joined along an edge.
fn sheets(values: &[f32; 8]) -> [Option<[f32; 3]>; 24] {
    let inside = values.map(|v| v > 0.0);
    // Crossings on a face belong to one sheet when a line on the face joins
    // them. Where a face has four, each inside corner is cut off alone; the
    // cell across the face sees the same corners and does the same.
    let mut sheet: [usize; 24] = std::array::from_fn(|edge| edge);
    for face in FACES {
        let crossed = |n: usize| inside[face[n]] != inside[face[(n + 1) % 4]];
        let edge = |n: usize| edge_between(face[n % 4], face[(n + 1) % 4]);
        let found: Vec<usize> = (0..4).filter(|n| crossed(*n)).collect();
        let pairs: Vec<[usize; 2]> = match found.as_slice() {
            &[a, b] => vec![[edge(a), edge(b)]],
            [_, _, _, _] => (0..4)
                .filter(|n| inside[face[*n]])
                .map(|n| [edge(n + 3), edge(n)])
                .collect(),
            _ => Vec::new(),
        };
        for [a, b] in pairs {
            let (from, to) = (sheet[a], sheet[b]);
            for member in &mut sheet {
                if *member == from {
                    *member = to;
                }
            }
        }
    }
    let mut middle = [[0.0_f32; 4]; 24];
    let crossing = |edge: usize| {
        let (from, axis) = (edge / 3, edge % 3);
        let to = from | 1 << axis;
        (to != from && inside[from] != inside[to]).then(|| {
            let along = values[from] / (values[from] - values[to]);
            let place = |side: usize| (from >> side & 1) as f32;
            std::array::from_fn::<f32, 3, _>(|k| if k == axis { along } else { place(k) })
        })
    };
    for edge in 0..24 {
        if let Some(at) = crossing(edge) {
            let total = &mut middle[sheet[edge]];
            (0..3).for_each(|k| total[k] += at[k]);
            total[3] += 1.0;
        }
    }
    std::array::from_fn(|edge| {
        crossing(edge).map(|_| {
            let [x, y, z, count] = middle[sheet[edge]];
            [x / count, y / count, z / count]
        })
    })
}

/// The surface where the shares pass one half, as quads facing outwards:
/// surface nets, with one vertex for each sheet through each cell of eight
/// neighbouring shares. Each quad is listed under the edge it crosses.
fn level(shares: &Shares) -> Vec<(usize, [Corner; 4])> {
    let [nx, ny, nz] = shares.size;
    let value = |at: [usize; 3]| shares.values[shares.index(at)] - 0.5;
    let mut corners: HashMap<(usize, usize), Corner> = HashMap::new();
    for k in 0..nz - 1 {
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let values: [f32; 8] =
                    std::array::from_fn(|n| value([i + (n & 1), j + (n >> 1 & 1), k + (n >> 2)]));
                let inside = values.iter().filter(|v| **v > 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let cell = shares.index([i, j, k]);
                for (edge, middle) in sheets(&values).into_iter().enumerate() {
                    if let Some(middle) = middle {
                        corners.insert((cell, edge), (cell, middle.map(f32::to_bits)));
                    }
                }
            }
        }
    }
    let mut quads = Vec::new();
    for k in 1..nz - 1 {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let here = [i, j, k];
                for axis in 0..3 {
                    let mut next = here;
                    next[axis] += 1;
                    let (a, b) = (value(here) > 0.0, value(next) > 0.0);
                    if a == b {
                        continue;
                    }
                    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                    // The cell `du` and `dv` back from the edge has it at its
                    // corner as far on.
                    let cell = |du: usize, dv: usize| {
                        let mut at = here;
                        at[u] -= du;
                        at[v] -= dv;
                        let edge = (du << u | dv << v) * 3 + axis;
                        corners.get(&(shares.index(at), edge)).copied()
                    };
                    // Round the edge; reversed where it leads inwards.
                    if let [Some(p), Some(q), Some(r), Some(s)] =
                        [cell(1, 1), cell(0, 1), cell(0, 0), cell(1, 0)]
                    {
                        let quad = if a { [p, q, r, s] } else { [s, r, q, p] };
                        quads.push((shares.index(here) * 3 + axis, quad));
                    }
                }
            }
        }
    }
    quads
}

/// Parts sheets that touch along an edge, which would otherwise be shared by
/// four triangles: two of them, one from each side of the edge, are cut at
/// its middle, at a vertex of their own. Nothing moves.
fn part((vertices, triangles): &mut Surface) {
    loop {
        // Every edge from its lower vertex to its higher, whether the
        // triangle runs along it backwards, and the triangle.
        let mut along: Vec<([u32; 2], bool, usize)> = Vec::with_capacity(triangles.len() * 3);
        for (index, &[a, b, c]) in triangles.iter().enumerate() {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                along.push(([from.min(to), from.max(to)], from > to, index));
            }
        }
        along.sort_unstable();
        let shared = along
            .chunk_by(|p, q| p.0 == q.0)
            .find(|uses| uses.len() > 2);
        let Some(uses) = shared else {
            return;
        };
        let [low, high] = uses[0].0;
        let middle = vertices.len() as u32;
        let ends = [low, high].map(|end| vertices[end as usize]);
        vertices.push(std::array::from_fn(|k| (ends[0][k] + ends[1][k]) * 0.5));
        // Sorted, so the first runs forwards and the last backwards.
        for index in [uses[0].2, uses[uses.len() - 1].2] {
            let whole = triangles[index];
            triangles[index] = whole.map(|v| if v == low { middle } else { v });
            triangles.push(whole.map(|v| if v == high { middle } else { v }));
        }
    }
}

impl VoxelFile {
    pub fn from_json(text: &str) -> Result<Self, VolumeError> {
        let file: Self = serde_json::from_str(text)
            .map_err(|error| VolumeError::Input(format!("the voxel file: {error}")))?;
        let wrong = |what: String| Err(VolumeError::Input(format!("the voxel file: {what}")));
        if file.schema != SCHEMA {
            return wrong(format!("schema {}, not {SCHEMA}", file.schema));
        }
        let (runs, rest) = file.runs.as_chunks::<2>();
        if !rest.is_empty() || runs.iter().any(|run| run[0] >= file.labels.len()) {
            return wrong("a run has no length, or names no label".into());
        }
        if runs.iter().map(|run| run[1]).sum::<usize>() != file.size.iter().product::<usize>() {
            return wrong("the runs do not fill the grid".into());
        }
        Ok(file)
    }

    pub fn label(&self, name: &str) -> Option<&VoxelLabel> {
        self.labels.iter().find(|label| label.name == name)
    }

    /// The volume of the voxels that carry the label `name`, cm³.
    pub fn volume_cm3(&self, name: &str) -> f64 {
        let (runs, _) = self.runs.as_chunks::<2>();
        let voxels: usize = runs
            .iter()
            .filter(|run| self.labels[run[0]].name == name)
            .map(|run| run[1])
            .sum();
        voxels as f64 * self.voxel_mm.powi(3) * 1e-3
    }

    /// The shares of the region whose labels `belongs` picks, with room for
    /// the average to fade out on every side.
    fn shares(&self, belongs: impl Fn(&VoxelLabel) -> bool) -> Shares {
        let belongs: Vec<bool> = self.labels.iter().map(belongs).collect();
        let room = REACH + 1;
        let size = self.size.map(|n| n.div_ceil(FACTOR) + 2 * room);
        let mut shares = Shares {
            size,
            values: vec![0.0; size.iter().product()],
        };
        let one = 1.0 / (FACTOR * FACTOR * FACTOR) as f32;
        let mut start = 0;
        let (runs, _) = self.runs.as_chunks::<2>();
        for &[label, count] in runs {
            if belongs[label] {
                let [nx, ny, _] = self.size;
                let mut voxel = start;
                while voxel < start + count {
                    // As far as the run goes along this row.
                    let x = voxel % nx;
                    let length = (start + count - voxel).min(nx - x);
                    let row = [0, voxel / nx % ny, voxel / (nx * ny)];
                    let first = shares.index(row.map(|n| n / FACTOR + room));
                    for step in x..x + length {
                        shares.values[first + step / FACTOR] += one;
                    }
                    voxel += length;
                }
            }
            start += count;
        }
        (0..3).for_each(|axis| shares.blur(axis));
        shares
    }

    /// The closed surface of what lies in the region `outer` and not in the
    /// region `inner`, which must lie within it. Where the two have the same
    /// boundary there is nothing between them, and nothing is drawn.
    pub fn between(
        &self,
        outer: impl Fn(&VoxelLabel) -> bool,
        inner: impl Fn(&VoxelLabel) -> bool,
    ) -> Surface {
        let shares = self.shares(outer);
        let size = shares.size;
        let mut outside = level(&shares);
        let mut inside = level(&self.shares(inner));
        let within: HashMap<usize, [Corner; 4]> = inside.iter().copied().collect();
        let both: HashMap<usize, [Corner; 4]> = outside
            .iter()
            .filter(|(edge, quad)| within.get(edge) == Some(quad))
            .copied()
            .collect();
        outside.retain(|(edge, _)| !both.contains_key(edge));
        inside.retain(|(edge, _)| !both.contains_key(edge));
        for (_, quad) in &mut inside {
            quad.reverse();
        }

        let mut numbers: HashMap<Corner, u32> = HashMap::new();
        let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
        let step = self.voxel_mm * FACTOR as f64;
        for (_, quad) in outside.iter().chain(&inside) {
            let [a, b, c, d] = quad.map(|corner| {
                *numbers.entry(corner).or_insert_with(|| {
                    let (cell, within) = corner;
                    let at = [
                        cell % size[0],
                        cell / size[0] % size[1],
                        cell / (size[0] * size[1]),
                    ];
                    // Shares stand at the cells' centres.
                    vertices.push(atlas_to_world(std::array::from_fn(|k| {
                        let along = at[k] as f64 - (REACH + 1) as f64 + 0.5;
                        self.origin_mm[k] + (along + f64::from(f32::from_bits(within[k]))) * step
                    })));
                    (vertices.len() - 1) as u32
                })
            });
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
        let mut surface = (vertices, triangles);
        part(&mut surface);
        surface
    }
}
