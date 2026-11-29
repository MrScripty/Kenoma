//! The elbow's ligaments as deformable solids (issue I39, first round).
//!
//! The real elbow ([`crate::real_elbow`]) can be held by line bundles or by
//! the bodies described here. Each body is a band of eight-node bricks swept
//! along the bone between its two footprints, with one fibre family along
//! the band and the Weiss–Maker law of the knee's medial collateral
//! ligament ([`biomech::tissue::weiss_maker`]), its fibres calibrated so
//! that the band is as stiff as the spring of the line model. It is bound to
//! the bones over its footprints, may be kept out of a bone over part of its
//! surface, and may end in another body (the radial collateral ligament in
//! the annular ligament). The shapes are built by the `arm_builder` tool
//! (`crates/arm_builder/src/ligaments.rs`) from `models/arm/ligament-spec.toml`
//! and written to `models/arm/ligaments.json`.
//!
//! [`LigamentSolids::element`] turns the definition into a
//! [`biomech::joint::solid_ligament::SolidLigaments`] force element of a
//! skeleton. [`pull_stiffness`] measures one body's bundle stiffness by
//! pulling its insertion away from its origin, the measurement the
//! calibration aims at.

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::joint::solid_ligament::{
    Binding, ContactPatch, EmbeddedTie, LigamentBody, SolidLigamentError, SolidLigamentSettings,
    SolidLigaments,
};
use biomech::tissue::contact::{smooth_interpolant, ContactPoint, ContactSurface};
use biomech::tissue::coupled::LinkObstacle;
use biomech::tissue::newton::minimise;
use biomech::tissue::solid::{Element, Material, NewtonOptions, Solid, SolidError};
use biomech::tissue::system::System;
use biomech::tissue::weiss_maker::{WeissMaker, WeissMakerError};
use nalgebra::{DVector, Vector3};
use serde::{Deserialize, Serialize};

use crate::definition::Provenance;
use crate::Arm;

/// The ligament bodies built from the anatomy atlas, as written to
/// `models/arm/ligaments.json` by the `arm_builder` tool.
pub const ATLAS_LIGAMENTS_JSON: &str = include_str!("../../../models/arm/ligaments.json");

/// The file format version this crate reads.
pub const LIGAMENTS_SCHEMA: u32 = 1;

/// How far outside its contact a surface point must start to take part in
/// it, in metres (chosen: a twentieth of a millimetre).
pub const CLEAR_AT_START: f64 = 5e-5;

/// The distance grid every obstacle is read through (chosen: 0.4 mm
/// spacing). Its narrow band must reach beyond the largest contact offset by
/// at least `√3` spacings, where the interpolated value stops being exact
/// (`biomech::geometry::sdf`): the lateral ulnar collateral ligament is kept
/// 3.3 mm off the radius (the annular ligament and cartilage under it), so
/// the band is 5 mm, and the grid reaches 6 mm beyond the bone's box. The
/// builder lays bodies clear of their contacts as this grid reads them.
pub const OBSTACLE_GRID: SdfSettings = SdfSettings {
    spacing: 0.4e-3,
    padding: 6e-3,
    narrow_band: Some(5e-3),
};

/// The ligament bodies of one joint. Positions are in the world frame in
/// the arm's reference pose, in metres; moduli in pascals.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LigamentSolidsDefinition {
    pub schema: u32,
    pub name: String,
    /// The law's shape constants, shared by every body; each body scales
    /// the fibres' two stiffness coefficients by its own calibrated factor.
    pub law: LawDefinition,
    pub structures: Vec<StructureDefinition>,
    /// Bone surfaces that bodies are kept out of.
    pub obstacles: Vec<ObstacleDefinition>,
    /// Nodes of one body held to the material of another.
    pub ties: Vec<TieDefinition>,
    /// The proximal radio-ulnar joint, for an elbow whose radius is free to
    /// shift on the ulna (`ElbowOptions::radius_free`): the annular
    /// ligament holds the radial head in the ulna's radial notch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radioulnar: Option<RadioulnarDefinition>,
    pub provenance: Vec<Provenance>,
}

