//! Fibres that run from a muscle's origin onto its internal tendon.
//!
//! The fibre field of [`super::fibre_field`] runs from the origin's nodes to
//! the insertion's, so every fibre is as long as the belly. In a pennate
//! muscle the tendon of insertion runs on into the belly as an aponeurosis
//! or internal tendon, and the fibres leave the origin and end on it: they
//! are shorter than the belly and lie at an angle to it. This module builds
//! that arrangement on a lattice in two steps.
//!
//! 1. **The internal tendon.** Its cubes are chosen from the body's
//!    stations along the muscle (those of the field from origin to
//!    insertion): every cube of the belly whose centre lies within a given
//!    length of the insertion end, measured along the body (the stations'
//!    thicknesses), and that lies in a chosen part of its cross-section
//!    ([`Band`]): a band through the middle of the cross-section, or the
//!    cubes the surface cuts on the side of the cross-section away from a
//!    set of points (a bone's surface), as deep as the caller says. A cube
//!    with a corner in the origin's
//!    set ([`origin_set`]) is never chosen: a fibre must have room between
//!    the two.
//! 2. **The fibre field.** A second potential is solved
//!    ([`super::fibre_field::FibreField::solve`]), 0 on the origin's nodes
//!    and on every node of the tendon of origin, 1 on the insertion's nodes
//!    and every node of the tendon of insertion and of the internal tendon.
//!    It changes only across the belly, so its field lines are the belly's
//!    fibre paths, each from where the belly begins to the first tendon it
//!    meets, and its level surfaces cut every such path once. It may conduct
//!    more along the muscle than across it, which lays the fibres along the
//!    muscle instead of straight across from origin to tendon.
//!
//! Which cubes, how far up the belly and on which side are anatomical
//! choices the caller makes from measurements; this module only carries
//! them out.

use nalgebra::Vector3;

use super::fibre_field::{FibreField, FibreFieldError, OriginCondition, Stations};
use super::lattice::Lattice;
use super::regions::{Region, Regions};

/// Which part of each cross-section of the belly an internal tendon takes.
#[derive(Clone, Debug, PartialEq)]
pub enum Band {
    /// The cubes whose centres lie within `width / 2` of the line through
    /// the centres of the stations, measured across it, and in each station
    /// at least the one nearest that line.
    Core { width: f64 },
    /// The outer layer, `depth` metres deep, of the body on the side of each
    /// station away from the nearest of `points`: the cubes whose centres
    /// lie within `half_angle` (radians) of the direction, across the
    /// muscle, from that point to the centre of their station, and no
    /// further below the outermost such centre of the station, along that
    /// direction, than `depth`.
    AwayFrom {
        points: Vec<Vector3<f64>>,
        half_angle: f64,
        depth: f64,
    },
}

/// Why an internal tendon could not be placed.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum InternalTendonError {
    #[error("the reach must be positive and finite, not {0}")]
    Reach(f64),
    #[error("the band's width must be positive and finite, not {0}")]
    Width(f64),
    #[error("the band's half angle must lie in (0, 90°], not {0} rad")]
    HalfAngle(f64),
    #[error("the band's depth must be positive and finite, not {0}")]
    Depth(f64),
    #[error("the band faces away from no points")]
    NoPoints,
    #[error("no cube of the belly lies within the reach and the band")]
    Empty,
    #[error(transparent)]
    Field(#[from] FibreFieldError),
}

/// The nodes the fibre field starts from: those of the origin and every
/// node of a cube of the tendon of origin, in ascending order.
pub fn origin_set(lattice: &Lattice, regions: &Regions, origin: &[usize]) -> Vec<usize> {
    set_of(lattice, regions, origin, &[Region::OriginTendon])
}

/// The nodes the fibre field ends on: those of the insertion and every node
/// of a cube of the tendon of insertion or of the internal tendon, less any
/// in `start` (the origin's set), in ascending order.
pub fn insertion_set(
    lattice: &Lattice,
    regions: &Regions,
    insertion: &[usize],
    start: &[usize],
) -> Vec<usize> {
    let mut nodes = set_of(
        lattice,
        regions,
        insertion,
        &[Region::InsertionTendon, Region::InternalTendon],
    );
    nodes.retain(|node| start.binary_search(node).is_err());
    nodes
}

fn set_of(lattice: &Lattice, regions: &Regions, ends: &[usize], kinds: &[Region]) -> Vec<usize> {
    let mut chosen = vec![false; lattice.nodes().len()];
    for &node in ends {
        if let Some(slot) = chosen.get_mut(node) {
            *slot = true;
        }
    }
    for (cell, region) in lattice.cells().iter().zip(&regions.cells) {
        if kinds.contains(region) {
            for &node in &cell.nodes {
                chosen[node] = true;
            }
        }
    }
    (0..chosen.len()).filter(|&node| chosen[node]).collect()
}

