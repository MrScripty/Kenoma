//! The measured incongruity of the trochlear notch (joint round 3).
//!
//! The real notch is deeper than the trochlea it holds. At light load it
//! touches only at its front and back, and the two contacts spread inwards
//! and merge in the middle as the load rises (`eckstein1993`,
//! `eckstein1994`, both read in full: about 10 % of the notch in contact at
//! 10 N, 64-73 % at 1280 N, merged between 640 and 1280 N). R15
//! (`docs/plans/accurate-arm-baseline/reports/r15-radial-head-dish.md`
//! section 4.2) gives the gap as a function of the position on the notch:
//!
//! g(θ, u) = min(e ((θ − m₁)/h₁)², e ((θ − m₂)/h₂)², c) · (1 + f u²)
//!
//! where θ is the angle along the notch's arc in degrees, 0 at the coronoid
//! tip and 180 at the olecranon tip, and u runs across the notch from −1 at
//! one edge to 1 at the other. The gap is zero at the middles of the two
//! contact sectors Eckstein found at 80 N, e at their edges, capped at the
//! measured depth c in the middle of the notch, and widens towards the
//! medial and lateral edges. The shape is constructed; its magnitudes are
//! measured.
//!
//! The gap is added to the clearance of each patch point of the notch, along
//! the trochlea's normal: the notch's cartilage surface stands that much
//! further off the trochlea. With [`NotchIncongruity`] absent from the
//! definition, or switched off by [`crate::real_elbow::ElbowOptions`], the
//! notch is the trochlea's mate, as before.

use biomech::joint::contact::{PatchPoint, Revolution};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

/// The shape and size of the notch's gap over the trochlea.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NotchIncongruity {
    /// The notch angle (radians, measured as
    /// [`crate::real_elbow::HumeroulnarDefinition::notch_angles`]) of the
    /// coronoid tip; the olecranon tip is the other end of the notch.
    pub coronoid_angle: f64,
    /// Middles of the two contact sectors, in degrees of the arc from the
    /// coronoid tip (0) to the olecranon tip (180).
    pub sector_middles: [f64; 2],
    /// Half-widths of the two sectors, in degrees: the gap is
    /// `sector_edge_gap` this far from a sector's middle.
    pub sector_half_widths: [f64; 2],
    /// Gap at the sectors' edges, in metres.
    pub sector_edge_gap: f64,
    /// Largest gap along the notch's middle line, in metres.
    pub depth_gap: f64,
    /// The gap grows by `1 + edge_factor u²` towards the notch's edges.
    pub edge_factor: f64,
    /// Largest gap, edges included, beyond the sectors' middles towards the
    /// coronoid and olecranon tips (joint round 5, R18h section 3.3):
    /// `eckstein1993` (read in full) found the joint space under 0.3 mm
    /// everywhere at the front and back of the notch. Absent, the quadratic
    /// sectors keep growing towards the tips up to `depth_gap` (joint
    /// round 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip_cap: Option<f64>,
}

/// Where one patch point of the notch lies on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotchCell {
    /// Degrees of the arc from the coronoid tip (0) to the olecranon tip (180).
    pub arc: f64,
    /// Across the notch, −1 to 1.
    pub across: f64,
}

impl NotchIncongruity {
    /// The gap at a cell, in metres.
    pub fn gap(&self, cell: &NotchCell) -> f64 {
        let sector = |k: usize| {
            let t = (cell.arc - self.sector_middles[k]) / self.sector_half_widths[k];
            self.sector_edge_gap * t * t
        };
        let gap = sector(0).min(sector(1)).min(self.depth_gap)
            * (1.0 + self.edge_factor * cell.across.powi(2));
        // The gap is zero at both sectors' middles, so the cap joins the
        // middle part continuously.
        let [front, back] = self.sector_middles;
        match self.tip_cap {
            Some(cap) if cell.arc < front || cell.arc > back => gap.min(cap),
            _ => gap,
        }
    }

    /// The cells of a `along × around` grid over the notch, in the order of
    /// [`Revolution::patch`]'s points.
    pub fn cells(
        &self,
        along_range: (f64, f64),
        angle_range: (f64, f64),
        grid: (usize, usize),
    ) -> Vec<NotchCell> {
        notch_cells(self.coronoid_angle, along_range, angle_range, grid)
    }
}

/// The cells of a `along × around` grid over the notch, in the order of
/// [`Revolution::patch`]'s points, with the coronoid tip at
/// `coronoid_angle` (one end of the angle range).
pub fn notch_cells(
    coronoid_angle: f64,
    (s_first, s_last): (f64, f64),
    (angle_first, angle_last): (f64, f64),
    (along, around): (usize, usize),
) -> Vec<NotchCell> {
    // The olecranon tip is the other end of the angle range.
    let olecranon = if (coronoid_angle - angle_first).abs() < (coronoid_angle - angle_last).abs() {
        angle_last
    } else {
        angle_first
    };
    let span = olecranon - coronoid_angle;
    let (ds, dangle) = (
        (s_last - s_first) / along as f64,
        (angle_last - angle_first) / around as f64,
    );
    let mut cells = Vec::with_capacity(along * around);
    for i in 0..along {
        let s = s_first + (i as f64 + 0.5) * ds;
        let across = 2.0 * (s - s_first) / (s_last - s_first) - 1.0;
        for j in 0..around {
            let angle = angle_first + (j as f64 + 0.5) * dangle;
            cells.push(NotchCell {
                arc: 180.0 * (angle - coronoid_angle) / span,
                across,
            });
        }
    }
    cells
}

