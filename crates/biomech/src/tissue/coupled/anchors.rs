//! Parts of bodies' surfaces held to bones over their area (tissue round
//! T30; [`crate::tissue::anchor`]). Nothing here runs unless
//! [`CoupledTissue::add_anchor`] is called: with no anchor the solves are
//! those of before, bit for bit.

use super::{lock, CoupledError, CoupledTissue, Group};
use crate::multibody::Kinematics;
use crate::tissue::anchor::{AnchorPointTerm, AnchorTerm, BoneAnchor};
use crate::tissue::lattice::Lattice;
use crate::tissue::newton::Factorisation;
use crate::tissue::solid::SolidError;

impl CoupledTissue {
    /// Holds the points of `anchor` to its link. `lattice` is the lattice
    /// the body's solid was built on, in which the points are embedded.
    /// Returns the anchor's index. Its pull on the link is part of the
    /// tissue's load on the skeleton from then on, counted with the body's
    /// attachments to that link ([`super::BodyLoad::attachments`]).
    pub fn add_anchor(&mut self, anchor: BoneAnchor, lattice: &Lattice) -> Result<usize, CoupledError> {
        let count = self.bodies.len();
        if anchor.body >= count {
            return Err(CoupledError::UnknownBody {
                body: anchor.body,
                count,
            });
        }
        let nodes = self.bodies[anchor.body].solid.node_count();
        if lattice.nodes().len() != nodes {
            return Err(SolidError::WrongLength {
                expected: nodes,
                found: lattice.nodes().len(),
            }
            .into());
        }
        let cells = lattice.cells().len();
        if let Some(point) = anchor.points.iter().find(|p| p.point.cell >= cells) {
            return Err(SolidError::WrongLength {
                expected: point.point.cell + 1,
                found: cells,
            }
            .into());
        }
        let corners = anchor
            .points
            .iter()
            .map(|point| lattice.cells()[point.point.cell].nodes)
            .collect();
        let group = self.place[anchor.body].0;
        self.anchors.push((anchor, corners));
        *lock(&self.factorisations[group]) = Factorisation::default();
        Ok(self.anchors.len() - 1)
    }

    /// The anchors, in the order added.
    pub fn anchors(&self) -> impl Iterator<Item = &BoneAnchor> {
        self.anchors.iter().map(|(anchor, _)| anchor)
    }

    /// The anchors of the bodies of `group` in pose `kinematics`, numbered
    /// for the group, each with its body.
    pub(super) fn group_anchors(
        &self,
        group: &Group,
        kinematics: &Kinematics,
    ) -> Result<Vec<(usize, usize, AnchorTerm)>, CoupledError> {
        let mut terms = Vec::new();
        for (anchor, corners) in &self.anchors {
            let Some(slot) = group.bodies.iter().position(|&body| body == anchor.body) else {
                continue;
            };
            let offset = group.offsets[slot];
            let mut points = Vec::with_capacity(anchor.points.len());
            for (point, corners) in anchor.points.iter().zip(corners) {
                let mut nodes = *corners;
                for node in &mut nodes {
                    *node += offset;
                }
                points.push(AnchorPointTerm {
                    nodes,
                    weights: point.point.weights(),
                    target: kinematics.point(anchor.link, &point.location)?,
                    area: point.area,
                });
            }
            terms.push((
                anchor.body,
                anchor.link,
                AnchorTerm {
                    points,
                    stiffness: anchor.stiffness,
                },
            ));
        }
        Ok(terms)
    }
}
