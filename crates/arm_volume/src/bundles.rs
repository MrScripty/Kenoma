//! Tissue round 17: the space the arm's neurovascular bundles take inside
//! the deep fascia, which the muscles never grow into.
//!
//! The volume's filler was grown to a measured share of each section
//! (`intermuscular_filler`, R14f section 1.3) without regard to where the
//! vessels and nerves run, so a muscle could grow over the brachial artery.
//! A gap rule with `placement = "around-bundles"` keeps, of the space no
//! body claims, every voxel within a bundle's radius and a sheath round it
//! of a vessel's or nerve's centreline; those voxels count toward the
//! grow-to-budget filler's share of their section (the budget includes the
//! bundles, R14f section 1.3), so the muscles take the rest of the gap
//! only until that share is left.
//!
//! - **Vessels**: the repaired BodyParts3D centrelines of
//!   `models/atlas/bodyparts3d/vessels_interim/centrelines.json` (points
//!   every 2 mm, sections every 5 mm with the equivalent diameter of the
//!   vessel's own surface; `reports/vessels-geometry-interim.md`).
//! - **Nerves**: the coarse paths of `models/arm/volume/nerve-paths.json`
//!   (R18a's AnatomicMaps annotations, ordered by height,
//!   `tools/meshes/nerve_paths_from_annotations.py`), each a round nerve of
//!   its measured cross-sectional area in the upper arm or the forearm.

use std::path::Path;

use crate::grid::Grid;
use crate::label::ArmLevels;
use crate::rules::GapRule;
use crate::{sources, VolumeError};

/// The vessel centrelines, relative to the repository root.
pub const VESSELS: &str = "models/atlas/bodyparts3d/vessels_interim/centrelines.json";
/// The nerve paths, relative to the repository root.
pub const NERVES: &str = "models/arm/volume/nerve-paths.json";

/// One bundle as a polyline in the atlas frame (mm) with its radius at
/// each point (mm).
#[derive(Clone, Debug, PartialEq)]
pub struct Bundle {
    pub name: String,
    pub points: Vec<[f64; 3]>,
    pub radii: Vec<f64>,
}

fn number(value: &serde_json::Value, what: &str) -> Result<f64, VolumeError> {
    value
        .as_f64()
        .ok_or_else(|| VolumeError::Input(format!("{what} is not a number")))
}

fn point(value: &serde_json::Value, what: &str) -> Result<[f64; 3], VolumeError> {
    let list = value
        .as_array()
        .filter(|l| l.len() == 3)
        .ok_or_else(|| VolumeError::Input(format!("{what} is not a point")))?;
    Ok([
        number(&list[0], what)?,
        number(&list[1], what)?,
        number(&list[2], what)?,
    ])
}

/// The bundles of `gap`, read from the vessel and nerve files under `root`.
pub fn load(root: &Path, gap: &GapRule, levels: &ArmLevels) -> Result<Vec<Bundle>, VolumeError> {
    let read = |file: &str| -> Result<serde_json::Value, VolumeError> {
        serde_json::from_str(&sources::read(&root.join(file))?)
            .map_err(|error| VolumeError::Input(format!("{file}: {error}")))
    };
    let vessels = gap
        .bundles
        .iter()
        .any(|b| b.vessel.is_some())
        .then(|| read(VESSELS))
        .transpose()?;
    let nerves = gap
        .bundles
        .iter()
        .any(|b| b.nerve.is_some())
        .then(|| read(NERVES))
        .transpose()?;
    let mut out = Vec::new();
    for bundle in &gap.bundles {
        match (&bundle.vessel, &bundle.nerve) {
            (Some(file), None) => {
                let entry = vessels
                    .as_ref()
                    .and_then(|v| v["files"].get(file))
                    .ok_or_else(|| VolumeError::Rules(format!("no vessel centreline `{file}`")))?;
                let what = format!("vessel `{file}`");
                let points: Vec<[f64; 3]> = entry["points_mm"]
                    .as_array()
                    .ok_or_else(|| VolumeError::Input(format!("{what} has no points")))?
                    .iter()
                    .map(|p| point(p, &what))
                    .collect::<Result<_, _>>()?;
                let stations: Vec<(f64, f64)> = entry["stations"]
                    .as_array()
                    .ok_or_else(|| VolumeError::Input(format!("{what} has no stations")))?
                    .iter()
                    .map(|s| {
                        Ok((
                            number(&s["s_mm"], &what)?,
                            number(&s["diameter_mm"], &what)?,
                        ))
                    })
                    .collect::<Result<_, VolumeError>>()?;
                if points.len() < 2 || stations.is_empty() {
                    return Err(VolumeError::Input(format!("{what} is too short")));
                }
                // Each point's radius: the diameter of the station nearest
                // along the centreline, over two.
                let mut along = 0.0;
                let mut radii = Vec::with_capacity(points.len());
                for (i, p) in points.iter().enumerate() {
                    if i > 0 {
                        along += distance(&points[i - 1], p);
                    }
                    let nearest = stations
                        .iter()
                        .min_by(|a, b| (a.0 - along).abs().total_cmp(&(b.0 - along).abs()))
                        .map_or(0.0, |s| s.1);
                    radii.push(0.5 * nearest);
                }
                out.push(Bundle {
                    name: bundle.name.clone(),
                    points,
                    radii,
                });
            }
            (None, Some(key)) => {
                let entry = nerves
                    .as_ref()
                    .and_then(|v| v["nerves"].get(key))
                    .ok_or_else(|| VolumeError::Rules(format!("no nerve path `{key}`")))?;
                let what = format!("nerve `{key}`");
                let points: Vec<[f64; 3]> = entry["points_mm"]
                    .as_array()
                    .ok_or_else(|| VolumeError::Input(format!("{what} has no points")))?
                    .iter()
                    .map(|p| point(p, &what))
                    .collect::<Result<_, _>>()?;
                let (Some(upper), Some(fore)) =
                    (&bundle.area_upper_arm_mm2, &bundle.area_forearm_mm2)
                else {
                    return Err(VolumeError::Rules(format!(
                        "nerve `{key}` needs its areas in the upper arm and the forearm"
                    )));
                };
                let radius = |area: f64| (area / std::f64::consts::PI).sqrt();
                let radii = points
                    .iter()
                    .map(|p| {
                        if levels.level(p[2]) < 1.0 {
                            radius(upper.value)
                        } else {
                            radius(fore.value)
                        }
                    })
                    .collect();
                out.push(Bundle {
                    name: bundle.name.clone(),
                    points,
                    radii,
                });
            }
            _ => {
                return Err(VolumeError::Rules(format!(
                    "bundle `{}` names neither one vessel nor one nerve",
                    bundle.name
                )))
            }
        }
    }
    Ok(out)
}

