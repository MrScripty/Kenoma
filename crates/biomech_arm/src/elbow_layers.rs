//! The seated elbow's lateral trochlea and its cartilage map (joint
//! round 8).
//!
//! - [`FlankDefinition`]: the trochlea beyond the crest of its lateral
//!   ridge, fitted to the atlas humerus as a function of position and angle
//!   (the bone climbs behind and falls into the capitulotrochlear sulcus in
//!   front), in place of the profile's constructed continuation.
//! - [`NotchLayers`] and [`DishLayers`]: cartilage thickness that varies
//!   over the joint (`miyamura2019`; the MULTIS MRI for the olecranon part
//!   of the notch), in place of one combined thickness per pair.
//!
//! Each is optional in the definition; absent, the elbow is as before.

use biomech::joint::contact::PatchPoint;
use biomech::joint::flank::Flank;
use biomech::joint::layers::{LayerField, Layers};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

use crate::elbow_incongruity::NotchCell;

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

/// The trochlea's flank beyond one end of its profile ([`Flank`]), in the
/// definition's reference pose.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FlankDefinition {
    /// Unit vector square to the trochlear axis from which the flank's angle
    /// is measured (the humerus's anterior direction).
    pub zero_direction: [f64; 3],
    /// Position along the axis (from `axis_point`) where the flank begins.
    pub start: f64,
    /// `+1`: lateral of `start`.
    pub side: f64,
    /// Length over which the flank was fitted, in metres.
    pub length: f64,
    /// `coefficients[j][k]` multiplies `x^(j+3) bₖ(θ)` (see [`Flank`]), in
    /// metres.
    pub coefficients: Vec<Vec<f64>>,
    /// The turns of flexion (radians, from the reference pose) through
    /// which the notch, built as the flank's mate, must clear it
    /// ([`Flank::mate_turns`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mate_turns: Option<[f64; 2]>,
}

impl FlankDefinition {
    pub fn flank(&self) -> Flank {
        Flank {
            zero_direction: vector(&self.zero_direction).normalize(),
            start: self.start,
            side: self.side,
            length: self.length,
            coefficients: self.coefficients.clone(),
            mate_turns: self.mate_turns,
        }
    }
}

/// A humeral layer's thickness over positions along an axis and angles
/// about it ([`LayerField`]), in the definition's reference pose.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HumeralLayer {
    pub point: [f64; 3],
    pub axis: [f64; 3],
    pub zero_direction: [f64; 3],
    /// Knots along the axis from `point`, in metres.
    pub along: Vec<f64>,
    /// Knots in angle about the axis from `zero_direction`, in radians.
    pub angles: Vec<f64>,
    /// Thickness at the knots, in metres, `values[i * angles.len() + j]`.
    pub values: Vec<f64>,
}

impl HumeralLayer {
    /// The field, with its point moved by `shift` (into the link's frame).
    pub fn field(&self, shift: &Vector3<f64>) -> LayerField {
        LayerField {
            point: vector(&self.point) - shift,
            axis: vector(&self.axis).normalize(),
            zero_direction: vector(&self.zero_direction).normalize(),
            along: self.along.clone(),
            angles: self.angles.clone(),
            values: self.values.clone(),
        }
    }
}

/// Linear interpolation in `knots`, held beyond the ends.
fn interpolate(knots: &[f64], x: f64) -> (usize, f64) {
    if knots.len() < 2 || x <= knots[0] {
        return (0, 0.0);
    }
    let last = knots.len() - 1;
    if x >= knots[last] {
        return (last - 1, 1.0);
    }
    let i = knots.partition_point(|k| *k <= x) - 1;
    (i, (x - knots[i]) / (knots[i + 1] - knots[i]))
}

