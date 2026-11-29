//! Round V2: soft tissues the solver treats as rigid obstacles carried by a
//! bone.
//!
//! The solver has no body for the elbow's fat pads or its capsule, so the
//! space they fill would be empty to the muscles that lie on them (P22
//! section 2.3: the medial head of triceps over the olecranon fossa). An
//! `[[obstacle]]` rule makes that space a rigid surface carried by a bone:
//! in each layer of the rule's levels, the voxels inside the convex hull of
//! the bone's section (with its cartilage) that the bone does not fill (a
//! fossa, filled to its rims), on the bone's `side`, within `reach_mm` of
//! the bone, less every muscle
//! and `clearance_mm` round it in the atlas pose. The fossa's contents are
//! confined fat under the capsule: incompressible, so a load across them
//! reaches the bone, and free to slide along the muscle, which a
//! frictionless rigid surface represents (see the rules file for sources).

use crate::grid::{squared_distance, Grid};
use crate::label::{keep_largest_pieces, Volume};
use crate::rules::{Kind, ObstacleRule};
use crate::surface;
use crate::VolumeError;

/// One obstacle's voxels and its surface (atlas frame, mm).
pub struct Obstacle {
    pub name: String,
    pub tissue: String,
    pub carried_by: String,
    pub source: String,
    pub voxels: usize,
    /// Its voxels by the label they carry in the volume.
    pub by_label: Vec<(u8, usize)>,
    /// Its voxels.
    pub indices: Vec<usize>,
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

fn side_holds(side: &str, d: [f64; 2]) -> Result<bool, VolumeError> {
    // Atlas frame: y is back, x to the subject's left (medial for the
    // right arm).
    Ok(match side {
        "posterior" => d[1] >= d[0].abs(),
        "anterior" => -d[1] >= d[0].abs(),
        "any" => true,
        other => {
            return Err(VolumeError::Rules(format!(
                "obstacle side `{other}`: posterior, anterior or any"
            )))
        }
    })
}

/// The obstacles of `rules` on the labelled volume, with their surfaces on
/// cells of `factor` voxels.
pub fn build(
    volume: &Volume,
    rules: &[ObstacleRule],
    factor: usize,
    smoothing_rounds: usize,
    clamp: f64,
) -> Result<Vec<Obstacle>, VolumeError> {
    let grid = &volume.grid;
    let labels = &volume.labels;
    let h = grid.h;
    let layer_size = grid.n[0] * grid.n[1];
    let is_muscle: Vec<bool> = volume
        .table
        .iter()
        .map(|l| l.kind == Kind::Muscle)
        .collect();
    let mut out = Vec::new();
    for rule in rules {
        let mut set = vec![false; volume.table.len()];
        for name in std::iter::once(&rule.bone).chain(&rule.with) {
            let id = volume.label(name).ok_or_else(|| {
                VolumeError::Rules(format!("obstacle `{}` names `{name}`, no label", rule.name))
            })?;
            set[id as usize] = true;
        }
        let bone = volume
            .label(&rule.bone)
            .ok_or_else(|| VolumeError::Rules(format!("obstacle `{}`: no bone", rule.name)))?;
        let reach = rule.reach_mm.value / h;
        let clearance = rule.clearance_mm.value / h;
        let near = squared_distance(grid.n, |i| set[labels[i] as usize]);
        let muscle = squared_distance(grid.n, |i| is_muscle[labels[i] as usize]);
        let mut mask = vec![false; labels.len()];
        for k in 0..grid.n[2] {
            let level = volume.levels.level(grid.origin[2] + (k as f64 + 0.5) * h);
            if !rule.levels.iter().any(|l| level >= l[0] && level < l[1]) {
                continue;
            }
            // The bone's section in this layer, its centre and its convex
            // hull (its concavities filled to their rims).
            let base = k * layer_size;
            let mut points = Vec::new();
            let (mut sx, mut sy) = (0.0, 0.0);
            for i in 0..layer_size {
                if set[labels[base + i] as usize] {
                    let p = [(i % grid.n[0]) as f64, (i / grid.n[0]) as f64];
                    if labels[base + i] == bone {
                        sx += p[0];
                        sy += p[1];
                    }
                    points.push(p);
                }
            }
            let bone_count = (0..layer_size)
                .filter(|&i| labels[base + i] == bone)
                .count();
            if bone_count == 0 {
                continue;
            }
            let centre = [sx / bone_count as f64, sy / bone_count as f64];
            let hull = convex_hull(&mut points);
            for (i, slot) in mask[base..base + layer_size].iter_mut().enumerate() {
                let at = base + i;
                if set[labels[at] as usize]
                    || f64::from(near[at]) > reach * reach
                    || f64::from(muscle[at]) <= clearance * clearance
                {
                    continue;
                }
                let p = [(i % grid.n[0]) as f64, (i / grid.n[0]) as f64];
                if inside_hull(&hull, p)
                    && side_holds(&rule.side, [p[0] - centre[0], p[1] - centre[1]])?
                {
                    *slot = true;
                }
            }
        }
        drop(near);
        drop(muscle);
        // One piece.
        let mut binary: Vec<u8> = mask.iter().map(|&m| u8::from(m)).collect();
        keep_largest_pieces(grid, &mut binary, &[false, true], Some(0));
        let voxels = binary.iter().filter(|&&b| b == 1).count();
        let mut by: Vec<usize> = vec![0; volume.table.len()];
        for (at, &b) in binary.iter().enumerate() {
            if b == 1 {
                by[labels[at] as usize] += 1;
            }
        }
        let by_label: Vec<(u8, usize)> = by
            .iter()
            .enumerate()
            .filter(|(_, &c)| c > 0)
            .map(|(l, &c)| (l as u8, c))
            .collect();
        if voxels == 0 {
            return Err(VolumeError::Rules(format!(
                "obstacle `{}` holds no voxel",
                rule.name
            )));
        }
        let (vertices, triangles) = surface_of(grid, &binary, factor, smoothing_rounds, clamp);
        out.push(Obstacle {
            name: rule.name.clone(),
            tissue: rule.tissue.clone(),
            carried_by: rule.carried_by.clone(),
            source: rule.source.clone(),
            voxels,
            by_label,
            indices: binary
                .iter()
                .enumerate()
                .filter(|(_, &b)| b == 1)
                .map(|(i, _)| i)
                .collect(),
            vertices,
            triangles,
        });
    }
    Ok(out)
}

/// The convex hull of `points` (counter-clockwise; Andrew's monotone chain).
fn convex_hull(points: &mut [[f64; 2]]) -> Vec<[f64; 2]> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut hull: Vec<[f64; 2]> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let iter: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for &p in iter {
            while hull.len() >= start + 2
                && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    hull
}

/// Whether `p` lies inside (or on) the counter-clockwise hull.
fn inside_hull(hull: &[[f64; 2]], p: [f64; 2]) -> bool {
    if hull.len() < 3 {
        return false;
    }
    (0..hull.len()).all(|i| {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) >= -1e-9
    })
}