/// The cubes of the internal tendon (step 1 of the module description), in
/// ascending order: cubes of the belly whose centres lie within `reach`
/// metres of the insertion end along the body and within `band`, none with
/// a corner in `start` (sorted). `field`, `stations` and `regions` are the
/// body's field from origin to insertion and what it gives.
pub fn cells(
    lattice: &Lattice,
    field: &FibreField,
    stations: &Stations,
    regions: &Regions,
    reach: f64,
    band: &Band,
    start: &[usize],
) -> Result<Vec<usize>, InternalTendonError> {
    if !(reach.is_finite() && reach > 0.0) {
        return Err(InternalTendonError::Reach(reach));
    }
    match band {
        Band::Core { width } if !(width.is_finite() && *width > 0.0) => {
            return Err(InternalTendonError::Width(*width));
        }
        Band::AwayFrom { points, .. } if points.is_empty() => {
            return Err(InternalTendonError::NoPoints);
        }
        Band::AwayFrom { half_angle, .. }
            if !(*half_angle > 0.0 && *half_angle <= std::f64::consts::FRAC_PI_2) =>
        {
            return Err(InternalTendonError::HalfAngle(*half_angle));
        }
        Band::AwayFrom { depth, .. } if !(depth.is_finite() && *depth > 0.0) => {
            return Err(InternalTendonError::Depth(*depth));
        }
        _ => {}
    }
    let count = stations.count();
    let length = stations.length();
    let h = lattice.spacing();
    let filled = |k: usize| stations.volume[k] > 0.0;
    // The direction of the muscle at station `k`: from the centre of the
    // station before to that of the station after.
    let axis = |k: usize| {
        let before = (0..k).rev().find(|&j| filled(j)).unwrap_or(k);
        let after = (k + 1..count).find(|&j| filled(j)).unwrap_or(k);
        (stations.centroid[after] - stations.centroid[before]).try_normalize(1e-12)
    };
    let across = |offset: Vector3<f64>, along: &Vector3<f64>| offset - along * offset.dot(along);
    // For each station, the direction across the muscle away from the
    // nearest point (the band `AwayFrom` only).
    let away: Vec<Option<Vector3<f64>>> = (0..count)
        .map(|k| {
            let Band::AwayFrom { points, .. } = band else {
                return None;
            };
            let centre = stations.centroid[k];
            let nearest = points
                .iter()
                .min_by(|a, b| (*a - centre).norm().total_cmp(&(*b - centre).norm()))?;
            let along = axis(k)?;
            across(centre - nearest, &along).try_normalize(1e-12)
        })
        .collect();
    let mut chosen = Vec::new();
    // Per station: the belly cube within reach nearest the middle (`Core`).
    let mut nearest: Vec<Option<(f64, usize)>> = vec![None; count];
    // Cubes on the side away from the points, with their station and how
    // far out they lie along the direction away (`AwayFrom`), and the
    // outermost of each station.
    let mut outer: Vec<(usize, usize, f64)> = Vec::new();
    let mut outermost = vec![f64::NEG_INFINITY; count];
    for (index, cell) in lattice.cells().iter().enumerate() {
        if regions.cells[index] != Region::Muscle
            || cell
                .nodes
                .iter()
                .any(|node| start.binary_search(node).is_ok())
        {
            continue;
        }
        let value = field.potential_at_centre(lattice, index);
        if length - stations.length_between(0.0, value.clamp(0.0, 1.0)) > reach {
            continue;
        }
        let k = stations.station_of(value);
        let Some(along) = axis(k) else {
            continue;
        };
        let centre = lattice.cell_corner(index) + Vector3::repeat(0.5 * h);
        let offset = across(centre - stations.centroid[k], &along);
        match band {
            Band::Core { width } => {
                let distance = offset.norm();
                if distance <= 0.5 * width {
                    chosen.push(index);
                }
                if nearest[k].is_none_or(|(best, _)| distance < best) {
                    nearest[k] = Some((distance, index));
                }
            }
            Band::AwayFrom { half_angle, .. } => {
                let Some(direction) = away[k] else {
                    continue;
                };
                let out = offset.dot(&direction);
                outermost[k] = outermost[k].max(out);
                let Some(unit) = offset.try_normalize(1e-12) else {
                    continue;
                };
                if unit.dot(&direction) >= half_angle.cos() {
                    outer.push((index, k, out));
                }
            }
        }
    }
    if let Band::AwayFrom { depth, .. } = band {
        chosen.extend(
            outer
                .into_iter()
                .filter(|&(_, k, out)| out >= outermost[k] - depth)
                .map(|(index, _, _)| index),
        );
    }
    chosen.extend(nearest.into_iter().flatten().map(|(_, index)| index));
    chosen.sort_unstable();
    chosen.dedup();
    if chosen.is_empty() {
        return Err(InternalTendonError::Empty);
    }
    Ok(chosen)
}