/// The cartilage of the humero-ulnar joint when its thickness varies.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NotchLayers {
    /// The notch angle of the coronoid tip, as
    /// [`crate::elbow_incongruity::NotchIncongruity::coronoid_angle`].
    pub coronoid_angle: f64,
    /// Knots of the notch's own layer: degrees of arc from the coronoid tip
    /// (0) to the olecranon tip (180)…
    pub arcs: Vec<f64>,
    /// …and across the notch from its medial (−1) to its lateral (1) edge.
    pub across: Vec<f64>,
    /// The notch's layer at the knots, in metres, `ulnar[i * across.len() + j]`;
    /// bilinear between knots.
    pub ulnar: Vec<f64>,
    /// The trochlea's layer, fixed to the humerus.
    pub humeral: HumeralLayer,
}

impl NotchLayers {
    /// The notch's own layer at a cell.
    pub fn ulnar_at(&self, cell: &NotchCell) -> f64 {
        let columns = self.across.len();
        let at = |i: usize, j: usize| {
            self.ulnar[i.min(self.arcs.len() - 1) * columns + j.min(columns - 1)]
        };
        let (i, u) = interpolate(&self.arcs, cell.arc);
        let (j, v) = interpolate(&self.across, cell.across);
        let low = at(i, j) + (at(i, j + 1) - at(i, j)) * v;
        let high = at(i + 1, j) + (at(i + 1, j + 1) - at(i + 1, j)) * v;
        low + (high - low) * u
    }

    /// The pair's layers for patch points on `cells`, the humeral field
    /// moved by `shift` into the humerus's frame.
    pub fn layers(&self, cells: &[NotchCell], shift: &Vector3<f64>) -> Layers {
        Layers {
            patch: cells.iter().map(|cell| self.ulnar_at(cell)).collect(),
            surface: self.humeral.field(shift),
        }
    }
}

/// The cartilage of the humero-radial joint when its thickness varies.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DishLayers {
    /// Knots of the dish's own layer: the fraction of the way from the
    /// dish's middle (0) to its rim (1), measured in polar angle on the
    /// dish's sphere…
    pub fractions: Vec<f64>,
    /// …and the layer there, in metres; linear between knots.
    pub dish: Vec<f64>,
    /// The capitellum's layer, fixed to the humerus.
    pub humeral: HumeralLayer,
}

impl DishLayers {
    /// The pair's layers for the dish's patch points (rings of
    /// [`biomech::joint::contact::sphere_cap_patch`], `per_ring` points
    /// each, out to `half_angle` about `pole` from `centre`).
    pub fn layers(
        &self,
        points: &[PatchPoint],
        (centre, pole, half_angle): (&Vector3<f64>, &Vector3<f64>, f64),
        shift: &Vector3<f64>,
    ) -> Layers {
        let patch = points
            .iter()
            .map(|point| {
                let polar = (point.position - centre)
                    .normalize()
                    .dot(pole)
                    .clamp(-1.0, 1.0)
                    .acos();
                let (i, t) = interpolate(&self.fractions, polar / half_angle);
                let next = (i + 1).min(self.dish.len() - 1);
                self.dish[i] + (self.dish[next] - self.dish[i]) * t
            })
            .collect();
        Layers {
            patch,
            surface: self.humeral.field(shift),
        }
    }
}

/// The notch's outline where it was widened past the fitted trochlea
/// (joint round 8): the measured notch narrows laterally, its tips
/// retreating towards its middle, so the cells of the patch's rectangle
/// that lie beyond the retreated tips are left out of the contact.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NotchOutline {
    /// The notch angle of the coronoid tip (one end of `notch_angles`).
    pub coronoid_angle: f64,
    /// Rows at or before this position along the axis keep every cell.
    pub from: f64,
    /// Knots along the axis, in metres from `axis_point`…
    pub along: Vec<f64>,
    /// …and how far each tip has retreated there, in radians; linear
    /// between knots and held beyond them.
    pub coronoid_retreat: Vec<f64>,
    pub olecranon_retreat: Vec<f64>,
}

