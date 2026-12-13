//! Round SOLVE3: the nodes that only nearly empty bricks hold, put where
//! their own bricks balance them at every shape the line search tries.
//!
//! A brick the body's surface cuts is weighted by its filled fraction, but
//! never by less than [`super::solid::DEFAULT_MIN_FILL`]. A corner of such a
//! brick that lies outside the body and belongs to no fuller brick is held
//! by that weight alone: its stiffness is small, and the brick's energy is
//! far from quadratic in it (round SOLVE3 measured the line search's
//! rejected steps: in 58 rejected full steps of the curl's first balance,
//! the brick that rose most above its own quadratic model held a median 98%
//! of its body's excess, and in 50 of them that brick was filled less than
//! a tenth). A Newton step moves such a node by the linear estimate, which
//! is poor, and the line search shortens the whole step for it.
//!
//! This is **nonlinear elimination**: the few unknowns that make the
//! problem locally very nonlinear are solved for, by a small Newton search
//! of their own, inside every evaluation of the function, so that the
//! global search sees the function with them eliminated (Lanzkron, Rose and
//! Wilkes 1996, *SIAM J. Sci. Comput.* 17:538–559; Cai and Li 2011,
//! *SIAM J. Sci. Comput.* 33:746–762, who apply it where the nonlinearity
//! is "high" in a small part of the domain). Here the eliminated nodes are
//! fixed once per search: the free nodes, not tied and followed by no tied
//! node, every brick of which is filled less than a given fraction and
//! carries its own volume law (no aggregate's). Nodes that share a brick
//! are solved together; the groups share no brick, so they are solved
//! independently.
//!
//! The energy each group minimises is its bricks' energy less the loads'
//! work on its nodes; the other terms of the system (contact, ties) are not
//! in it. The line search still judges the whole potential at the relaxed
//! shape, so the search stays a descent method on the true potential; only
//! the shapes it tries change. A path choice, off by default
//! ([`super::economy::EconomyOptions::relax`]).

use std::sync::atomic::{AtomicU64, Ordering};

use nalgebra::{DMatrix, DVector, Vector3};

use super::solid::{Curvature, FibreHistory, Solid};
use super::sparse::Held;
use super::system::System;

/// Newton iterations each group is given at each shape.
const ITERATIONS: usize = 4;
/// Halvings of a group's step before it is left where it is.
const HALVINGS: usize = 12;
/// A group is balanced when no coordinate carries more than this force, in
/// newtons (far below the searches' 10 mN).
const BALANCED: f64 = 1e-6;
/// Eigenvalues of a group's stiffness are raised to at least this fraction
/// of its largest, so that its step points downhill.
const FLOOR: f64 = 1e-8;

static GROUPS_RELAXED: AtomicU64 = AtomicU64::new(0);
static LOCAL_ITERATIONS: AtomicU64 = AtomicU64::new(0);
static RELAX_NANOS: AtomicU64 = AtomicU64::new(0);
static SHAPES: AtomicU64 = AtomicU64::new(0);
static ACCEPTED: AtomicU64 = AtomicU64::new(0);

/// Smallest distance, in metres, a group may move from the step's shape.
const REACH_FLOOR: f64 = 1e-5;

/// Counts a relaxed shape the line search accepted.
pub(super) fn count_accepted() {
    ACCEPTED.fetch_add(1, Ordering::Relaxed);
}

/// Nodes solved together, and the bricks that hold them, of one body.
#[derive(Clone, Debug)]
struct Group {
    body: usize,
    /// The nodes, in the body's numbering.
    nodes: Vec<usize>,
    /// Every brick that holds one of them.
    bricks: Vec<usize>,
}

/// The eliminated nodes of a system, found once per search.
#[derive(Clone, Debug, Default)]
pub(super) struct Relaxation {
    groups: Vec<Group>,
}

