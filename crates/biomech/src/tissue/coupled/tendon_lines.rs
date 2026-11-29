//! Tendons that run on from bodies as lines (lane T, stage F0;
//! [`crate::tissue::tendon_line`]). Nothing here runs unless
//! [`CoupledTissue::add_tendon_line`] is called: with no tendon line the
//! solves are those of before, bit for bit.

use super::{lock, CoupledError, CoupledTissue, Group};
use crate::multibody::Kinematics;
use crate::tissue::lattice::Lattice;
use crate::tissue::newton::Factorisation;
use crate::tissue::solid::SolidError;
use crate::tissue::tendon_line::{TendonLine, TendonState, TendonTerm};

impl CoupledTissue {
    /// Carries the tendon of body `line.body` on from its end as a line to
    /// its insertion. `lattice` is the lattice the body's solid was built on,
    /// in which `line.end`'s points are embedded. Returns the line's index.
    /// The tendon's pull on the links its path lies on is part of the
    /// tissue's load on the skeleton from then on ([`Self::hold`]).
    pub fn add_tendon_line(
        &mut self,
        line: TendonLine,
        lattice: &Lattice,
    ) -> Result<usize, CoupledError> {
        let count = self.bodies.len();
        if line.body >= count {
            return Err(CoupledError::UnknownBody {
                body: line.body,
                count,
            });
        }
        let nodes = self.bodies[line.body].solid.node_count();
        if lattice.nodes().len() != nodes {
            return Err(SolidError::WrongLength {
                expected: nodes,
                found: lattice.nodes().len(),
            }
            .into());
        }
        let shares = line.node_shares(lattice)?;
        let group = self.place[line.body].0;
        self.tendon_lines.push((line, shares));
        *lock(&self.factorisations[group]) = Factorisation::default();
        Ok(self.tendon_lines.len() - 1)
    }

    /// The tendon lines, in the order added.
    pub fn tendon_lines(&self) -> impl Iterator<Item = &TendonLine> {
        self.tendon_lines.iter().map(|(line, _)| line)
    }

    /// Each tendon line's state in the present shape with the skeleton in
    /// pose `kinematics`, in the order added.
    pub fn tendon_states(&self, kinematics: &Kinematics) -> Result<Vec<TendonState>, CoupledError> {
        let mut states = Vec::with_capacity(self.tendon_lines.len());
        for group in &self.groups {
            for (index, term) in self.group_tendons(group, kinematics)? {
                states.push((index, term.state(&group.x)?));
            }
        }
        states.sort_by_key(|(index, _)| *index);
        Ok(states.into_iter().map(|(_, state)| state).collect())
    }

    /// The tendon lines of the bodies of `group` in pose `kinematics`,
    /// numbered for the group, each with its index among the lines.
    pub(super) fn group_tendons(
        &self,
        group: &Group,
        kinematics: &Kinematics,
    ) -> Result<Vec<(usize, TendonTerm)>, CoupledError> {
        let mut terms = Vec::new();
        for (index, (line, shares)) in self.tendon_lines.iter().enumerate() {
            let Some(slot) = group.bodies.iter().position(|&body| body == line.body) else {
                continue;
            };
            let offset = group.offsets[slot];
            let (anchor, beyond) = line.anchor(kinematics)?;
            terms.push((
                index,
                TendonTerm {
                    nodes: shares
                        .iter()
                        .map(|&(node, share)| (offset + node, share))
                        .collect(),
                    anchor,
                    beyond,
                    law: line.law,
                },
            ));
        }
        Ok(terms)
    }
}
