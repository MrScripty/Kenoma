//! The arm's muscles as deformable bodies bound to its skeleton.
//!
//! A body is built from two files: the tissue definition
//! ([`crate::tissue_definition`]: the muscle's atlas surface and where it
//! lies on its bones) and the arm definition ([`crate::definition`]: the
//! line muscle of the same name, whose fibre length, tendon and path the
//! body is made consistent with). The steps, for one muscle:
//!
//! 1. **Lattice.** Cubes of the chosen spacing are laid over the surface,
//!    aligned with the world axes ([`biomech::tissue::lattice`]).
//! 2. **Attachments.** The corners of every cube that holds a surface vertex
//!    lying on a bone are bound to that bone's body. An end that lies on
//!    another muscle is tied to that muscle's body instead
//!    ([`biomech::tissue::tie`]). One part of an origin is left unbound:
//!    vertices closer to the insertion, in a straight line, than the line
//!    muscle's fibres are long in the atlas pose. A fibre bound there would
//!    be shorter than any fibre the line muscle has, and where a broad
//!    origin runs down to the joint (brachialis and the medial head of
//!    triceps lie on the humerus to within 3 mm of the ulna) it would have
//!    to shorten to nothing as the joint turns. The muscle still lies on
//!    the bone there, kept out of it by contact, but is free to slide.
//!    The definition may also name places that are bound without being an
//!    end of the muscle (the long tendon of the biceps in its groove, while
//!    the shoulder is held; `models/arm/tissue-spec.toml` gives the reason).
//! 3. **Fibres.** The fibre direction of each cube is the gradient of the
//!    potential that is 0 on the origin's nodes and 1 on the insertion's
//!    ([`biomech::tissue::fibre_field`]).
//! 4. **Tendon and muscle.** The body is cut across its fibres into
//!    stations; working inwards from each end it is tendon while its
//!    cross-section stays below a fraction of the largest
//!    ([`biomech::tissue::regions`]). The fraction is the one for which the
//!    muscle between the tendons is as long, along the fibres, as the line
//!    muscle's fibres are in the atlas pose, so that a change of the
//!    muscle's length strains the body's fibres as it strains the line
//!    muscle's; but not less than a quarter, the geometric convention for
//!    where a tendon begins, and that convention alone for a muscle whose
//!    origin runs along the bone (part of it left unbound in step 2), for
//!    which no cut across the body separates belly from tendon.
//! 5. **Fibre law.** Muscle cubes carry the line model's force–length and
//!    force–velocity curves ([`biomech::tissue::rate`]). Their reference
//!    length is the line muscle's normalised fibre length in the atlas
//!    pose, `r`, with the line muscle in balance at the resting activation
//!    ([`BodySettings::resting_activation`]). Their peak stress is the specific tension times `r`: the
//!    specific tension is force per unit of physiological cross-section,
//!    which is the cross-section at optimal length, and a fibre at `r`
//!    times its optimal length is (its volume being kept) `1/r` times as
//!    thick, so the same force is `r` times the stress on the reference
//!    shape's area. No stress is fitted to a muscle.
//! 6. **Tendon law.** Tendon cubes carry the line model's tendon curve,
//!    stretched in the atlas pose as the line muscle's tendon is in that
//!    balance, with the stress at which it strains by the
//!    line model's reference strain set to the line muscle's peak force over
//!    the tendon's cross-section (the harmonic mean of its stations'
//!    areas), so that each tendon stretches under the muscle's force as the
//!    line model's does. This is a choice: it ties the tendon's stiffness to
//!    the line model instead of to a measured modulus and the cross-section
//!    the atlas happens to draw.
//!
//! The line muscle's peak force is computed here, not read: the specific
//! tension times the volume enclosed by the muscle's atlas surface, over the
//! optimal fibre length ([`line_peak_force`]). The arm definition's own
//! `peak_force` is not used, so the comparison of the two models does not
//! depend on which rule filled that field.
//!
//! # Where bodies are built
//!
//! Bodies are built when they are needed, from the surfaces in the tissue
//! definition, and are not stored. The definition is 0.72 MB of text for the
//! nine elbow muscles and three bones. Building all nine bodies with the
//! distance grids of the bones and of each other takes about 2.5 s on 8 mm
//! cubes (printed by `tests/tissue_muscles.rs`), and the nine lattices,
//! fibre fields and regions alone about 1.5 s on 5 mm cubes (the builder's
//! report): a small part of any run that uses them. Built
//! bodies would be larger than the surfaces they come from (cubes, fibre
//! directions, embedded points, distance grids of bones: several megabytes
//! per spacing), would fix the spacing, and would still need the surfaces
//! for drawing. Every step above is deterministic, so the same inputs give
//! the same bodies.

use biomech::geometry::mesh::{MeshError, TriangleMesh};
use biomech::geometry::sdf::{SdfError, SdfSettings, SignedDistanceGrid};
use biomech::model::Tendon;
use biomech::muscle::unit::{MuscleError, MuscleParameters};
use biomech::path::PathError;
use biomech::tissue::attached::Attachment;
use biomech::tissue::contact::ContactSettings;
use biomech::tissue::coupled::{
    points_away_from_nodes, BodyTie, CoupledError, CoupledTissue, CouplingSettings, LinkObstacle,
    TissueBody, TouchSurface,
};
use biomech::tissue::fibre::{MuscleFibre, TendonFibre};
use biomech::tissue::fibre_field::{FibreField, FibreFieldError, Stations};
use biomech::tissue::lattice::{
    CellTissue, EmbeddedSurface, Lattice, LatticeError, LatticeSettings,
};
use biomech::tissue::overlap::{DeformedSurface, SurfaceOverlap};
use biomech::tissue::rate::RateMuscleFibre;
use biomech::tissue::regions::{
    area_fraction_for_tendon_length, Region, RegionError, Regions, DEFAULT_TENDON_AREA_FRACTION,
};
use biomech::tissue::solid::{Material, NewtonOptions, DEFAULT_MIN_FILL};
use nalgebra::{DVector, Vector3};

use crate::definition::ArmDefinition;
use crate::tissue_definition::{
    AttachedTo, AttachmentDefinition, TissueDefinition, TissueDefinitionError,
    TissueMuscleDefinition,
};
use crate::{Arm, ArmError};

