//! Each pair of neighbouring bodies with an interface law of its own (lane
//! T, stage F0; report R22b section 4.2's laws: bonded, sliding with the
//! saturating shear of loose tissue, frictionless sliding, touching).
//!
//! Round P10's option ([`super::TissuePath::interfaces`]) gives every pair
//! kept apart against each other's triangles one law. Here a pair named by
//! [`CoupledTissue::set_pair_law`] is held by permanent interfaces
//! ([`crate::tissue::interface::SharedInterface`]) of the laws of its zones,
//! and every other pair keeps the contact it had. A zone is a part of the
//! first body's contact points, chosen by where they lie at the first
//! balance (for example, bonded near a shared origin and sliding beyond).
//! The first body's points are paired against the second's whole closed
//! surface; the second direction of the pair gets no contact of its own,
//! since the interface holds both bodies. Nothing here runs unless a law is
//! set: with none the solves are those of before, bit for bit.
//!
//! Soft-tissue round ST1 (the intermuscular filler, report R25a section
//! 3.1): a pair whose zones are all tethers
//! ([`crate::tissue::interface::InterfaceLaw::Tethered`]) keeps its contact
//! in both directions, and the first body's points within the reach of the
//! second at the first balance are tethered to it besides.

use nalgebra::Vector3;

use super::{lock, CoupledError, CoupledTissue};
use crate::tissue::interface::{
    InterfaceLaw, InterfacePatch, InterfaceSettings, InterfaceTraction, SharedInterface,
};
use crate::tissue::mesh_contact::SamplePoint;
use crate::tissue::newton::Factorisation;
use crate::tissue::solid::{Curvature, SolidError};
use crate::tissue::system::EnergyTerm;

/// Which of the first body's contact points a zone holds, by where they lie
/// at the first balance.
#[derive(Clone, Debug, PartialEq)]
pub enum ZonePoints {
    /// Every point.
    All,
    /// The points within the distance (metres) of any of the places given.
    Within(Vec<Vector3<f64>>, f64),
    /// The points further than the distance from every place given.
    Beyond(Vec<Vector3<f64>>, f64),
}

impl ZonePoints {
    fn holds(&self, at: &Vector3<f64>) -> bool {
        let near = |places: &[Vector3<f64>], reach: f64| {
            places.iter().any(|place| (place - at).norm() <= reach)
        };
        match self {
            Self::All => true,
            Self::Within(places, reach) => near(places, *reach),
            Self::Beyond(places, reach) => !near(places, *reach),
        }
    }
}

/// One zone of a pair's own interface.
#[derive(Clone, Debug, PartialEq)]
pub struct PairZone {
    pub law: InterfaceLaw,
    /// How far from the second body's surface a point of the first is
    /// paired at the first balance, in metres ([`InterfaceSettings::reach`]).
    pub reach: f64,
    pub points: ZonePoints,
}

impl CoupledTissue {
    /// Holds the pair of bodies `a` and `b`, which must be kept apart
    /// against each other's triangles ([`Self::with_mesh_pairs`]), by
    /// interfaces of the laws of `zones` instead of contact, from the first
    /// balance on. Call before the first balance. Setting a pair again
    /// replaces its zones. A pair whose zones are all tethers
    /// ([`InterfaceLaw::Tethered`], soft-tissue round ST1) keeps its contact
    /// both ways, and the tethers are added to it.
    pub fn set_pair_law(
        &mut self,
        a: usize,
        b: usize,
        zones: Vec<PairZone>,
    ) -> Result<(), CoupledError> {
        if self.last_balance.is_some() || !self.zoned.is_empty() {
            return Err(CoupledError::PairLawTooLate);
        }
        let pair = self
            .directed_pairs
            .iter()
            .position(|&found| found == (a, b))
            .ok_or(CoupledError::NoPair { a, b })?;
        if self.covered.is_empty() {
            self.covered = vec![false; self.directed_pairs.len()];
        }
        let replaces_contact = zones
            .iter()
            .any(|zone| !matches!(zone.law, InterfaceLaw::Tethered { .. }));
        self.covered[pair] = replaces_contact;
        if let Some(back) = self
            .directed_pairs
            .iter()
            .position(|&found| found == (b, a))
        {
            self.covered[back] = replaces_contact;
        }
        self.pair_laws.retain(|(found, _)| *found != pair);
        self.pair_laws.push((pair, zones));
        *lock(&self.factorisations[self.place[a].0]) = Factorisation::default();
        Ok(())
    }

