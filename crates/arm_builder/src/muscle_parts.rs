//! Shoulder round 3: a broad muscle drawn as one atlas surface, modelled as
//! several lines (`spec.toml`, `part`).
//!
//! The muscles of the rotator cuff arise from a whole fossa of the scapula
//! and converge on one tendon. Measured moment arms are of their parts:
//! `ackland2008` divided infraspinatus into a superior and an inferior part
//! and subscapularis into three. One line through the centre of the whole
//! muscle passes 2 to 4 mm on the other side of the joint centre from the
//! upper parts (`reports/shoulder-round2.md`, section 1.3).
//!
//! The rule:
//!
//! - **The direction across the muscle** is perpendicular to its line of
//!   pull (whole origin centre to whole insertion centre) in the plane of
//!   its origin area (the area's least-spread direction is its normal),
//!   pointing up.
//! - **Bands.** The origin area and the insertion area are each sorted
//!   along that direction and cut into bands of equal area, highest first.
//!   Part `k` runs from the centre of origin band `k` to the centre of
//!   insertion band `k`: the fibres of a cuff muscle keep their order from
//!   the fossa to the footprint (judgement, from the anatomy: the upper
//!   fibres of infraspinatus and subscapularis insert on the upper part of
//!   their facets).
//! - **Volume.** Each part takes an equal share of the surface's volume:
//!   the origin area predicts the volume of the three large cuff muscles
//!   (`vanbeesel2025`, r = 0.95 on logarithms across nine hominoids), and
//!   the bands have equal origin area.
//! - **Measured footprints** (shoulder round 4). Where a part names a
//!   `footprint`, its insertion band is cut from that measured area
//!   ([`footprint`]) in place of the atlas tendon's far end, by the same
//!   rule and direction.

use std::path::Path;

use nalgebra::{Matrix3, Vector3};

use crate::spec::{FootprintSpec, PartSpec};
use crate::BuildError;

/// The unit vector across a muscle: perpendicular to `pull` in the plane
/// of the origin area `patch` (points with the area each stands for),
/// pointing towards +y (up, in the atlas world frame).
pub fn across(patch: &[(Vector3<f64>, f64)], pull: &Vector3<f64>) -> Option<Vector3<f64>> {
    let total: f64 = patch.iter().map(|(_, a)| a).sum();
    if total <= 0.0 {
        return None;
    }
    let centre = patch.iter().map(|(p, a)| p * *a).sum::<Vector3<f64>>() / total;
    let mut spread = Matrix3::zeros();
    for (p, a) in patch {
        let r = p - centre;
        spread += r * r.transpose() * *a;
    }
    let eigen = spread.symmetric_eigen();
    let least = eigen
        .eigenvalues
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map(|(k, _)| k)?;
    let normal = eigen.eigenvectors.column(least).into_owned();
    let mut way = normal.cross(&pull.normalize());
    if way.norm() < 1e-9 {
        return None;
    }
    way.normalize_mut();
    if way.y < 0.0 {
        way = -way;
    }
    Some(way)
}

/// Shoulder round 5: the unit vector along an area's length, its direction
/// of largest spread, pointing forward (+x in the atlas world frame). The
/// infraspinatus's upper fibres end on the front of its footprint, the
/// highest impression of the greater tubercle, and its lower fibres behind
/// on the middle facet (`mochizuki2008`, 113 shoulders).
pub fn along_length(patch: &[(Vector3<f64>, f64)]) -> Option<Vector3<f64>> {
    let total: f64 = patch.iter().map(|(_, a)| a).sum();
    if total <= 0.0 {
        return None;
    }
    let centre = patch.iter().map(|(p, a)| p * *a).sum::<Vector3<f64>>() / total;
    let mut spread = Matrix3::zeros();
    for (p, a) in patch {
        let r = p - centre;
        spread += r * r.transpose() * *a;
    }
    let eigen = spread.symmetric_eigen();
    let largest = eigen
        .eigenvalues
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(k, _)| k)?;
    let mut way = eigen.eigenvectors.column(largest).into_owned();
    if way.x < 0.0 {
        way = -way;
    }
    Some(way)
}

/// The vertices of band `part.index` of `of` bands of equal area of the
/// area `vertices` (with `area` per vertex and positions `at`), counted from
/// the highest along `way`.
pub fn band(
    vertices: &[usize],
    at: &[Vector3<f64>],
    area: &[f64],
    way: &Vector3<f64>,
    part: &PartSpec,
) -> Vec<usize> {
    let mut sorted = vertices.to_vec();
    // Highest first.
    sorted.sort_by(|&a, &b| at[b].dot(way).total_cmp(&at[a].dot(way)));
    let total: f64 = sorted.iter().map(|&v| area[v]).sum();
    let (low, high) = (
        total * part.index as f64 / part.of as f64,
        total * (part.index + 1) as f64 / part.of as f64,
    );
    let mut before = 0.0;
    let mut chosen = Vec::new();
    for v in sorted {
        // A vertex belongs to the band its area's middle falls in.
        let middle = before + area[v] / 2.0;
        if (low..high).contains(&middle) {
            chosen.push(v);
        }
        before += area[v];
    }
    chosen
}