/// How bodies are built. Every value here is a choice of this model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodySettings {
    /// Edge of the lattice's cubes, in metres.
    pub spacing: f64,
    /// Number of stations the body is cut into along its fibres to find its
    /// cross-sections. Sixty is about one per cube along a muscle 0.3 m long
    /// on a 5 mm lattice; the tendon boundary is interpolated between
    /// stations, so the count matters little.
    pub stations: usize,
    /// Surface points within this many cubes of a bound node take no part
    /// in contact: there the muscle is meant to lie on the bone, the atlas
    /// draws it up to 6 mm inside, and where several muscles reach one
    /// attachment they overlap by design. One cube is the least that keeps
    /// contact from pushing on a cube that has a bound corner's neighbour.
    pub contact_free_layers: usize,
    /// Node spacing of the distance grids of the bones, in metres. The
    /// bones' joint surfaces curve with radii of 10 mm and more, so 1.5 mm
    /// keeps the interpolated distance within about 0.06 mm
    /// (`biomech::geometry::sdf`).
    pub bone_grid_spacing: f64,
    /// How far from a surface its distance grid is exact, in metres. It
    /// must exceed the deepest overlap that can occur; the atlas's deepest
    /// between these structures is 7 mm.
    pub distance_band: f64,
    /// The activation at which the body, in the atlas pose, is taken to be
    /// at rest: the reference lengths of its fibres and tendons are those
    /// of the line muscle in balance at this activation in that pose. It is
    /// the lowest activation the simulations use (0.02; the line model's
    /// controller keeps a floor of 0.01). Zero would put every tendon of a
    /// muscle that is slack in the atlas pose exactly at its slack length,
    /// where its stiffness jumps from nothing to its full value, and the
    /// search for the first balance then makes no headway.
    pub resting_activation: f64,
}

impl BodySettings {
    /// The settings used throughout with cubes of edge `spacing`.
    pub fn with_spacing(spacing: f64) -> Self {
        Self {
            spacing,
            stations: 60,
            contact_free_layers: 1,
            bone_grid_spacing: 0.0015,
            distance_band: 0.012,
            resting_activation: 0.02,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TissueArmError {
    #[error(transparent)]
    Definition(#[from] TissueDefinitionError),
    #[error(transparent)]
    Arm(#[from] ArmError),
    #[error("the tissue definition is for the arm `{tissue}`, not `{arm}`")]
    OtherArm { tissue: String, arm: String },
    #[error("the arm has no muscle `{0}`")]
    UnknownMuscle(String),
    #[error("the tissue definition has no muscle `{0}`")]
    NoTissueMuscle(String),
    #[error("`{owner}` names the body `{body}`, which the arm does not have")]
    UnknownBody { owner: String, body: String },
    #[error("muscle `{muscle}`: its surface is not a usable mesh: {source}")]
    Mesh { muscle: String, source: MeshError },
    #[error("muscle `{muscle}`: {source}")]
    Lattice {
        muscle: String,
        source: LatticeError,
    },
    #[error("muscle `{muscle}`: {source}")]
    FibreField {
        muscle: String,
        source: FibreFieldError,
    },
    #[error("muscle `{muscle}`: {source}")]
    Regions { muscle: String, source: RegionError },
    #[error("muscle `{muscle}`: {source}")]
    Path { muscle: String, source: PathError },
    #[error("muscle `{muscle}`: {source}")]
    Line { muscle: String, source: MuscleError },
    #[error("`{owner}`: its distance grid could not be built: {source}")]
    Distance { owner: String, source: SdfError },
    #[error(
        "muscle `{muscle}`: no part of its origin is as far from its insertion as its fibres are long ({fibre_span} m)"
    )]
    OriginTooClose { muscle: String, fibre_span: f64 },
    #[error(
        "muscle `{muscle}` joins `{other}`, but none of its attachment lies inside that body's lattice"
    )]
    NothingToTie { muscle: String, other: String },
    #[error("muscle `{muscle}` joins `{other}`, which is not among the bodies being built")]
    JoinsAbsentBody { muscle: String, other: String },
    #[error(transparent)]
    Coupled(#[from] CoupledError),
}

/// The line muscle a body is made consistent with, in the atlas pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineFacts {
    /// Index of the muscle in the arm's model.
    pub index: usize,
    /// The line muscle with its peak force computed from the atlas volume
    /// ([`line_peak_force`]).
    pub parameters: MuscleParameters,
    /// Length of the muscle's path in the atlas pose, in metres.
    pub path_length: f64,
    /// Fibre length over optimal fibre length in the atlas pose, with the
    /// muscle in balance at the resting activation.
    pub norm_fibre_length: f64,
    /// Tendon length over slack length in that state.
    pub norm_tendon_length: f64,
    /// Length the fibres take up along the path in that state, in metres:
    /// the path less the tendon.
    pub fibre_span: f64,
}

/// What building a body found, for the report and the comparison with the
/// line muscle.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyFacts {
    pub nodes: usize,
    pub cubes: usize,
    /// Volume the lattice gives the body over the volume its surface
    /// encloses.
    pub volume_ratio: f64,
    /// Nodes bound to the origin's and the insertion's bone (zero for an end
    /// tied to another muscle).
    pub origin_nodes: usize,
    pub insertion_nodes: usize,
    /// Share of the origin's area that is bound: the part at least the line
    /// muscle's fibre span from the insertion.
    pub origin_bound_share: f64,
    /// Length of the body along its fibres, from origin to insertion, in
    /// metres.
    pub length: f64,
    /// Area fraction that divides tendon from muscle, and whether it is the
    /// one that makes the belly as long as the line muscle's fibres.
    pub area_fraction: f64,
    pub fraction_matched: bool,
    /// Lengths along the fibres, in metres.
    pub origin_tendon: f64,
    pub insertion_tendon: f64,
    pub belly: f64,
    /// Largest cross-section, and the smallest and the mean (volume over
    /// length) within the belly, in square metres.
    pub largest_area: f64,
    pub smallest_belly_area: f64,
    pub mean_belly_area: f64,
    /// Volume of the cubes that are muscle, in cubic metres.
    pub muscle_volume: f64,
    /// Harmonic-mean cross-sections of the two tendons, in square metres
    /// (zero where there is none).
    pub origin_tendon_area: f64,
    pub insertion_tendon_area: f64,
    /// Volume-weighted mean angle between the muscle cubes' fibres and the
    /// line through the centres of the neighbouring stations, in radians:
    /// zero for fibres that run along the muscle.
    pub mean_fibre_angle: f64,
}

/// A muscle built as a body, before it is bound to a skeleton.
pub struct MuscleBody {
    pub name: String,
    pub line: LineFacts,
    pub facts: BodyFacts,
    pub mesh: TriangleMesh,
    pub lattice: Lattice,
    pub surface: EmbeddedSurface,
    pub field: FibreField,
    pub stations: Stations,
    pub regions: Regions,
    /// Nodes bound to bones.
    pub attachments: Vec<Attachment>,
    /// Nodes of the cubes that hold the vertices of an end tied to another
    /// muscle.
    pub tied_nodes: Vec<usize>,
    /// Materials of the body's solid: muscle, origin tendon, insertion tendon.
    materials: Vec<Material>,
}

