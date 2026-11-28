//! Vessels round 4: the walls of the deep veins' channels on the volume's
//! bodies (`docs/plans/accurate-arm-baseline/reports/vessels-round3.md`
//! section 4 step 1).
//!
//! The labelled volume gives the six venae comitantes' tubes (each station's
//! radius and the bundles' 0.5 mm sheath) a label of their own,
//! `vein_channel` (`models/arm/volume/volume-rules.toml`). The interface
//! between that label and a body is the body's wall of a channel. Each
//! triangle of a body's written surface that is one of those interface
//! triangles (the same three vertices, which the volume's bodies share with
//! their neighbours bit for bit) is given to the station of the deep vein
//! whose centre is nearest the triangle's centre.

use std::collections::{BTreeMap, HashSet};

use arm_volume::file::SurfaceFile;
use biomech_arm::tissue_definition::{ChannelWallDefinition, TissueMuscleDefinition};
use biomech_arm::veins::{atlas_mm_to_world, DEEP_VEINS, VESSEL_CENTRELINES_JSON};
use nalgebra::Vector3;
use serde::Deserialize;

use crate::BuildError;

/// The volume's label of the deep veins' channels.
pub const VEIN_CHANNEL: &str = "vein_channel";

#[derive(Deserialize)]
struct CentrelineFile {
    files: BTreeMap<String, VesselLine>,
}

#[derive(Deserialize)]
struct VesselLine {
    stations: Vec<StationFile>,
}

#[derive(Deserialize)]
struct StationFile {
    point_mm: [f64; 3],
}

/// A triangle by its three corners, rounded to a tenth of a micrometre as
/// both files write them, in a fixed order (the two sides of an interface
/// wind it oppositely).
type Corners = [[i64; 3]; 3];

fn corners(points: [[f64; 3]; 3]) -> Corners {
    let mut out = points.map(|p| p.map(|c| (c * 1e7).round() as i64));
    out.sort_unstable();
    out
}

/// Every deep-vein station's centre (world frame, m), with its vein's place
/// in `DEEP_VEINS` and its number.
fn stations() -> Result<Vec<(usize, usize, Vector3<f64>)>, BuildError> {
    let file: CentrelineFile = serde_json::from_str(VESSEL_CENTRELINES_JSON)
        .map_err(|error| BuildError::Atlas(format!("the vessel centrelines: {error}")))?;
    let mut out = Vec::new();
    for (vein, (key, _)) in DEEP_VEINS.iter().enumerate() {
        let line = file
            .files
            .get(*key)
            .ok_or_else(|| BuildError::Atlas(format!("the vessel centrelines have no `{key}`")))?;
        for (i, station) in line.stations.iter().enumerate() {
            out.push((vein, i, atlas_mm_to_world(station.point_mm)));
        }
    }
    Ok(out)
}

/// The channel walls of `muscles` (their written surfaces) in the volume
/// `file`; none when the volume has no `vein_channel` label.
pub fn of(
    file: &SurfaceFile,
    muscles: &[TissueMuscleDefinition],
) -> Result<Vec<ChannelWallDefinition>, BuildError> {
    let Some(channel) = file.label(VEIN_CHANNEL).map(|l| l.id) else {
        return Ok(Vec::new());
    };
    let vertex = |v: u32| -> Result<[f64; 3], BuildError> {
        file.vertices
            .get(v as usize)
            .copied()
            .ok_or_else(|| BuildError::Atlas(format!("the volume has no vertex {v}")))
    };
    let mut walls: HashSet<Corners> = HashSet::new();
    for interface in file
        .interfaces
        .iter()
        .filter(|i| i.a == channel || i.b == channel)
    {
        for t in &interface.triangles {
            walls.insert(corners([vertex(t[0])?, vertex(t[1])?, vertex(t[2])?]));
        }
    }
    let stations = stations()?;
    // (the muscle's place in `muscles`, the vein's in `DEEP_VEINS`, the
    // station) → the wall's triangles
    let mut by_station: BTreeMap<(usize, usize, usize), Vec<u32>> = BTreeMap::new();
    for (m, muscle) in muscles.iter().enumerate() {
        let v = &muscle.surface.vertices;
        for (index, t) in muscle.surface.triangles.iter().enumerate() {
            let at = |i: usize| v.get(t[i] as usize).copied().unwrap_or([f64::NAN; 3]);
            let points = [at(0), at(1), at(2)];
            if !walls.contains(&corners(points)) {
                continue;
            }
            let centre = points
                .iter()
                .map(|p| Vector3::new(p[0], p[1], p[2]))
                .sum::<Vector3<f64>>()
                / 3.0;
            let nearest = stations
                .iter()
                .min_by(|a, b| (a.2 - centre).norm().total_cmp(&(b.2 - centre).norm()))
                .ok_or_else(|| BuildError::Atlas("no deep-vein stations".into()))?;
            by_station
                .entry((m, nearest.0, nearest.1))
                .or_default()
                .push(index as u32);
        }
    }
    // In the order of the muscles, then of the veins as `DEEP_VEINS` lists
    // them, then of the stations.
    Ok(by_station
        .into_iter()
        .map(
            |((muscle, vein, station), triangles)| ChannelWallDefinition {
                muscle: muscles[muscle].name.clone(),
                vein: DEEP_VEINS[vein].0.to_string(),
                station,
                triangles,
            },
        )
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_is_the_same_wound_either_way() {
        let a = [[0.1, 0.2, 0.3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let b = [a[0], a[2], a[1]];
        assert_eq!(corners(a), corners(b));
        let c = [a[1], a[2], [0.0, 0.0, 1.0]];
        assert_ne!(corners(a), corners(c));
    }
}
