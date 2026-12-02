//! Membranes on nodes of their own and their interfaces with the bodies they
//! lie on (tissue round 18; [`crate::tissue::membrane_body`]). Nothing here
//! runs unless [`CoupledTissue::add_membrane`] is called: with no membrane
//! the solves are those of before, bit for bit.

use nalgebra::Vector3;

use super::{lock, CoupledError, CoupledTissue, TissueBody};
use crate::tissue::contact::ContactSurface;
use crate::tissue::embedded_sheet::EmbeddedSheet;
use crate::tissue::interface::{
    InterfaceHealth, InterfaceLaw, InterfacePatch, InterfaceSettings, InterfaceTraction,
    SharedInterface,
};
use crate::tissue::membrane_body::Slide;
use crate::tissue::mesh_contact::SamplePoint;
use crate::tissue::newton::Factorisation;
use crate::tissue::solid::{Curvature, SolidError};
use crate::tissue::system::EnergyTerm;

impl CoupledTissue {
    /// Adds a membrane ([`crate::tissue::membrane_body::body`]) carrying
    /// `sheets` to the group of body `beside`, and returns its index among
    /// the bodies. It has no surface: its `touch` is not read, and it takes
    /// part in contact only through the interfaces given by
    /// [`Self::add_slide`]. Activations are given for it as for every
    /// body (an empty list: it has no bricks). Call before the first
    /// balance and before any body is given mass or viscosity.
    pub fn add_membrane(
        &mut self,
        body: TissueBody,
        sheets: Vec<EmbeddedSheet>,
        beside: usize,
    ) -> Result<usize, CoupledError> {
        let count = self.bodies.len();
        if beside >= count {
            return Err(CoupledError::UnknownBody {
                body: beside,
                count,
            });
        }
        let (group_index, _) = self.place[beside];
        let late = self.last_balance.is_some()
            || !self.shared.is_empty()
            || self.masses.iter().any(Option::is_some)
            || self.viscosities.iter().any(Option::is_some)
            || self.viscoelastic.iter().any(Option::is_some)
            || self.groups[group_index].motion.is_some()
            || self.groups[group_index].earlier.is_some();
        if late {
            return Err(CoupledError::MembraneTooLate);
        }
        let nodes = body.solid.node_count();
        if body.start.len() != nodes {
            return Err(SolidError::WrongLength {
                expected: nodes,
                found: body.start.len(),
            }
            .into());
        }
        let mut held = vec![[false; 3]; nodes];
        for attachment in &body.attachments {
            let flag = held
                .get_mut(attachment.node)
                .ok_or(CoupledError::UnknownNode {
                    body: count,
                    node: attachment.node,
                    count: nodes,
                })?;
            if flag[0] {
                return Err(CoupledError::DuplicateAttachment {
                    body: count,
                    node: attachment.node,
                });
            }
            *flag = [true; 3];
        }
        if let Some(&node) = sheets
            .iter()
            .flat_map(|sheet| sheet.triangles.iter())
            .flat_map(|triangle| triangle.nodes.iter().flatten())
            .find(|&&node| node >= nodes)
        {
            return Err(SolidError::WrongLength {
                expected: node + 1,
                found: nodes,
            }
            .into());
        }
        let group = &mut self.groups[group_index];
        let offset = group.x.len();
        self.place.push((group_index, group.bodies.len()));
        group.bodies.push(count);
        group.offsets.push(offset);
        group.x.extend_from_slice(&body.start);
        group.held.extend(held);
        group.surfaces.push(None);
        group.carried.push(None);
        group.meshes.push(None);
        group.samples.push(None);
        self.obstacle_offsets.push(vec![0.0; self.obstacles.len()]);
        self.multipliers
            .push(vec![Vec::new(); self.obstacles.len()]);
        self.masses.push(None);
        self.viscosities.push(None);
        self.viscoelastic.push(None);
        self.sheets.push(sheets);
        self.bodies.push(body);
        *lock(&self.factorisations[group_index]) = Factorisation::default();
        Ok(count)
    }

