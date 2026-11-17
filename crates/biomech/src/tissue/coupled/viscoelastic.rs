//! The bodies' Prony laws (round P14, [`super::super::prony`]): which body
//! has which, their branches' state from step to step, and the term each
//! step adds. Off unless set ([`CoupledTissue::set_viscoelastic`]).

use nalgebra::Vector3;

use super::super::prony::{
    advance, stored_energy, BodyLaw, BodyState, BodyStep, FibreBranches, MatrixLaw, Viscoelastic,
    ViscoelasticBody,
};
use super::super::solid::SolidError;
use super::{CoupledError, CoupledTissue, Group};

/// A body's laws and its branches' state.
#[derive(Clone, Debug)]
pub(in crate::tissue) struct BodyViscoelastic {
    pub(in crate::tissue) law: BodyLaw,
    pub(in crate::tissue) state: BodyState,
    /// The materials whose ground substance the matrix law took over, with
    /// their shear moduli as built (put back when the law is taken off).
    taken: Vec<(usize, f64)>,
}

/// Why a body's laws cannot be given.
fn invalid(body: usize) -> CoupledError {
    CoupledError::InvalidViscosity { body }
}

impl CoupledTissue {
    /// Gives body `body` Prony laws ([`super::super::prony`]): `matrix` on
    /// the ground substance of the bricks `matrix_bricks` marks, and
    /// `fibre` on the fibres of the bricks `fibre_bricks` marks (both one
    /// flag per brick of the body's solid). The matrix law takes over the
    /// ground substance of every material of the marked bricks, so every
    /// brick of those materials must be marked; each brick's reference
    /// modulus is its material's shear modulus as built. The fibre
    /// branches need a fibre law on each marked brick. `None` for both
    /// takes the laws off again. The branches start relaxed.
    pub fn set_viscoelastic(
        &mut self,
        body: usize,
        matrix: Option<(MatrixLaw, &[bool])>,
        fibre: Option<(FibreBranches, &[bool])>,
    ) -> Result<(), CoupledError> {
        let count = self.bodies.len();
        if body >= count {
            return Err(CoupledError::UnknownBody { body, count });
        }
        // Put back what an earlier law took.
        if let Some(old) = self.viscoelastic[body].take() {
            for (material, shear) in old.taken {
                self.bodies[body].solid.set_shear_modulus(material, shear);
            }
        }
        if matrix.is_none() && fibre.is_none() {
            return Ok(());
        }
        let solid = &self.bodies[body].solid;
        let bricks = solid.elements().len();
        for flags in [matrix.as_ref().map(|m| m.1), fibre.as_ref().map(|f| f.1)]
            .into_iter()
            .flatten()
        {
            if flags.len() != bricks {
                return Err(SolidError::WrongLength {
                    expected: bricks,
                    found: flags.len(),
                }
                .into());
            }
        }
        let mut matrix_reference = vec![0.0; bricks];
        let mut materials: Vec<usize> = Vec::new();
        if let Some((_, flags)) = &matrix {
            for (index, &flag) in flags.iter().enumerate() {
                let element = &solid.elements()[index];
                if flag {
                    if !materials.contains(&element.material) {
                        materials.push(element.material);
                    }
                    matrix_reference[index] =
                        solid.material_of(index).map_or(0.0, |m| m.shear_modulus);
                }
            }
            for (index, element) in solid.elements().iter().enumerate() {
                if materials.contains(&element.material) && !flags[index] {
                    return Err(invalid(body));
                }
            }
        }
        let mut fibre_modulus = vec![0.0; bricks];
        if let Some((_, flags)) = &fibre {
            for (index, &flag) in flags.iter().enumerate() {
                if !flag {
                    continue;
                }
                let law = solid
                    .material_of(index)
                    .and_then(|m| m.fibre_law.as_deref())
                    .ok_or_else(|| invalid(body))?;
                // The curve's tangent in its linear region: the largest
                // tangent up to 15 % stretch.
                let tangent = (0..=150)
                    .map(|k| law.response(1.0 + 0.001 * k as f64, 0.0).stiffness)
                    .fold(0.0_f64, f64::max);
                if !(tangent > 0.0 && tangent.is_finite()) {
                    return Err(invalid(body));
                }
                fibre_modulus[index] = tangent;
            }
        }
        let law = BodyLaw {
            matrix: matrix.map(|m| m.0),
            matrix_reference,
            fibre: fibre.map(|f| f.0),
            fibre_modulus,
        };
        if !law.valid(bricks) {
            return Err(invalid(body));
        }
        let mut taken = Vec::new();
        for material in materials {
            if let Some(shear) = self.bodies[body].solid.set_shear_modulus(material, 0.0) {
                taken.push((material, shear));
            }
        }
        let state = BodyState::relaxed(&law);
        self.viscoelastic[body] = Some(BodyViscoelastic { law, state, taken });
        Ok(())
    }

    /// Body `body`'s Prony laws and its branches' state, when it has them.
    pub fn viscoelastic(&self, body: usize) -> Option<(&BodyLaw, &BodyState)> {
        self.viscoelastic
            .get(body)?
            .as_ref()
            .map(|v| (&v.law, &v.state))
    }

    /// Whether any body has a Prony law.
    pub(super) fn has_viscoelastic(&self) -> bool {
        self.viscoelastic.iter().any(Option::is_some)
    }