    /// Makes the interfaces of the pairs given laws, in the present shapes,
    /// once.
    pub(super) fn make_pair_laws(&mut self) -> Result<(), CoupledError> {
        if self.pair_laws.is_empty() || !self.zoned.is_empty() {
            return Ok(());
        }
        let mut zoned = Vec::new();
        for (pair, zones) in &self.pair_laws {
            let (a, b) = self.directed_pairs[*pair];
            let group = &self.groups[self.place[a].0];
            let (slot_a, slot_b) = (self.place[a].1, self.place[b].1);
            let samples = group
                .samples
                .get(slot_a)
                .and_then(Option::as_ref)
                .ok_or(CoupledError::NoContactSurface { body: a })?;
            let (mesh, _) = group
                .meshes
                .get(slot_b)
                .and_then(Option::as_ref)
                .ok_or(CoupledError::NoContactSurface { body: b })?;
            for zone in zones {
                let points: Vec<SamplePoint> = samples
                    .points
                    .iter()
                    .filter(|point| {
                        let at: Vector3<f64> = point
                            .nodes
                            .iter()
                            .map(|&(node, weight)| group.x[node] * weight)
                            .sum();
                        zone.points.holds(&at)
                    })
                    .cloned()
                    .collect();
                let mut interface = SharedInterface::pair(
                    &points,
                    InterfacePatch {
                        vertices: mesh.vertices.clone(),
                        triangles: mesh.triangles.clone(),
                        closed: true,
                    },
                    &group.x,
                    InterfaceSettings {
                        law: zone.law,
                        stiffness: self.settings.body_stiffness,
                        reach: zone.reach,
                    },
                )?;
                if matches!(zone.law, InterfaceLaw::Sliding(_) | InterfaceLaw::Touching) {
                    interface.renew(&group.x)?;
                }
                zoned.push((*pair, interface));
            }
        }
        self.zoned = zoned;
        Ok(())
    }

    /// Pairs each sliding or touching zone again where `shapes` (one per
    /// group) put its points, and adds the change this makes to its energy
    /// there to [`Self::augmentation_energy`], as round P10's renewals do.
    pub(super) fn hold_pair_laws(
        &mut self,
        shapes: &[Vec<Vector3<f64>>],
    ) -> Result<(), CoupledError> {
        for index in 0..self.zoned.len() {
            let (pair, interface) = &self.zoned[index];
            // A bond and a tether act through their anchors alone.
            if matches!(
                interface.settings.law,
                InterfaceLaw::Bonded | InterfaceLaw::Tethered { .. }
            ) {
                continue;
            }
            let (a, _) = self.directed_pairs[*pair];
            let Some(shape) = shapes.get(self.place[a].0) else {
                continue;
            };
            let energy = |interface: &SharedInterface| -> Result<f64, SolidError> {
                let mut gradient = vec![Vector3::zeros(); shape.len()];
                interface.accumulate(shape, &mut gradient, None, Curvature::Exact)
            };
            let before = energy(interface)?;
            let mut renewed = interface.clone();
            renewed.renew(shape)?;
            self.augmentation_energy += energy(&renewed)? - before;
            self.zoned[index].1 = renewed;
        }
        Ok(())
    }

    /// The traction across each zone of each pair given a law, in the
    /// present shape: the pair's first and second body, the zone's law and
    /// the traction at each of its points. Empty until the first balance.
    #[allow(clippy::type_complexity)]
    pub fn pair_law_tractions(
        &self,
    ) -> Result<Vec<(usize, usize, InterfaceLaw, Vec<InterfaceTraction>)>, CoupledError> {
        let mut found = Vec::with_capacity(self.zoned.len());
        for (pair, interface) in &self.zoned {
            let (a, b) = self.directed_pairs[*pair];
            let group = &self.groups[self.place[a].0];
            found.push((a, b, interface.settings.law, interface.tractions(&group.x)?));
        }
        Ok(found)
    }
}
