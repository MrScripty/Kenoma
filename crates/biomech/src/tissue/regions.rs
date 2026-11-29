//! Muscle and tendon regions of a body drawn as one surface.
//!
//! An anatomy atlas draws a muscle and its tendons as a single closed
//! surface. This module divides the lattice built on that surface into
//! tendon at the origin, muscle belly, and tendon at the insertion, from the
//! shape alone: a tendon is where the body is thin.
//!
//! The rule works on the stations of [`super::fibre_field`], which cut the
//! body across its fibres from origin to insertion and give the
//! cross-sectional area of each cut. Working inwards from each end, the body
//! is tendon for as long as its cross-sectional area stays below a stated
//! fraction of the largest area; everything between the two tendons is
//! muscle, including any narrow waist in the belly. The place where the area
//! crosses the threshold is found by interpolating between the middles of
//! neighbouring stations, so it is not tied to the stations' edges. The
//! stations are equal steps of the potential, which makes them thin where
//! the body is thin and thick where it is thick: a boundary in a thin part
//! or on a taper is located well (to half a lattice cube in the tests), one
//! placed high on the shoulder of the belly only as well as the few thick
//! stations there allow. Use more stations for a fraction close to 1.
//!
//! The fraction is a modelling choice, not a measurement. The rule reports
//! the length of each tendon it produces, so that the choice can be checked
//! against, or fitted to, the tendon slack length of the one-dimensional
//! model of the same muscle ([`area_fraction_for_tendon_length`]).

use super::fibre_field::{FibreField, Stations};
use super::lattice::Lattice;

/// Fraction of the largest cross-sectional area below which the body counts
/// as tendon, when the caller has no better figure: the body is tendon
/// where it has narrowed to less than half the belly's greatest width. A
/// geometric convention only; compare the tendon length it gives with the
/// one-dimensional model's and adjust.
pub const DEFAULT_TENDON_AREA_FRACTION: f64 = 0.25;

/// What an element is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    /// Tendon between the origin attachment and the belly.
    OriginTendon,
    /// The muscle belly.
    Muscle,
    /// Tendon between the belly and the insertion attachment.
    InsertionTendon,
    /// Tendon inside the belly, running on from the tendon of insertion,
    /// onto which fibres insert (an aponeurosis; [`super::internal_tendon`]).
    /// [`Regions::from_area`] never assigns it.
    InternalTendon,
}

/// Why regions could not be assigned.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RegionError {
    #[error("the area fraction must be above 0 and at most 1")]
    InvalidFraction,
    #[error("the stations hold no cross-sectional area")]
    NoArea,
}

/// The division of a body into tendon and muscle.
#[derive(Clone, Debug, PartialEq)]
pub struct Regions {
    /// Region of each cube of the lattice, in the lattice's order.
    pub cells: Vec<Region>,
    /// Value of the potential (0 at the origin, 1 at the insertion) where
    /// the origin tendon gives way to muscle; 0 when there is no origin tendon.
    pub origin_boundary: f64,
    /// Value of the potential where muscle gives way to the insertion
    /// tendon; 1 when there is no insertion tendon.
    pub insertion_boundary: f64,
    /// Length of the origin tendon along the fibres, in metres.
    pub origin_tendon_length: f64,
    /// Length of the insertion tendon along the fibres, in metres.
    pub insertion_tendon_length: f64,
    /// Length of the muscle belly along the fibres, in metres.
    pub belly_length: f64,
    /// Largest cross-sectional area of any station, in square metres.
    pub largest_area: f64,
}

impl Regions {
    /// Total tendon length, origin and insertion together, in metres: the
    /// figure to set beside the one-dimensional model's tendon slack length.
    pub fn tendon_length(&self) -> f64 {
        self.origin_tendon_length + self.insertion_tendon_length
    }

