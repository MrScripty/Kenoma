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
//! - **Nerves** (nerves round 3): the nerve lines of
//!   `models/arm/nerves/nerves.json` (nerves rounds 1 and 2: R18a's
//!   annotations corrected by the measured landmarks, through the measured
//!   fixed points), each along its course in the arm's reference pose, the
//!   atlas pose the volume is built in, round its held cylinders
//!   ([`biomech_arm::nerves::NerveSet::reference_course`]); each a round
//!   nerve of its measured cross-sectional area in the upper arm or the
//!   forearm. They replace R18a's coarse annotated trunks
//!   (`models/arm/volume/nerve-paths.json`, tissue round 17), which ran as
//!   straight segments between a few annotated points.
//!
//! Tissue round 18: with a rule's `displace`, the chosen bundles (the
//! vessels, whose geometry R18b checked against measurement) also take the
//! muscle voxels the atlas draws over them ([`displacing`], [`which`]), so
//! that a vessel's measured channel wins over the atlas's muscle surface.

use std::path::Path;

use crate::grid::Grid;
use crate::label::ArmLevels;
use crate::rules::GapRule;
use crate::{sources, VolumeError};

/// The vessel centrelines, relative to the repository root.
pub const VESSELS: &str = "models/atlas/bodyparts3d/vessels_interim/centrelines.json";

