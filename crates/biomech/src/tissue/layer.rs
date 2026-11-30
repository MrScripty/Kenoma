//! The parts of a layer body: soft tissue built on nodes of its own, not on
//! a lattice (soft-tissue rounds ST2 and ST3).
//!
//! A layer body is a body with nodes and no bricks, as a membrane is
//! ([`super::membrane_body`]); its energy is that of the parts it carries:
//! the skin's membrane ([`super::skin`]) and layers of fat wedges
//! ([`super::prism`]). It is added to a group of bodies by
//! [`super::coupled::CoupledTissue::add_layer_body`], held to the bodies it
//! lies on by permanent interfaces ([`super::coupled::CoupledTissue::add_slide`])
//! and kept out of the bones by contact.

use nalgebra::Vector3;

use super::prism::PrismLayer;
use super::skin::SkinSheet;
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// One part of a layer body, numbered in the body's own nodes.
#[derive(Clone, Debug, PartialEq)]
pub enum LayerPart {
    Skin(SkinSheet),
    Prisms(PrismLayer),
}

impl LayerPart {
    /// The part as a term of a system in which the body's first node is
    /// `offset`.
    pub fn term(&self, offset: usize) -> LayerTerm<'_> {
        LayerTerm { part: self, offset }
    }

    /// The part's energy with the body's nodes at `x`, in joules.
    pub fn energy(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        self.term(0)
            .accumulate(x, &mut gradient, None, Curvature::Exact)
    }

    /// Every node the part uses, in the body's numbering.
    pub fn nodes(&self) -> Vec<usize> {
        match self {
            Self::Skin(sheet) => sheet.triangles.iter().flat_map(|t| t.nodes).collect(),
            Self::Prisms(layer) => layer.nodes.iter().flatten().copied().collect(),
        }
    }
}

/// A [`LayerPart`] in a system's numbering of nodes.
pub struct LayerTerm<'a> {
    pub part: &'a LayerPart,
    pub offset: usize,
}

impl EnergyTerm for LayerTerm<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        match self.part {
            LayerPart::Skin(sheet) => {
                sheet.accumulate(x, self.offset, gradient, stiffness, curvature)
            }
            LayerPart::Prisms(layer) => {
                layer.accumulate(x, self.offset, gradient, stiffness, curvature)
            }
        }
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        match self.part {
            LayerPart::Skin(sheet) => sheet.term(self.offset).couplings(),
            LayerPart::Prisms(layer) => layer.term(self.offset).couplings(),
        }
    }
}
