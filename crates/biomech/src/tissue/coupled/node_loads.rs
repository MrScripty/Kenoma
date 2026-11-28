//! Loads given on a body's nodes from outside the tissue (vessels round 4,
//! the two-way veins: `docs/plans/accurate-arm-baseline/reports/
//! neurovascular-volume.md`). Each is a dead load for one balance or step:
//! a fixed force on each node, with the energy `−Σ f·x`, so the search
//! stays a minimisation. The caller sets the forces from the solved shape
//! (a vein's push on its channel's wall) and sets them again as the shape
//! changes; a load that follows the shape is thus taken one balance late.
//!
//! Nothing here runs unless [`CoupledTissue::set_node_loads`] is called:
//! with no load the solves are those of before, bit for bit. The energy
//! ledger ([`super::ledger`]) does not book these loads: a run that keeps
//! the ledger and sets them shows their work as unaccounted.

use nalgebra::Vector3;

use super::{CoupledError, CoupledTissue, Group};
use crate::tissue::solid::{Curvature, SolidError};
use crate::tissue::sparse::BlockMatrix;
use crate::tissue::system::EnergyTerm;

/// One body's node loads in a group's numbering.
pub(super) struct NodeLoads<'a> {
    pub offset: usize,
    pub forces: &'a [Vector3<f64>],
}

impl EnergyTerm for NodeLoads<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        _stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let end = self.offset + self.forces.len();
        let (Some(at), Some(slots)) = (x.get(self.offset..end), gradient.get_mut(self.offset..end))
        else {
            return Err(SolidError::WrongLength {
                expected: end,
                found: x.len().min(gradient.len()),
            });
        };
        let mut energy = 0.0;
        for ((position, slot), force) in at.iter().zip(slots.iter_mut()).zip(self.forces) {
            energy -= force.dot(position);
            *slot -= force;
        }
        Ok(energy)
    }
}

impl CoupledTissue {
    /// Sets the force on each node of body `body` (world frame, N; one per
    /// node of its solid) for the balances and steps that follow, or takes
    /// it off with `None`.
    pub fn set_node_loads(
        &mut self,
        body: usize,
        forces: Option<Vec<Vector3<f64>>>,
    ) -> Result<(), CoupledError> {
        let count = self.bodies.len();
        let nodes = self
            .bodies
            .get(body)
            .ok_or(CoupledError::UnknownBody { body, count })?
            .solid
            .node_count();
        if let Some(list) = &forces {
            if list.len() != nodes {
                return Err(SolidError::WrongLength {
                    expected: nodes,
                    found: list.len(),
                }
                .into());
            }
        }
        if self.node_loads.len() < count {
            self.node_loads.resize_with(count, || None);
        }
        self.node_loads[body] = forces;
        Ok(())
    }

    /// The forces set on body `body`'s nodes, if any.
    pub fn node_loads(&self, body: usize) -> Option<&[Vector3<f64>]> {
        self.node_loads.get(body)?.as_deref()
    }

    /// The node loads of `group`'s bodies as terms.
    pub(super) fn group_node_loads<'a>(&'a self, group: &Group) -> Vec<NodeLoads<'a>> {
        group
            .bodies
            .iter()
            .zip(&group.offsets)
            .filter_map(|(&body, &offset)| {
                self.node_loads
                    .get(body)?
                    .as_deref()
                    .map(|forces| NodeLoads { offset, forces })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The term's gradient is minus the forces and its energy their
    /// potential, at any shape.
    #[test]
    fn a_node_load_is_a_dead_load() -> Result<(), SolidError> {
        let forces = vec![Vector3::new(1.0, -2.0, 0.5), Vector3::new(0.0, 3.0, 0.0)];
        let term = NodeLoads {
            offset: 1,
            forces: &forces,
        };
        let x = vec![
            Vector3::new(9.0, 9.0, 9.0),
            Vector3::new(0.1, 0.2, 0.3),
            Vector3::new(-1.0, 2.0, 0.0),
        ];
        let mut gradient = vec![Vector3::zeros(); 3];
        let energy = term.accumulate(&x, &mut gradient, None, Curvature::Positive)?;
        let expected = -(forces[0].dot(&x[1]) + forces[1].dot(&x[2]));
        assert!((energy - expected).abs() < 1e-12);
        assert_eq!(gradient[0], Vector3::zeros());
        assert_eq!(gradient[1], -forces[0]);
        assert_eq!(gradient[2], -forces[1]);
        let short = vec![Vector3::zeros(); 2];
        let mut g = vec![Vector3::zeros(); 2];
        assert!(term
            .accumulate(&short, &mut g, None, Curvature::Positive)
            .is_err());
        Ok(())
    }
}
