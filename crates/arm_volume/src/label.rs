//! The labelling: every voxel of the box given exactly one tissue.
//!
//! 1. Each body is voxelised. A voxel claimed by several bodies goes to the
//!    one of higher kind (bone, cartilage, ligament, muscle) and, between
//!    bodies of one kind, to the one it lies deeper in (the nearer-surface
//!    rule of R13c 6.4: a Voronoi split of the overlap).
//! 2. Of each bone and muscle only its largest connected piece is kept.
//! 3. With the composite build, the muscles with a measured largest section
//!    are scaled to it, section by section about their centre.
//! 4. The deep fascia's envelope is the union of the bodies closed by a
//!    radius, with any space it encloses.
//! 5. The space inside the envelope that no body claims is given by the gap
//!    rules, level by level: fat at the axilla and the elbow, and along the
//!    shaft and forearm the muscles grown into it, by the nearest muscle along
//!    the space, until only the measured share of filler is left.
//! 6. Outside the envelope the layers (deep fascia, subcutaneous fat, skin)
//!    are laid by their measured thickness, by side and level.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::path::Path;

use crate::grid::{squared_distance, Grid};
use crate::rules::{
    BuildChoice, Displacing, FillerChoice, GrowthChoice, Kind, Placement, Rules, LEVEL_NAMES,
    SEGMENTS, SIDES,
};
use crate::sources::{self, Surface};
use crate::voxelise::{element_mask, surface_mask, Mask};
use crate::VolumeError;

/// What a label is.
#[derive(Clone, Debug)]
pub struct Label {
    pub name: String,
    pub kind: Kind,
    /// The tissue or structure.
    pub tissue: String,
    /// How it was placed.
    pub rule: String,
    pub source: String,
}

/// The arm's axis along the atlas z: the levels of the shoulder, elbow and
/// wrist landmarks, mm.
#[derive(Clone, Copy, Debug)]
pub struct ArmLevels {
    pub shoulder: f64,
    pub elbow: f64,
    pub wrist: f64,
}

impl ArmLevels {
    /// The arm's level at atlas height `z`: 0 at the shoulder, 1 at the
    /// elbow, 2 at the wrist.
    pub fn level(&self, z: f64) -> f64 {
        if z >= self.elbow {
            (self.shoulder - z) / (self.shoulder - self.elbow)
        } else {
            1.0 + (self.elbow - z) / (self.elbow - self.wrist)
        }
    }

    /// The atlas height of level `level`.
    pub fn height(&self, level: f64) -> f64 {
        if level <= 1.0 {
            self.shoulder - level * (self.shoulder - self.elbow)
        } else {
            self.elbow - (level - 1.0) * (self.elbow - self.wrist)
        }
    }
}

/// What the build measured on its way, for the report.
#[derive(Clone, Debug, Default)]
pub struct BuildLog {
    /// Per body: the atlas surface's volume (mm³; `None` for elements), the
    /// voxels it claims, those it keeps after the overlaps, after keeping its
    /// largest piece, after the composite scaling, and at the end.
    pub bodies: Vec<BodyLog>,
    /// Voxels claimed by two bodies, by pair of labels.
    pub overlaps: BTreeMap<(u8, u8), usize>,
    pub overlap_voxels: usize,
    /// Per composite target: the atlas's largest section (mm²), the target
    /// (mm²) and the linear scale applied across.
    pub composite: Vec<(String, f64, f64, f64)>,
    pub envelope_voxels: usize,
    /// Per z layer of the grown levels: z, the space inside the envelope
    /// (mm²), the gap before growing (mm²), the filler left (mm²), and the
    /// distance up to which the muscles grew (mm).
    pub growth: Vec<GrowthLayer>,
    /// Round V2: voxels a muscle kept next to its insertion bone (or in the
    /// ligament it inserts into), by (muscle, label it kept them against).
    pub kept: BTreeMap<(u8, u8), usize>,
    /// Round V2: each share group's members as grown.
    pub shares: Vec<crate::grow::ShareLog>,
    /// Round V2: voxels grown by a muscle with no share, and voxels a
    /// member with a share grew past it because no member below its share
    /// could reach them.
    pub grown_unshared: usize,
    /// Round V2: per insertion muscle, the bone voxels the atlas draws it
    /// in, those on the bone's surface, and the voxels it took over them.
    pub followed: Vec<(u8, usize, usize, usize)>,
    /// Round V2: voxels moved, per muscle, to keep one piece after the
    /// growth by share.
    pub share_pieces_moved: BTreeMap<u8, usize>,
    /// Tissue round 18: muscle voxels a bundle displaced, by (bundle,
    /// muscle), and the tendon voxels inside a displacing bundle's tube that
    /// were left as tendon.
    pub displaced: BTreeMap<(String, u8), usize>,
    pub displace_kept_tendon: BTreeMap<(String, u8), usize>,
    /// Tissue round 18: voxels of the bundles' rules in the space no body
    /// claimed (tissue round 17's reach), and in all.
    pub bundle_empty_voxels: usize,
    /// Voxels the envelope gained by being drawn round the deep vessels.
    pub deep_vessel_voxels: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BodyLog {
    pub label: u8,
    pub atlas_volume: Option<f64>,
    pub claimed: usize,
    pub after_overlap: usize,
    pub after_pieces: usize,
    pub after_composite: usize,
    pub grown: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GrowthLayer {
    pub z: f64,
    pub inside: f64,
    pub gap: f64,
    pub filler: f64,
    pub reach: f64,
    /// The bundles' filler in the layer (mm²), which counts toward the
    /// budget with `filler` (tissue rounds 17 and 18).
    pub bundles: f64,
}

/// The labelled volume.
pub struct Volume {
    pub grid: Grid,
    /// One label per voxel; 0 is outside the arm.
    pub labels: Vec<u8>,
    /// Label `i` is `table[i]`; `table[0]` is the outside.
    pub table: Vec<Label>,
    pub levels: ArmLevels,
    pub log: BuildLog,
    /// The deep fascia's envelope, per voxel.
    pub envelope: Vec<bool>,
}

impl Volume {
    pub fn label(&self, name: &str) -> Option<u8> {
        self.table
            .iter()
            .position(|l| l.name == name)
            .and_then(|i| u8::try_from(i).ok())
    }

    pub fn kind(&self, label: u8) -> Option<Kind> {
        self.table.get(label as usize).map(|l| l.kind)
    }
}

/// The squared distance to a bone, per voxel, and the bone's centre in
/// each layer.
type NearBone = (Vec<f32>, Vec<Option<[f64; 2]>>);

/// A heap entry for the growth: nearest first.
#[derive(Clone, Copy, PartialEq)]
struct Front {
    distance: f64,
    index: usize,
}

impl Eq for Front {}

impl Ord for Front {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.index.cmp(&self.index))
    }
}