impl Relaxation {
    /// The groups of `system` whose every brick is filled less than
    /// `fill`, among the nodes `held` leaves free.
    pub(super) fn new(system: &System<'_>, held: &[Held], fill: f64) -> Self {
        let extension = system.extension();
        let mut followed = vec![false; system.node_count()];
        for entry in extension.tied() {
            if let Some(flag) = followed.get_mut(entry.node) {
                *flag = true;
            }
            for &master in &entry.masters {
                if let Some(flag) = followed.get_mut(master) {
                    *flag = true;
                }
            }
        }
        let mut groups = Vec::new();
        for (body, (offset, solid, _, _)) in system.body_views().enumerate() {
            let count = solid.node_count();
            let mut eligible = vec![true; count];
            let mut holders: Vec<Vec<usize>> = vec![Vec::new(); count];
            for (brick, element) in solid.elements().iter().enumerate() {
                let empty = element.fill < fill && solid.volume_group_of(brick).is_none();
                for &node in &element.nodes {
                    holders[node].push(brick);
                    if !empty {
                        eligible[node] = false;
                    }
                }
            }
            for (node, flag) in eligible.iter_mut().enumerate() {
                let system_node = offset + node;
                let free = held
                    .get(system_node)
                    .is_some_and(|flags| flags.iter().all(|&held| !held));
                if holders[node].is_empty()
                    || !free
                    || followed.get(system_node).copied().unwrap_or(true)
                {
                    *flag = false;
                }
            }
            // Groups: eligible nodes joined by a shared brick.
            let mut group_of = vec![usize::MAX; count];
            for start in 0..count {
                if !eligible[start] || group_of[start] != usize::MAX {
                    continue;
                }
                let id = groups.len();
                let mut nodes = vec![start];
                group_of[start] = id;
                let mut bricks = Vec::new();
                let mut next = 0;
                while let Some(&node) = nodes.get(next) {
                    next += 1;
                    for &brick in &holders[node] {
                        if !bricks.contains(&brick) {
                            bricks.push(brick);
                        }
                        for &other in &solid.elements()[brick].nodes {
                            if eligible[other] && group_of[other] == usize::MAX {
                                group_of[other] = id;
                                nodes.push(other);
                            }
                        }
                    }
                }
                groups.push(Group {
                    body,
                    nodes,
                    bricks,
                });
            }
        }
        Self { groups }
    }

    /// Number of nodes eliminated.
    pub(super) fn node_count(&self) -> usize {
        self.groups.iter().map(|group| group.nodes.len()).sum()
    }