fn distance(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Every voxel of `grid` whose centre lies within a bundle's radius plus
/// `sheath` (mm) of its polyline (the radius taken linearly between the
/// points of a segment).
pub fn mask(grid: &Grid, bundles: &[Bundle], sheath: f64) -> Vec<bool> {
    let mut inside = vec![false; grid.len()];
    let h = grid.h;
    for bundle in bundles {
        for (i, pair) in bundle.points.windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]];
            let (ra, rb) = (bundle.radii[i] + sheath, bundle.radii[i + 1] + sheath);
            let reach = ra.max(rb);
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let length2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            let range = |axis: usize| -> Option<(usize, usize)> {
                let lo = a[axis].min(b[axis]) - reach;
                let hi = a[axis].max(b[axis]) + reach;
                let first = ((lo - grid.origin[axis]) / h - 0.5).floor().max(0.0) as usize;
                let last = ((hi - grid.origin[axis]) / h - 0.5).ceil();
                if last < 0.0 {
                    return None;
                }
                let last = (last as usize).min(grid.n[axis].saturating_sub(1));
                (first <= last).then_some((first, last))
            };
            let (Some(x), Some(y), Some(z)) = (range(0), range(1), range(2)) else {
                continue;
            };
            for k in z.0..=z.1 {
                for j in y.0..=y.1 {
                    for i in x.0..=x.1 {
                        let p = grid.centre([i, j, k]);
                        let w = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
                        let t = if length2 > 0.0 {
                            ((w[0] * d[0] + w[1] * d[1] + w[2] * d[2]) / length2).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let near = [a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2]];
                        if distance(&p, &near) <= ra + t * (rb - ra) {
                            inside[grid.index(i, j, k)] = true;
                        }
                    }
                }
            }
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bundle_keeps_the_voxels_within_its_radius_and_sheath() {
        let grid = Grid {
            origin: [0.0, 0.0, 0.0],
            h: 1.0,
            n: [21, 21, 21],
        };
        let bundle = Bundle {
            name: "straight".into(),
            points: vec![[10.5, 10.5, 2.0], [10.5, 10.5, 17.0]],
            radii: vec![2.0, 2.0],
        };
        let kept = mask(&grid, &[bundle], 0.5);
        // At mid-height: the voxel centres within 2.5 mm of the axis.
        let k = 10;
        let mut count = 0;
        for j in 0..21 {
            for i in 0..21 {
                let p = grid.centre([i, j, k]);
                let r = ((p[0] - 10.5).powi(2) + (p[1] - 10.5).powi(2)).sqrt();
                assert_eq!(kept[grid.index(i, j, k)], r <= 2.5, "at ({i}, {j})");
                count += usize::from(r <= 2.5);
            }
        }
        assert!(count > 12 && count < 30, "{count} voxels across");
        // Nothing beyond the ends' reach.
        assert!(!kept[grid.index(10, 10, 20)]);
    }
}