/// The line muscle's greatest isometric force: the specific tension times
/// the volume enclosed by the muscle's atlas surface, over its optimal fibre
/// length, in newtons.
pub fn line_peak_force(
    tissue: &TissueDefinition,
    muscle: &TissueMuscleDefinition,
    optimal_fibre_length: f64,
) -> f64 {
    tissue.constants.specific_tension.value * muscle.volume / optimal_fibre_length
}

/// The arm definition with the peak force of every muscle that has a tissue
/// body replaced by [`line_peak_force`], and every other muscle removed:
/// the line model that the tissue bodies are compared with and that a
/// controller of the tissue arm reasons with.
pub fn line_definition(
    arm: &ArmDefinition,
    tissue: &TissueDefinition,
    muscles: &[&str],
) -> Result<ArmDefinition, TissueArmError> {
    let mut definition = arm.clone();
    definition
        .muscles
        .retain(|line| muscles.contains(&line.name.as_str()));
    for name in muscles {
        let body = tissue
            .muscle(name)
            .ok_or_else(|| TissueArmError::NoTissueMuscle((*name).into()))?;
        let line = definition
            .muscles
            .iter_mut()
            .find(|line| line.name == *name)
            .ok_or_else(|| TissueArmError::UnknownMuscle((*name).into()))?;
        line.peak_force = line_peak_force(tissue, body, line.optimal_fibre_length);
    }
    Ok(definition)
}

/// Facts about the line muscle `name` of `arm` in the atlas pose, with its
/// peak force computed from the atlas volume.
fn line_facts(
    arm: &Arm,
    tissue: &TissueDefinition,
    muscle: &TissueMuscleDefinition,
    resting_activation: f64,
) -> Result<LineFacts, TissueArmError> {
    let index = arm
        .muscle(&muscle.name)
        .ok_or_else(|| TissueArmError::UnknownMuscle(muscle.name.clone()))?;
    let line = &arm.model.muscles()[index];
    let mut parameters = line.parameters;
    parameters.max_isometric_force =
        line_peak_force(tissue, muscle, parameters.optimal_fiber_length);
    let path = line
        .path
        .state(arm.model.skeleton(), &arm.reference_pose())
        .map_err(|source| TissueArmError::Path {
            muscle: muscle.name.clone(),
            source,
        })?;
    let state = parameters
        .equilibrium(path.length, 0.0, resting_activation)
        .map_err(|source| TissueArmError::Line {
            muscle: muscle.name.clone(),
            source,
        })?;
    Ok(LineFacts {
        index,
        parameters,
        path_length: path.length,
        norm_fibre_length: state.norm_fiber_length,
        norm_tendon_length: 1.0 + state.tendon_strain,
        fibre_span: path.length - state.tendon_length,
    })
}

/// The nodes of the cubes that hold the given surface vertices, in
/// ascending order.
fn nodes_of_vertices(lattice: &Lattice, surface: &EmbeddedSurface, vertices: &[u32]) -> Vec<usize> {
    let mut chosen = vec![false; lattice.nodes().len()];
    for &vertex in vertices {
        let cell = surface.points[vertex as usize].cell;
        for &node in &lattice.cells()[cell].nodes {
            chosen[node] = true;
        }
    }
    (0..chosen.len()).filter(|&node| chosen[node]).collect()
}

impl MuscleBody {
    /// Builds the body of `muscle` for the assembled `arm`; see the module
    /// description for the steps.
    pub fn build(
        arm: &Arm,
        tissue: &TissueDefinition,
        muscle: &TissueMuscleDefinition,
        settings: &BodySettings,
    ) -> Result<Self, TissueArmError> {
        let name = &muscle.name;
        let line = line_facts(arm, tissue, muscle, settings.resting_activation)?;
        let mesh = muscle
            .surface
            .mesh()
            .map_err(|source| TissueArmError::Mesh {
                muscle: name.clone(),
                source,
            })?;
        let lattice_error = |source| TissueArmError::Lattice {
            muscle: name.clone(),
            source,
        };
        let lattice =
            Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(settings.spacing))
                .map_err(lattice_error)?;
        let surface = lattice.embed_surface(&mesh).map_err(lattice_error)?;

