//! Layer bodies: soft tissue on nodes of its own, carrying skin and fat
//! (soft-tissue rounds ST2 and ST3; [`crate::tissue::layer`]). Nothing here
//! runs unless [`CoupledTissue::add_layer_body`] is called: with no layer
//! body the solves are those of before, bit for bit.

use nalgebra::Vector3;

use super::{lock, CoupledError, CoupledTissue, TissueBody};
use crate::tissue::contact::{ContactPoint, ContactSurface};
use crate::tissue::interface::{InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface};
use crate::tissue::layer::{LayerPart, LayerTerm};
use crate::tissue::membrane_body::Slide;
use crate::tissue::mesh_contact::SamplePoint;
use crate::tissue::newton::Factorisation;
use crate::tissue::solid::SolidError;

/// The guard of a searched layer slide the other way round
/// ([`CoupledTissue::add_searched_layer_slide`]).
#[derive(Clone, Copy, Debug)]
pub struct LayerGuard<'a> {
    /// The lower side's nodes, each with the area it stands for (m²).
    pub lower: &'a [(usize, f64)],
    /// The upper side's triangles, turned toward the lower side.
    pub upper: &'a [[usize; 3]],
    /// How far a node may pass through before the guard acts, metres.
    pub depth: f64,
}

impl CoupledTissue {
    /// Adds a layer body (`body`, nodes and no bricks, as
    /// [`crate::tissue::membrane_body::body`] makes) carrying `parts` to the
    /// group of body `beside`, and returns its index among the bodies. Its
    /// nodes `touching` (each with the reference area it stands for, in
    /// square metres) are kept out of every bone by the same contact as
    /// the bodies' surfaces (frictionless and unilateral: the bursa over
    /// the olecranon, R25a 3.8). It is held to the bodies it lies on by
    /// [`Self::add_slide`]. Call before the first balance and before any
    /// body is given mass or viscosity.
    pub fn add_layer_body(
        &mut self,
        body: TissueBody,
        parts: Vec<LayerPart>,
        beside: usize,
        touching: &[(usize, f64)],
    ) -> Result<usize, CoupledError> {
        let nodes = body.solid.node_count();
        if let Some(node) = parts
            .iter()
            .flat_map(LayerPart::nodes)
            .chain(touching.iter().map(|&(node, _)| node))
            .find(|&node| node >= nodes)
        {
            return Err(SolidError::WrongLength {
                expected: node + 1,
                found: nodes,
            }
            .into());
        }
        let index = self.add_membrane(body, Vec::new(), beside)?;
        let (group_index, slot) = self.place[index];
        let group = &mut self.groups[group_index];
        let offset = group.offsets[slot];
        if !touching.is_empty() {
            group.surfaces[slot] = Some(ContactSurface {
                points: touching
                    .iter()
                    .map(|&(node, area)| ContactPoint {
                        nodes: [offset + node; 8],
                        weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                        area,
                    })
                    .collect(),
            });
        }
        self.layers.push((index, parts));
        Ok(index)
    }

    /// Holds nodes `upper` of layer body `body` (each with the reference
    /// area it stands for, in square metres) to the triangles `lower` of
    /// the same body (its own nodes, turned toward `upper`) by a permanent
    /// interface with law `law` (soft-tissue round ST4: the superficial fat
    /// sliding on the deep fat at the membranous layer, R47a 2.4). Paired in
    /// the present shape within `reach`; a sliding interface is held
    /// against the plane through each node's closest point and paired again
    /// at the start of every solve, as [`Self::add_slide`]'s. Its penalty is
    /// the contact penalty between bodies. Returns how many nodes were
    /// paired.
    pub fn add_layer_slide(
        &mut self,
        body: usize,
        upper: &[(usize, f64)],
        lower: &[[usize; 3]],
        law: InterfaceLaw,
        reach: f64,
    ) -> Result<usize, CoupledError> {
        let mut interface = self.layer_interface(body, upper, lower, law, reach)?;
        let group_index = self.place[body].0;
        if matches!(law, InterfaceLaw::Sliding(_) | InterfaceLaw::Touching) {
            interface.renew(&self.groups[group_index].x)?;
        }
        let paired = interface.points.len();
        self.push_layer_slide(body, interface);
        Ok(paired)
    }

    /// [`Self::add_layer_slide`] with ST7's fix for a slide that is not small
    /// (soft-tissue round ST8): each point's closest point on `lower` is
    /// searched in every evaluation of the energy ([`SharedInterface::held`]
    /// `None`, however far: a tied point is never let go), so the surface's
    /// own shape holds the slide, and never renewed between solves; with
    /// `folds` the tied normal's stiffness at the faceted surface's edges and
    /// corners ([`SharedInterface::folds`], opt-in). With `guard`, the lower
    /// side is also kept from passing up through the upper side: its nodes
    /// `guard.lower` (each with the area it stands for) against the upper
    /// side's triangles `guard.upper` (the body's own nodes, turned toward
    /// the lower side) by frictionless contact that acts only once a node
    /// is `guard.depth` through (the one-way tie let the lower side's folds
    /// through, ST7). Returns how many nodes were paired each way.
    pub fn add_searched_layer_slide(
        &mut self,
        body: usize,
        upper: &[(usize, f64)],
        lower: &[[usize; 3]],
        law: InterfaceLaw,
        folds: bool,
        guard: Option<LayerGuard<'_>>,
    ) -> Result<(usize, usize), CoupledError> {
        let searched = |mut interface: SharedInterface| {
            interface.held = None;
            interface.folds = folds;
            interface.settings.reach = f64::INFINITY;
            interface
        };
        let interface = searched(self.layer_interface(body, upper, lower, law, f64::INFINITY)?);
        let paired = interface.points.len();
        self.push_layer_slide(body, interface);
        let mut guarded = 0;
        if let Some(guard) = guard {
            let mut interface = searched(self.layer_interface(
                body,
                guard.lower,
                guard.upper,
                InterfaceLaw::Touching,
                f64::INFINITY,
            )?);
            for point in &mut interface.points {
                point.rest_gap = -guard.depth;
            }
            guarded = interface.points.len();
            self.push_layer_slide(body, interface);
        }
        Ok((paired, guarded))
    }