impl NotchOutline {
    /// Whether the cell at position `s` and notch angle `angle` lies inside
    /// the outline of a notch spanning `angles`.
    pub fn keeps(&self, s: f64, angle: f64, angles: [f64; 2]) -> bool {
        if s <= self.from {
            return true;
        }
        let (i, t) = interpolate(&self.along, s);
        let next = (i + 1).min(self.along.len() - 1);
        let at = |values: &[f64]| values[i] + (values[next] - values[i]) * t;
        let (coronoid, olecranon) = (at(&self.coronoid_retreat), at(&self.olecranon_retreat));
        let coronoid_is_last =
            (self.coronoid_angle - angles[1]).abs() < (self.coronoid_angle - angles[0]).abs();
        let (low, high) = if coronoid_is_last {
            (angles[0] + olecranon, angles[1] - coronoid)
        } else {
            (angles[0] + coronoid, angles[1] - olecranon)
        };
        (low..=high).contains(&angle)
    }

    /// Sets to zero the area of every patch point (of a `grid` over
    /// `along` × `angles`, in [`biomech::joint::contact::Revolution::patch`]'s
    /// order) outside the outline.
    pub fn trim(
        &self,
        points: &mut [PatchPoint],
        along: [f64; 2],
        angles: [f64; 2],
        grid: [usize; 2],
    ) {
        let (ds, da) = (
            (along[1] - along[0]) / grid[0] as f64,
            (angles[1] - angles[0]) / grid[1] as f64,
        );
        for (index, point) in points.iter_mut().enumerate() {
            let (i, j) = (index / grid[1], index % grid[1]);
            let s = along[0] + (i as f64 + 0.5) * ds;
            let angle = angles[0] + (j as f64 + 0.5) * da;
            if !self.keeps(s, angle, angles) {
                point.area = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outline_keeps_the_fitted_rows_and_narrows_beyond_them() {
        let outline = NotchOutline {
            coronoid_angle: 1.5,
            from: 0.0,
            along: vec![0.001, 0.005],
            coronoid_retreat: vec![0.5, 0.7],
            olecranon_retreat: vec![0.0, 0.4],
        };
        let angles = [-2.0, 1.5];
        assert!(outline.keeps(-0.001, 1.49, angles) && outline.keeps(-0.001, -1.99, angles));
        // At 3 mm the coronoid tip has retreated 0.6 rad, the olecranon's 0.2.
        assert!(outline.keeps(0.003, 0.89, angles) && !outline.keeps(0.003, 0.91, angles));
        assert!(outline.keeps(0.003, -1.79, angles) && !outline.keeps(0.003, -1.81, angles));
    }

    #[test]
    fn the_notch_layer_meets_its_knots_and_holds_beyond_them() {
        let layers = NotchLayers {
            coronoid_angle: 0.0,
            arcs: vec![0.0, 90.0, 180.0],
            across: vec![-1.0, 1.0],
            ulnar: vec![1.0e-3, 2.0e-3, 0.3e-3, 0.3e-3, 0.7e-3, 0.7e-3],
            humeral: HumeralLayer {
                point: [0.0; 3],
                axis: [0.0, 0.0, 1.0],
                zero_direction: [1.0, 0.0, 0.0],
                along: vec![0.0],
                angles: vec![0.0],
                values: vec![1.0e-3],
            },
        };
        let at = |arc: f64, across: f64| layers.ulnar_at(&NotchCell { arc, across });
        assert!((at(0.0, -1.0) - 1.0e-3).abs() < 1e-15);
        assert!((at(0.0, 1.0) - 2.0e-3).abs() < 1e-15);
        assert!((at(0.0, 0.0) - 1.5e-3).abs() < 1e-15);
        assert!((at(45.0, 1.0) - 1.15e-3).abs() < 1e-15);
        assert!((at(200.0, 3.0) - 0.7e-3).abs() < 1e-15);
    }
}