        // The part of the origin far enough from the insertion to be bound.
        let at = |vertex: u32| mesh.vertices()[vertex as usize];
        let bound_origin: Vec<u32> = muscle
            .origin
            .vertices
            .iter()
            .copied()
            .filter(|&vertex| {
                muscle
                    .insertion
                    .vertices
                    .iter()
                    .all(|&other| (at(vertex) - at(other)).norm() >= line.fibre_span)
            })
            .collect();
        if bound_origin.is_empty() {
            return Err(TissueArmError::OriginTooClose {
                muscle: name.clone(),
                fibre_span: line.fibre_span,
            });
        }
        let origin = nodes_of_vertices(&lattice, &surface, &bound_origin);
        let insertion = nodes_of_vertices(&lattice, &surface, &muscle.insertion.vertices);
        let field_error = |source| TissueArmError::FibreField {
            muscle: name.clone(),
            source,
        };
        let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)
            .map_err(field_error)?;
        let stations = field
            .stations(&lattice, settings.stations)
            .map_err(field_error)?;

        // The tendons take what is left of the body's length after a belly
        // as long as the line muscle's fibres. Two cases fall back on the
        // geometric convention (tendon where the body has narrowed to a
        // quarter of its largest cross-section), and are reported:
        //
        // - The matching fraction is below the convention, or there is none
        //   (the body is shorter than the fibres). A line muscle whose
        //   fibres are said to be longer than the atlas muscle is thick
        //   would otherwise turn the drawn tendon into muscle a few square
        //   millimetres across.
        // - Part of the origin was left unbound: the muscle arises along
        //   the bone to within a fibre's length of its insertion. Its
        //   fibres then leave the bone all along it, and no cut across the
        //   body separates "the belly" from "the tendon": measured along
        //   the potential, the first fibre-span of such a body is the
        //   tissue lying on the bone, and everything between it and the
        //   insertion would become tendon. (It did, at first: the lateral
        //   and medial heads of triceps then resisted elbow flexion like
        //   straps, with 1,600 N and 1,100 N at 50° while relaxed.)
        let wanted_tendon = stations.length() - line.fibre_span;
        let origin_whole = bound_origin.len() == muscle.origin.vertices.len();
        let (area_fraction, fraction_matched) =
            match area_fraction_for_tendon_length(&stations, wanted_tendon) {
                Some(fraction) if origin_whole && fraction >= DEFAULT_TENDON_AREA_FRACTION => {
                    (fraction, true)
                }
                _ => (DEFAULT_TENDON_AREA_FRACTION, false),
            };
        let regions =
            Regions::from_area(&lattice, &field, &stations, area_fraction).map_err(|source| {
                TissueArmError::Regions {
                    muscle: name.clone(),
                    source,
                }
            })?;

        // Bound nodes and tied nodes.
        let mut attachments = Vec::new();
        let mut tied_nodes = Vec::new();
        let (mut origin_bound, mut insertion_bound) = (0, 0);
        for (end, nodes, bound) in [
            (&muscle.origin, &origin, &mut origin_bound),
            (&muscle.insertion, &insertion, &mut insertion_bound),
        ] {
            match &end.on {
                AttachedTo::Bone { body, .. } => {
                    let carrier = arm.body(body).ok_or_else(|| TissueArmError::UnknownBody {
                        owner: name.clone(),
                        body: body.clone(),
                    })?;
                    for &node in nodes {
                        attachments.push(Attachment {
                            node,
                            link: carrier.link,
                            location: lattice.nodes()[node] - carrier.reference_origin,
                        });
                    }
                    *bound = nodes.len();
                }
                AttachedTo::Muscle { .. } => tied_nodes.extend(nodes.iter().copied()),
            }
        }

        let origin_bound_share = bound_origin
            .iter()
            .map(|&vertex| surface.areas[vertex as usize])
            .sum::<f64>()
            / muscle
                .origin
                .vertices
                .iter()
                .map(|&vertex| surface.areas[vertex as usize])
                .sum::<f64>();
        // Places bound to a bone that are not ends of the muscle.
        for area in &muscle.held {
            let AttachedTo::Bone { body, .. } = &area.on else {
                continue;
            };
            let carrier = arm.body(body).ok_or_else(|| TissueArmError::UnknownBody {
                owner: name.clone(),
                body: body.clone(),
            })?;
            for node in nodes_of_vertices(&lattice, &surface, &area.vertices) {
                if attachments.iter().all(|bound| bound.node != node) {
                    attachments.push(Attachment {
                        node,
                        link: carrier.link,
                        location: lattice.nodes()[node] - carrier.reference_origin,
                    });
                }
            }
        }

        let facts = Self::facts(
            muscle,
            &lattice,
            &field,
            &stations,
            &regions,
            (origin_bound, insertion_bound, origin_bound_share),
            (area_fraction, fraction_matched),
        );
        let constants = &tissue.constants;
        let reference = line.norm_fibre_length;
        let tendon = |area: f64| Material {
            shear_modulus: constants.tendon_shear_modulus.value,
            bulk_modulus: constants.tendon_bulk_modulus.value,
            fibre_law: Some(Box::new(TendonFibre {
                // A tendon region with no cross-section has no cubes; any
                // positive stress keeps the unused material valid.
                reference_stress: if area > 0.0 {
                    line.parameters.max_isometric_force / area
                } else {
                    constants.specific_tension.value
                },
                strain_at_reference_stress: line.parameters.tendon_strain_at_one_norm_force,
                reference_norm_length: line.norm_tendon_length,
            })),
        };
        let materials = vec![
            Material {
                shear_modulus: constants.muscle_shear_modulus.value,
                bulk_modulus: constants.muscle_bulk_modulus.value,
                fibre_law: Some(Box::new(RateMuscleFibre {
                    fibre: MuscleFibre {
                        peak_stress: constants.specific_tension.value * reference,
                        reference_norm_length: reference,
                        passive_strain_at_peak: line.parameters.passive_strain_at_one_norm_force,
                        velocity_multiplier: 1.0,
                    },
                    max_shortening_velocity: line.parameters.max_contraction_velocity,
                })),
            },
            tendon(facts.origin_tendon_area),
            tendon(facts.insertion_tendon_area),
        ];
        Ok(Self {
            name: name.clone(),
            line,
            facts,
            mesh,
            lattice,
            surface,
            field,
            stations,
            regions,
            attachments,
            tied_nodes,
            materials,
        })
    }

    fn facts(
        muscle: &TissueMuscleDefinition,
        lattice: &Lattice,
        field: &FibreField,
        stations: &Stations,
        regions: &Regions,
        (origin_nodes, insertion_nodes, origin_bound_share): (usize, usize, f64),
        (area_fraction, fraction_matched): (f64, bool),
    ) -> BodyFacts {
        let count = stations.count();
        let cube = lattice.spacing().powi(3);
        // Stations whose middle lies in the belly.
        let middle = |k: usize| (k as f64 + 0.5) / count as f64;
        let in_belly = |k: usize| {
            middle(k) >= regions.origin_boundary && middle(k) <= regions.insertion_boundary
        };
        let harmonic = |chosen: &dyn Fn(usize) -> bool| {
            let (mut length, mut over_area) = (0.0, 0.0);
            for k in (0..count).filter(|&k| chosen(k)) {
                if stations.area[k] > 0.0 {
                    length += stations.thickness[k];
                    over_area += stations.thickness[k] / stations.area[k];
                }
            }
            if over_area > 0.0 {
                length / over_area
            } else {
                0.0
            }
        };
        let smallest_belly_area = (0..count)
            .filter(|&k| in_belly(k))
            .map(|k| stations.area[k])
            .fold(f64::INFINITY, f64::min);
        let mut muscle_volume = 0.0;
        let (mut angle_sum, mut angle_weight) = (0.0, 0.0);
        for (index, cell) in lattice.cells().iter().enumerate() {
            if regions.cells[index] != Region::Muscle {
                continue;
            }
            let volume = cell.fill * cube;
            muscle_volume += volume;
            // Direction of the muscle here: from the centre of the station
            // before to the centre of the station after.
            let station = stations.station_of(field.potential_at_centre(lattice, index));
            let (before, after) = (station.saturating_sub(1), (station + 1).min(count - 1));
            let along = stations.centroid[after] - stations.centroid[before];
            if let Some(along) = along.try_normalize(1e-12) {
                let cosine = field.directions()[index].dot(&along).clamp(-1.0, 1.0);
                angle_sum += volume * cosine.acos();
                angle_weight += volume;
            }
        }
        BodyFacts {
            nodes: lattice.nodes().len(),
            cubes: lattice.cells().len(),
            volume_ratio: lattice.filled_volume() / muscle.volume,
            origin_nodes,
            insertion_nodes,
            origin_bound_share,
            length: stations.length(),
            area_fraction,
            fraction_matched,
            origin_tendon: regions.origin_tendon_length,
            insertion_tendon: regions.insertion_tendon_length,
            belly: regions.belly_length,
            largest_area: regions.largest_area,
            smallest_belly_area: if smallest_belly_area.is_finite() {
                smallest_belly_area
            } else {
                0.0
            },
            mean_belly_area: if regions.belly_length > 0.0 {
                muscle_volume / regions.belly_length
            } else {
                0.0
            },
            muscle_volume,
            origin_tendon_area: harmonic(&|k| middle(k) < regions.origin_boundary),
            insertion_tendon_area: harmonic(&|k| middle(k) > regions.insertion_boundary),
            mean_fibre_angle: if angle_weight > 0.0 {
                angle_sum / angle_weight
            } else {
                0.0
            },
        }
    }

    /// The force this body could pull with at full activation if every
    /// fibre of its belly were at optimal length and pulled along the
    /// muscle, over the line muscle's peak force: the belly's volume over
    /// its length, against the line muscle's volume over its fibres' span
    /// in the atlas pose. One when the two models are the same muscle.
    pub fn capacity_ratio(&self, tissue_volume: f64) -> f64 {
        let line_area = tissue_volume / self.line.fibre_span;
        self.facts.mean_belly_area / line_area
    }
}