    /// Moves each group's nodes in `x` (the system's shape) to where their
    /// own bricks, less the loads on them, are least, by a few Newton steps
    /// from where they are; a group whose bricks cannot be evaluated is left
    /// where it is.
    pub(super) fn relax(
        &self,
        system: &System<'_>,
        x: &mut [Vector3<f64>],
        loads: &[Vector3<f64>],
        step: &[Vector3<f64>],
        scale: f64,
    ) {
        if self.groups.is_empty() {
            return;
        }
        let start = std::time::Instant::now();
        let bodies: Vec<_> = system.body_views().collect();
        let solve = |group: &Group| -> Option<Vec<(usize, Vector3<f64>)>> {
            let (offset, solid, activations, history) = *bodies.get(group.body)?;
            let count = solid.node_count();
            let mut shape = x.get(offset..offset + count)?.to_vec();
            let load = |node: usize| loads.get(offset + node).copied().unwrap_or_default();
            // No node goes further from the step's shape than the step
            // moved the group's nodes (at least a hundredth of a millimetre).
            let reach = group
                .nodes
                .iter()
                .filter_map(|&node| step.get(offset + node))
                .map(|d| d.norm() * scale)
                .fold(REACH_FLOOR, f64::max);
            let iterations = local_search(
                solid,
                activations,
                history,
                group,
                &mut shape,
                &load,
                reach,
            );
            LOCAL_ITERATIONS.fetch_add(iterations as u64, Ordering::Relaxed);
            Some(
                group
                    .nodes
                    .iter()
                    .map(|&node| (offset + node, shape[node]))
                    .collect(),
            )
        };
        #[cfg(feature = "parallel")]
        let moved: Vec<_> = {
            use rayon::prelude::*;
            self.groups.par_iter().map(solve).collect()
        };
        #[cfg(not(feature = "parallel"))]
        let moved: Vec<_> = self.groups.iter().map(solve).collect();
        for (node, position) in moved.into_iter().flatten().flatten() {
            if let Some(slot) = x.get_mut(node) {
                *slot = position;
            }
        }
        GROUPS_RELAXED.fetch_add(self.groups.len() as u64, Ordering::Relaxed);
        SHAPES.fetch_add(1, Ordering::Relaxed);
        RELAX_NANOS.fetch_add(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}

/// The energy, gradient and (with `hessian`) stiffness of `group`'s bricks
/// in `shape` over the group's nodes, less the loads' work; `None` when a
/// brick cannot be evaluated (turned inside out).
fn local_value(
    solid: &Solid,
    activations: &[f64],
    history: Option<&FibreHistory>,
    group: &Group,
    shape: &[Vector3<f64>],
    load: &dyn Fn(usize) -> Vector3<f64>,
    hessian: bool,
) -> Option<(f64, DVector<f64>, Option<DMatrix<f64>>)> {
    let size = 3 * group.nodes.len();
    let mut energy = 0.0;
    let mut gradient = DVector::zeros(size);
    let mut stiffness = hessian.then(|| DMatrix::zeros(size, size));
    for &brick in &group.bricks {
        let response = solid
            .respond(brick, shape, activations, history, hessian, Curvature::Exact)
            .ok()?;
        let weight = solid.weight(brick);
        energy += weight * response.energy;
        let element = &solid.elements()[brick];
        // The brick's corners among the group's nodes.
        let corners: Vec<(usize, usize)> = element
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(corner, node)| {
                group
                    .nodes
                    .iter()
                    .position(|other| other == node)
                    .map(|index| (corner, index))
            })
            .collect();
        for &(corner, index) in &corners {
            for axis in 0..3 {
                gradient[3 * index + axis] += weight * response.gradient[3 * corner + axis];
            }
            if let Some(matrix) = stiffness.as_mut() {
                for &(other_corner, other_index) in &corners {
                    for axis in 0..3 {
                        for other_axis in 0..3 {
                            matrix[(3 * index + axis, 3 * other_index + other_axis)] += weight
                                * response.hessian
                                    [(3 * corner + axis, 3 * other_corner + other_axis)];
                        }
                    }
                }
            }
        }
    }
    for (index, &node) in group.nodes.iter().enumerate() {
        let force = load(node);
        energy -= force.dot(&shape[node]);
        for axis in 0..3 {
            gradient[3 * index + axis] -= force[axis];
        }
    }
    Some((energy, gradient, stiffness))
}

/// A few Newton steps on `group`'s nodes in `shape`, each step's
/// stiffness made positive by raising its eigenvalues to a floor, and its
/// length halved until the group's energy falls enough; returns the number
/// of steps taken.
fn local_search(
    solid: &Solid,
    activations: &[f64],
    history: Option<&FibreHistory>,
    group: &Group,
    shape: &mut [Vector3<f64>],
    load: &dyn Fn(usize) -> Vector3<f64>,
    reach: f64,
) -> usize {
    let origin: Vec<Vector3<f64>> = group.nodes.iter().map(|&node| shape[node]).collect();
    let mut taken = 0;
    for _ in 0..ITERATIONS {
        let Some((energy, gradient, Some(stiffness))) =
            local_value(solid, activations, history, group, shape, load, true)
        else {
            break;
        };
        if gradient.amax() <= BALANCED {
            break;
        }
        let symmetric = (&stiffness + stiffness.transpose()) * 0.5;
        let eigen = symmetric.symmetric_eigen();
        let largest = eigen.eigenvalues.amax();
        if !(largest.is_finite() && largest > 0.0) {
            break;
        }
        let floor = FLOOR * largest;
        // −V Λ⁻¹ Vᵀ g with Λ's entries at least the floor (and their sizes
        // where they are negative).
        let projected = eigen.eigenvectors.transpose() * &gradient;
        let scaled = DVector::from_iterator(
            projected.len(),
            projected
                .iter()
                .zip(eigen.eigenvalues.iter())
                .map(|(value, lambda)| -value / lambda.abs().max(floor)),
        );
        let mut step = &eigen.eigenvectors * scaled;
        // Shortened so that no node leaves the ball of radius `reach`
        // about where the group began.
        let farthest = group
            .nodes
            .iter()
            .enumerate()
            .map(|(index, &node)| {
                (shape[node]
                    + Vector3::new(step[3 * index], step[3 * index + 1], step[3 * index + 2])
                    - origin[index])
                    .norm()
            })
            .fold(0.0, f64::max);
        if farthest > reach {
            step *= reach / farthest;
        }
        let slope = gradient.dot(&step);
        if slope.is_nan() || slope >= 0.0 {
            break;
        }
        let before: Vec<Vector3<f64>> = group.nodes.iter().map(|&node| shape[node]).collect();
        let mut scale = 1.0;
        let mut accepted = false;
        for _ in 0..HALVINGS {
            for (index, &node) in group.nodes.iter().enumerate() {
                shape[node] = before[index]
                    + Vector3::new(step[3 * index], step[3 * index + 1], step[3 * index + 2])
                        * scale;
            }
            if let Some((trial, _, _)) =
                local_value(solid, activations, history, group, shape, load, false)
            {
                if trial <= energy + 1e-4 * scale * slope {
                    accepted = true;
                    break;
                }
            }
            scale *= 0.5;
        }
        if !accepted {
            for (index, &node) in group.nodes.iter().enumerate() {
                shape[node] = before[index];
            }
            break;
        }
        taken += 1;
    }
    taken
}

/// What the elimination did so far in this process: shapes relaxed, groups
/// relaxed, local Newton steps and the time taken; `None` before any.
pub fn summary() -> Option<String> {
    let shapes = SHAPES.load(Ordering::Relaxed);
    (shapes > 0).then(|| {
        format!(
            "relaxation: shapes {shapes} (accepted {}), groups relaxed {}, local steps {}, in {:.2} s",
            ACCEPTED.load(Ordering::Relaxed),
            GROUPS_RELAXED.load(Ordering::Relaxed),
            LOCAL_ITERATIONS.load(Ordering::Relaxed),
            RELAX_NANOS.load(Ordering::Relaxed) as f64 * 1e-9
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tissue::economy::EconomyOptions;
    use crate::tissue::newton::{minimise_with, Factorisation, PathOptions};
    use crate::tissue::solid::{Material, NewtonOptions};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// Three bricks in a row along x, 1 cm each; the last filled a
    /// thousandth, so the four nodes of its far face are held by it alone.
    fn row() -> Result<Solid, Box<dyn std::error::Error>> {
        let material = || Material {
            shear_modulus: 5.0e4,
            bulk_modulus: 1.0e6,
            fibre_law: None,
        };
        let block = Solid::block(
            Vector3::zeros(),
            Vector3::new(0.03, 0.01, 0.01),
            [3, 1, 1],
            material(),
            Vector3::x(),
        )?;
        let mut elements = block.elements().to_vec();
        if let Some(last) = elements.last_mut() {
            last.fill = 1e-3;
        }
        Ok(Solid::new(block.reference().to_vec(), elements, vec![material()])?)
    }

    #[test]
    fn the_nodes_only_a_nearly_empty_brick_holds_are_put_where_it_balances_them() -> TestResult {
        let solid = row()?;
        let activations = [0.0];
        let mut system = System::new();
        system.add_body(&solid, &activations, None);
        let held: Vec<Held> = vec![[false; 3]; solid.node_count()];
        let relaxation = Relaxation::new(&system, &held, 0.02);
        // The far face: x = 3 cm.
        let far: Vec<usize> = (0..solid.node_count())
            .filter(|&node| solid.reference()[node].x > 0.029)
            .collect();
        assert_eq!(far.len(), 4);
        assert_eq!(relaxation.node_count(), far.len());
        // The far face sheared 0.3 mm by a step.
        let mut x = solid.reference().to_vec();
        let mut step = vec![Vector3::zeros(); x.len()];
        for &node in &far {
            step[node] = Vector3::new(0.0, 3e-4, 0.0);
            x[node] += step[node];
        }
        let loads = vec![Vector3::zeros(); x.len()];
        let before = solid.assemble(&x, &activations, None)?;
        relaxation.relax(&system, &mut x, &loads, &step, 1.0);
        let after = solid.assemble(&x, &activations, None)?;
        assert!(
            after.energy < 1e-3 * before.energy,
            "{} J, then {} J",
            before.energy,
            after.energy
        );
        for &node in &far {
            assert!(after.gradient[node].norm() < 1e-3 * before.gradient[node].norm());
        }
        // The other nodes are where they were.
        for node in (0..x.len()).filter(|node| !far.contains(node)) {
            assert_eq!(x[node], solid.reference()[node]);
        }
        Ok(())
    }

    #[test]
    fn a_search_with_the_nodes_eliminated_reaches_the_same_balance() -> TestResult {
        // The row held at x = 0 and loaded across, solved with and without
        // the elimination from the same start: one balance, reached both
        // ways to well within what the force tolerance allows.
        let solid = row()?;
        let activations = [0.0];
        let mut system = System::new();
        system.add_body(&solid, &activations, None);
        let held: Vec<Held> = (0..solid.node_count())
            .map(|node| [solid.reference()[node].x < 1e-9; 3])
            .collect();
        let loads: Vec<Vector3<f64>> = (0..solid.node_count())
            .map(|node| Vector3::new(0.0, -0.05 * solid.reference()[node].x, 0.0))
            .collect();
        let options = NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 200,
            linear_tolerance: 1e-12,
            max_linear_iterations: 20_000,
        };
        let solve = |path: &PathOptions| -> Result<Vec<Vector3<f64>>, Box<dyn std::error::Error>> {
            let mut x = solid.reference().to_vec();
            let report = minimise_with(
                &system,
                &mut x,
                &held,
                &loads,
                &options,
                path,
                &mut Factorisation::default(),
            )?;
            assert!(report.converged, "{report:?}");
            Ok(x)
        };
        let plain = solve(&PathOptions::default())?;
        let relaxed = solve(&PathOptions {
            economy: EconomyOptions {
                relax: Some(0.02),
                ..EconomyOptions::default()
            },
            ..PathOptions::default()
        })?;
        let apart = plain
            .iter()
            .zip(&relaxed)
            .map(|(a, b)| (a - b).norm())
            .fold(0.0, f64::max);
        assert!(apart < 1e-8, "{apart} m apart");
        assert!(summary().is_some());
        Ok(())
    }
}