    /// Each group's step of the laws, for a step of `time_step` seconds
    /// (or a balance without one) from the shapes the groups have now.
    pub(super) fn begin_viscoelastic(
        &mut self,
        time_step: Option<f64>,
    ) -> Result<(), CoupledError> {
        if !self.has_viscoelastic() {
            return Ok(());
        }
        for index in 0..self.groups.len() {
            let group = &self.groups[index];
            let mut steps = Vec::with_capacity(group.bodies.len());
            for (slot, &body) in group.bodies.iter().enumerate() {
                let Some(visco) = &self.viscoelastic[body] else {
                    steps.push(None);
                    continue;
                };
                let solid = &self.bodies[body].solid;
                let nodes = group.offsets[slot]..group.offsets[slot] + solid.node_count();
                steps.push(Some(BodyStep::begin(
                    &visco.law,
                    &visco.state,
                    solid,
                    &group.x[nodes],
                    time_step,
                )?));
            }
            self.groups[index].viscoelastic_step = Some(steps);
        }
        Ok(())
    }

    /// The term of `group`'s laws for the step being taken.
    pub(super) fn viscoelastic_term<'a>(&'a self, group: &'a Group) -> Option<Viscoelastic<'a>> {
        let steps = group.viscoelastic_step.as_ref()?;
        let bodies: Vec<ViscoelasticBody<'a>> = group
            .bodies
            .iter()
            .zip(&group.offsets)
            .zip(steps)
            .filter_map(|((&body, &offset), step)| {
                Some(ViscoelasticBody {
                    solid: &self.bodies[body].solid,
                    offset,
                    law: &self.viscoelastic[body].as_ref()?.law,
                    step: step.as_ref()?,
                })
            })
            .collect();
        (!bodies.is_empty()).then_some(Viscoelastic { bodies })
    }

    /// The branches' state at the end of the step each group took from
    /// `starts` to `ends`, body by body (`None` for a body without laws).
    pub(super) fn viscoelastic_ends(
        &self,
        starts: &[Vec<Vector3<f64>>],
        ends: &[Vec<Vector3<f64>>],
    ) -> Result<Vec<Option<BodyState>>, CoupledError> {
        let mut out: Vec<Option<BodyState>> = vec![None; self.bodies.len()];
        if !self.has_viscoelastic() {
            return Ok(out);
        }
        for (index, group) in self.groups.iter().enumerate() {
            let Some(steps) = &group.viscoelastic_step else {
                continue;
            };
            for (slot, (&body, step)) in group.bodies.iter().zip(steps).enumerate() {
                let (Some(visco), Some(step)) = (&self.viscoelastic[body], step) else {
                    continue;
                };
                let solid = &self.bodies[body].solid;
                let nodes = group.offsets[slot]..group.offsets[slot] + solid.node_count();
                out[body] = Some(advance(
                    &visco.law,
                    &visco.state,
                    step,
                    solid,
                    &starts[index][nodes.clone()],
                    &ends[index][nodes],
                )?);
            }
        }
        Ok(out)
    }

    /// The laws' stored energy of `group` (number `index`) at the start
    /// shape `start` with the present state and at the end shape `end`
    /// with the state `next` would leave: for the ledger.
    pub(super) fn viscoelastic_stored(
        &self,
        group: &Group,
        start: &[Vector3<f64>],
        end: &[Vector3<f64>],
    ) -> Result<(f64, f64), CoupledError> {
        let (mut before, mut after) = (0.0, 0.0);
        let Some(steps) = &group.viscoelastic_step else {
            return Ok((0.0, 0.0));
        };
        for (slot, (&body, step)) in group.bodies.iter().zip(steps).enumerate() {
            let (Some(visco), Some(step)) = (&self.viscoelastic[body], step) else {
                continue;
            };
            let solid = &self.bodies[body].solid;
            let nodes = group.offsets[slot]..group.offsets[slot] + solid.node_count();
            let (x0, x1) = (&start[nodes.clone()], &end[nodes]);
            let next = advance(&visco.law, &visco.state, step, solid, x0, x1)?;
            before += stored_energy(&visco.law, &visco.state, solid, x0)?;
            after += stored_energy(&visco.law, &next, solid, x1)?;
        }
        Ok((before, after))
    }

    /// Keeps the branches' state `ends` found for the step just taken.
    pub(super) fn finish_viscoelastic(&mut self, ends: Vec<Option<BodyState>>) {
        for (visco, end) in self.viscoelastic.iter_mut().zip(ends) {
            if let (Some(visco), Some(end)) = (visco.as_mut(), end) {
                visco.state = end;
            }
        }
    }

    /// Every body's branch state, for [`super::TissueShape`].
    pub(super) fn viscoelastic_states(&self) -> Vec<Option<BodyState>> {
        self.viscoelastic
            .iter()
            .map(|v| v.as_ref().map(|v| v.state.clone()))
            .collect()
    }

    /// Puts back states taken with [`Self::viscoelastic_states`].
    pub(super) fn set_viscoelastic_states(&mut self, states: &[Option<BodyState>]) {
        if states.len() != self.viscoelastic.len() {
            return;
        }
        for (visco, state) in self.viscoelastic.iter_mut().zip(states) {
            if let (Some(visco), Some(state)) = (visco.as_mut(), state) {
                if state.matrix.len() == visco.state.matrix.len()
                    && state.fibre.len() == visco.state.fibre.len()
                {
                    visco.state.clone_from(state);
                }
            }
        }
    }
}