/// Which muscles are kept out of each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MuscleContact<'a> {
    /// None: bodies pass through each other.
    None,
    /// Every two bodies whose surfaces come within one cube of each other
    /// in the atlas pose.
    Near,
    /// The named pairs, where they come within one cube of each other.
    Between(&'a [(&'a str, &'a str)]),
}

/// What the bodies are kept out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact<'a> {
    /// The tissue definition's bones.
    pub bones: bool,
    pub muscles: MuscleContact<'a>,
}

impl Contact<'_> {
    /// Bones and every neighbouring muscle.
    pub fn all() -> Self {
        Self {
            bones: true,
            muscles: MuscleContact::Near,
        }
    }

    /// Nothing: bodies are held only by their attachments.
    pub fn none() -> Self {
        Self {
            bones: false,
            muscles: MuscleContact::None,
        }
    }
}

/// The assembled tissue of an arm.
pub struct TissueArm {
    pub tissue: CoupledTissue,
    /// The bodies, in the order of the tissue's bodies.
    pub bodies: Vec<BodyInfo>,
    /// Names of the bones that act as obstacles, in the order of the
    /// tissue's obstacles.
    pub obstacles: Vec<String>,
    /// Pairs of bodies kept out of each other.
    pub pairs: Vec<(usize, usize)>,
    pub settings: BodySettings,
}

/// What is kept of a body once it is part of a [`TissueArm`].
pub struct BodyInfo {
    pub name: String,
    pub line: LineFacts,
    pub facts: BodyFacts,
    /// Peak active stress of the body's muscle fibres per unit area of the
    /// reference shape, in pascals: the specific tension times the fibres'
    /// reference length over optimal length.
    pub peak_stress: f64,
    /// Triangles of the body's surface; its vertices are the tissue's
    /// surface positions of this body.
    pub triangles: Vec<[u32; 3]>,
    /// The link each end is bound to; `None` for an end tied to a muscle.
    pub origin_link: Option<usize>,
    pub insertion_link: Option<usize>,
    /// Region of each cube and the station it lies in.
    pub regions: Vec<Region>,
    pub station_of_cube: Vec<usize>,
    /// The station each point of the body's surface lies in.
    pub station_of_point: Vec<usize>,
    /// First and last station that hold muscle; `None` for a body with none.
    pub belly_stations: Option<(usize, usize)>,
    pub stations: Stations,
}

/// Iterations allowed to each solve that removes the starting overlap. With
/// the fibres held still and nearly relaxed the tangent stiffness is
/// indefinite for most of such a search, which then advances slowly; a
/// hundred or two iterations are common, once, before a run begins.
pub const SETTLING_ITERATIONS: usize = 400;

/// How the assembled bodies are solved and how hard contact pushes back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolveSettings {
    /// The searches stop when no free node has more unbalanced force than
    /// this, in newtons.
    pub force_tolerance: f64,
    pub max_iterations: usize,
    /// Largest contact pressure the penalty is sized for, in pascals: under
    /// it a surface point penetrates by a twentieth of a cube.
    pub contact_pressure: f64,
    pub max_halvings: usize,
}

impl Default for SolveSettings {
    /// A millinewton of imbalance (muscle forces are tens to hundreds of
    /// newtons); a contact pressure of 1 MPa, about twice the fibres' peak
    /// stress, which is what a muscle can press on its neighbours with.
    fn default() -> Self {
        Self {
            force_tolerance: 1e-3,
            max_iterations: 60,
            contact_pressure: 1.0e6,
            max_halvings: 4,
        }
    }
}

