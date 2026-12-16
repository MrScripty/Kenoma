//! Tissue round T30: how deep each pair's terms go, with the two measures
//! that [`CoupledTissue::deepest_overlap`] and the load's
//! `deepest_in_body` mix kept apart: a contact's **penetration** (a point
//! pressed into the other body, signed, only pressing counts) and a shared
//! interface's **displacement from its rest gap** (both ways: pressed in
//! beyond the rest gap, or opened beyond it). A diagnostic; it changes no
//! result.

use nalgebra::DVector;

use super::{CoupledError, CoupledTissue, PairTerm};
use crate::multibody::Multibody;
use crate::tissue::interface::InterfaceLaw;

/// One term between a directed pair of bodies ([`CoupledTissue::pair_depths`]),
/// metres.
#[derive(Clone, Debug, PartialEq)]
pub struct PairDepth {
    /// The body whose points are tested.
    pub a: usize,
    /// The body they are tested against.
    pub b: usize,
    /// The term: `contact` (cubes, surface or mesh contact), or
    /// `interface (bonded|sliding|touching|tethered)`.
    pub term: &'static str,
    /// The deepest point pressed into the other body (zero when none).
    /// For a contact, its signed penetration; for a shared interface, how
    /// far a point lies below its rest gap, `max(g₀ − g, 0)`, against the
    /// held plane the load itself reads.
    pub pressed: f64,
    /// For a shared interface, how far a point lies above its rest gap (the
    /// interface opened), `max(g − g₀, 0)`, against the same held plane;
    /// zero for a contact.
    pub opened: f64,
    /// For a shared interface, `pressed` by the surface's true closest
    /// point (`SharedInterface::health`), which the held plane may have
    /// drifted from; zero for a contact.
    pub true_pressed: f64,
    /// For a shared interface, `opened` by the true closest point; zero for
    /// a contact.
    pub true_opened: f64,
    /// What the load reports as this term's `deepest` (and so what the
    /// curl's check reads): a contact's penetration; for a shared
    /// interface its largest `|g − g₀|` (sliding), offset (bonded), press
    /// below the rest gap (touching), or zero (tethered).
    pub reported: f64,
}

impl CoupledTissue {
    /// Every pair term's depths in the present shape, with the skeleton in
    /// pose `q` ([`PairDepth`]).
    pub fn pair_depths(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
    ) -> Result<Vec<PairDepth>, CoupledError> {
        let kinematics = skeleton.kinematics(q)?;
        let mut out = Vec::new();
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            for (a, b, term) in &terms.body {
                let reported = term.load(&group.x)?.deepest;
                let depth = match term {
                    PairTerm::Shared(interface) => {
                        let name = match interface.settings.law {
                            InterfaceLaw::Bonded => "interface (bonded)",
                            InterfaceLaw::Sliding(_) => "interface (sliding)",
                            InterfaceLaw::Touching => "interface (touching)",
                            InterfaceLaw::Tethered { .. } => "interface (tethered)",
                        };
                        // The signed `g − g₀` of every paired point, as the
                        // load reads it (a bonded interface reads none).
                        let (mut pressed, mut opened) = (0.0_f64, 0.0_f64);
                        for traction in interface.tractions(&group.x)? {
                            if traction.triangle.is_some() {
                                pressed = pressed.max(-traction.gap);
                                opened = opened.max(traction.gap);
                            }
                        }
                        let health = interface.health(&group.x)?;
                        PairDepth {
                            a: *a,
                            b: *b,
                            term: name,
                            pressed,
                            opened,
                            true_pressed: (-health.deepest).max(0.0),
                            true_opened: health.widest.max(0.0),
                            reported,
                        }
                    }
                    _ => PairDepth {
                        a: *a,
                        b: *b,
                        term: "contact",
                        pressed: reported,
                        opened: 0.0,
                        true_pressed: 0.0,
                        true_opened: 0.0,
                        reported,
                    },
                };
                out.push(depth);
            }
        }
        Ok(out)
    }
}
