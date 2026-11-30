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
            membrane: body,
            onto: body,
            interface,
        });
        *lock(&self.factorisations[group_index]) = Factorisation::default();
        Ok(paired)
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