impl TissueArm {
    /// Builds the bodies of `muscles` (every muscle of the tissue
    /// definition when the list is empty) and binds them to `arm`'s
    /// skeleton, kept out of what `contact` names.
    pub fn build(
        arm: &Arm,
        tissue: &TissueDefinition,
        muscles: &[&str],
        contact: &Contact<'_>,
        settings: &BodySettings,
        solve: &SolveSettings,
    ) -> Result<Self, TissueArmError> {
        let with_contact = contact.bones || contact.muscles != MuscleContact::None;
        if tissue.arm != arm.definition.name {
            return Err(TissueArmError::OtherArm {
                tissue: tissue.arm.clone(),
                arm: arm.definition.name.clone(),
            });
        }
        let chosen: Vec<&TissueMuscleDefinition> = if muscles.is_empty() {
            tissue.muscles.iter().collect()
        } else {
            muscles
                .iter()
                .map(|name| {
                    tissue
                        .muscle(name)
                        .ok_or_else(|| TissueArmError::NoTissueMuscle((*name).into()))
                })
                .collect::<Result<_, _>>()?
        };
        let built: Vec<MuscleBody> = chosen
            .iter()
            .map(|muscle| MuscleBody::build(arm, tissue, muscle, settings))
            .collect::<Result<_, _>>()?;

        // Ties: an end that lies on another muscle is held to that body.
        let mut ties = Vec::new();
        for (index, (muscle, body)) in chosen.iter().zip(&built).enumerate() {
            for end in [&muscle.origin, &muscle.insertion] {
                let AttachedTo::Muscle { muscle: other } = &end.on else {
                    continue;
                };
                let into = chosen
                    .iter()
                    .position(|candidate| &candidate.name == other)
                    .ok_or_else(|| TissueArmError::JoinsAbsentBody {
                        muscle: muscle.name.clone(),
                        other: other.clone(),
                    })?;
                let points: Vec<_> = end
                    .vertices
                    .iter()
                    .filter_map(|&vertex| {
                        let position = body.mesh.vertices()[vertex as usize];
                        built[into].lattice.embed(&position).map(|place| {
                            (
                                body.surface.points[vertex as usize],
                                place,
                                body.surface.areas[vertex as usize],
                            )
                        })
                    })
                    .collect();
                if points.is_empty() {
                    return Err(TissueArmError::NothingToTie {
                        muscle: muscle.name.clone(),
                        other: other.clone(),
                    });
                }
                ties.push(BodyTie {
                    from: index,
                    into,
                    points,
                });
            }
        }

        // Distance grids, for the bodies to be kept out of each other.
        let grid = |owner: &str, mesh: &TriangleMesh, spacing: f64| {
            SignedDistanceGrid::build(
                mesh,
                &SdfSettings {
                    spacing,
                    padding: settings.distance_band.max(2.0 * settings.spacing),
                    narrow_band: Some(settings.distance_band),
                },
            )
            .map_err(|source| TissueArmError::Distance {
                owner: owner.into(),
                source,
            })
        };
        let distances: Vec<Option<SignedDistanceGrid>> = built
            .iter()
            .map(|body| {
                with_contact
                    .then(|| grid(&body.name, &body.mesh, 0.5 * settings.spacing))
                    .transpose()
            })
            .collect::<Result<_, _>>()?;
        let mut pairs = Vec::new();
        if contact.muscles != MuscleContact::None {
            for a in 0..built.len() {
                for b in a + 1..built.len() {
                    if let MuscleContact::Between(wanted) = contact.muscles {
                        let (first, second) = (built[a].name.as_str(), built[b].name.as_str());
                        let named = wanted.iter().any(|&(one, other)| {
                            (one == first && other == second) || (one == second && other == first)
                        });
                        if !named {
                            continue;
                        }
                    }
                    let near = |from: usize, to: usize| {
                        distances[to].as_ref().is_some_and(|distance| {
                            built[from].mesh.vertices().iter().any(|vertex| {
                                distance
                                    .sample(vertex)
                                    .is_some_and(|value| value < settings.spacing)
                            })
                        })
                    };
                    if near(a, b) || near(b, a) {
                        pairs.push((a, b));
                    }
                }
            }
        }

        let mut obstacles = Vec::new();
        let mut obstacle_names = Vec::new();
        if contact.bones {
            for bone in &tissue.bones {
                let carrier = arm
                    .body(&bone.body)
                    .ok_or_else(|| TissueArmError::UnknownBody {
                        owner: bone.name.clone(),
                        body: bone.body.clone(),
                    })?;
                // The grid is in the link's frame, which in the atlas pose
                // is the world frame moved to the body's joint centre.
                let mesh = bone
                    .surface
                    .mesh()
                    .and_then(|mesh| {
                        mesh.transformed(&nalgebra::Matrix3::identity(), &-carrier.reference_origin)
                    })
                    .map_err(|source| TissueArmError::Mesh {
                        muscle: bone.name.clone(),
                        source,
                    })?;
                obstacles.push(LinkObstacle {
                    link: carrier.link,
                    distance: grid(&bone.name, &mesh, settings.bone_grid_spacing)?,
                });
                obstacle_names.push(bone.name.clone());
            }
        }

        let mut infos = Vec::new();
        let mut bodies = Vec::new();
        for ((muscle, body), distance) in chosen.iter().zip(built).zip(distances) {
            let link_of = |end: &AttachmentDefinition| match &end.on {
                AttachedTo::Bone { body, .. } => arm.body(body).map(|carrier| carrier.link),
                AttachedTo::Muscle { .. } => None,
            };
            let field = &body.field;
            let regions = &body.regions;
            let solid = body
                .lattice
                .solid(body.materials, |cell| CellTissue {
                    material: match regions.cells[cell] {
                        Region::Muscle => 0,
                        Region::OriginTendon => 1,
                        Region::InsertionTendon => 2,
                    },
                    fibre: field.directions()[cell],
                    activation_group: 0,
                })
                .map_err(|source| TissueArmError::Lattice {
                    muscle: body.name.clone(),
                    source,
                })?;
            let bound = body
                .attachments
                .iter()
                .map(|attachment| attachment.node)
                .chain(body.tied_nodes.iter().copied());
            let active = points_away_from_nodes(
                &body.lattice,
                &body.surface,
                bound,
                settings.contact_free_layers,
            );
            let station_of_cube: Vec<usize> = (0..body.lattice.cells().len())
                .map(|cell| {
                    body.stations
                        .station_of(field.potential_at_centre(&body.lattice, cell))
                })
                .collect();
            // A surface point's station: the potential carried to the point
            // by its cube's corners.
            let station_of_point = body
                .surface
                .points
                .iter()
                .map(|point| {
                    let corners = &body.lattice.cells()[point.cell].nodes;
                    let potential: f64 = corners
                        .iter()
                        .zip(point.weights())
                        .map(|(&node, weight)| weight * field.potential()[node])
                        .sum();
                    body.stations.station_of(potential)
                })
                .collect();
            let muscle_stations = || {
                regions
                    .cells
                    .iter()
                    .zip(&station_of_cube)
                    .filter(|(region, _)| **region == Region::Muscle)
                    .map(|(_, &station)| station)
            };
            let belly_stations = muscle_stations().min().zip(muscle_stations().max());
            infos.push(BodyInfo {
                name: body.name,
                line: body.line,
                facts: body.facts,
                peak_stress: tissue.constants.specific_tension.value * body.line.norm_fibre_length,
                triangles: body.mesh.triangles().to_vec(),
                origin_link: link_of(&muscle.origin),
                insertion_link: link_of(&muscle.insertion),
                regions: body.regions.cells.clone(),
                station_of_cube,
                station_of_point,
                belly_stations,
                stations: body.stations,
            });
            let start = body.lattice.nodes().to_vec();
            bodies.push(TissueBody {
                solid,
                attachments: body.attachments,
                touch: Some(TouchSurface {
                    lattice: body.lattice,
                    surface: body.surface,
                    active,
                    triangles: body.mesh.triangles().to_vec(),
                    distance,
                }),
                start,
            });
        }
        let penalty =
            ContactSettings::for_pressure(solve.contact_pressure, settings.spacing).stiffness;
        let tissue = CoupledTissue::new(
            bodies,
            obstacles,
            &pairs,
            &ties,
            CouplingSettings {
                newton: NewtonOptions {
                    force_tolerance: solve.force_tolerance,
                    max_iterations: solve.max_iterations,
                    linear_tolerance: 1e-10,
                    max_linear_iterations: 20_000,
                },
                obstacle_stiffness: penalty,
                body_stiffness: penalty,
                tie_stiffness: penalty,
                max_halvings: solve.max_halvings,
            },
        )?;
        Ok(Self {
            tissue,
            bodies: infos,
            obstacles: obstacle_names,
            pairs,
            settings: *settings,
        })
    }