/// The proximal radio-ulnar joint: the radial head's circumference, a
/// cylinder about the forearm's axis on the radius, bears on the radial
/// notch of the ulna through their cartilage; the radius may slide on the
/// ulna square to the forearm's axis. World frame, reference pose, metres.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RadioulnarDefinition {
    /// Unit directions of the radius's two slides on the ulna: towards the
    /// notch, and square to it and to the forearm's axis.
    pub slides: [[f64; 3]; 2],
    /// Largest slide either way, in metres.
    pub slide_range: f64,
    /// A point on the forearm's axis (the radial head's centre) and the
    /// axis's direction, towards the elbow.
    pub axis_point: [f64; 3],
    pub axis: [f64; 3],
    /// Radius of the head's cartilage surface about the axis.
    pub radius: f64,
    /// The notch covers the head between these positions along the axis
    /// from `axis_point`, and between these angles from `zero_direction`
    /// (right-hand rule about the axis).
    pub notch_along: [f64; 2],
    pub notch_angles: [f64; 2],
    pub zero_direction: [f64; 3],
    pub notch_grid: [usize; 2],
    /// Gap left between the two cartilage surfaces in the reference pose.
    pub clearance: f64,
    pub cartilage: crate::real_elbow::CartilageDefinition,
    pub provenance: Vec<Provenance>,
}

/// Constants of the Weiss–Maker law, in pascals (C₄ and λ* without units).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LawDefinition {
    pub c1: f64,
    pub c3: f64,
    pub c4: f64,
    pub c5: f64,
    pub lambda_star: f64,
    pub bulk_modulus: f64,
}

impl LawDefinition {
    pub fn law(&self) -> WeissMaker {
        WeissMaker {
            c1: self.c1,
            c3: self.c3,
            c4: self.c4,
            c5: self.c5,
            lambda_star: self.lambda_star,
            bulk_modulus: self.bulk_modulus,
        }
    }
}

/// One ligament body.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StructureDefinition {
    pub name: String,
    pub nodes: Vec<[f64; 3]>,
    pub elements: Vec<ElementDefinition>,
    /// Groups of elements with one reference stretch each.
    pub bands: Vec<BandDefinition>,
    /// Factor on the law's C₃ and C₅ for this body.
    pub fibre_scale: f64,
    /// The bundle stiffness the factor was calibrated to, in N/m.
    pub stiffness_target: f64,
    /// Nodes bound to bones.
    pub bound: Vec<BoundDefinition>,
    /// Parts of the surface kept out of a bone.
    pub contacts: Vec<ContactDefinition>,
    /// The node at the middle of each footprint's deep face, for measuring
    /// the distance between them: origin, insertion.
    pub footprint_centres: [usize; 2],
    /// The bodies the two footprints are on (the insertion may be another
    /// ligament body).
    pub footprint_bodies: [String; 2],
    /// Element indices along the band, from origin to insertion, of the
    /// bricks that cross each section (for strain along the band); empty
    /// for a body that is not a band.
    pub sections: Vec<Vec<usize>>,
    pub facts: StructureFacts,
    /// When set, the body is an isotropic matrix with no fibres (the joint
    /// capsule), instead of the shared law with its fibres scaled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matrix: Option<MatrixDefinition>,
    /// With a matrix of its own: the body is also a fabric of two families
    /// of fibres that carry tension only, one along each element's fibre
    /// direction (with its band's reference stretch) and one across it in
    /// the sheet (taut as drawn), with the shared law's fibre term scaled
    /// by this factor (round 3's capsule).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fabric: Option<FabricDefinition>,
    pub provenance: Vec<Provenance>,
}

/// The two fibre families of a fabric body.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FabricDefinition {
    /// Factor on the shared law's C₃ and C₅.
    pub fibre_scale: f64,
}

