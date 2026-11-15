//! The elbow's joint cartilage as solid layers (issue I39, third round).
//!
//! By default the real elbow ([`crate::real_elbow`]) presses its joint
//! surfaces together through an elastic foundation: each pair of surfaces
//! is two rigid shapes, and the pressure at a point of one depends only on
//! how far it has sunk into the other ([`biomech::joint::contact`]). Here
//! each cartilage is instead a layer of eight-node bricks bonded to its
//! bone over its deep face, with the measured regional thickness, and the
//! two layers of a joint press on each other through their articular faces
//! ([`biomech::tissue::layer_contact`]): each layer spreads load to its
//! neighbours, bulges at the edge of a patch and slides on the other.
//!
//! The layers are built by the `arm_builder` tool
//! (`crates/arm_builder/src/cartilage.rs`) from the elbow's fitted joint
//! surfaces and `models/arm/cartilage-spec.toml`, and written to
//! `models/arm/cartilage.json`. [`CartilageLayers::element`] makes them a
//! [`SolidLigaments`] force element (the same element as the ligament
//! bodies: bodies bound to bones, balanced in every pose).

use biomech::joint::solid_ligament::{
    Binding, LayerContactSpec, LigamentBody, SolidLigamentError, SolidLigamentSettings,
    SolidLigaments,
};
use biomech::tissue::layer_contact::{LayerFace, LayerPoint};
use biomech::tissue::solid::{Element, Material, Solid, SolidError};
use nalgebra::{DVector, Vector3};
use serde::{Deserialize, Serialize};

use crate::definition::Provenance;
use crate::ligament_solids::MatrixDefinition;
use crate::Arm;

/// The cartilage layers built for the atlas elbow, as written to
/// `models/arm/cartilage.json` by the `arm_builder` tool.
pub const ATLAS_CARTILAGE_JSON: &str = include_str!("../../../models/arm/cartilage.json");

/// The file format version this crate reads.
pub const CARTILAGE_SCHEMA: u32 = 1;

/// The layers of one joint. Positions are in the world frame in the arm's
/// reference pose, in metres; moduli in pascals.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CartilageLayersDefinition {
    pub schema: u32,
    pub name: String,
    pub layers: Vec<LayerDefinition>,
    pub contacts: Vec<LayerContactDefinition>,
    pub provenance: Vec<Provenance>,
}

/// One layer of cartilage on one bone.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LayerDefinition {
    pub name: String,
    /// The arm's body the layer is bonded to.
    pub body: String,
    pub nodes: Vec<[f64; 3]>,
    pub elements: Vec<[usize; 8]>,
    pub matrix: MatrixDefinition,
    /// Nodes of the deep face, bonded to the bone.
    pub bound: Vec<usize>,
    /// The articular face: a grid of nodes, row by row, the cross product
    /// of the column and row directions pointing out of the layer.
    pub face_rows: usize,
    pub face_columns: usize,
    pub face: Vec<usize>,
    /// Reference area of face each face node stands for, in square metres.
    pub face_areas: Vec<f64>,
    /// Thickness at each face node, in metres.
    pub thickness: Vec<f64>,
    /// Bricks around (along the columns), along (the rows) and through.
    pub divisions: [usize; 3],
}

/// One layer's face pressed on another's.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LayerContactDefinition {
    /// The name the joint's contact is reported by (`humeroulnar`, `humeroradial`).
    pub name: String,
    /// The layer whose face nodes press.
    pub slave: String,
    /// The layer whose face is pressed on.
    pub master: String,
    /// Penalty, in pascals per metre of overlap.
    pub stiffness: f64,
    /// Face nodes further than this from the other face are not paired, in metres.
    pub reach: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum CartilageLayersError {
    #[error("the cartilage definition is not valid JSON for schema {CARTILAGE_SCHEMA}: {0}")]
    Parse(#[from] serde_json::Error),
    #[error(
        "the cartilage definition is schema {found}; this build reads schema {CARTILAGE_SCHEMA}"
    )]
    Schema { found: u32 },
    #[error("`{owner}` names `{name}`, which is not there")]
    Unknown { owner: String, name: String },
    #[error("layer `{layer}`: {message}")]
    Layer { layer: String, message: String },
    #[error("layer `{layer}`: {source}")]
    Solid { layer: String, source: SolidError },
    #[error(transparent)]
    Element(#[from] SolidLigamentError),
}

impl CartilageLayersDefinition {
    /// Reads a definition from JSON text.
    pub fn from_json(text: &str) -> Result<Self, CartilageLayersError> {
        let definition: Self = serde_json::from_str(text)?;
        if definition.schema != CARTILAGE_SCHEMA {
            return Err(CartilageLayersError::Schema {
                found: definition.schema,
            });
        }
        Ok(definition)
    }