    /// Removes the overlap the atlas draws between the bodies and the bones
    /// and between neighbouring bodies, with the skeleton in pose `q`; see
    /// [`CoupledTissue::settle`]. These solves hold the fibres still and
    /// start further from balance than any step of a simulation, so they
    /// are allowed [`SETTLING_ITERATIONS`] iterations each.
    pub fn settle(
        &mut self,
        skeleton: &biomech::multibody::Multibody,
        q: &DVector<f64>,
        activations: &[f64],
        stages: usize,
    ) -> Result<(f64, f64, biomech::tissue::coupled::TissueLoad), CoupledError> {
        let usual = self.tissue.settings.newton.max_iterations;
        self.tissue.settings.newton.max_iterations = usual.max(SETTLING_ITERATIONS);
        let outcome = self
            .tissue
            .settle(skeleton, q, &self.activations(activations), stages);
        self.tissue.settings.newton.max_iterations = usual;
        outcome
    }

    /// How far the surface of body `a`, outside its attachment zones, lies
    /// inside the surface of body `b` now: an independent measure on the
    /// two deformed surfaces ([`biomech::tissue::overlap`]), sampled at
    /// `a`'s vertices and triangle centres. `None` for a body that does
    /// not exist.
    pub fn overlap(
        &self,
        a: usize,
        b: usize,
    ) -> Result<Option<SurfaceOverlap>, biomech::tissue::overlap::OverlapError> {
        let (Some(first), Some(second)) = (self.bodies.get(a), self.bodies.get(b)) else {
            return Ok(None);
        };
        let Some(touch) = self.tissue.body(a).and_then(|body| body.touch.as_ref()) else {
            return Ok(None);
        };
        let other = DeformedSurface::new(&self.tissue.surface_positions(b), &second.triangles)?;
        let positions = self.tissue.surface_positions(a);
        let active = |vertex: u32| touch.active.get(vertex as usize).copied() == Some(true);
        let mut samples: Vec<Vector3<f64>> = positions
            .iter()
            .zip(&touch.active)
            .filter(|(_, active)| **active)
            .map(|(position, _)| *position)
            .collect();
        for corners in &first.triangles {
            if corners.iter().all(|&corner| active(corner)) {
                samples.push(
                    corners
                        .iter()
                        .map(|&corner| positions[corner as usize])
                        .sum::<Vector3<f64>>()
                        / 3.0,
                );
            }
        }
        Ok(Some(other.overlap_of(&samples)))
    }

    /// Index of the body of the muscle `name`.
    pub fn body(&self, name: &str) -> Option<usize> {
        self.bodies.iter().position(|body| body.name == name)
    }

    /// One activation per body, in the tissue's form.
    pub fn activations(&self, per_body: &[f64]) -> Vec<Vec<f64>> {
        per_body.iter().map(|&value| vec![value]).collect()
    }

    /// Thickness of body `index`'s belly now along `direction`, as an
    /// ultrasound probe laid on the muscle and looking along that direction
    /// would measure it: for each station of the belly between `from` and
    /// `to` (fractions of the belly's stations counted from its origin
    /// end), the distance along `direction` between the two extreme points
    /// of the muscle's surface in that station; then the mean over those
    /// stations. `None` when no surface point lies there.
    pub fn thickness(
        &self,
        index: usize,
        direction: &Vector3<f64>,
        (from, to): (f64, f64),
    ) -> Option<f64> {
        let info = self.bodies.get(index)?;
        let positions = self.tissue.surface_positions(index);
        let count = info.stations.count();
        let (first, last) = info.belly_stations?;
        let span = (last - first) as f64;
        let chosen = |station: usize| {
            let share = if span > 0.0 {
                (station as f64 - first as f64) / span
            } else {
                0.5
            };
            station >= first && station <= last && share >= from && share <= to
        };
        let mut low = vec![f64::INFINITY; count];
        let mut high = vec![f64::NEG_INFINITY; count];
        for (position, &station) in positions.iter().zip(&info.station_of_point) {
            if chosen(station) {
                let along = position.dot(direction);
                low[station] = low[station].min(along);
                high[station] = high[station].max(along);
            }
        }
        let extents: Vec<f64> = (0..count)
            .filter(|&station| high[station] > low[station])
            .map(|station| high[station] - low[station])
            .collect();
        (!extents.is_empty()).then(|| extents.iter().sum::<f64>() / extents.len() as f64)
    }

    /// The belly of body `index` now, station by station (stations that hold
    /// no muscle are left out): each station's place along the belly, its
    /// fibres' mean stretch, and its cross-section.
    ///
    /// The stretch is the volume-weighted mean, over the station's muscle
    /// cubes, of the stretch along the fibre at the cube's centre. The
    /// cross-section is the station's present volume over its present
    /// length along the fibres (its reference length times that stretch).
    pub fn belly(&self, index: usize) -> Option<Vec<BellyStation>> {
        let info = self.bodies.get(index)?;
        let body = self.tissue.body(index)?;
        let touch = body.touch.as_ref()?;
        let x = self.tissue.positions(index);
        let count = info.stations.count();
        let h = touch.lattice.spacing();
        let mut volume = vec![0.0; count];
        let mut stretch = vec![0.0; count];
        let mut weight = vec![0.0; count];
        for (cube, cell) in touch.lattice.cells().iter().enumerate() {
            if info.regions[cube] != Region::Muscle {
                continue;
            }
            let station = info.station_of_cube[cube];
            // Deformation gradient at the cube's centre from its corners.
            let mut gradient = nalgebra::Matrix3::zeros();
            for (corner, &node) in cell.nodes.iter().enumerate() {
                let sign = |axis: usize| {
                    if (corner >> axis) & 1 == 1 {
                        1.0
                    } else {
                        -1.0
                    }
                };
                let shape = Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
                gradient += x[node] * shape.transpose();
            }
            let amount = cell.fill * h.powi(3);
            volume[station] += amount * gradient.determinant();
            stretch[station] += amount * (gradient * body.solid.elements()[cube].fibre).norm();
            weight[station] += amount;
        }
        let chosen: Vec<usize> = (0..count)
            .filter(|&station| weight[station] > 0.0 && info.stations.area[station] > 0.0)
            .collect();
        // Reference length of the belly's part of each station: its muscle
        // volume over the station's cross-section.
        let lengths: Vec<f64> = chosen
            .iter()
            .map(|&station| weight[station] / info.stations.area[station])
            .collect();
        let whole: f64 = lengths.iter().sum();
        let mut before = 0.0;
        Some(
            chosen
                .iter()
                .zip(&lengths)
                .map(|(&station, &length)| {
                    let mean_stretch = stretch[station] / weight[station];
                    let place = (before + 0.5 * length) / whole;
                    before += length;
                    BellyStation {
                        station,
                        place,
                        reference_length: length,
                        stretch: mean_stretch,
                        area: volume[station] / (length * mean_stretch),
                    }
                })
                .collect(),
        )
    }