/// `tendon` (cubes, from [`cells`], ascending) made continuous: a sheet
/// thinner than a cube that slants through the grid is picked as a staircase
/// whose cubes meet along an edge only, and two solids joined along an edge
/// turn about it as on a hinge, where a sheet carries its pull straight on.
/// For every two tendon cubes (of the internal tendon or of the tendon of
/// insertion) that share an edge and no face, and of which no cube beside
/// both is tendon, the fuller of the two beside both that is belly and has
/// no corner in `start` (sorted) joins the tendon. Returned ascending.
pub fn joined(
    lattice: &Lattice,
    regions: &Regions,
    tendon: &[usize],
    start: &[usize],
) -> Vec<usize> {
    let count = lattice.cells().len();
    let mut chosen = vec![false; count];
    for &cell in tendon {
        chosen[cell] = true;
    }
    let is_tendon = |cell: usize, chosen: &[bool]| {
        chosen[cell] || regions.cells[cell] == Region::InsertionTendon
    };
    let free = |cell: usize| {
        regions.cells[cell] == Region::Muscle
            && !lattice.cells()[cell]
                .nodes
                .iter()
                .any(|node| start.binary_search(node).is_ok())
    };
    // The cube `steps` along each axis from `index`, where there is one.
    let beside = |index: [usize; 3], steps: [isize; 3]| {
        let mut at = [0; 3];
        for axis in 0..3 {
            at[axis] = index[axis].checked_add_signed(steps[axis])?;
        }
        lattice.cell_at(at)
    };
    let mut added = Vec::new();
    for (index, cube) in lattice.cells().iter().enumerate() {
        if !is_tendon(index, &chosen) {
            continue;
        }
        for (first, second) in [(0, 1), (0, 2), (1, 2)] {
            for sign in [1, -1] {
                let (mut a, mut b) = ([0; 3], [0; 3]);
                a[first] = 1;
                b[second] = sign;
                let mut both = a;
                both[second] = sign;
                let Some(other) = beside(cube.index, both) else {
                    continue;
                };
                if !is_tendon(other, &chosen) {
                    continue;
                }
                let between: Vec<usize> = [a, b]
                    .into_iter()
                    .filter_map(|steps| beside(cube.index, steps))
                    .collect();
                if between.iter().any(|&cell| is_tendon(cell, &chosen)) {
                    continue;
                }
                let fuller = between
                    .into_iter()
                    .filter(|&cell| free(cell))
                    .max_by(|&c, &d| {
                        let fill = |cell: usize| lattice.cells()[cell].fill;
                        fill(c).total_cmp(&fill(d))
                    });
                added.extend(fuller);
            }
        }
    }
    for cell in added {
        chosen[cell] = true;
    }
    (0..count).filter(|&cell| chosen[cell]).collect()
}

/// The body's regions with `tendon` (cubes, from [`cells`]) made internal
/// tendon, and the fibre field from the origin's set to the insertion's
/// (step 2 of the module description). `origin` and `insertion` are the
/// nodes bound (or tied) at the two ends. With `along`, a unit direction for
/// each cube and a ratio, the field conducts that many times more along it
/// ([`FibreField::solve_along`]); `condition` is what the field is given on
/// the origin's set, and counts only with `along`.
pub fn fibre_field(
    lattice: &Lattice,
    regions: &Regions,
    tendon: &[usize],
    (origin, insertion): (&[usize], &[usize]),
    min_fill: f64,
    along: Option<(&[Vector3<f64>], f64)>,
    condition: OriginCondition,
) -> Result<(Regions, FibreField), InternalTendonError> {
    let mut regions = regions.clone();
    for &cell in tendon {
        if let Some(region) = regions.cells.get_mut(cell) {
            *region = Region::InternalTendon;
        }
    }
    let start = origin_set(lattice, &regions, origin);
    let end = insertion_set(lattice, &regions, insertion, &start);
    let field = match along {
        Some((directions, ratio)) => FibreField::solve_from(
            lattice, &start, &end, min_fill, directions, ratio, condition,
        )?,
        None => FibreField::solve(lattice, &start, &end, min_fill)?,
    };
    Ok((regions, field))
}