impl PartialOrd for Front {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The 26 neighbours of a voxel as offsets, with their distances in voxels.
fn neighbours() -> Vec<([i64; 3], f64)> {
    let mut list = Vec::new();
    for dz in -1i64..=1 {
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                list.push(([dx, dy, dz], ((dx * dx + dy * dy + dz * dz) as f64).sqrt()));
            }
        }
    }
    list
}

#[inline]
fn step(grid: &Grid, ijk: [usize; 3], d: [i64; 3]) -> Option<usize> {
    let mut out = [0usize; 3];
    for axis in 0..3 {
        let v = ijk[axis] as i64 + d[axis];
        if v < 0 || v >= grid.n[axis] as i64 {
            return None;
        }
        out[axis] = v as usize;
    }
    Some(grid.index(out[0], out[1], out[2]))
}

const FACES: [[i64; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

/// Labels each 6-connected piece of every label in `keep_largest` other
/// than its largest as `replacement` (or, with `None`, as the label most of
/// its face neighbours carry), returning the voxels moved per label.
pub fn keep_largest_pieces(
    grid: &Grid,
    labels: &mut [u8],
    keep_largest: &[bool],
    replacement: Option<u8>,
) -> BTreeMap<u8, usize> {
    let mut piece = vec![u32::MAX; labels.len()];
    let mut pieces: Vec<(u8, Vec<usize>)> = Vec::new();
    let mut queue = VecDeque::new();
    for start in 0..labels.len() {
        let label = labels[start];
        if piece[start] != u32::MAX || !keep_largest.get(label as usize).copied().unwrap_or(false) {
            continue;
        }
        let id = pieces.len() as u32;
        let mut members = vec![start];
        piece[start] = id;
        queue.push_back(start);
        while let Some(at) = queue.pop_front() {
            let ijk = grid.ijk(at);
            for d in FACES {
                if let Some(next) = step(grid, ijk, d) {
                    if piece[next] == u32::MAX && labels[next] == label {
                        piece[next] = id;
                        members.push(next);
                        queue.push_back(next);
                    }
                }
            }
        }
        pieces.push((label, members));
    }
    let mut largest: BTreeMap<u8, usize> = BTreeMap::new();
    for (index, (label, members)) in pieces.iter().enumerate() {
        let best = largest.entry(*label).or_insert(index);
        if members.len() > pieces[*best].1.len() {
            *best = index;
        }
    }
    let mut moved: BTreeMap<u8, usize> = BTreeMap::new();
    for (index, (label, members)) in pieces.iter().enumerate() {
        if largest.get(label) == Some(&index) {
            continue;
        }
        let to = match replacement {
            Some(to) => to,
            None => {
                let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
                for &at in members {
                    let ijk = grid.ijk(at);
                    for d in FACES {
                        if let Some(next) = step(grid, ijk, d) {
                            if labels[next] != *label {
                                *counts.entry(labels[next]).or_default() += 1;
                            }
                        }
                    }
                }
                counts
                    .into_iter()
                    .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
                    .map_or(0, |(l, _)| l)
            }
        };
        for &at in members {
            labels[at] = to;
        }
        *moved.entry(*label).or_default() += members.len();
    }
    moved
}

/// The mean of the named landmarks.
fn mean_landmark(
    landmarks: &BTreeMap<String, [f64; 3]>,
    names: &[String],
) -> Result<[f64; 3], VolumeError> {
    let mut sum = [0.0; 3];
    for name in names {
        let p = landmarks
            .get(name)
            .ok_or_else(|| VolumeError::Rules(format!("no atlas landmark `{name}`")))?;
        for axis in 0..3 {
            sum[axis] += p[axis] / names.len() as f64;
        }
    }
    Ok(sum)
}

/// A body's voxels and, for each, how deep inside it the voxel lies (in
/// voxels squared).
fn depths(mask: &Mask) -> Vec<f32> {
    // Pad by one voxel so the box's faces count as outside.
    let n = [mask.n[0] + 2, mask.n[1] + 2, mask.n[2] + 2];
    let inside = |index: usize| {
        let i = index % n[0];
        let rest = index / n[0];
        let (j, k) = (rest % n[1], rest / n[1]);
        if i == 0 || j == 0 || k == 0 || i > mask.n[0] || j > mask.n[1] || k > mask.n[2] {
            return false;
        }
        mask.inside[mask.local(i - 1, j - 1, k - 1)]
    };
    let field = squared_distance(n, |index| !inside(index));
    let mut out = vec![0.0f32; mask.inside.len()];
    for k in 0..mask.n[2] {
        for j in 0..mask.n[1] {
            for i in 0..mask.n[0] {
                out[mask.local(i, j, k)] = field[(i + 1) + n[0] * ((j + 1) + n[1] * (k + 1))];
            }
        }
    }
    out
}

/// The muscle's thickness round each voxel of its sub-box: the greatest
/// `depth` (squared voxels) within `window` voxels along each axis.
fn local_thickness(mask: &Mask, depth: &[f32], window: usize) -> Vec<f32> {
    let mut field = depth.to_vec();
    let strides = [1, mask.n[0], mask.n[0] * mask.n[1]];
    let mut line = Vec::new();
    for axis in 0..3 {
        let (a, b) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        for u in 0..mask.n[a] {
            for w in 0..mask.n[b] {
                let start = u * strides[a] + w * strides[b];
                line.clear();
                line.extend((0..mask.n[axis]).map(|t| field[start + t * strides[axis]]));
                for t in 0..mask.n[axis] {
                    let lo = t.saturating_sub(window);
                    let hi = (t + window).min(mask.n[axis] - 1);
                    let most = line[lo..=hi].iter().copied().fold(0.0f32, f32::max);
                    field[start + t * strides[axis]] = most;
                }
            }
        }
    }
    field
}

/// The thickness of a layer at a side angle (degrees from anterior toward
/// lateral) and level, interpolated between the four sides and between the
/// six measured levels, three to a segment. The elbow lies between two of
/// them; beyond the first and the last the nearest is taken.
pub struct LayerThickness {
    /// `[segment][level][side]` in mm.
    pub values: [[[f64; 4]; 3]; 2],
    /// `[segment][level]` places as a share of the segment.
    pub places: [[f64; 3]; 2],
}

impl LayerThickness {
    pub fn at(&self, angle: f64, level: f64) -> f64 {
        let side = |values: &[f64; 4]| {
            let a = angle.rem_euclid(360.0) / 90.0;
            let lower = (a.floor() as usize) % 4;
            let upper = (lower + 1) % 4;
            let t = a - a.floor();
            values[lower] * (1.0 - t) + values[upper] * t
        };
        let stations: [(f64, f64); 6] = std::array::from_fn(|k| {
            let (segment, site) = (k / 3, k % 3);
            let place = segment as f64 + self.places[segment][site];
            (place, side(&self.values[segment][site]))
        });
        let after = stations.partition_point(|station| station.0 <= level);
        let (from, to) = (stations[after.max(1) - 1], stations[after.min(5)]);
        if after == 0 || after == 6 {
            return from.1;
        }
        let t = (level - from.0) / (to.0 - from.0);
        from.1 * (1.0 - t) + to.1 * t
    }
}

/// The thicknesses of every layer rule, in the order of the rules.
pub fn layer_thicknesses(root: &Path, rules: &Rules) -> Result<Vec<LayerThickness>, VolumeError> {
    let places = [
        LEVEL_NAMES.map(|l| rules.levels.upper_arm.get(l).copied().unwrap_or(f64::NAN)),
        LEVEL_NAMES.map(|l| rules.levels.forearm.get(l).copied().unwrap_or(f64::NAN)),
    ];
    if places.iter().flatten().any(|p| !p.is_finite()) {
        return Err(VolumeError::Rules(
            "[levels] needs proximal, central and distal for both segments".into(),
        ));
    }
    let mut out = Vec::new();
    for layer in &rules.layers {
        let mut values = [[[0.0; 4]; 3]; 2];
        for (s, segment) in SEGMENTS.iter().enumerate() {
            for (l, level) in LEVEL_NAMES.iter().enumerate() {
                for (d, side) in SIDES.iter().enumerate() {
                    values[s][l][d] = match (&layer.thickness, &layer.table) {
                        (Some(by_segment), None) => by_segment
                            .get(*segment)
                            .and_then(|sides| sides.get(*side))
                            .copied()
                            .ok_or_else(|| {
                                VolumeError::Rules(format!(
                                    "layer `{}` has no thickness for {segment}, {side}",
                                    layer.name
                                ))
                            })?,
                        (None, Some(table)) => {
                            let rows = sources::table(root, &table.file)?;
                            let group = table
                                .group
                                .replace("{segment}", &segment.replace('_', " "))
                                .replace("{side}", side)
                                .replace("{level}", level);
                            let row = rows
                                .get(&(table.quantity.clone(), group.clone()))
                                .ok_or_else(|| {
                                    VolumeError::Rules(format!(
                                        "layer `{}`: {} has no row `{}` / `{group}`",
                                        layer.name, table.file, table.quantity
                                    ))
                                })?;
                            if row.unit != "mm" || row.source_id != layer.source {
                                return Err(VolumeError::Rules(format!(
                                    "layer `{}`: row `{group}` is in {} from {}, not mm from {}",
                                    layer.name, row.unit, row.source_id, layer.source
                                )));
                            }
                            row.value
                        }
                        _ => {
                            return Err(VolumeError::Rules(format!(
                                "layer `{}` needs either a thickness or a table",
                                layer.name
                            )))
                        }
                    };
                }
            }
        }
        out.push(LayerThickness { values, places });
    }
    Ok(out)
}

/// Side angle of a point about a centre, in degrees from anterior (the
/// atlas's −y) toward lateral (the right arm's −x).
pub fn side_angle(point: [f64; 3], centre: [f64; 2]) -> f64 {
    let anterior = -(point[1] - centre[1]);
    let lateral = -(point[0] - centre[0]);
    lateral.atan2(anterior).to_degrees().rem_euclid(360.0)
}

/// The labelled volume built from `rules` with `filler` and `build` chosen.
/// `solid` closed by a ball of `radius` voxels, with any space it encloses.
fn closed(grid: &Grid, radius: f64, solid: impl Fn(usize) -> bool + Sync) -> Vec<bool> {
    let len = grid.n[0] * grid.n[1] * grid.n[2];
    let near = squared_distance(grid.n, &solid);
    let dilated: Vec<bool> = near
        .iter()
        .map(|&d| (d as f64) <= radius * radius)
        .collect();
    drop(near);
    let far = squared_distance(grid.n, |i| !dilated[i]);
    let mut closed: Vec<bool> = (0..len)
        .map(|i| solid(i) || (far[i] as f64) > radius * radius)
        .collect();
    drop(far);
    drop(dilated);
    // Space it encloses is inside it.
    let mut outside = vec![false; len];
    let mut queue = VecDeque::new();
    for i in 0..len {
        let [a, b, c] = grid.ijk(i);
        let on_face = a == 0
            || b == 0
            || c == 0
            || a + 1 == grid.n[0]
            || b + 1 == grid.n[1]
            || c + 1 == grid.n[2];
        if on_face && !closed[i] {
            outside[i] = true;
            queue.push_back(i);
        }
    }
    while let Some(at) = queue.pop_front() {
        let ijk = grid.ijk(at);
        for d in FACES {
            if let Some(next) = step(grid, ijk, d) {
                if !outside[next] && !closed[next] {
                    outside[next] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    for (closed, outside) in closed.iter_mut().zip(outside) {
        *closed |= !outside;
    }
    closed
}

pub fn build(
    root: &Path,
    rules: &Rules,
    filler: FillerChoice,
    build: BuildChoice,
) -> Result<Volume, VolumeError> {
    if rules.schema != 1 {
        return Err(VolumeError::Rules(format!(
            "schema {} is not 1",
            rules.schema
        )));
    }
    let h = rules.grid.voxel_mm;
    let factor = (rules.grid.surface_cell_mm / h).round();
    if h.is_nan()
        || h <= 0.0
        || factor < 1.0
        || (factor * h - rules.grid.surface_cell_mm).abs() > 1e-9
    {
        return Err(VolumeError::Rules(
            "the surface cell must be a whole multiple of the voxel".into(),
        ));
    }
    let factor = factor as usize;
    let landmarks = sources::landmarks(root)?;
    let levels = ArmLevels {
        shoulder: mean_landmark(&landmarks, &rules.landmarks.shoulder)?[2],
        elbow: mean_landmark(&landmarks, &rules.landmarks.elbow)?[2],
        wrist: mean_landmark(&landmarks, &rules.landmarks.wrist)?[2],
    };

    // The bodies' shapes.
    enum Shape {
        Surface(Surface),
        Elements(Vec<[f64; 3]>, Vec<[usize; 8]>),
    }
    let mut shapes = Vec::new();
    for body in &rules.bodies {
        let shape = match (&body.atlas, &body.elements) {
            (Some(id), None) => Shape::Surface(sources::atlas_surface(root, id)?),
            (None, Some(e)) => {
                let (nodes, elements) = sources::element_part(root, &e.file, &e.part)?;
                Shape::Elements(nodes, elements)
            }
            _ => {
                return Err(VolumeError::Rules(format!(
                    "body `{}` needs either an atlas surface or elements",
                    body.name
                )))
            }
        };
        shapes.push(shape);
    }

    // The box.
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for name in &rules.grid.box_from {
        let index = rules
            .bodies
            .iter()
            .position(|b| &b.name == name)
            .ok_or_else(|| VolumeError::Rules(format!("box_from names `{name}`, no body")))?;
        let points: &[[f64; 3]] = match &shapes[index] {
            Shape::Surface(s) => &s.vertices,
            Shape::Elements(nodes, _) => nodes,
        };
        for p in points {
            if p[2] < rules.grid.z_mm[0] || p[2] > rules.grid.z_mm[1] {
                continue;
            }
            for axis in 0..2 {
                lo[axis] = lo[axis].min(p[axis]);
                hi[axis] = hi[axis].max(p[axis]);
            }
        }
    }
    let cell = rules.grid.surface_cell_mm;
    let snap_down = |x: f64| (x / cell).floor() * cell;
    let origin = [
        snap_down(lo[0] - rules.grid.margin_mm),
        snap_down(lo[1] - rules.grid.margin_mm),
        snap_down(rules.grid.z_mm[0]),
    ];
    let extent = [
        hi[0] + rules.grid.margin_mm - origin[0],
        hi[1] + rules.grid.margin_mm - origin[1],
        rules.grid.z_mm[1] - origin[2],
    ];
    let n = extent.map(|e| ((e / cell).ceil() as usize) * factor);
    let grid = Grid { origin, h, n };
    let len = grid.len();

    // Labels: 0 outside, then the bodies, the gap rules and the layers.
    let mut table = vec![Label {
        name: "outside".into(),
        kind: Kind::Outside,
        tissue: "outside the arm".into(),
        rule: "beyond the skin".into(),
        source: String::new(),
    }];
    for body in &rules.bodies {
        table.push(Label {
            name: body.name.clone(),
            kind: body.kind,
            tissue: body.structure.clone(),
            rule: match (&body.atlas, &body.elements) {
                (Some(id), _) => format!("atlas surface {id}"),
                (_, Some(e)) => format!("the hexahedra of `{}` in models/arm/{}", e.part, e.file),
                _ => String::new(),
            },
            source: body.provenance(),
        });
    }
    // Round V2: each common tendon is one label, after the bodies.
    for tendon in &rules.tendons {
        table.push(Label {
            name: tendon.name.clone(),
            kind: Kind::Muscle,
            tissue: tendon.structure.clone(),
            rule: format!(
                "the tendon voxels of {} at or below level {}, as one",
                tendon.muscles.join(", "),
                tendon.from_level.value
            ),
            source: tendon.source.clone(),
        });
    }
    let gap_first = table.len();
    for gap in &rules.gaps {
        table.push(Label {
            name: gap.name.clone(),
            kind: gap.kind,
            tissue: gap.tissue.clone(),
            rule: format!("{:?} in levels {:?}", gap.placement, gap.levels),
            source: gap.source.clone(),
        });
    }
    let layer_first = table.len();
    for layer in &rules.layers {
        table.push(Label {
            name: layer.name.clone(),
            kind: layer.kind,
            tissue: layer.tissue.clone(),
            rule: "a layer outside the deep fascia's envelope, by measured thickness".into(),
            source: layer.source.clone(),
        });
    }
    if table.len() > 255 {
        return Err(VolumeError::Rules("more than 255 labels".into()));
    }
    let mut seen = std::collections::BTreeSet::new();
    for label in &table {
        if !seen.insert(&label.name) {
            return Err(VolumeError::Rules(format!(
                "two labels are named `{}`",
                label.name
            )));
        }
    }

    // 1. The bodies, overlaps resolved.
    let mut labels = vec![0u8; len];
    let mut rank = vec![u8::MAX; len];
    let mut depth = vec![0.0f32; len];
    let mut thin = vec![false; len];
    let mut log = BuildLog::default();
    let label_named = |name: &str, what: &str| -> Result<u8, VolumeError> {
        table
            .iter()
            .position(|l| l.name == name)
            .map(|i| i as u8)
            .ok_or_else(|| VolumeError::Rules(format!("{what} names `{name}`, no label")))
    };
    // Round V2: the common tendon each body's tendon voxels join, and the
    // insertion each keeps next to its bone.
    let mut tendon_of: BTreeMap<u8, (u8, f64)> = BTreeMap::new();
    for (t, tendon) in rules.tendons.iter().enumerate() {
        let id = (rules.bodies.len() + 1 + t) as u8;
        for m in &tendon.muscles {
            tendon_of.insert(label_named(m, "a tendon")?, (id, tendon.from_level.value));
        }
        label_named(&tendon.carried_by, "a tendon")?;
        for m in &tendon.ending_on_it {
            label_named(m, "a tendon")?;
        }
    }
    struct Keeps {
        bone: u8,
        over: Vec<u8>,
        against: Vec<u8>,
        depth2: f32,
        /// The landmark, the unit axis and the reach along it (mm).
        along: ([f64; 3], [f64; 3], f64),
    }
    let mut insertion_of: BTreeMap<u8, Keeps> = BTreeMap::new();
    for rule in &rules.insertions {
        let named = |list: &[String]| {
            list.iter()
                .map(|o| label_named(o, "an insertion"))
                .collect::<Result<Vec<_>, _>>()
        };
        insertion_of.insert(
            label_named(&rule.muscle, "an insertion")?,
            Keeps {
                bone: label_named(&rule.bone, "an insertion")?,
                over: named(&rule.over)?,
                against: named(&rule.against)?,
                depth2: (rule.depth_mm.value / h).powi(2) as f32,
                along: {
                    let from = mean_landmark(&landmarks, std::slice::from_ref(&rule.along.from))?;
                    let to = mean_landmark(&landmarks, std::slice::from_ref(&rule.along.to))?;
                    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
                    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    (from, d.map(|x| x / n), rule.along.stop_mm.value)
                },
            },
        );
    }
    let within = |k: &Keeps, at: usize| {
        let p = grid.centre(grid.ijk(at));
        let (o, axis, stop) = k.along;
        (0..3).map(|a| (p[a] - o[a]) * axis[a]).sum::<f64>() <= stop
    };
    let mut near_bone: BTreeMap<u8, Vec<f32>> = BTreeMap::new();
    // The voxels of the insertion bone the atlas draws each such muscle in.
    let mut into_bone: BTreeMap<u8, Vec<usize>> = BTreeMap::new();
    for (index, (body, shape)) in rules.bodies.iter().zip(&shapes).enumerate() {
        let label = (index + 1) as u8;
        if let Some(keeps) = insertion_of.get(&label) {
            if !near_bone.contains_key(&keeps.bone) {
                let bone = keeps.bone;
                near_bone.insert(bone, squared_distance(grid.n, |i| labels[i] == bone));
            }
        }
        let keeps = insertion_of
            .get(&label)
            .and_then(|k| near_bone.get(&k.bone).map(|field| (k, field)));
        let common = tendon_of.get(&label).copied();
        let (mask, atlas_volume) = match shape {
            Shape::Surface(s) => (
                surface_mask(&grid, &s.vertices, &s.triangles),
                Some(s.signed_volume()),
            ),
            Shape::Elements(nodes, elements) => (element_mask(&grid, nodes, elements), None),
        };
        let deep = depths(&mask);
        let priority = body.kind.priority();
        let thin_below = (rules.overlap.tendon_mm.value / h).powi(2) as f32;
        let thickness = (body.kind == Kind::Muscle).then(|| {
            local_thickness(
                &mask,
                &deep,
                (rules.overlap.window_mm.value / h).round() as usize,
            )
        });
        let mut claimed = 0;
        for (local, voxel) in mask
            .grid_indices(&grid)
            .zip((0..mask.inside.len()).filter(|&l| mask.inside[l]))
        {
            claimed += 1;
            let d = deep[voxel];
            let at = local;
            if labels[at] != 0 {
                log.overlap_voxels += 1;
                let pair = (labels[at].min(label), labels[at].max(label));
                *log.overlaps.entry(pair).or_default() += 1;
            }
            // A tendon keeps its course through a bone, a built ligament
            // or cartilage, or a muscle's belly the atlas draws it in;
            // between two tendons, or two bellies, the deeper wins.
            let tendon = thickness.as_ref().is_some_and(|t| t[voxel] <= thin_below);
            let muscle = Kind::Muscle.priority();
            // Round V2: next to its bone a muscle with its own insertion
            // keeps the voxels the atlas also draws in the bodies named;
            // elsewhere its tendon voxels below the common tendon's level
            // are the common tendon.
            let near = keeps.is_some_and(|(k, field)| field[at] <= k.depth2 && within(k, at));
            let kept = keeps.is_some_and(|(k, _)| {
                (near && k.over.contains(&labels[at])) || k.against.contains(&labels[at])
            });
            let claim = match common {
                Some((id, from))
                    if tendon && !near && levels.level(grid.centre(grid.ijk(at))[2]) >= from =>
                {
                    id
                }
                _ => label,
            };
            let wins = if labels[at] == 0 || kept || (tendon && rank[at] < muscle) {
                true
            } else if priority == muscle && rank[at] == muscle && tendon != thin[at] {
                tendon
            } else {
                priority < rank[at] || (priority == rank[at] && d > depth[at])
            };
            if !wins && keeps.is_some_and(|(k, _)| labels[at] == k.bone) {
                into_bone.entry(label).or_default().push(at);
            }
            if wins {
                if kept && labels[at] != 0 {
                    *log.kept.entry((label, labels[at])).or_default() += 1;
                }
                let label = claim;
                labels[at] = label;
                rank[at] = priority;
                depth[at] = d;
                thin[at] = tendon;
            }
        }
        log.bodies.push(BodyLog {
            label,
            atlas_volume,
            claimed,
            ..BodyLog::default()
        });
    }
    // Round V2: the muscle's end follows the bone's surface where the atlas
    // draws it into the bone: it takes the layer `depth_mm` deep over that
    // footprint, from the bodies it keeps its insertion against and from the
    // space no body claims (not from the bone, nor from other bodies).
    for (&muscle, inside) in &into_bone {
        let Some(k) = insertion_of.get(&muscle) else {
            continue;
        };
        let mut footprint = vec![false; len];
        for &at in inside {
            let ijk = grid.ijk(at);
            // On the bone's surface: a face neighbour is not bone.
            if FACES
                .iter()
                .any(|&d| step(&grid, ijk, d).is_some_and(|n| labels[n] != k.bone))
            {
                footprint[at] = true;
            }
        }
        let from = squared_distance(grid.n, |i| footprint[i]);
        let open = |l: u8| l == 0 || l == muscle || k.over.contains(&l) || k.against.contains(&l);
        let near = near_bone.get(&k.bone);
        let mut queue: VecDeque<usize> = (0..len).filter(|&i| footprint[i]).collect();
        let mut seen = footprint.clone();
        let mut taken = 0usize;
        while let Some(at) = queue.pop_front() {
            let ijk = grid.ijk(at);
            for d in FACES {
                let Some(next) = step(&grid, ijk, d) else {
                    continue;
                };
                if seen[next] || from[next] > k.depth2 || !open(labels[next]) || !within(k, next) {
                    continue;
                }
                if near.is_some_and(|f| f[next] > k.depth2) {
                    continue;
                }
                seen[next] = true;
                if labels[next] != muscle {
                    if labels[next] != 0 {
                        *log.kept.entry((muscle, labels[next])).or_default() += 1;
                    }
                    labels[next] = muscle;
                    rank[next] = Kind::Muscle.priority();
                    thin[next] = false;
                    taken += 1;
                }
                queue.push_back(next);
            }
        }
        log.followed.push((
            muscle,
            inside.len(),
            footprint.iter().filter(|&&f| f).count(),
            taken,
        ));
    }
    drop(rank);
    drop(depth);
    drop(near_bone);
    let count = |labels: &[u8]| {
        let mut counts = vec![0usize; table.len()];
        for &l in labels {
            counts[l as usize] += 1;
        }
        counts
    };
    let counts = count(&labels);
    for body in &mut log.bodies {
        body.after_overlap = counts[body.label as usize];
    }

    // 2. One piece per bone and muscle.
    let keep: Vec<bool> = table
        .iter()
        .enumerate()
        .map(|(i, l)| i > 0 && i < gap_first && matches!(l.kind, Kind::Bone | Kind::Muscle))
        .collect();
    keep_largest_pieces(&grid, &mut labels, &keep, Some(0));
    let counts = count(&labels);
    for body in &mut log.bodies {
        body.after_pieces = counts[body.label as usize];
    }

    // 3. The composite build.
    if build == BuildChoice::Composite {
        for target in &rules.composite {
            let group: Vec<u8> = target
                .muscles
                .iter()
                .map(|m| {
                    table
                        .iter()
                        .position(|l| &l.name == m)
                        .map(|i| i as u8)
                        .ok_or_else(|| {
                            VolumeError::Rules(format!("composite names `{m}`, no body"))
                        })
                })
                .collect::<Result<_, _>>()?;
            let in_group = |l: u8| group.contains(&l);
            let layer_size = grid.n[0] * grid.n[1];
            let peak = (0..grid.n[2])
                .map(|k| {
                    labels[k * layer_size..(k + 1) * layer_size]
                        .iter()
                        .filter(|&&l| in_group(l))
                        .count()
                })
                .max()
                .unwrap_or(0) as f64
                * h
                * h;
            let target_area = target.peak_section.value * 100.0;
            if peak <= 0.0 {
                return Err(VolumeError::Rules(format!(
                    "composite: `{}` has no voxels",
                    target.muscles.join(", ")
                )));
            }
            let scale = (target_area / peak).sqrt();
            log.composite
                .push((target.muscles.join(" + "), peak, target_area, scale));
            for k in 0..grid.n[2] {
                let layer = &mut labels[k * layer_size..(k + 1) * layer_size];
                let members: Vec<usize> = (0..layer_size).filter(|&i| in_group(layer[i])).collect();
                if members.is_empty() {
                    continue;
                }
                let (mut cx, mut cy) = (0.0, 0.0);
                for &i in &members {
                    cx += (i % grid.n[0]) as f64 / members.len() as f64;
                    cy += (i / grid.n[0]) as f64 / members.len() as f64;
                }
                let before: Vec<u8> = layer.to_vec();
                for &i in &members {
                    layer[i] = 0;
                }
                let reach = if scale > 1.0 { scale } else { 1.0 };
                let (mut x0, mut x1, mut y0, mut y1) = (usize::MAX, 0, usize::MAX, 0);
                for &i in &members {
                    x0 = x0.min(i % grid.n[0]);
                    x1 = x1.max(i % grid.n[0]);
                    y0 = y0.min(i / grid.n[0]);
                    y1 = y1.max(i / grid.n[0]);
                }
                let grow = |a: usize, b: usize, c: f64, n: usize| {
                    let lo = c - (c - a as f64) * reach - 1.0;
                    let hi = c + (b as f64 - c) * reach + 1.0;
                    (lo.max(0.0) as usize, (hi.ceil() as usize).min(n - 1))
                };
                let (x0, x1) = grow(x0, x1, cx, grid.n[0]);
                let (y0, y1) = grow(y0, y1, cy, grid.n[1]);
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let sx = (cx + (x as f64 - cx) / scale).round();
                        let sy = (cy + (y as f64 - cy) / scale).round();
                        if sx < 0.0 || sy < 0.0 {
                            continue;
                        }
                        let (sx, sy) = (sx as usize, sy as usize);
                        if sx >= grid.n[0] || sy >= grid.n[1] {
                            continue;
                        }
                        let from = before[sx + grid.n[0] * sy];
                        let at = x + grid.n[0] * y;
                        if in_group(from) && layer[at] == 0 {
                            layer[at] = from;
                        }
                    }
                }
            }
        }
        keep_largest_pieces(&grid, &mut labels, &keep, Some(0));
    }
    let counts = count(&labels);
    for body in &mut log.bodies {
        body.after_composite = counts[body.label as usize];
    }

    // 4. The envelope.
    let closing = rules.envelope.closing_mm.value / h;
    let mut envelope = closed(&grid, closing, |i| labels[i] != 0);
    log.envelope_voxels = envelope.iter().filter(|&&e| e).count();

    // 5. The gaps inside the envelope.
    let layer_size = grid.n[0] * grid.n[1];
    let z_of = |k: usize| grid.origin[2] + (k as f64 + 0.5) * h;
    let rule_of_level = |level: f64, placement: Option<Placement>| {
        rules.gaps.iter().position(|g| {
            placement.is_none_or(|p| g.placement == p)
                && g.levels.iter().any(|r| level >= r[0] && level < r[1])
        })
    };
    // Distance to each bone a near-bone rule names, and that bone's centre
    // per layer.
    let mut bone_near: BTreeMap<u8, NearBone> = BTreeMap::new();
    for gap in &rules.gaps {
        if gap.placement != Placement::NearBone {
            continue;
        }
        let bone = gap
            .bone
            .as_deref()
            .and_then(|b| table.iter().position(|l| l.name == b))
            .ok_or_else(|| VolumeError::Rules(format!("gap `{}` names no known bone", gap.name)))?
            as u8;
        let field = squared_distance(grid.n, |i| labels[i] == bone);
        let centres = (0..grid.n[2])
            .map(|k| {
                let (mut sx, mut sy, mut count) = (0.0, 0.0, 0usize);
                for i in 0..layer_size {
                    if labels[k * layer_size + i] == bone {
                        sx += (i % grid.n[0]) as f64;
                        sy += (i / grid.n[0]) as f64;
                        count += 1;
                    }
                }
                (count > 0).then(|| {
                    [
                        grid.origin[0] + (sx / count as f64 + 0.5) * h,
                        grid.origin[1] + (sy / count as f64 + 0.5) * h,
                    ]
                })
            })
            .collect();
        bone_near.insert(bone, (field, centres));
    }
    // Tissue round 17: the space of the neurovascular bundles of each
    // around-bundles rule (crate::bundles).
    let mut bundle_masks: Vec<Option<Vec<bool>>> = Vec::with_capacity(rules.gaps.len());
    for gap in &rules.gaps {
        if gap.placement != Placement::AroundBundles {
            bundle_masks.push(None);
            continue;
        }
        let bundles = crate::bundles::load(root, gap, &levels)?;
        let sheath = gap.sheath_mm.as_ref().map_or(0.0, |s| s.value);
        bundle_masks.push(Some(crate::bundles::mask(&grid, &bundles, sheath)));
    }
    let mut reserved = vec![0usize; grid.n[2]];
    // Tissue round 18: the chosen bundles displace the muscle voxels the
    // atlas draws over them (research beats the atlas: R18b checked the
    // vessels' courses and sizes against measurement), where the bundle's
    // centreline runs inside the deep fascia. Each such voxel becomes the
    // rule's filler and counts toward the budget's share of its section.
    let mut displaced_of = vec![0usize; table.len()];
    for (g, gap) in rules.gaps.iter().enumerate() {
        let Some(rule) = gap
            .displace
            .as_ref()
            .filter(|d| gap.placement == Placement::AroundBundles && d.bundles != Displacing::None)
        else {
            continue;
        };
        let bundles = crate::bundles::load(root, gap, &levels)?;
        let inside_fascia = |p: &[f64; 3]| grid.voxel_of(p).is_some_and(|at| envelope[at]);
        let chosen: Vec<crate::bundles::Bundle> =
            crate::bundles::displacing(&bundles, rule.bundles)
                .into_iter()
                .flat_map(|b| crate::bundles::runs(b, inside_fascia))
                .collect();
        let sheath = gap.sheath_mm.as_ref().map_or(0.0, |s| s.value);
        let which = crate::bundles::which(&grid, &chosen, sheath);
        let ranges = if rule.levels.is_empty() {
            &gap.levels
        } else {
            &rule.levels
        };
        let open = |at: usize, current: u8| {
            let current = current as usize;
            let level = levels.level(z_of(at / layer_size));
            current != 0
                && current < gap_first
                && table[current].kind == Kind::Muscle
                && ranges.iter().any(|r| level >= r[0] && level < r[1])
        };
        let done = crate::bundles::displace(
            &mut labels,
            &mut thin,
            &which,
            open,
            rule.keep_tendons,
            (gap_first + g) as u8,
        );
        let name = |number: u8| chosen[number as usize - 1].name.clone();
        for (at, number, from) in done.moved {
            *log.displaced.entry((name(number), from)).or_default() += 1;
            displaced_of[from as usize] += 1;
            reserved[at / layer_size] += 1;
        }
        for ((number, from), count) in done.kept_tendon {
            *log.displace_kept_tendon
                .entry((name(number), from))
                .or_default() += count;
        }
    }
    let mut to_grow: Vec<usize> = Vec::new();
    for k in 0..grid.n[2] {
        let level = levels.level(z_of(k));
        for i in 0..layer_size {
            let at = k * layer_size + i;
            if !envelope[at] || labels[at] != 0 {
                continue;
            }
            let mut assigned = None;
            for (g, gap) in rules.gaps.iter().enumerate() {
                if !gap.levels.iter().any(|r| level >= r[0] && level < r[1]) {
                    continue;
                }
                match gap.placement {
                    Placement::Fill => {
                        assigned = Some(g);
                    }
                    Placement::NearBone => {
                        let reach = gap.reach_mm.as_ref().map_or(0.0, |r| r.value);
                        let bone = gap
                            .bone
                            .as_deref()
                            .and_then(|b| table.iter().position(|l| l.name == b))
                            .map(|b| b as u8);
                        let Some((field, centres)) = bone.and_then(|b| bone_near.get(&b)) else {
                            continue;
                        };
                        let Some(centre) = centres.get(k).copied().flatten() else {
                            continue;
                        };
                        let p = grid.centre(grid.ijk(at));
                        let (dx, dy) = (p[0] - centre[0], p[1] - centre[1]);
                        let distance = (field[at] as f64).sqrt() * h;
                        if dy.abs() >= dx.abs() && distance - 0.5 * h <= reach {
                            assigned = Some(g);
                        }
                    }
                    Placement::GrowToBudget => {
                        to_grow.push(at);
                        assigned = Some(usize::MAX);
                    }
                    Placement::AroundBundles => {
                        if bundle_masks[g].as_ref().is_some_and(|m| m[at]) {
                            assigned = Some(g);
                            log.bundle_empty_voxels += 1;
                            if let Some(count) = reserved.get_mut(k) {
                                *count += 1;
                            }
                        }
                    }
                }
                if assigned.is_some() {
                    break;
                }
            }
            match assigned {
                Some(g) if g != usize::MAX => labels[at] = (gap_first + g) as u8,
                Some(_) => {}
                None => {
                    // No rule for this level: the nearest rule's filler.
                    let g = rule_of_level(level, None)
                        .or_else(|| rule_of_level(level, Some(Placement::GrowToBudget)))
                        .unwrap_or(0);
                    labels[at] = (gap_first + g) as u8;
                }
            }
        }
    }
    // The space to grow into, and the filler that is left.
    let grow_rule = rules
        .gaps
        .iter()
        .position(|g| g.placement == Placement::GrowToBudget);
    // Round V2: by measured share (crate::grow), unless the distance rule
    // of P13 is chosen.
    let by_share = filler == FillerChoice::Anatomy
        && rules.choices.growth == GrowthChoice::Share
        && !rules.shares.is_empty();
    if let Some(g) = grow_rule.filter(|_| by_share) {
        let atlas_voxels: BTreeMap<u8, f64> = log
            .bodies
            .iter()
            .filter_map(|b| b.atlas_volume.map(|v| (b.label, v / (h * h * h))))
            .collect();
        let grown = crate::grow::by_share(
            &grid,
            &mut labels,
            &table,
            &crate::grow::Space {
                to_grow: &to_grow,
                envelope: &envelope,
                thin: &thin,
                filler_label: (gap_first + g) as u8,
                budget: rules.gaps[g].budget.as_ref().map_or(0.0, |b| b.value),
                levels: &levels,
                atlas_voxels: &atlas_voxels,
                margin_mm: rules.overlap.tendon_mm.value,
                reserved: &reserved,
                displaced: &displaced_of,
            },
            &rules.shares,
        )?;
        log.growth = grown.layers;
        log.shares = grown.shares;
        log.grown_unshared = grown.unshared;
        // A member that gave voxels keeps one piece; a stray piece goes to
        // its neighbours' label.
        let keep_muscles: Vec<bool> = table
            .iter()
            .enumerate()
            .map(|(i, l)| i > 0 && i < gap_first && l.kind == Kind::Muscle)
            .collect();
        log.share_pieces_moved = keep_largest_pieces(&grid, &mut labels, &keep_muscles, None);
    }
    if let Some(g) = grow_rule.filter(|_| !by_share) {
        let filler_label = (gap_first + g) as u8;
        let budget = rules.gaps[g].budget.as_ref().map_or(0.0, |b| b.value);
        let mut growable = vec![false; len];
        for &at in &to_grow {
            growable[at] = true;
        }
        let is_muscle: Vec<bool> = table.iter().map(|l| l.kind == Kind::Muscle).collect();
        let mut distance = vec![f64::INFINITY; len];
        let mut source = vec![0u8; len];
        if filler == FillerChoice::Anatomy {
            let steps = neighbours();
            let mut heap = BinaryHeap::new();
            for &at in &to_grow {
                let ijk = grid.ijk(at);
                for (d, length) in &steps {
                    if let Some(next) = step(&grid, ijk, *d) {
                        if is_muscle[labels[next] as usize] && length * h < distance[at] {
                            distance[at] = length * h;
                            source[at] = labels[next];
                        }
                    }
                }
                if distance[at].is_finite() {
                    heap.push(Front {
                        distance: distance[at],
                        index: at,
                    });
                }
            }
            while let Some(Front { distance: d, index }) = heap.pop() {
                if d > distance[index] {
                    continue;
                }
                let ijk = grid.ijk(index);
                for (s, length) in &steps {
                    if let Some(next) = step(&grid, ijk, *s) {
                        let through = d + length * h;
                        if growable[next] && through < distance[next] {
                            distance[next] = through;
                            source[next] = source[index];
                            heap.push(Front {
                                distance: through,
                                index: next,
                            });
                        }
                    }
                }
            }
        }
        // Per layer, the reach that leaves the budget's share as filler,
        // then smoothed along the arm over a few millimetres.
        let half_window = (5.0 / h).round() as usize;
        let mut reach = vec![f64::NAN; grid.n[2]];
        let mut inside_area = vec![0usize; grid.n[2]];
        let mut gap_area = vec![0usize; grid.n[2]];
        for k in 0..grid.n[2] {
            let base = k * layer_size;
            inside_area[k] = (base..base + layer_size).filter(|&a| envelope[a]).count();
            let mut here: Vec<f64> = (base..base + layer_size)
                .filter(|&a| growable[a])
                .map(|a| distance[a])
                .collect();
            gap_area[k] = here.len();
            if here.is_empty() {
                continue;
            }
            // The bundles' space counts toward the filler left (tissue
            // round 17).
            let keep =
                ((budget * inside_area[k] as f64).round() as usize).saturating_sub(reserved[k]);
            if filler == FillerChoice::Atlas || here.len() <= keep {
                reach[k] = 0.0;
                continue;
            }
            here.sort_by(f64::total_cmp);
            // Grow into the nearest `len - keep` voxels.
            let grown = here.len() - keep;
            let edge = here[grown - 1];
            reach[k] = if edge.is_finite() {
                edge
            } else {
                f64::INFINITY
            };
        }
        let smoothed: Vec<f64> = (0..grid.n[2])
            .map(|k| {
                if reach[k].is_nan() {
                    return f64::NAN;
                }
                let lo = k.saturating_sub(half_window);
                let hi = (k + half_window).min(grid.n[2] - 1);
                let values: Vec<f64> = (lo..=hi)
                    .map(|j| reach[j])
                    .filter(|r| r.is_finite())
                    .collect();
                if values.is_empty() {
                    reach[k]
                } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            })
            .collect();
        for k in 0..grid.n[2] {
            let base = k * layer_size;
            let mut filler_left = 0;
            for at in base..base + layer_size {
                if !growable[at] {
                    continue;
                }
                if filler == FillerChoice::Anatomy && source[at] != 0 && distance[at] <= smoothed[k]
                {
                    labels[at] = source[at];
                } else {
                    labels[at] = filler_label;
                    filler_left += 1;
                }
            }
            if gap_area[k] > 0 {
                log.growth.push(GrowthLayer {
                    z: z_of(k),
                    inside: inside_area[k] as f64 * h * h,
                    gap: gap_area[k] as f64 * h * h,
                    filler: filler_left as f64 * h * h,
                    reach: smoothed[k],
                    bundles: reserved[k] as f64 * h * h,
                });
            }
        }
    }
    let counts = count(&labels);
    for body in &mut log.bodies {
        body.grown = counts[body.label as usize];
    }

    // The deep fascia covers the vessels known to run under it, too. Last,
    // so that no muscle gains from the room: it is the vessels' and the
    // loose tissue's round them.
    if let Some(deep) = &rules.envelope.deep_vessels {
        let vessels = crate::bundles::vessels(root, &deep.vessels)?;
        let tubes = crate::bundles::which(&grid, &vessels, deep.sheath_mm.value);
        let wider = closed(&grid, closing, |i| envelope[i] || tubes[i] != 0);
        // The label a vessel's own channel has, by the vessel's file.
        let channel = |file: &str| {
            rules.gaps.iter().position(|gap| {
                let vessels = gap.bundles.iter().filter_map(|b| b.vessel.as_deref());
                gap.placement == Placement::AroundBundles && vessels.into_iter().any(|v| v == file)
            })
        };
        let channels: Vec<Option<usize>> = deep.vessels.iter().map(|v| channel(v)).collect();
        for at in (0..len).filter(|&at| wider[at] && !envelope[at]) {
            let level = levels.level(z_of(grid.ijk(at)[2]));
            let own = usize::from(tubes[at])
                .checked_sub(1)
                .and_then(|vessel| channels[vessel])
                .filter(|&g| {
                    let mut within = rules.gaps[g].levels.iter();
                    within.any(|r| level >= r[0] && level < r[1])
                });
            let around = || {
                rule_of_level(level, Some(Placement::Fill))
                    .or_else(|| rule_of_level(level, Some(Placement::GrowToBudget)))
            };
            let gap = own.or_else(around).unwrap_or(0);
            labels[at] = (gap_first + gap) as u8;
            log.deep_vessel_voxels += 1;
        }
        envelope = wider;
    }

    // 6. The layers outside the envelope.
    let thickness = layer_thicknesses(root, rules)?;
    if !thickness.is_empty() {
        let field = squared_distance(grid.n, |i| envelope[i]);
        let centres: Vec<Option<[f64; 2]>> = (0..grid.n[2])
            .map(|k| {
                let (mut sx, mut sy, mut c) = (0.0, 0.0, 0usize);
                for i in 0..layer_size {
                    if envelope[k * layer_size + i] {
                        sx += (i % grid.n[0]) as f64;
                        sy += (i / grid.n[0]) as f64;
                        c += 1;
                    }
                }
                (c > 0).then(|| {
                    [
                        grid.origin[0] + (sx / c as f64 + 0.5) * h,
                        grid.origin[1] + (sy / c as f64 + 0.5) * h,
                    ]
                })
            })
            .collect();
        for (k, centre) in centres.iter().enumerate() {
            let Some(centre) = *centre else {
                continue;
            };
            let level = levels.level(z_of(k));
            for i in 0..layer_size {
                let at = k * layer_size + i;
                if envelope[at] {
                    continue;
                }
                let depth = (field[at] as f64).sqrt() * h - 0.5 * h;
                let angle = side_angle(grid.centre(grid.ijk(at)), centre);
                let mut outer = 0.0;
                for (l, t) in thickness.iter().enumerate() {
                    outer += t.at(angle, level);
                    if depth < outer {
                        labels[at] = (layer_first + l) as u8;
                        break;
                    }
                }
            }
        }
    }

    Ok(Volume {
        grid,
        labels,
        table,
        levels,
        log,
        envelope,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stray_piece_goes_to_its_neighbours_label() {
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [6, 3, 3],
        };
        let mut labels = vec![2u8; grid.len()];
        // Label 1: a block of four and a lone voxel inside label 2.
        for i in 0..4 {
            labels[grid.index(i, 1, 1)] = 1;
        }
        labels[grid.index(5, 0, 0)] = 1;
        let keep = vec![false, true, false];
        let moved = keep_largest_pieces(&grid, &mut labels, &keep, None);
        assert_eq!(moved.get(&1), Some(&1));
        assert_eq!(labels[grid.index(5, 0, 0)], 2);
        assert_eq!(labels[grid.index(0, 1, 1)], 1);
    }

    #[test]
    fn the_layer_thickness_interpolates_round_and_along() {
        let mut values = [[[0.0; 4]; 3]; 2];
        values[0][1] = [1.0, 2.0, 3.0, 4.0];
        values[0][0] = [1.0, 2.0, 3.0, 4.0];
        values[0][2] = [3.0, 3.0, 3.0, 3.0];
        let t = LayerThickness {
            values,
            places: [[0.25, 0.5, 0.75], [0.25, 0.5, 0.75]],
        };
        assert!((t.at(45.0, 0.5) - 1.5).abs() < 1e-12);
        assert!((t.at(315.0, 0.4) - 2.5).abs() < 1e-12);
        assert!((t.at(0.0, 0.625) - 2.0).abs() < 1e-12);
        // Across the elbow, from the last site above it to the first below;
        // beyond the first and the last site, as there.
        assert!((t.at(0.0, 0.9) - 2.1).abs() < 1e-12);
        assert!((t.at(0.0, 1.0) - 1.5).abs() < 1e-12);
        assert!((t.at(90.0, 0.1) - 2.0).abs() < 1e-12);
        assert!(t.at(0.0, 1.9).abs() < 1e-12);
    }

    #[test]
    fn the_side_angle_runs_from_anterior_to_lateral() {
        // Anterior is the atlas's −y, lateral (right arm) its −x.
        assert!((side_angle([0.0, -1.0, 0.0], [0.0, 0.0]) - 0.0).abs() < 1e-9);
        assert!((side_angle([-1.0, 0.0, 0.0], [0.0, 0.0]) - 90.0).abs() < 1e-9);
        assert!((side_angle([0.0, 1.0, 0.0], [0.0, 0.0]) - 180.0).abs() < 1e-9);
        assert!((side_angle([1.0, 0.0, 0.0], [0.0, 0.0]) - 270.0).abs() < 1e-9);
    }
}