    /// The layers built for the atlas elbow.
    pub fn atlas() -> Result<Self, CartilageLayersError> {
        Self::from_json(ATLAS_CARTILAGE_JSON)
    }

    pub fn layer(&self, name: &str) -> Option<&LayerDefinition> {
        self.layers.iter().find(|layer| layer.name == name)
    }
}

impl LayerDefinition {
    /// The layer's solid: an isotropic, compressible neo-Hookean matrix.
    pub fn solid(&self) -> Result<Solid, CartilageLayersError> {
        let failed = |source| CartilageLayersError::Solid {
            layer: self.name.clone(),
            source,
        };
        let elements = self
            .elements
            .iter()
            .map(|nodes| Element {
                nodes: *nodes,
                material: 0,
                fibre: Vector3::x(),
                activation_group: 0,
                fill: 1.0,
            })
            .collect();
        Solid::new(
            self.nodes
                .iter()
                .map(|p| Vector3::new(p[0], p[1], p[2]))
                .collect(),
            elements,
            vec![Material {
                shear_modulus: 2.0 * self.matrix.c1,
                bulk_modulus: self.matrix.bulk_modulus,
                fibre_law: None,
            }],
        )
        .map_err(failed)
    }
}

/// How the layers are solved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CartilageOptions {
    pub settings: SolidLigamentSettings,
}

impl Default for CartilageOptions {
    fn default() -> Self {
        Self {
            settings: SolidLigamentSettings::default(),
        }
    }
}

/// The layers made into a force element of an arm.
pub struct CartilageLayers;

impl CartilageLayers {
    /// The element for `arm`, which must have the bones the layers are
    /// bonded to; `start` is the pose the layers were drawn in (the arm's
    /// reference pose).
    pub fn element(
        arm: &Arm,
        definition: &CartilageLayersDefinition,
        options: &CartilageOptions,
        start: DVector<f64>,
    ) -> Result<SolidLigaments, CartilageLayersError> {
        let mut bodies = Vec::with_capacity(definition.layers.len());
        for layer in &definition.layers {
            let failed = |message: &str| CartilageLayersError::Layer {
                layer: layer.name.clone(),
                message: message.into(),
            };
            let bone = arm
                .body(&layer.body)
                .ok_or_else(|| CartilageLayersError::Unknown {
                    owner: layer.name.clone(),
                    name: layer.body.clone(),
                })?;
            if layer.face.len() != layer.face_rows * layer.face_columns
                || layer.face_areas.len() != layer.face.len()
            {
                return Err(failed("the face's grid does not match its nodes"));
            }
            let mut bindings = Vec::with_capacity(layer.bound.len());
            for &node in &layer.bound {
                let at = layer
                    .nodes
                    .get(node)
                    .ok_or_else(|| failed("a bound node is out of range"))?;
                bindings.push(Binding {
                    node,
                    link: bone.link,
                    location: Vector3::new(at[0], at[1], at[2]) - bone.reference_origin,
                });
            }
            bodies.push(LigamentBody {
                name: layer.name.clone(),
                solid: layer.solid()?,
                bindings,
                contacts: Vec::new(),
            });
        }
        let index = |owner: &str, name: &str| {
            definition
                .layers
                .iter()
                .position(|layer| layer.name == name)
                .ok_or_else(|| CartilageLayersError::Unknown {
                    owner: owner.into(),
                    name: name.into(),
                })
        };
        let mut contacts = Vec::with_capacity(definition.contacts.len());
        for contact in &definition.contacts {
            let (slave, master) = (
                index(&contact.name, &contact.slave)?,
                index(&contact.name, &contact.master)?,
            );
            let (pressing, pressed) = (&definition.layers[slave], &definition.layers[master]);
            contacts.push(LayerContactSpec {
                name: contact.name.clone(),
                slave,
                points: pressing
                    .face
                    .iter()
                    .zip(&pressing.face_areas)
                    .map(|(&node, &area)| LayerPoint { node, area })
                    .collect(),
                master,
                face: LayerFace {
                    nodes: pressed.face.clone(),
                    rows: pressed.face_rows,
                    columns: pressed.face_columns,
                },
                stiffness: contact.stiffness,
                reach: contact.reach,
            });
        }
        Ok(SolidLigaments::new(
            definition.name.clone(),
            bodies,
            Vec::new(),
            &[],
            start,
            options.settings,
        )?
        .with_layer_contacts(contacts)?)
    }
}