/// The closed outward surface of the voxels labelled 1, on cells of
/// `factor` voxels, cropped to their bounds.
fn surface_of(
    grid: &Grid,
    binary: &[u8],
    factor: usize,
    rounds: usize,
    clamp: f64,
) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let mut lo = [usize::MAX; 3];
    let mut hi = [0usize; 3];
    for (at, &b) in binary.iter().enumerate() {
        if b == 1 {
            let ijk = grid.ijk(at);
            for a in 0..3 {
                lo[a] = lo[a].min(ijk[a]);
                hi[a] = hi[a].max(ijk[a]);
            }
        }
    }
    // Crop to whole cells.
    let lo = lo.map(|l| (l / factor) * factor);
    let n = [0, 1, 2].map(|a| ((hi[a] + 1 - lo[a]).div_ceil(factor)) * factor);
    let sub = Grid {
        origin: [0, 1, 2].map(|a| grid.origin[a] + lo[a] as f64 * grid.h),
        h: grid.h,
        n,
    };
    let mut local = vec![0u8; sub.len()];
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                let (gi, gj, gk) = (lo[0] + i, lo[1] + j, lo[2] + k);
                if gi < grid.n[0] && gj < grid.n[1] && gk < grid.n[2] {
                    local[sub.index(i, j, k)] = binary[grid.index(gi, gj, gk)];
                }
            }
        }
    }
    let (coarse, mut cells) = surface::coarsen(&sub, &local, factor);
    keep_largest_pieces(&coarse, &mut cells, &[false, true], Some(0));
    let (padded_grid, mut padded) = surface::padded(&coarse, &cells);
    // The outside is the stronger label: the repair never grows the
    // obstacle toward the muscles.
    surface::make_manifold(&padded_grid, &mut padded, &[0, 1], 200);
    keep_largest_pieces(&padded_grid, &mut padded, &[false, true], Some(0));
    let surfaces = surface::extract(&padded_grid, &padded, rounds, clamp);
    let (vertices, triangles, _) = surfaces.body(1);
    (vertices, triangles)
}

/// What a muscle rests on that the solver does not see: per neighbour label
/// that is no solver body, the area of the muscle's voxel faces on it within
/// `deep_mm` of a bone, split by how far the neighbouring voxel lies from
/// the nearest solver body or obstacle (within 2 mm, 2-5 mm, beyond 5 mm),
/// mm².
pub fn resting(
    volume: &Volume,
    obstacles: &[Obstacle],
    muscle: u8,
    solver: &[u8],
    bones: &[u8],
    deep_mm: f64,
) -> Vec<(u8, [f64; 3])> {
    let grid = &volume.grid;
    let labels = &volume.labels;
    let h = grid.h;
    let mut solid = vec![false; labels.len()];
    for (at, slot) in solid.iter_mut().enumerate() {
        *slot = labels[at] != muscle && solver.contains(&labels[at]);
    }
    for o in obstacles {
        for &at in &o.indices {
            solid[at] = true;
        }
    }
    let to_solid = squared_distance(grid.n, |i| solid[i]);
    let to_bone = squared_distance(grid.n, |i| bones.contains(&labels[i]));
    let mut out: std::collections::BTreeMap<u8, [f64; 3]> = std::collections::BTreeMap::new();
    let faces: [[i64; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    for at in 0..labels.len() {
        if labels[at] != muscle {
            continue;
        }
        let ijk = grid.ijk(at);
        for d in faces {
            let mut n = [0usize; 3];
            let mut ok = true;
            for a in 0..3 {
                let v = ijk[a] as i64 + d[a];
                if v < 0 || v >= grid.n[a] as i64 {
                    ok = false;
                    break;
                }
                n[a] = v as usize;
            }
            if !ok {
                continue;
            }
            let next = grid.index(n[0], n[1], n[2]);
            let l = labels[next];
            if l == muscle || solid[next] || f64::from(to_bone[next]).sqrt() * h > deep_mm {
                continue;
            }
            let gap = f64::from(to_solid[next]).sqrt() * h;
            let slot = out.entry(l).or_insert([0.0; 3]);
            let bin = if gap <= 2.0 {
                0
            } else if gap <= 5.0 {
                1
            } else {
                2
            };
            slot[bin] += h * h;
        }
    }
    out.into_iter().collect()
}