    /// The interface of body `body`'s nodes `upper` on its triangles
    /// `lower`, paired in the present shape within `reach`.
    fn layer_interface(
        &self,
        body: usize,
        upper: &[(usize, f64)],
        lower: &[[usize; 3]],
        law: InterfaceLaw,
        reach: f64,
    ) -> Result<SharedInterface, CoupledError> {
        let count = self.bodies.len();
        if body >= count || !self.layers.iter().any(|(b, _)| *b == body) {
            return Err(CoupledError::UnknownBody { body, count });
        }
        let nodes = self.bodies[body].solid.node_count();
        if let Some(node) = upper
            .iter()
            .map(|&(node, _)| node)
            .chain(lower.iter().flatten().copied())
            .find(|&node| node >= nodes)
        {
            return Err(CoupledError::UnknownNode {
                body,
                node,
                count: nodes,
            });
        }
        let (group_index, slot) = self.place[body];
        let group = &self.groups[group_index];
        let offset = group.offsets[slot];
        let samples: Vec<SamplePoint> = upper
            .iter()
            .map(|&(node, area)| SamplePoint {
                nodes: vec![(offset + node, 1.0)],
                area,
            })
            .collect();
        // The patch's vertices are the body's own nodes, each carried by
        // itself alone.
        let patch = InterfacePatch {
            vertices: (0..nodes)
                .map(|node| ContactPoint {
                    nodes: [offset + node; 8],
                    weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                    area: 0.0,
                })
                .collect(),
            triangles: lower
                .iter()
                .map(|t| t.map(|v| u32::try_from(v).unwrap_or(u32::MAX)))
                .collect(),
            closed: false,
        };
        Ok(SharedInterface::pair(
            &samples,
            patch,
            &group.x,
            InterfaceSettings {
                law,
                stiffness: self.settings.body_stiffness,
                reach,
            },
        )?)
    }

    /// Removes every slide of layer body `body` on itself (soft-tissue round
    /// ST9: the membranous layer's bond through the first balance, before
    /// its slide is paired where that balance left it,
    /// `biomech_arm::tissue_soft::release_membranous`). The energy they
    /// stored in the present shape is taken into
    /// [`Self::augmentation_energy`], as a renewal of held planes is: the
    /// energy function changes, not the shape. Returns how many were
    /// removed.
    pub fn remove_layer_slides(&mut self, body: usize) -> Result<usize, CoupledError> {
        let count = self.bodies.len();
        if body >= count || !self.layers.iter().any(|(b, _)| *b == body) {
            return Err(CoupledError::UnknownBody { body, count });
        }
        let group_index = self.place[body].0;
        let before = self.slides.len();
        let mut stored = 0.0;
        for slide in self
            .slides
            .iter()
            .filter(|slide| slide.membrane == body && slide.onto == body)
        {
            stored += slide_energy(&slide.interface, &self.groups[group_index].x)?;
        }
        self.slides
            .retain(|slide| !(slide.membrane == body && slide.onto == body));
        self.augmentation_energy -= stored;
        *lock(&self.factorisations[group_index]) = Factorisation::default();
        Ok(before - self.slides.len())
    }

    /// Holds `interface` as one of body `body`'s slides on itself; the
    /// energy it stores in the present shape (none at a build, where it is
    /// paired) is taken into [`Self::augmentation_energy`].
    fn push_layer_slide(&mut self, body: usize, interface: SharedInterface) {
        let group_index = self.place[body].0;
        if let Ok(stored) = slide_energy(&interface, &self.groups[group_index].x) {
            self.augmentation_energy += stored;
        }
        self.slides.push(Slide {
            membrane: body,
            onto: body,
            interface,
        });
        *lock(&self.factorisations[group_index]) = Factorisation::default();
    }

    /// The parts each layer body carries, by body index.
    pub fn layer_parts(&self) -> &[(usize, Vec<LayerPart>)] {
        &self.layers
    }

    /// The layer parts of the bodies of `group`, as terms numbered for it.
    pub(super) fn group_layers<'a>(&'a self, group: &super::Group) -> Vec<LayerTerm<'a>> {
        self.layers
            .iter()
            .filter_map(|(body, parts)| {
                let slot = group.bodies.iter().position(|b| b == body)?;
                Some(parts.iter().map(move |part| part.term(group.offsets[slot])))
            })
            .flatten()
            .collect()
    }

    /// The forces the layer parts of body `body` exert on its nodes at `x`
    /// (the body's own numbering) added to `gradient`.
    pub(super) fn add_layer_gradient(
        &self,
        body: usize,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
    ) -> Result<(), SolidError> {
        for (_, parts) in self.layers.iter().filter(|(b, _)| *b == body) {
            for part in parts {
                crate::tissue::system::EnergyTerm::accumulate(
                    &part.term(0),
                    x,
                    gradient,
                    None,
                    crate::tissue::solid::Curvature::Exact,
                )?;
            }
        }
        Ok(())
    }
}

/// The energy `interface` stores at `x`, joules.
fn slide_energy(interface: &SharedInterface, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
    let mut gradient = vec![Vector3::zeros(); x.len()];
    crate::tissue::system::EnergyTerm::accumulate(
        interface,
        x,
        &mut gradient,
        None,
        crate::tissue::solid::Curvature::Exact,
    )
}
