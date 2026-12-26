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

#[derive(Clone, Debug, Deserialize, Serialize)]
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
    /// Patches in smaller voxels, laid over the places that carry the label
    /// [`FINER`]. A file on disk has none.
    #[serde(skip)]
    pub finer: Vec<Self>,
}

/// The label of the places that a patch in smaller voxels tells of.
const FINER: &str = "told by a finer patch";

#[derive(Clone, Debug, Deserialize, Serialize)]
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
        finer: Vec::new(),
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
        // Whole rows, or whole levels, at a time: a walk along y or z by
        // itself touches memory far apart at every step.
        for block in self.values.chunks_exact_mut(step * self.size[axis]) {
            if block.iter().all(|v| *v == 0.0) {
                continue;
            }
            let room = REACH * step;
            let mut old = vec![0.0_f32; block.len() + 2 * room];
            old[room..room + block.len()].copy_from_slice(block);
            for (value, was) in block.iter_mut().zip(&old[room..]) {
                *value = weights[0] * was;
            }
            for (d, weight) in weights.iter().enumerate().skip(1) {
                let (before, after) = (&old[room - d * step..], &old[room + d * step..]);
                for ((value, a), b) in block.iter_mut().zip(before).zip(after) {
                    *value += weight * (a + b);
                }
            }
            block.iter_mut().for_each(|value| *value /= sum);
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
        let mut cut = vec![false; triangles.len()];
        let mut any = false;
        for uses in along.chunk_by(|p, q| p.0 == q.0) {
            // Sorted, so the first runs forwards and the last backwards.
            let pair = [uses[0].2, uses[uses.len() - 1].2];
            if uses.len() <= 2 || pair.iter().any(|index| cut[*index]) {
                // A triangle already cut waits for the next round.
                any |= uses.len() > 2;
                continue;
            }
            any = true;
            let [low, high] = uses[0].0;
            let middle = vertices.len() as u32;
            let ends = [low, high].map(|end| vertices[end as usize]);
            vertices.push(std::array::from_fn(|k| (ends[0][k] + ends[1][k]) * 0.5));
            for index in pair {
                cut[index] = true;
                let whole = triangles[index];
                triangles[index] = whole.map(|v| if v == low { middle } else { v });
                triangles.push(whole.map(|v| if v == high { middle } else { v }));
            }
        }
        if !any {
            return;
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

    /// The volume with another laid over it: every voxel of `patch` whose
    /// label is not `unchanged` takes that label, and the grid grows to hold
    /// them all. What neither holds is `outside`.
    ///
    /// The patch's voxels may be a whole number of times smaller. It must then
    /// change whole voxels of the volume, and is kept beside it as it is: the
    /// surfaces are drawn on the same cells, but averaged there over as much
    /// less of the space round them. No other patch may lie over such a one.
    pub fn overlaid(&self, patch: &Self) -> Result<Self, VolumeError> {
        let wrong = |what: &str| Err(VolumeError::Input(format!("the voxel patch: {what}")));
        if patch.voxel_mm != self.voxel_mm {
            let times = (self.voxel_mm / patch.voxel_mm).round() as usize;
            if times < 2 || patch.voxel_mm * times as f64 != self.voxel_mm {
                return wrong("its voxels are of another size");
            }
            let mut whole = self.overlaid(&patch.places(times)?)?;
            whole.rules = format!("{} and {}", self.rules, patch.rules);
            whole.finer.push(patch.clone());
            return Ok(whole);
        }
        let apart: [f64; 3] =
            std::array::from_fn(|k| (patch.origin_mm[k] - self.origin_mm[k]) / self.voxel_mm);
        // Whole cells apart, or the surfaces would be drawn on other cells.
        if apart.iter().any(|n| n % FACTOR as f64 != 0.0) {
            return wrong("it does not lie on the volume's cells");
        }
        let mut labels: Vec<VoxelLabel> = Vec::new();
        let mut number = |label: &VoxelLabel| {
            let known = labels.iter().position(|l| l.name == label.name);
            known.unwrap_or_else(|| {
                labels.push(label.clone());
                labels.len() - 1
            })
        };
        let own: Vec<usize> = self.labels.iter().map(&mut number).collect();
        let laid: Vec<Option<usize>> = patch
            .labels
            .iter()
            .map(|label| (label.name != "unchanged").then(|| number(label)))
            .collect();
        // Tens of millions of voxels: a label's number takes two bytes.
        if labels.len() > usize::from(u16::MAX) {
            return wrong("the two have too many labels");
        }
        let Some(outside) = labels.iter().position(|l| l.name == "outside") else {
            return wrong("the volume has no label `outside`");
        };
        // Where each of the two starts in the grid that holds both.
        let starts = [
            apart.map(|n| (-n).max(0.0) as usize),
            apart.map(|n| n.max(0.0) as usize),
        ];
        let size: [usize; 3] = std::array::from_fn(|k| {
            (starts[0][k] + self.size[k]).max(starts[1][k] + patch.size[k])
        });
        let mut voxels = vec![outside as u16; size.iter().product()];
        let mut lay = |file: &Self, start: [usize; 3], to: &dyn Fn(usize) -> Option<usize>| {
            let [nx, ny, _] = file.size;
            let mut voxel = 0;
            for &[label, count] in file.runs.as_chunks::<2>().0 {
                if let Some(label) = to(label) {
                    // Row by row, as far as the run goes along each.
                    let mut n = voxel;
                    while n < voxel + count {
                        let at = [n % nx, n / nx % ny, n / (nx * ny)];
                        let length = (voxel + count - n).min(nx - at[0]);
                        let [x, y, z] = std::array::from_fn(|k| at[k] + start[k]);
                        let first = x + size[0] * (y + size[1] * z);
                        voxels[first..first + length].fill(label as u16);
                        n += length;
                    }
                }
                voxel += count;
            }
        };
        lay(self, starts[0], &|label| Some(own[label]));
        lay(patch, starts[1], &|label| laid[label]);
        let finer = labels.iter().position(|l| l.name == FINER);
        let count = |file: &Self| -> usize {
            let runs = file.runs.as_chunks::<2>().0.iter();
            let theirs = runs.filter(|run| file.labels[run[0]].name == FINER);
            theirs.map(|run| run[1]).sum()
        };
        let held = finer.map_or(0, |finer| {
            voxels.iter().filter(|v| usize::from(**v) == finer).count()
        });
        if held != count(self) + count(patch) {
            return wrong("it lies over a patch in smaller voxels");
        }
        Ok(Self {
            schema: SCHEMA,
            frame: self.frame.clone(),
            licence: self.licence.clone(),
            rules: format!("{} and {}", self.rules, patch.rules),
            origin_mm: std::array::from_fn(|k| self.origin_mm[k].min(patch.origin_mm[k])),
            voxel_mm: self.voxel_mm,
            size,
            labels,
            runs: voxels
                .chunk_by(|a, b| a == b)
                .flat_map(|run| [usize::from(run[0]), run.len()])
                .collect(),
            finer: self.finer.clone(),
        })
    }

    /// Which places the patch changes, in voxels so many times larger.
    fn places(&self, times: usize) -> Result<Self, VolumeError> {
        let wrong = |what: &str| Err(VolumeError::Input(format!("the voxel patch: {what}")));
        if self.size.iter().any(|n| n % times != 0) {
            return wrong("it does not fill whole voxels of the volume");
        }
        let size = self.size.map(|n| n / times);
        let mut changed = vec![0_usize; size.iter().product()];
        let [nx, ny, _] = self.size;
        let mut voxel = 0;
        for &[label, count] in self.runs.as_chunks::<2>().0 {
            if self.labels[label].name != "unchanged" {
                for n in voxel..voxel + count {
                    let at = [n % nx, n / nx % ny, n / (nx * ny)].map(|i| i / times);
                    changed[at[0] + size[0] * (at[1] + size[1] * at[2])] += 1;
                }
            }
            voxel += count;
        }
        if changed.iter().any(|n| ![0, times.pow(3)].contains(n)) {
            return wrong("it changes a part of a voxel of the volume");
        }
        let label = |name: &str| VoxelLabel {
            name: name.into(),
            kind: "none".into(),
            tissue: name.into(),
            source: String::new(),
        };
        Ok(Self {
            schema: SCHEMA,
            frame: self.frame.clone(),
            licence: self.licence.clone(),
            rules: self.rules.clone(),
            origin_mm: self.origin_mm,
            voxel_mm: self.voxel_mm * times as f64,
            size,
            labels: vec![label("unchanged"), label(FINER)],
            runs: changed
                .chunk_by(|a, b| a == b)
                .flat_map(|run| [usize::from(run[0] > 0), run.len()])
                .collect(),
            finer: Vec::new(),
        })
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
        let finer: f64 = self.finer.iter().map(|patch| patch.volume_cm3(name)).sum();
        voxels as f64 * self.voxel_mm.powi(3) * 1e-3 + finer
    }

    /// The shares of the region whose labels `belongs` picks, with room for
    /// the average to fade out on every side.
    fn shares(&self, belongs: impl Fn(&VoxelLabel) -> bool) -> Shares {
        let size = self.size.map(|n| n.div_ceil(FACTOR) + 2 * (REACH + 1));
        let mut shares = Shares {
            size,
            values: vec![0.0; size.iter().product()],
        };
        self.count(&mut shares, &belongs, [0; 3], FACTOR);
        for patch in &self.finer {
            // `overlaid` has seen to it that these are whole numbers, and that
            // the patch lies within the volume.
            let start = std::array::from_fn(|k| {
                ((patch.origin_mm[k] - self.origin_mm[k]) / patch.voxel_mm).round() as usize
            });
            let factor = FACTOR * (self.voxel_mm / patch.voxel_mm).round() as usize;
            patch.count(&mut shares, &belongs, start, factor);
        }
        (0..3).for_each(|axis| shares.blur(axis));
        for patch in &self.finer {
            self.sharpen(&mut shares, patch, &belongs);
        }
        shares
    }

    /// Where a patch in smaller voxels tells of a cell and its neighbourhood,
    /// the cell takes its share from an average over as many of the patch's
    /// own, smaller cells, so over less of the space round it: less of a
    /// tendon's ridge or a narrow finger tip is rounded off.
    fn sharpen(&self, shares: &mut Shares, patch: &Self, belongs: &impl Fn(&VoxelLabel) -> bool) {
        let average = |belongs: &dyn Fn(&VoxelLabel) -> bool| {
            let size = patch.size.map(|n| n.div_ceil(FACTOR) + 2 * (REACH + 1));
            let mut fine = Shares {
                size,
                values: vec![0.0; size.iter().product()],
            };
            patch.count(&mut fine, &belongs, [0; 3], FACTOR);
            (0..3).for_each(|axis| fine.blur(axis));
            fine
        };
        let (told, fine) = (average(&|_| true), average(&|label| belongs(label)));
        let times = (self.voxel_mm / patch.voxel_mm).round() as usize;
        let cell = self.voxel_mm * FACTOR as f64;
        let start: [usize; 3] = std::array::from_fn(|k| {
            ((patch.origin_mm[k] - self.origin_mm[k]) / cell).round() as usize
        });
        let cells = patch.size.map(|n| n.div_ceil(FACTOR * times));
        let room = REACH + 1;
        for n in 0..cells.iter().product() {
            let at = [
                n % cells[0],
                n / cells[0] % cells[1],
                n / (cells[0] * cells[1]),
            ];
            let mean = |of: &Shares| {
                let each = (0..times.pow(3)).map(|m| {
                    let within = [m % times, m / times % times, m / (times * times)];
                    of.values[of.index(std::array::from_fn(|k| at[k] * times + within[k] + room))]
                });
                each.sum::<f32>() / times.pow(3) as f32
            };
            let known = mean(&told);
            // At the patch's edge the two run into each other.
            let weight = (2.0 * known - 1.0).clamp(0.0, 1.0);
            if weight == 0.0 {
                continue;
            }
            // Near a flat surface a share tells how far off it is, in widths
            // of the average. Those are `times` smaller here; the logistic
            // curve, which is close to the Gaussian's, brings them to the
            // cells'.
            let share = (mean(&fine) / known).clamp(0.0, 1.0);
            let [inside, outside] = [share, 1.0 - share].map(|v| v.powf(1.0 / times as f32));
            let share = inside / (inside + outside);
            let index = shares.index(std::array::from_fn(|k| start[k] + at[k] + room));
            let value = &mut shares.values[index];
            *value += weight * (share - *value);
        }
    }

    /// Adds to each cell the shares of this file's own voxels, of which
    /// `factor` go to a cell's side and the first lies `from` voxels from the
    /// cells' corner.
    fn count(
        &self,
        shares: &mut Shares,
        belongs: &impl Fn(&VoxelLabel) -> bool,
        from: [usize; 3],
        factor: usize,
    ) {
        let told = |label: &VoxelLabel| label.name != FINER && label.name != "unchanged";
        let labels = self.labels.iter();
        let belongs: Vec<bool> = labels.map(|label| told(label) && belongs(label)).collect();
        let room = REACH + 1;
        let one = 1.0 / (factor * factor * factor) as f32;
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
                    let row = [0, voxel / nx % ny + from[1], voxel / (nx * ny) + from[2]];
                    let first = shares.index(row.map(|n| n / factor + room));
                    for step in x + from[0]..x + from[0] + length {
                        shares.values[first + step / factor] += one;
                    }
                    voxel += length;
                }
            }
            start += count;
        }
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