    /// Assigns each cube of `lattice` to tendon or muscle; see the module
    /// description. `field` and `stations` must belong to `lattice`.
    pub fn from_area(
        lattice: &Lattice,
        field: &FibreField,
        stations: &Stations,
        area_fraction: f64,
    ) -> Result<Self, RegionError> {
        let split = Split::of(stations, area_fraction)?;
        let cells = (0..lattice.cells().len())
            .map(|cell| {
                let value = field.potential_at_centre(lattice, cell);
                if value < split.origin_boundary {
                    Region::OriginTendon
                } else if value > split.insertion_boundary {
                    Region::InsertionTendon
                } else {
                    Region::Muscle
                }
            })
            .collect();
        let origin_tendon_length = length_up_to(stations, split.origin_boundary);
        let to_insertion = length_up_to(stations, split.insertion_boundary);
        let whole = stations.length();
        Ok(Self {
            cells,
            origin_boundary: split.origin_boundary,
            insertion_boundary: split.insertion_boundary,
            origin_tendon_length,
            insertion_tendon_length: whole - to_insertion,
            belly_length: to_insertion - origin_tendon_length,
            largest_area: split.largest_area,
        })
    }
}

/// Where the tendons end, in terms of the potential.
struct Split {
    origin_boundary: f64,
    insertion_boundary: f64,
    largest_area: f64,
}

impl Split {
    fn of(stations: &Stations, area_fraction: f64) -> Result<Self, RegionError> {
        if !(area_fraction > 0.0 && area_fraction <= 1.0) {
            return Err(RegionError::InvalidFraction);
        }
        let area = &stations.area;
        let count = area.len();
        let largest_area = area.iter().copied().fold(0.0, f64::max);
        if count == 0 || largest_area.is_nan() || largest_area <= 0.0 {
            return Err(RegionError::NoArea);
        }
        let threshold = area_fraction * largest_area;
        // Potential at the middle of station k.
        let middle = |k: usize| (k as f64 + 0.5) / count as f64;
        // Where the area, taken as varying linearly between the middles of
        // stations `thin` and `thick`, reaches the threshold.
        let crossing = |thin: usize, thick: usize| {
            let share = (threshold - area[thin]) / (area[thick] - area[thin]);
            middle(thin) + (middle(thick) - middle(thin)) * share.clamp(0.0, 1.0)
        };
        // The station holding the largest area is muscle whatever the
        // fraction, so both searches stop there at the latest.
        let first_thick = (0..count).find(|&k| area[k] >= threshold).unwrap_or(0);
        let last_thick = (0..count)
            .rev()
            .find(|&k| area[k] >= threshold)
            .unwrap_or(count - 1);
        Ok(Self {
            origin_boundary: if first_thick == 0 {
                0.0
            } else {
                crossing(first_thick - 1, first_thick)
            },
            insertion_boundary: if last_thick == count - 1 {
                1.0
            } else {
                crossing(last_thick + 1, last_thick)
            },
            largest_area,
        })
    }
}

/// Length along the fibres from the origin to the cross-section where the
/// potential equals `value`, taking each station's thickness as spread
/// evenly over its step of the potential.
fn length_up_to(stations: &Stations, value: f64) -> f64 {
    let count = stations.count();
    let position = value.clamp(0.0, 1.0) * count as f64;
    stations
        .thickness
        .iter()
        .enumerate()
        .map(|(k, thickness)| thickness * (position - k as f64).clamp(0.0, 1.0))
        .sum()
}