    /// Length of body `index`'s belly along its fibres now, in metres: the
    /// sum of its stations' reference lengths times their stretches.
    pub fn belly_length(&self, index: usize) -> Option<f64> {
        Some(
            self.belly(index)?
                .iter()
                .map(|station| station.reference_length * station.stretch)
                .sum(),
        )
    }
}

/// One station of a body's belly in its present shape; see
/// [`TissueArm::belly`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BellyStation {
    /// Index of the station along the whole body.
    pub station: usize,
    /// Where the station's middle lies along the belly in the reference
    /// shape, from 0 at its origin end to 1 at its insertion end.
    pub place: f64,
    /// Length of the station along the fibres in the reference shape, in
    /// metres.
    pub reference_length: f64,
    /// Mean stretch of its fibres from the reference shape.
    pub stretch: f64,
    /// Cross-section now, in square metres.
    pub area: f64,
}

/// The joint coordinates of `arm` with the coordinate `name` at `value`
/// (radians) and every other at its value in the atlas pose.
pub fn pose_with(arm: &Arm, name: &str, value: f64) -> Option<DVector<f64>> {
    let mut q = arm.reference_pose();
    let index = arm.coordinate(name)?;
    q[index] = value;
    Some(q)
}

/// The section of the tissue report that describes the bodies built at
/// `spacing` beside their line muscles.
pub fn body_report(
    arm: &ArmDefinition,
    tissue: &TissueDefinition,
    spacing: f64,
) -> Result<String, TissueArmError> {
    use std::fmt::Write as _;
    let names: Vec<&str> = tissue
        .muscles
        .iter()
        .map(|muscle| muscle.name.as_str())
        .collect();
    let assembled = Arm::assemble(line_definition(arm, tissue, &names)?, Tendon::Rigid)?;
    let settings = BodySettings::with_spacing(spacing);
    let mut text = format!(
        "\n## Bodies on a {:.0} mm lattice beside their line muscles\n\nBuilt as \
         `biomech_arm::tissue_arm` describes. The line muscle's peak force is the specific \
         tension ({:.1} N/cm², `{}`) times the atlas volume over its optimal fibre length; its \
         fibre span is its path in the atlas pose less its tendon, in balance at activation \
         {}. Lengths in mm, \
         areas in cm², forces in N.\n\n",
        spacing * 1e3,
        tissue.constants.specific_tension.value * 1e-4,
        tissue.constants.specific_tension.source,
        settings.resting_activation,
    );
    text.push_str(
        "| muscle | nodes | cubes | lattice volume ÷ atlas volume | bound nodes (origin, \
         insertion) | share of the origin area bound | line: peak force | line: norm. fibre length in the atlas pose | line: \
         fibre span | line: tendon slack | body: length along fibres | body: origin tendon | \
         body: belly | body: insertion tendon | area fraction | belly matched to fibre span | \
         line: volume ÷ fibre span | body: mean belly area | body: smallest belly area | body: \
         largest area | muscle volume ÷ atlas volume | mean fibre angle to the muscle's line | \
         capacity ratio |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for muscle in &tissue.muscles {
        let body = MuscleBody::build(&assembled, tissue, muscle, &settings)?;
        let (line, facts) = (&body.line, &body.facts);
        let _ = writeln!(
            text,
            "| {} | {} | {} | {:.4} | {}, {} | {:.2} | {:.1} | {:.3} | {:.1} | {:.1} | {:.1} | {:.1} | \
             {:.1} | {:.1} | {:.3} | {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.3} | {:.1}° | {:.3} |",
            muscle.name,
            facts.nodes,
            facts.cubes,
            facts.volume_ratio,
            facts.origin_nodes,
            facts.insertion_nodes,
            facts.origin_bound_share,
            line.parameters.max_isometric_force,
            line.norm_fibre_length,
            line.fibre_span * 1e3,
            line.parameters.tendon_slack_length * 1e3,
            facts.length * 1e3,
            facts.origin_tendon * 1e3,
            facts.belly * 1e3,
            facts.insertion_tendon * 1e3,
            facts.area_fraction,
            if facts.fraction_matched { "yes" } else { "no" },
            muscle.volume / line.fibre_span * 1e4,
            facts.mean_belly_area * 1e4,
            facts.smallest_belly_area * 1e4,
            facts.largest_area * 1e4,
            facts.muscle_volume / muscle.volume,
            facts.mean_fibre_angle.to_degrees(),
            body.capacity_ratio(muscle.volume),
        );
    }
    text.push_str(
        "\nThe body's tendons are what is left of its length along the fibres after a belly as \
         long as the line muscle's fibre span; they are not set by the line muscle's tendon \
         slack length, and the two differ wherever the body is longer than the line muscle's \
         path. A line muscle whose path runs from the centre of a broad origin is shorter \
         than its atlas muscle and can have almost no tendon (the medial head of triceps: \
         3.8 mm) while its body, which reaches further up the bone, is given tens of \
         millimetres of tendon region at its thin end. That region carries the line model's \
         tendon curve scaled to its own cross-section, so it stretches by the reference \
         strain over its own length at the line muscle's peak force: more, in millimetres, \
         than the line muscle's short tendon does.\n",
    );
    text.push_str(
        "\nThe capacity ratio is the body's mean belly area over the line muscle's volume \
         per fibre span: what the body's peak force would be, as a fraction of the line \
         muscle's, if all its belly fibres pulled along the muscle at one length. It leaves \
         out what the fibre angle and the uneven cross-section take away; the measured forces \
         are in `crates/biomech_arm/tests/tissue_muscles.rs`.\n",
    );
    Ok(text)
}