/// An isotropic, nearly incompressible neo-Hookean matrix, in pascals:
/// `W = C₁(Ĩ₁ − 3) + K/2 (ln J)²`.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MatrixDefinition {
    pub c1: f64,
    pub bulk_modulus: f64,
}

/// One brick.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ElementDefinition {
    pub nodes: [usize; 8],
    /// Unit fibre direction in the reference shape.
    pub fibre: [f64; 3],
    pub band: usize,
}

/// Elements sharing a reference stretch.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BandDefinition {
    pub name: String,
    /// Stretch of the fibres in the reference shape over their stress-free
    /// length.
    pub reference_stretch: f64,
}

/// A node bound to a bone.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BoundDefinition {
    pub node: usize,
    /// The arm's body the node moves with.
    pub body: String,
}

/// Surface nodes kept out of an obstacle.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ContactDefinition {
    /// Name of the obstacle.
    pub obstacle: String,
    pub nodes: Vec<usize>,
    /// Area of surface each node stands for, in square metres.
    pub areas: Vec<f64>,
    /// The obstacle's surface moved inwards by this much (negative: kept
    /// this far outside it), in metres.
    pub offset: f64,
}

/// A bone surface, in the world frame in the reference pose.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObstacleDefinition {
    pub name: String,
    pub body: String,
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

/// A node of one body held to a material point of another.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TieDefinition {
    pub from: String,
    pub node: usize,
    pub into: String,
    pub nodes: [usize; 8],
    pub weights: [f64; 8],
    /// Area of surface the node stands for, in square metres.
    pub area: f64,
}

/// The body's measures, for comparison with the published ones. Lengths in
/// metres, areas in square metres, volumes in cubic metres.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StructureFacts {
    /// Distance between the footprint centres in the reference pose, and
    /// with the elbow flexed to 90° about the fitted axis.
    pub centre_distance: f64,
    pub centre_distance_at_90: f64,
    /// Length of the band's middle line between the footprints.
    pub free_length: f64,
    /// Width at the origin, the middle and the insertion of the free span.
    pub widths: [f64; 3],
    pub thickness: f64,
    /// Cross-section at the middle of the free span.
    pub middle_section: f64,
    /// Volume of the whole body and of its free span.
    pub volume: f64,
    pub free_volume: f64,
    /// Area of the deep face bound (or tied) at the origin and the insertion.
    pub footprint_areas: [f64; 2],
    /// Brick counts along, across and through.
    pub divisions: [usize; 3],
}