/// The area fraction for which the two tendons together have length
/// `target` (metres), or `None` when no fraction gives it: the tendon length
/// grows with the fraction, from nothing to the whole body (at fraction 1
/// the two tendons meet at the station of largest area). Found by bisection
/// to a millionth of the fraction's range. Use it to make the tendon of the three-dimensional body as long as
/// the tendon slack length of the one-dimensional model.
pub fn area_fraction_for_tendon_length(stations: &Stations, target: f64) -> Option<f64> {
    let tendon = |fraction: f64| {
        Split::of(stations, fraction).ok().map(|split| {
            length_up_to(stations, split.origin_boundary) + stations.length()
                - length_up_to(stations, split.insertion_boundary)
        })
    };
    let (mut low, mut high) = (f64::MIN_POSITIVE, 1.0);
    if target.is_nan() || target < tendon(low)? || target > tendon(high)? {
        return None;
    }
    for _ in 0..20 {
        let middle = 0.5 * (low + high);
        if tendon(middle)? < target {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(0.5 * (low + high))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra::Vector3;

    /// Stations of unit thickness with the given areas.
    fn stations(area: &[f64]) -> Stations {
        Stations {
            volume: area.to_vec(),
            area: area.to_vec(),
            thickness: vec![1.0; area.len()],
            centroid: vec![Vector3::zeros(); area.len()],
        }
    }

    #[test]
    fn tendons_end_where_the_area_crosses_the_threshold() {
        // Areas 1, 1, 3, 9, 10, 9, 3, 1 with threshold 0.5 × 10 = 5: the
        // crossings lie between the middles of stations 2 and 3 (areas 3
        // and 9, a third of the way) and of stations 5 and 6 (two thirds).
        let list = stations(&[1.0, 1.0, 3.0, 9.0, 10.0, 9.0, 3.0, 1.0]);
        let split = match Split::of(&list, 0.5) {
            Ok(split) => split,
            Err(error) => panic!("{error}"),
        };
        assert!((split.origin_boundary - (2.5 + 1.0 / 3.0) / 8.0).abs() < 1e-12);
        assert!((split.insertion_boundary - (5.5 + 2.0 / 3.0) / 8.0).abs() < 1e-12);
        assert_eq!(split.largest_area, 10.0);
        // Lengths: unit thickness per station, so length = 8 × potential.
        assert!((length_up_to(&list, split.origin_boundary) - (2.5 + 1.0 / 3.0)).abs() < 1e-12);
        assert!((length_up_to(&list, 1.0) - 8.0).abs() < 1e-12);
    }

    #[test]
    fn a_waist_in_the_belly_stays_muscle_and_a_thick_end_has_no_tendon() {
        // Thick at the origin end, a thin waist in the middle, thin at the
        // insertion: only the insertion end is tendon.
        let list = stations(&[10.0, 9.0, 2.0, 9.0, 8.0, 2.0, 1.0]);
        let split = match Split::of(&list, 0.5) {
            Ok(split) => split,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(split.origin_boundary, 0.0);
        assert!((split.insertion_boundary - 5.0 / 7.0).abs() < 1e-12);
    }

    #[test]
    fn the_fraction_that_gives_a_tendon_length_is_found() {
        let list = stations(&[1.0, 1.0, 3.0, 9.0, 10.0, 9.0, 3.0, 1.0]);
        // With fraction 0.5 the origin tendon is 2.5 + 1/3 long and the
        // insertion tendon 8 − (5.5 + 2/3).
        let target = (2.5 + 1.0 / 3.0) + (8.0 - 5.5 - 2.0 / 3.0);
        let fraction = area_fraction_for_tendon_length(&list, target);
        assert!(
            fraction.is_some_and(|f| (f - 0.5).abs() < 1e-5),
            "{fraction:?}"
        );
        // At fraction 1 the whole body, 8 long, is tendon; nothing is longer.
        assert!(area_fraction_for_tendon_length(&list, 8.0).is_some());
        assert_eq!(area_fraction_for_tendon_length(&list, 8.5), None);
        assert_eq!(area_fraction_for_tendon_length(&list, -1.0), None);
        assert_eq!(
            Split::of(&list, 0.0).err(),
            Some(RegionError::InvalidFraction)
        );
        assert_eq!(
            Split::of(&stations(&[0.0, 0.0]), 0.5).err(),
            Some(RegionError::NoArea)
        );
    }
}