    /// Holds nodes `nodes` of membrane `membrane` (each with the reference
    /// area it stands for, in square metres) to the closed surface of body
    /// `onto` by a permanent interface with law `law`
    /// ([`crate::tissue::membrane_body`]), paired in the present shape:
    /// nodes further than `reach` from the surface are left out. Its
    /// penalty is the contact penalty between bodies. A sliding interface
    /// is held against the plane through each node's closest point and
    /// paired again at the start of every solve, as is a touching one
    /// ([`InterfaceLaw::Touching`]). Returns how many nodes
    /// were paired.
    pub fn add_slide(
        &mut self,
        membrane: usize,
        onto: usize,
        nodes: &[(usize, f64)],
        law: InterfaceLaw,
        reach: f64,
    ) -> Result<usize, CoupledError> {
        let count = self.bodies.len();
        for body in [membrane, onto] {
            if body >= count {
                return Err(CoupledError::UnknownBody { body, count });
            }
        }
        let touch = self.bodies[onto]
            .touch
            .as_ref()
            .ok_or(CoupledError::NoLattice { body: onto })?;
        let (group_index, membrane_slot) = self.place[membrane];
        let (onto_group, onto_slot) = self.place[onto];
        if group_index != onto_group {
            return Err(CoupledError::UnknownBody { body: onto, count });
        }
        let group = &self.groups[group_index];
        let membrane_nodes = self.bodies[membrane].solid.node_count();
        let offset = group.offsets[membrane_slot];
        let mut samples = Vec::with_capacity(nodes.len());
        for &(node, area) in nodes {
            if node >= membrane_nodes {
                return Err(CoupledError::UnknownNode {
                    body: membrane,
                    node,
                    count: membrane_nodes,
                });
            }
            samples.push(SamplePoint {
                nodes: vec![(offset + node, 1.0)],
                area,
            });
        }
        let patch = InterfacePatch {
            vertices: ContactSurface::new(&touch.lattice, &touch.surface, group.offsets[onto_slot])
                .points,
            triangles: touch.triangles.clone(),
            closed: true,
        };
        let mut interface = SharedInterface::pair(
            &samples,
            patch,
            &group.x,
            InterfaceSettings {
                law,
                stiffness: self.settings.body_stiffness,
                reach,
            },
        )?;
        if matches!(law, InterfaceLaw::Sliding(_) | InterfaceLaw::Touching) {
            interface.renew(&group.x)?;
        }
        let paired = interface.points.len();
        self.slides.push(Slide {
            membrane,
            onto,
            interface,
        });
        *lock(&self.factorisations[group_index]) = Factorisation::default();
        Ok(paired)
    }

    /// The membranes' interfaces whose membrane is in `group`.
    pub(super) fn group_slides<'a>(&'a self, group: &super::Group) -> Vec<&'a SharedInterface> {
        self.slides
            .iter()
            .filter(|slide| group.bodies.contains(&slide.membrane))
            .map(|slide| &slide.interface)
            .collect()
    }

    /// Pairs each sliding membrane interface again where `shapes` (one per
    /// group) put its nodes, and adds the change this makes to its energy
    /// there to [`Self::augmentation_energy`].
    pub(super) fn hold_slides(&mut self, shapes: &[Vec<Vector3<f64>>]) -> Result<(), CoupledError> {
        for index in 0..self.slides.len() {
            let slide = &self.slides[index];
            // Bonded, or searched in the energy (soft-tissue round ST8's layer
            // slides): nothing held to renew.
            if matches!(slide.interface.settings.law, InterfaceLaw::Bonded)
                || slide.interface.held.is_none()
            {
                continue;
            }
            let Some(shape) = shapes.get(self.place[slide.membrane].0) else {
                continue;
            };
            let energy = |interface: &SharedInterface| -> Result<f64, SolidError> {
                let mut gradient = vec![Vector3::zeros(); shape.len()];
                interface.accumulate(shape, &mut gradient, None, Curvature::Exact)
            };
            let before = energy(&slide.interface)?;
            let mut renewed = slide.interface.clone();
            renewed.renew(shape)?;
            self.augmentation_energy += energy(&renewed)? - before;
            self.slides[index].interface = renewed;
        }
        Ok(())
    }

    /// The traction across each membrane interface in the present shape:
    /// the membrane, the body it lies on, and the traction at each of the
    /// membrane's points on it ([`SharedInterface::tractions`]). Empty
    /// while there are none.
    pub fn slide_tractions(
        &self,
    ) -> Result<Vec<(usize, usize, Vec<InterfaceTraction>)>, CoupledError> {
        let mut found = Vec::with_capacity(self.slides.len());
        for slide in &self.slides {
            let group = &self.groups[self.place[slide.membrane].0];
            found.push((
                slide.membrane,
                slide.onto,
                slide.interface.tractions(&group.x)?,
            ));
        }
        Ok(found)
    }

    /// Each membrane or layer interface against the surface it lies on in
    /// the present shape (soft-tissue round ST8;
    /// [`SharedInterface::health`]): the membrane, the body it lies on, and
    /// its health. A monitor: nothing here changes the solve.
    pub fn slide_health(&self) -> Result<Vec<(usize, usize, InterfaceHealth)>, CoupledError> {
        let mut found = Vec::with_capacity(self.slides.len());
        for slide in &self.slides {
            let group = &self.groups[self.place[slide.membrane].0];
            found.push((
                slide.membrane,
                slide.onto,
                slide.interface.health(&group.x)?,
            ));
        }
        Ok(found)
    }

    /// The positions of the group holding body `body`, in the group's
    /// numbering (the numbering of the body's interfaces), with the offset
    /// of the body's own nodes in it.
    pub fn group_positions(&self, body: usize) -> Option<(&[Vector3<f64>], usize)> {
        let (group, slot) = *self.place.get(body)?;
        let group = self.groups.get(group)?;
        Some((&group.x, *group.offsets.get(slot)?))
    }

    /// How many of the bodies are membranes (no surface and no bricks).
    pub fn membrane_count(&self) -> usize {
        self.bodies
            .iter()
            .filter(|body| body.touch.is_none() && body.solid.elements().is_empty())
            .count()
    }
}