impl NotchIncongruity {
    /// The notch's patch points, as [`Revolution::patch`] with `offset`,
    /// each moved a further [`NotchIncongruity::gap`] outward along the
    /// trochlea's normal.
    pub fn patch(
        &self,
        trochlea: &Revolution,
        along_range: (f64, f64),
        angle_range: (f64, f64),
        zero_direction: &Vector3<f64>,
        grid: (usize, usize),
        offset: f64,
    ) -> Vec<PatchPoint> {
        let cells = self.cells(along_range, angle_range, grid);
        let (s_first, s_last) = along_range;
        let (angle_first, angle_last) = angle_range;
        let (along, around) = grid;
        let side = trochlea.axis.cross(zero_direction);
        let (ds, dangle) = (
            (s_last - s_first) / along as f64,
            (angle_last - angle_first) / around as f64,
        );
        let mut points = Vec::with_capacity(along * around);
        for i in 0..along {
            let s = s_first + (i as f64 + 0.5) * ds;
            for j in 0..around {
                let angle = angle_first + (j as f64 + 0.5) * dangle;
                let outward = zero_direction * angle.cos() + side * angle.sin();
                let (on, normal, stretch) = trochlea.surface_at(s, &outward);
                let gap = self.gap(&cells[i * around + j]);
                points.push(PatchPoint {
                    position: on + normal * (offset + gap),
                    area: (stretch * ds * dangle).abs(),
                });
            }
        }
        points
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use biomech::joint::contact::Profile;

    fn r15() -> NotchIncongruity {
        NotchIncongruity {
            coronoid_angle: 1.0,
            sector_middles: [55.0, 150.0],
            sector_half_widths: [25.0, 20.0],
            sector_edge_gap: 0.3e-3,
            depth_gap: 1.0e-3,
            edge_factor: 1.45,
            tip_cap: None,
        }
    }

    #[test]
    fn the_gap_follows_r15s_shape() {
        let g = r15();
        let at = |arc: f64, across: f64| 1e3 * g.gap(&NotchCell { arc, across });
        assert!(at(55.0, 0.0).abs() < 1e-12 && at(150.0, 0.0).abs() < 1e-12);
        assert!((at(80.0, 0.0) - 0.3).abs() < 1e-9 && (at(130.0, 0.0) - 0.3).abs() < 1e-9);
        // Capped at the depth in the middle; 2.45 mm at the edges.
        assert!((at(105.0, 0.0) - 1.0).abs() < 1e-9);
        assert!((at(105.0, 1.0) - 2.45).abs() < 1e-9);
        // Uncapped, the sectors grow past their outer edges (R18h): 1.0 mm
        // at the coronoid tip and 0.68 mm at the olecranon tip.
        assert!((at(0.0, 0.0) - 1.0).abs() < 1e-9);
        assert!((at(180.0, 0.0) - 0.675).abs() < 1e-9);
    }

    #[test]
    fn the_tip_cap_holds_the_front_and_back_under_eckstein1993s_0_3_mm() {
        let g = NotchIncongruity {
            tip_cap: Some(0.3e-3),
            ..r15()
        };
        let at = |arc: f64, across: f64| 1e3 * g.gap(&NotchCell { arc, across });
        for arc in [0.0, 20.0, 40.0, 54.9, 150.1, 165.0, 180.0] {
            for across in [-1.0, -0.4, 0.0, 1.0] {
                assert!(at(arc, across) <= 0.3 + 1e-12, "{arc} {across}");
            }
        }
        assert!((at(0.0, 0.0) - 0.3).abs() < 1e-9 && (at(180.0, 1.0) - 0.3).abs() < 1e-9);
        // Unchanged between the sectors' middles, and continuous there.
        for (arc, across) in [(80.0, 0.0), (105.0, 1.0), (130.0, 0.5), (60.0, 1.0)] {
            assert_eq!(
                g.gap(&NotchCell { arc, across }),
                r15().gap(&NotchCell { arc, across })
            );
        }
        assert!(at(55.0 - 1e-9, 1.0) < 1e-9 && at(150.0 + 1e-9, 1.0) < 1e-9);
    }

    #[test]
    fn the_patch_is_the_congruent_patch_moved_out_by_the_gap() {
        let trochlea = Revolution {
            point: Vector3::new(0.01, 0.02, 0.03),
            axis: Vector3::z(),
            profile: Profile {
                centre: 0.0,
                half_width: 0.01,
                coefficients: vec![0.01, 0.001, 0.002],
                ramp: 0.0,
            },
            flank: None,
        };
        let g = r15();
        let zero = Vector3::x();
        let (along, angles, grid) = ((-0.01, 0.01), (-1.9, 1.0), (4, 9));
        let plain = trochlea.patch(along, angles, &zero, grid, 2e-4);
        let moved = g.patch(&trochlea, along, angles, &zero, grid, 2e-4);
        let cells = g.cells(along, angles, grid);
        // The coronoid end (angle 1.0) is arc 0; the other end 180.
        assert!(cells[0].arc > 165.0 && cells[8].arc < 15.0);
        for ((p, q), cell) in plain.iter().zip(&moved).zip(&cells) {
            assert!(((q.position - p.position).norm() - g.gap(cell)).abs() < 1e-12);
            assert_eq!(p.area, q.area);
        }
    }
}