/// Shoulder round 4: a measured footprint (`spec.toml`, `insertion.footprint`),
/// as points on the atlas bone in the world frame (metres), each with the
/// area it stands for (square metres). The file is written by
/// `tools/research/shoulder4/cuff_footprints.py` (van Beesel 2025's
/// humeral patches carried onto the atlas humerus and scaled to the
/// measured mean size).
pub fn footprint(spec: &FootprintSpec) -> Result<Vec<(Vector3<f64>, f64)>, BuildError> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let path = root.join(&spec.file);
    let text = std::fs::read_to_string(&path).map_err(|source| BuildError::Read {
        path: path.clone(),
        source,
    })?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|source| BuildError::Json {
            path: path.clone(),
            source,
        })?;
    let entry = &value["footprints"][&spec.name];
    let bad = || BuildError::Spec(format!("{}: no footprint `{}`", spec.file, spec.name));
    let points = entry["points"].as_array().ok_or_else(bad)?;
    let areas = entry["areas"].as_array().ok_or_else(bad)?;
    if points.len() != areas.len() || points.is_empty() {
        return Err(bad());
    }
    points
        .iter()
        .zip(areas)
        .map(|(p, a)| {
            let at = p.as_array().filter(|c| c.len() == 3).ok_or_else(bad)?;
            let c = |k: usize| at[k].as_f64().ok_or_else(bad);
            Ok((
                Vector3::new(c(0)?, c(1)?, c(2)?),
                a.as_f64().filter(|a| *a > 0.0).ok_or_else(bad)?,
            ))
        })
        .collect()
}

/// One part for [`cross_section_shares`]: its name, its group, its share,
/// its volume as drawn (m³) and its optimal fibre length (m).
pub type PartShare = (String, String, f64, f64, f64);

/// Shoulder round 6: the factor on each part's volume that gives the parts
/// of one measured muscle, drawn as separate atlas surfaces, their measured
/// shares of its cross-section, the group keeping its volume.
///
/// With `V_i` a part's volume as drawn (its size factor applied), `L_i` its
/// optimal fibre length and `s_i` its share, the cross-section is
/// `V_i m_i / L_i`; the factors `m_i = k s_i L_i / V_i` with
/// `k = Σ V_i / Σ s_i L_i` give the shares and keep `Σ V_i m_i = Σ V_i`.
/// `parts` holds, per muscle, its group, share, volume and fibre length.
pub fn cross_section_shares(
    parts: &[PartShare],
) -> Result<std::collections::BTreeMap<String, f64>, String> {
    let mut groups: std::collections::BTreeMap<&str, Vec<&PartShare>> =
        std::collections::BTreeMap::new();
    for part in parts {
        groups.entry(part.1.as_str()).or_default().push(part);
    }
    let mut factors = std::collections::BTreeMap::new();
    for (group, members) in groups {
        let shares: f64 = members.iter().map(|m| m.2).sum();
        if (shares - 1.0).abs() > 1e-3 || members.iter().any(|m| m.2 <= 0.0) {
            return Err(format!(
                "the cross-section shares of `{group}` add to {shares:.4}, not 1"
            ));
        }
        let volume: f64 = members.iter().map(|m| m.3).sum();
        let weighted: f64 = members.iter().map(|m| m.2 / shares * m.4).sum();
        let k = volume / weighted;
        for m in members {
            factors.insert(m.0.clone(), k * m.2 / shares * m.4 / m.3);
        }
    }
    Ok(factors)
}

/// The share of the surface's volume a part stands for.
pub fn share(part: Option<&PartSpec>) -> f64 {
    part.map_or(1.0, |p| 1.0 / p.of as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_shares_keep_the_volume_and_give_the_cross_sections() {
        let parts = vec![
            ("a".to_string(), "g".to_string(), 0.25, 2.0, 0.1),
            ("b".to_string(), "g".to_string(), 0.75, 1.0, 0.2),
            ("c".to_string(), "h".to_string(), 1.0, 3.0, 0.3),
        ];
        let Ok(found) = cross_section_shares(&parts) else {
            panic!("the shares add to 1");
        };
        let (ma, mb) = (found["a"], found["b"]);
        assert!((2.0 * ma + 1.0 * mb - 3.0).abs() < 1e-12);
        let (pa, pb) = (2.0 * ma / 0.1, 1.0 * mb / 0.2);
        assert!((pa / (pa + pb) - 0.25).abs() < 1e-12);
        assert!((found["c"] - 1.0).abs() < 1e-12);
        let bad = vec![("a".to_string(), "g".to_string(), 0.5, 2.0, 0.1)];
        assert!(cross_section_shares(&bad).is_err());
    }

    #[test]
    fn bands_of_equal_area_cover_the_area_once_highest_first() {
        // A flat strip of ten unit areas, from y = 0 to y = 9, pulled along x.
        let at: Vec<Vector3<f64>> = (0..10)
            .map(|k| Vector3::new(0.0, f64::from(k), 0.0))
            .collect();
        let mut patch: Vec<(Vector3<f64>, f64)> = at.iter().map(|p| (*p, 1.0)).collect();
        // Give the strip some width along x so that its normal is z.
        patch.extend(at.iter().map(|p| (p + Vector3::new(3.0, 0.0, 0.0), 1.0)));
        let Some(way) = across(&patch, &Vector3::x()) else {
            panic!("a flat strip has a direction across it");
        };
        assert!((way - Vector3::y()).norm() < 1e-9, "{way}");
        let area = vec![1.0; 10];
        let all: Vec<usize> = (0..10).collect();
        let mut seen = Vec::new();
        for index in 0..3 {
            let part = PartSpec {
                index,
                of: 3,
                source: String::new(),
                note: String::new(),
            };
            let found = band(&all, &at, &area, &way, &part);
            // Highest first: the first band holds the top vertices.
            if index == 0 {
                assert!(found.contains(&9) && !found.contains(&0));
            }
            seen.extend(found);
        }
        seen.sort_unstable();
        assert_eq!(seen, all);
    }
}