/// One bundle as a polyline in the atlas frame (mm) with its radius at
/// each point (mm).
#[derive(Clone, Debug, PartialEq)]
pub struct Bundle {
    pub name: String,
    pub points: Vec<[f64; 3]>,
    pub radii: Vec<f64>,
    /// A vessel (from the repaired centrelines) rather than a nerve.
    pub vessel: bool,
    /// Whether it may displace muscle under its rule's `displace` (tissue
    /// round 18; `displaces` in the rules, true unless set false).
    pub displaces: bool,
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

/// The vessels' centrelines file under `root`.
fn read_vessels(root: &Path) -> Result<serde_json::Value, VolumeError> {
    parse_vessels(&sources::read(&root.join(VESSELS))?)
}

fn parse_vessels(text: &str) -> Result<serde_json::Value, VolumeError> {
    serde_json::from_str(text).map_err(|error| VolumeError::Input(format!("{VESSELS}: {error}")))
}

/// The centreline of the vessel `file` and its radius at each point (mm).
#[allow(clippy::type_complexity)]
fn tube(
    vessels: Option<&serde_json::Value>,
    file: &str,
) -> Result<(Vec<[f64; 3]>, Vec<f64>), VolumeError> {
    let entry = vessels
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
    Ok((points, radii))
}

/// The vessels in the files `files`, each under its file's name.
pub fn vessels(root: &Path, files: &[String]) -> Result<Vec<Bundle>, VolumeError> {
    vessels_in(&sources::read(&root.join(VESSELS))?, files)
}

/// As [`vessels`], from the text of the centrelines' file.
pub fn vessels_in(text: &str, files: &[String]) -> Result<Vec<Bundle>, VolumeError> {
    let all = parse_vessels(text)?;
    let bundle = |file: &String| {
        let (points, radii) = tube(Some(&all), file)?;
        Ok(Bundle {
            name: file.clone(),
            points,
            radii,
            vessel: true,
            displaces: false,
        })
    };
    files.iter().map(bundle).collect()
}

/// The bundles of `gap`, read from the vessel and nerve files under `root`.
pub fn load(root: &Path, gap: &GapRule, levels: &ArmLevels) -> Result<Vec<Bundle>, VolumeError> {
    let vessels = gap
        .bundles
        .iter()
        .any(|b| b.vessel.is_some())
        .then(|| read_vessels(root))
        .transpose()?;
    let vessels = vessels.as_ref();
    let nerves = gap
        .bundles
        .iter()
        .any(|b| b.nerve.is_some())
        .then(nerve_lines)
        .transpose()?;
    let mut out = Vec::new();
    for bundle in &gap.bundles {
        match (&bundle.vessel, &bundle.nerve) {
            (Some(file), None) => {
                let (points, radii) = tube(vessels, file)?;
                out.push(Bundle {
                    name: bundle.name.clone(),
                    points,
                    radii,
                    vessel: true,
                    displaces: bundle.displaces.unwrap_or(true),
                });
            }
            (None, Some(key)) => {
                let (arm, set) = nerves
                    .as_ref()
                    .ok_or_else(|| VolumeError::Input("no nerve lines".into()))?;
                let points: Vec<[f64; 3]> = set
                    .reference_course(arm, key)
                    .ok_or_else(|| VolumeError::Rules(format!("no nerve line `{key}`")))?
                    .map_err(|error| VolumeError::Input(format!("nerve line `{key}`: {error}")))?
                    .iter()
                    .map(|p| crate::sources::world_to_atlas([p.x, p.y, p.z]))
                    .collect();
                if points.len() < 2 {
                    return Err(VolumeError::Input(format!(
                        "nerve line `{key}` is too short"
                    )));
                }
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
                    vessel: false,
                    displaces: bundle.displaces.unwrap_or(true),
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

/// The arm and its nerve lines (`models/arm/nerves/nerves.json` on the
/// committed arm, both compiled into `biomech_arm`).
fn nerve_lines() -> Result<(biomech_arm::Arm, biomech_arm::nerves::NerveSet), VolumeError> {
    let arm = biomech_arm::Arm::atlas_as_drawn(biomech::model::Tendon::Rigid)
        .map_err(|error| VolumeError::Input(format!("the arm: {error}")))?;
    let set = biomech_arm::nerves::NerveSet::atlas(&arm)
        .map_err(|error| VolumeError::Input(format!("the nerve lines: {error}")))?;
    Ok((arm, set))
}

fn distance(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Every voxel of `grid` whose centre lies within a bundle's radius plus
/// `sheath` (mm) of its polyline (the radius taken linearly between the
/// points of a segment).
pub fn mask(grid: &Grid, bundles: &[Bundle], sheath: f64) -> Vec<bool> {
    which(grid, bundles, sheath)
        .into_iter()
        .map(|b| b != 0)
        .collect()
}

/// The parts of `bundle` whose centreline points satisfy `keep`, each a run
/// of consecutive points (tissue round 18: the stretches of a vessel that
/// run inside the deep fascia, so that a vein drawn in the subcutaneous fat
/// never displaces the muscle under it).
pub fn runs(bundle: &Bundle, keep: impl Fn(&[f64; 3]) -> bool) -> Vec<Bundle> {
    let mut out = Vec::new();
    let mut current: Option<Bundle> = None;
    for (p, r) in bundle.points.iter().zip(&bundle.radii) {
        if keep(p) {
            let run = current.get_or_insert_with(|| Bundle {
                name: bundle.name.clone(),
                points: Vec::new(),
                radii: Vec::new(),
                vessel: bundle.vessel,
                displaces: bundle.displaces,
            });
            run.points.push(*p);
            run.radii.push(*r);
        } else if let Some(run) = current.take() {
            out.push(run);
        }
    }
    out.extend(current);
    out
}

/// The bundles of `all` that displace muscle under `choice`.
pub fn displacing(all: &[Bundle], choice: crate::rules::Displacing) -> Vec<&Bundle> {
    use crate::rules::Displacing;
    all.iter()
        .filter(|b| b.displaces)
        .filter(|b| match choice {
            Displacing::None => false,
            Displacing::Vessels => b.vessel,
            Displacing::All => true,
        })
        .collect()
}

/// What [`displace`] did: each voxel it moved, with the number of the
/// bundle (counted from 1, as [`which`] gives it) and the label it took the
/// voxel from; and per (bundle number, label) the tendon voxels it left.
#[derive(Debug, Default, PartialEq)]
pub struct Displaced {
    pub moved: Vec<(usize, u8, u8)>,
    pub kept_tendon: std::collections::BTreeMap<(u8, u8), usize>,
}

/// Tissue round 18: gives label `to` every voxel inside a bundle's tube
/// (`which`, from [`which`]) whose current label `open` accepts (a muscle,
/// in the rule's levels), except, with `keep_tendons`, the voxels the
/// tendon rule made tendon (`thin`).
pub fn displace(
    labels: &mut [u8],
    thin: &mut [bool],
    which: &[u8],
    open: impl Fn(usize, u8) -> bool,
    keep_tendons: bool,
    to: u8,
) -> Displaced {
    let mut out = Displaced::default();
    for (at, &number) in which.iter().enumerate() {
        if number == 0 || !open(at, labels[at]) {
            continue;
        }
        if keep_tendons && thin[at] {
            *out.kept_tendon.entry((number, labels[at])).or_default() += 1;
            continue;
        }
        out.moved.push((at, number, labels[at]));
        labels[at] = to;
        thin[at] = false;
    }
    out
}

/// As [`mask`], with each voxel given the number of the first bundle of
/// `bundles` (counted from 1) whose tube holds it, 0 for none (at most 255
/// bundles).
pub fn which(grid: &Grid, bundles: &[Bundle], sheath: f64) -> Vec<u8> {
    let mut inside = vec![0u8; grid.len()];
    let h = grid.h;
    for (number, bundle) in bundles.iter().enumerate() {
        let number = u8::try_from(number + 1).unwrap_or(u8::MAX);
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
                        let at = grid.index(i, j, k);
                        if inside[at] == 0 && distance(&p, &near) <= ra + t * (rb - ra) {
                            inside[at] = number;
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
            vessel: true,
            displaces: true,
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

    #[test]
    fn a_vessel_displaces_muscle_but_not_tendon_bone_or_its_stretch_outside() {
        // Labels: 1 a muscle filling x < 10, 2 a bone filling x >= 14, 0
        // the gap between; a vessel along y at x = 11.5, radius 3, from
        // z = 2 to 17, whose last stretch (z > 12) runs outside.
        let grid = Grid {
            origin: [0.0, 0.0, 0.0],
            h: 1.0,
            n: [21, 21, 21],
        };
        let mut labels: Vec<u8> = (0..grid.len())
            .map(|at| match grid.ijk(at)[0] {
                0..=9 => 1,
                10..=13 => 0,
                _ => 2,
            })
            .collect();
        // One tendon voxel of the muscle inside the tube.
        let tendon = grid.index(9, 10, 5);
        let mut thin = vec![false; grid.len()];
        thin[tendon] = true;
        let vessel = Bundle {
            name: "artery".into(),
            points: (2..=17).map(|z| [11.5, 10.5, f64::from(z)]).collect(),
            radii: vec![3.0; 16],
            vessel: true,
            displaces: true,
        };
        let nerve = Bundle {
            vessel: false,
            name: "nerve".into(),
            ..vessel.clone()
        };
        let all = [vessel, nerve];
        let chosen: Vec<Bundle> = displacing(&all, crate::rules::Displacing::Vessels)
            .into_iter()
            .flat_map(|b| runs(b, |p| p[2] <= 12.0))
            .collect();
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].name, "artery");
        let which = which(&grid, &chosen, 0.0);
        let before = labels.clone();
        let done = displace(&mut labels, &mut thin, &which, |_, l| l == 1, true, 9);
        assert_eq!(done.kept_tendon.get(&(1, 1)), Some(&1));
        assert_eq!(labels[tendon], 1);
        for at in 0..grid.len() {
            let p = grid.centre(grid.ijk(at));
            // Within 3 mm of the stretch inside, z 2 to 12 (round ends).
            let near = [11.5, 10.5, p[2].clamp(2.0, 12.0)];
            let in_tube = distance(&p, &near) <= 3.0;
            let expected = if before[at] == 1 && in_tube && at != tendon {
                9
            } else {
                before[at]
            };
            assert_eq!(labels[at], expected, "at {:?}", grid.ijk(at));
        }
        assert!(!done.moved.is_empty());
        assert!(done
            .moved
            .iter()
            .all(|&(_, number, from)| number == 1 && from == 1));
        // Off: nothing is chosen.
        assert!(displacing(&all, crate::rules::Displacing::None).is_empty());
    }
}
