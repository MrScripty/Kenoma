//! Round P17: the cap on what a balance stopped by its energy test may leave
//! unbalanced, stated as a share of the active muscles' pulls.
//!
//! The energy stop of round P16 (`biomech::tissue::near_balance::
//! NearBalanceOptions::energy_stop`) ends a search near the balance when a
//! Newton step promises less than a set energy. On the curl it left a
//! largest unbalanced node force of median 63 mN and at most 0.76 N (P16
//! section 5). The owner asked for a cap tied to the forces the run is
//! about: no node may be left with more than [`BalanceCap::fraction`] of the
//! smallest pull of an active muscle. Before each tissue solve the cap is
//! set from the pulls of the last solve ([`BalanceCap::cap`]), with the
//! search's force tolerance as its floor.

use biomech::tissue::coupled::TissueLoad;

use crate::tissue_arm::TissueArm;

/// The share of the active muscles' pulls a balance may leave unbalanced at
/// any node when it stops on its energy test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceCap {
    /// The share of the smallest active pull (round P17 proposes 0.01).
    pub fraction: f64,
    /// A body counts as active from this activation ([`ACTIVE`]).
    pub active: f64,
}

/// The activation from which a body counts as active for the cap: above the
/// bodies' resting activation (0.02, `BodySettings::resting_activation`),
/// below what the curl's controller gives a flexor once the lift is under
/// way (a choice).
pub const ACTIVE: f64 = 0.05;

/// Round P17's proposal: 1 % of the smallest active pull. A node force of
/// that size is at most a 1 % error in the weakest active muscle's pull,
/// under the 2 kg curl's pull tolerance of 6 N (I46) for every active muscle
/// (judgement).
pub const PROPOSED_FRACTION: f64 = 0.01;

impl BalanceCap {
    /// Round P17's proposal ([`PROPOSED_FRACTION`], [`ACTIVE`]).
    pub const PROPOSED: Self = Self {
        fraction: PROPOSED_FRACTION,
        active: ACTIVE,
    };

    /// The cap for the next solve, in newtons: the share of the smallest
    /// pull among the bodies at least [`Self::active`] in `activations`, at
    /// least `floor`; `None` when no body is active (no lift is under way,
    /// and the energy test alone decides).
    pub fn cap(
        &self,
        bodies: &TissueArm,
        load: &TissueLoad,
        activations: &[f64],
        floor: f64,
    ) -> Option<f64> {
        let pulls = body_pulls(bodies, Some(load));
        pulls
            .iter()
            .zip(activations)
            .filter(|(_, &activation)| activation >= self.active)
            .map(|(&pull, _)| pull)
            .fold(None, |smallest: Option<f64>, pull| {
                Some(smallest.map_or(pull, |s| s.min(pull)))
            })
            .map(|smallest| (self.fraction * smallest).max(floor))
    }
}

/// Each body's pull on the bone it inserts on (or through its tie, for a
/// body that ends on another muscle) in `load`, in newtons; zeros without a
/// load.
pub(super) fn body_pulls(bodies: &TissueArm, load: Option<&TissueLoad>) -> Vec<f64> {
    bodies
        .bodies
        .iter()
        .enumerate()
        .map(|(index, body)| {
            load.and_then(|load| load.bodies.get(index))
                .map_or(0.0, |found| match body.insertion_link {
                    // Lane T, stage F0: a body whose tendon runs on as a
                    // line pulls through it.
                    // Its first is the insertion's (a tendon of origin,
                    // round 20, comes after it).
                    Some(_) if !found.tendons.is_empty() => {
                        found.tendons.first().map_or(0.0, |tendon| tendon.tension)
                    }
                    Some(link) => found
                        .attachments
                        .iter()
                        .filter(|entry| entry.link == link)
                        .map(|entry| entry.force.norm())
                        .sum(),
                    // A body that ends on another muscle pulls through
                    // its tie.
                    None => found.ties.iter().map(|tie| tie.force.norm()).sum(),
                })
        })
        .collect()
}