#[derive(Debug, thiserror::Error)]
pub enum LigamentSolidsError {
    #[error("the ligament definition is not valid JSON for schema {LIGAMENTS_SCHEMA}: {0}")]
    Parse(#[from] serde_json::Error),
    #[error(
        "the ligament definition is schema {found}; this build reads schema {LIGAMENTS_SCHEMA}"
    )]
    Schema { found: u32 },
    #[error("`{owner}` names the body `{body}`, which the arm does not have")]
    UnknownBody { owner: String, body: String },
    #[error("`{owner}` names `{name}`, which the definition does not have")]
    Unknown { owner: String, name: String },
    #[error("`{structure}`: {source}")]
    Law {
        structure: String,
        source: WeissMakerError,
    },
    #[error("`{structure}`: {source}")]
    Solid {
        structure: String,
        source: SolidError,
    },
    #[error("obstacle `{obstacle}`: {message}")]
    Obstacle { obstacle: String, message: String },
    #[error(transparent)]
    Element(#[from] SolidLigamentError),
    #[error("`{structure}`: the pull did not balance: {message}")]
    Pull { structure: String, message: String },
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

impl LigamentSolidsDefinition {
    /// Reads a definition from JSON text.
    pub fn from_json(text: &str) -> Result<Self, LigamentSolidsError> {
        let definition: Self = serde_json::from_str(text)?;
        if definition.schema != LIGAMENTS_SCHEMA {
            return Err(LigamentSolidsError::Schema {
                found: definition.schema,
            });
        }
        Ok(definition)
    }

    /// The bodies built from the anatomy atlas.
    pub fn atlas() -> Result<Self, LigamentSolidsError> {
        Self::from_json(ATLAS_LIGAMENTS_JSON)
    }

    pub fn structure(&self, name: &str) -> Option<&StructureDefinition> {
        self.structures
            .iter()
            .find(|structure| structure.name == name)
    }
}

impl StructureDefinition {
    /// The body's solid, with its fibres scaled by `fibre_scale` (the
    /// calibrated factor unless another is given) and, with `slack_free`,
    /// every band's reference stretch set to one.
    pub fn solid(
        &self,
        law: &LawDefinition,
        fibre_scale: Option<f64>,
        slack_free: bool,
    ) -> Result<Solid, LigamentSolidsError> {
        let shared = law.law();
        let law = shared.with_fibre_scale(fibre_scale.unwrap_or(self.fibre_scale));
        if let (Some(matrix), Some(fabric)) = (&self.matrix, &self.fabric) {
            return self.fabric_solid(&shared, matrix, fabric, slack_free);
        }
        let materials: Vec<Material> = match &self.matrix {
            Some(matrix) => self
                .bands
                .iter()
                .map(|_| Material {
                    shear_modulus: 2.0 * matrix.c1,
                    bulk_modulus: matrix.bulk_modulus,
                    fibre_law: None,
                })
                .collect(),
            None => self
                .bands
                .iter()
                .map(|band| {
                    law.material(if slack_free {
                        1.0
                    } else {
                        band.reference_stretch
                    })
                })
                .collect::<Result<_, _>>()
                .map_err(|source| LigamentSolidsError::Law {
                    structure: self.name.clone(),
                    source,
                })?,
        };
        let elements = self
            .elements
            .iter()
            .map(|element| Element {
                nodes: element.nodes,
                material: element.band,
                fibre: vector(&element.fibre).normalize(),
                activation_group: 0,
                fill: 1.0,
            })
            .collect();
        Solid::new(self.nodes.iter().map(vector).collect(), elements, materials).map_err(|source| {
            LigamentSolidsError::Solid {
                structure: self.name.clone(),
                source,
            }
        })
    }

    /// A fabric body: every brick twice over the same nodes, once with the
    /// fibres along its fibre direction (its band's reference stretch) and
    /// once with the fibres across it in the sheet (taut as drawn), each
    /// with half the matrix, so that the matrix is counted once.
    fn fabric_solid(
        &self,
        law: &WeissMaker,
        matrix: &MatrixDefinition,
        fabric: &FabricDefinition,
        slack_free: bool,
    ) -> Result<Solid, LigamentSolidsError> {
        let failed = |source| LigamentSolidsError::Law {
            structure: self.name.clone(),
            source,
        };
        let law = law.with_fibre_scale(fabric.fibre_scale);
        let half = |reference: f64| -> Result<Material, LigamentSolidsError> {
            Ok(Material {
                shear_modulus: matrix.c1,
                bulk_modulus: 0.5 * matrix.bulk_modulus,
                fibre_law: Some(Box::new(law.fibre(reference).map_err(failed)?)),
            })
        };
        let mut materials = Vec::with_capacity(self.bands.len() + 1);
        for band in &self.bands {
            materials.push(half(if slack_free {
                1.0
            } else {
                band.reference_stretch
            })?);
        }
        let across_material = materials.len();
        materials.push(half(1.0)?);
        let nodes: Vec<Vector3<f64>> = self.nodes.iter().map(vector).collect();
        let mut elements = Vec::with_capacity(2 * self.elements.len());
        for element in &self.elements {
            let along = vector(&element.fibre).normalize();
            // The brick's two edge directions in the sheet (corner bits 0
            // and 1): the one less aligned with the fibre, made square to it.
            let edge = |bit: usize| {
                let mut sum = Vector3::zeros();
                for corner in 0..8 {
                    if corner & (1 << bit) == 0 {
                        sum += nodes[element.nodes[corner | (1 << bit)]]
                            - nodes[element.nodes[corner]];
                    }
                }
                sum
            };
            let (first, second) = (edge(0), edge(1));
            let pick = if first.normalize().dot(&along).abs() < second.normalize().dot(&along).abs()
            {
                first
            } else {
                second
            };
            let across = (pick - along * pick.dot(&along)).normalize();
            for (fibre, material) in [(along, element.band), (across, across_material)] {
                elements.push(Element {
                    nodes: element.nodes,
                    material,
                    fibre,
                    activation_group: 0,
                    fill: 1.0,
                });
            }
        }
        Solid::new(nodes, elements, materials).map_err(|source| LigamentSolidsError::Solid {
            structure: self.name.clone(),
            source,
        })
    }

    /// Fibre stretch at the eight Gauss points of every brick in shape `x`,
    /// from the reference shape (not including the reference stretch).
    pub fn fibre_stretches(
        &self,
        x: &[Vector3<f64>],
    ) -> Result<Vec<[f64; 8]>, LigamentSolidsError> {
        let solid = self.solid(
            &LawDefinition {
                c1: 1.0,
                c3: 1.0,
                c4: 1.0,
                c5: 1.0,
                lambda_star: 1.1,
                bulk_modulus: 1.0,
            },
            Some(1.0),
            true,
        )?;
        let history = solid
            .fibre_history(x, 1.0)
            .map_err(|source| LigamentSolidsError::Solid {
                structure: self.name.clone(),
                source,
            })?;
        Ok(history.stretches().to_vec())
    }
}

/// Which bodies to build, and how.
#[derive(Clone, Debug, PartialEq)]
pub struct LigamentSolidOptions {
    /// Bodies to leave out ("cut"): every body whose name starts with one of these.
    pub cut: Vec<String>,
    /// Whether the surfaces named in the definition are kept out of bone.
    pub contact: bool,
    /// Multiplies every band's reference strain `λ₀ − 1` (a sensitivity).
    pub reference_strain_factor: f64,
    pub settings: SolidLigamentSettings,
}

impl Default for LigamentSolidOptions {
    fn default() -> Self {
        Self {
            cut: Vec::new(),
            contact: true,
            reference_strain_factor: 1.0,
            settings: SolidLigamentSettings::default(),
        }
    }
}

/// The ligament bodies made into a force element of an arm.
pub struct LigamentSolids;

impl LigamentSolids {
    /// The element for `arm`, which must have the bodies the definition
    /// binds to; `start` is the pose in which the bodies have their
    /// reference shapes (the arm's reference pose).
    pub fn element(
        arm: &Arm,
        definition: &LigamentSolidsDefinition,
        options: &LigamentSolidOptions,
        start: DVector<f64>,
    ) -> Result<SolidLigaments, LigamentSolidsError> {
        let place = |owner: &str, body: &str| {
            arm.body(body)
                .map(|found| (found.link, found.reference_origin))
                .ok_or_else(|| LigamentSolidsError::UnknownBody {
                    owner: owner.into(),
                    body: body.into(),
                })
        };
        let kept: Vec<&StructureDefinition> = definition
            .structures
            .iter()
            .filter(|structure| {
                !options
                    .cut
                    .iter()
                    .any(|prefix| structure.name.starts_with(prefix.as_str()))
            })
            .collect();
        for prefix in &options.cut {
            if !definition
                .structures
                .iter()
                .any(|structure| structure.name.starts_with(prefix.as_str()))
            {
                return Err(LigamentSolidsError::Unknown {
                    owner: "the cut".into(),
                    name: prefix.clone(),
                });
            }
        }

        // Obstacles: only those some kept body touches.
        let mut obstacle_names: Vec<&str> = Vec::new();
        if options.contact {
            for structure in &kept {
                for contact in &structure.contacts {
                    if !obstacle_names.contains(&contact.obstacle.as_str()) {
                        obstacle_names.push(&contact.obstacle);
                    }
                }
            }
        }
        let mut obstacles = Vec::with_capacity(obstacle_names.len());
        let mut obstacle_origins = Vec::with_capacity(obstacle_names.len());
        for name in &obstacle_names {
            let found = definition
                .obstacles
                .iter()
                .find(|obstacle| obstacle.name == *name)
                .ok_or_else(|| LigamentSolidsError::Unknown {
                    owner: "a contact".into(),
                    name: (*name).into(),
                })?;
            let (link, origin) = place(&found.name, &found.body)?;
            let failed = |message: String| LigamentSolidsError::Obstacle {
                obstacle: found.name.clone(),
                message,
            };
            let mesh = TriangleMesh::new(
                found.vertices.iter().map(|v| vector(v) - origin).collect(),
                found.triangles.clone(),
            )
            .map_err(|error| failed(error.to_string()))?;
            let distance = SignedDistanceGrid::build(&mesh, &OBSTACLE_GRID)
                .map_err(|error| failed(error.to_string()))?;
            obstacles.push(LinkObstacle { link, distance });
            obstacle_origins.push(origin);
        }

        let mut bodies = Vec::with_capacity(kept.len());
        for structure in &kept {
            let scaled = |stretch: f64| 1.0 + (stretch - 1.0) * options.reference_strain_factor;
            let mut adjusted = (*structure).clone();
            for band in &mut adjusted.bands {
                band.reference_stretch = scaled(band.reference_stretch);
            }
            let solid = adjusted.solid(&definition.law, None, false)?;
            let mut bindings = Vec::with_capacity(structure.bound.len());
            for bound in &structure.bound {
                let (link, origin) = place(&structure.name, &bound.body)?;
                let at = structure.nodes.get(bound.node).ok_or_else(|| {
                    LigamentSolidsError::Unknown {
                        owner: structure.name.clone(),
                        name: format!("node {}", bound.node),
                    }
                })?;
                bindings.push(Binding {
                    node: bound.node,
                    link,
                    location: vector(at) - origin,
                });
            }
            let mut contacts = Vec::new();
            for contact in &structure.contacts {
                let Some(obstacle) = obstacle_names
                    .iter()
                    .position(|name| *name == contact.obstacle)
                else {
                    continue;
                };
                // Points that start within the contact's reach of the bone
                // (as this grid reads it) take no part: pushed at full
                // strength in the first solve they would throw the body.
                let grid = &obstacles[obstacle].distance;
                let origin = obstacle_origins[obstacle];
                let points = contact
                    .nodes
                    .iter()
                    .zip(&contact.areas)
                    .filter(|(&node, _)| {
                        structure.nodes.get(node).is_some_and(|at| {
                            smooth_interpolant(grid, &(vector(at) - origin))
                                .is_none_or(|(value, _, _)| value + contact.offset > CLEAR_AT_START)
                        })
                    })
                    .map(|(&node, &area)| {
                        let mut weights = [0.0; 8];
                        weights[0] = 1.0;
                        ContactPoint {
                            nodes: [node; 8],
                            weights,
                            area,
                        }
                    })
                    .collect();
                contacts.push(ContactPatch {
                    obstacle,
                    surface: ContactSurface { points },
                    offset: contact.offset,
                });
            }
            bodies.push(LigamentBody {
                name: structure.name.clone(),
                solid,
                bindings,
                contacts,
            });
        }

        let mut ties = Vec::new();
        for tie in &definition.ties {
            let (Some(body), Some(into)) = (
                kept.iter().position(|s| s.name == tie.from),
                kept.iter().position(|s| s.name == tie.into),
            ) else {
                // One end was cut: nothing to tie.
                continue;
            };
            ties.push(EmbeddedTie {
                body,
                node: tie.node,
                into,
                nodes: tie.nodes,
                weights: tie.weights,
                area: tie.area,
            });
        }
        // A body whose insertion is tied into a body that was cut is held by
        // nothing at that end.
        Ok(SolidLigaments::new(
            definition.name.clone(),
            bodies,
            obstacles,
            &ties,
            start,
            options.settings,
        )?)
    }
}

/// What a pull of one body measured.
#[derive(Clone, Debug, PartialEq)]
pub struct Pull {
    /// Displacements of the insertion, in metres, and the force along the
    /// pull at each, in newtons.
    pub points: Vec<(f64, f64)>,
    /// Slope between the last two points, in N/m.
    pub stiffness: f64,
}

/// Pulls one body's insertion footprint away from its origin footprint,
/// along the line between their centres, its fibres scaled by `fibre_scale`
/// and every reference stretch set to one; the stiffness is the slope of
/// force against displacement between displacements of `window` (fractions
/// of the free length). Nothing touches the body; a body tied into another
/// at its insertion has those nodes held instead.
pub fn pull_stiffness(
    definition: &LigamentSolidsDefinition,
    structure: &StructureDefinition,
    fibre_scale: f64,
    window: [f64; 2],
    steps: usize,
) -> Result<Pull, LigamentSolidsError> {
    let solid = structure.solid(&definition.law, Some(fibre_scale), true)?;
    let reference: Vec<Vector3<f64>> = structure.nodes.iter().map(vector).collect();
    let origin = reference[structure.footprint_centres[0]];
    let insertion = reference[structure.footprint_centres[1]];
    let along = (insertion - origin).normalize();
    // Origin and insertion nodes: those bound to the origin's body, and the
    // rest of the bound or tied ones.
    let mut moved = vec![false; reference.len()];
    let mut held = vec![[false; 3]; reference.len()];
    for bound in &structure.bound {
        held[bound.node] = [true; 3];
        moved[bound.node] = bound.body != structure.footprint_bodies[0];
    }
    for tie in definition
        .ties
        .iter()
        .filter(|tie| tie.from == structure.name)
    {
        held[tie.node] = [true; 3];
        moved[tie.node] = true;
    }
    let options = NewtonOptions {
        // Joint round 16: on the ulna with its olecranon extended the anterior
        // bundle's Newton solve stalls at 1.4e-7 N (the same after 200 or 600
        // iterations), a rounding floor; 5e-7 N is still a millionth of the
        // pull's forces.
        force_tolerance: 5e-7,
        max_iterations: 200,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    };
    let length = structure.facts.free_length;
    let mut x = reference.clone();
    let mut points = Vec::with_capacity(steps + 1);
    let activations = [0.0];
    let loads = vec![Vector3::zeros(); x.len()];
    let failed = |message: String| LigamentSolidsError::Pull {
        structure: structure.name.clone(),
        message,
    };
    let schedule: Vec<f64> = (1..=steps)
        .map(|step| window[1] * step as f64 / steps as f64)
        .chain([window[0]])
        .collect();
    let mut sorted = schedule.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    sorted.dedup();
    for fraction in sorted {
        let shift = along * (fraction * length);
        for (node, flag) in moved.iter().enumerate() {
            if *flag {
                x[node] = reference[node] + shift;
            }
        }
        let mut system = System::new();
        system.add_body(&solid, &activations, None);
        let report = minimise(&system, &mut x, &held, &loads, &options)
            .map_err(|error| failed(error.to_string()))?;
        if !report.converged {
            return Err(failed(format!(
                "{} iterations left {:.2e} N",
                report.iterations, report.residual
            )));
        }
        let state = solid.assemble(&x, &activations, None).map_err(|source| {
            LigamentSolidsError::Solid {
                structure: structure.name.clone(),
                source,
            }
        })?;
        let force: f64 = moved
            .iter()
            .enumerate()
            .filter(|(_, flag)| **flag)
            .map(|(node, _)| state.gradient[node].dot(&along))
            .sum();
        points.push((fraction * length, force));
    }
    let at = |fraction: f64| {
        points
            .iter()
            .find(|(shift, _)| (shift / length - fraction).abs() < 1e-9)
            .copied()
    };
    let (Some(low), Some(high)) = (at(window[0]), at(window[1])) else {
        return Err(failed("the window's ends were not reached".into()));
    };
    Ok(Pull {
        stiffness: (high.1 - low.1) / (high.0 - low.0),
        points,
    })
}
