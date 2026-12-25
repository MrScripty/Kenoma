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
//!    of an attachment are bound to that bone's body. The tissue definition
//!    gives the attachment's vertices: where the surface lies on the bone,
//!    or, where a footprint has been measured in dissection (brachialis and
//!    the three heads of triceps on the ulna; brachioradialis, brachialis
//!    and the medial head of triceps on the humerus; the short head of
//!    biceps along the long head's internal tendon), only the part of that
//!    contact within the footprint, with, for the muscles that arise from
//!    the intermuscular septa, the part that lies on those constructed
//!    sheets fixed to the humerus
//!    (`models/arm/tissue-spec.toml`, the builder's `tissue-report.md`); the
//!    rest lies on the bone, kept out of it by contact, free to slide. An
//!    insertion the definition holds at its enthesis (brachialis's, tissue
//!    round 17) binds only the corners of those cubes within half a cube
//!    edge of the footprint's surface ([`BodySettings::bind_reach`]): bound
//!    through whole 8 mm cubes, the brachialis was held over the coronoid
//!    and the capsule's insertion beyond its footprint, and at 90° its pull
//!    left the ulna 16–17 mm from the elbow's axis instead of 25–26 mm. The
//!    atlas draws brachioradialis on the humerus down to the lateral
//!    epicondyle, over the origin of extensor carpi radialis longus; bound
//!    there, its body was held at the elbow's axis, lay along the radius
//!    when the elbow bent and pressed on it, and turned the elbow toward
//!    extension (fully active at 90° on 8 mm cubes −0.16 N·m, its line
//!    muscle +11.44 N·m). Bound only above that origin, it crosses the
//!    elbow as its line muscle does (+10.06 N·m; `tests/tissue_muscles.rs`,
//!    `measure_how_a_body_turns_the_elbow`). An end that lies on
//!    another muscle is tied to that muscle's body instead
//!    ([`biomech::tissue::tie`]). The definition's origin is the part that
//!    is bound: the builder leaves out of a broad origin without a measured
//!    footprint the vertices closer to the insertion, in a straight line,
//!    than the line muscle's fibres are long in the atlas pose
//!    (`crates/arm_builder/src/tissue.rs`, with [`line_facts_with_force`]);
//!    the muscle still lies on the bone there, kept out of it by contact,
//!    but is free to slide. The definition may also name places that are bound without being an
//!    end of the muscle (the long tendon of the biceps in its groove, while
//!    the shoulder is held; `models/arm/tissue-spec.toml` gives the reason).
//! 3. **Fibres.** The fibre direction of each cube is the gradient of the
//!    potential that is 0 on the origin's nodes and 1 on the insertion's
//!    ([`biomech::tissue::fibre_field`]).
//! 4. **Tendon and muscle.** The body is cut across its fibres into
//!    stations (surfaces of constant potential, which every fibre crosses
//!    once); working inwards from each end it is tendon while its
//!    cross-section stays below a quarter of the largest
//!    ([`biomech::tissue::regions`]), the geometric convention for where a
//!    tendon begins. Everything between is belly.
//! 5. **Fibre law.** Muscle cubes carry the line model's force–length and
//!    force–velocity curves through the belly law of
//!    [`biomech::tissue::belly`], which makes each station carry the line
//!    muscle's force: the nominal stress is the line muscle's peak force
//!    over the station's cross-section, and a stretch of the belly's
//!    fibres changes their normalised length by the belly's length over
//!    the line muscle's optimal fibre length (`κ`), with the line
//!    muscle's pennation. Their reference length is the line muscle's
//!    normalised fibre length in the atlas pose, `r`, with the line muscle
//!    in balance at the resting activation
//!    ([`BodySettings::resting_activation`]). Nothing is fitted to a
//!    muscle: the force, lengths and pennation are the line muscle's, the
//!    cross-sections and the belly's length the body's own.
//!
//!    The belly length that sets `κ` is that of the fibre path through
//!    each muscle cube ([`biomech::tissue::fibre_field::FibreField::line_lengths`]),
//!    not one length for the whole belly. The belly law takes the fibres to
//!    take all of the belly's change of length; along one fibre path that
//!    is the path's own change of length. Where an origin is spread along
//!    the muscle, the paths from its far end are short: on 8 mm cubes those
//!    of the lateral head of triceps run from 53 to 187 mm (tenth to
//!    ninetieth percentile by volume) beside a belly 122 mm long along its
//!    stations. With the belly's length for every cube, a short path's
//!    fibres changed their length by up to twice what its change of length
//!    allows, and the relaxed lateral head pulled 350 N at 90° and 701 N at
//!    110° where its line muscle pulls 22 N and 27.5 N; with each path's
//!    own, 64 N and 93 N, and 55 N and 78 N once it is bound only beyond the
//!    olecranon's capsule (`tests/tissue_muscles.rs`, the measurement of
//!    where each body loses force). That is still two and a half times its
//!    line muscle, and above the 0–20 N that the relaxed elbow's measured
//!    stiffness allows the lateral head (`reference/measurements/
//!    i_elbow_body_targets.csv`). [`BodySettings::path_gain`] turns this
//!    off.
//!
//!    **Fibres onto an internal tendon** (step 4 of R10b's stages, tissue
//!    round 10). Where the definition describes an internal tendon (an
//!    aponeurosis or tendon that runs on from the insertion into the belly;
//!    `models/arm/tissue-spec.toml`), its cubes are chosen from the
//!    measured reach and side ([`biomech::tissue::internal_tendon`]) and
//!    carry the line model's tendon curve along the field from origin to
//!    insertion, at its own reference strain, with the line muscle's peak
//!    force over the internal tendon's cross-section in their station. The
//!    muscle cubes' fibres then follow a second field, from where the belly
//!    begins onto the first tendon they meet, which conducts more along the
//!    muscle than across it by the ratio at which the median fibre path is
//!    as long as the line muscle's fibres in the atlas pose (fitted to the
//!    measured optimal fibre length, within 1 to
//!    [`CONDUCTION_RATIO_LIMIT`]; [`FibreArrangement::conduction_ratio`]).
//!    Each muscle cube's cross-section is its station's of that field, its
//!    pennation is the field's own (the belly law adds none), and its
//!    fibres take the change of length of their own path onto the tendon
//!    over the line muscle's optimal length, as in the paragraph above.
//!    [`BodySettings::own_fibre_lengths`] gives each its own path's length as
//!    its resting length instead (an optimal length of that length over the
//!    line muscle's normalised fibre length in the atlas pose, every fibre at
//!    the same sarcomere length there): tried in tissue round 10, it made the
//!    fibres of short paths stiff, and the curl strayed further and pressed
//!    deeper into the paired muscles (2.00° and 0.48 mm against 1.82° and
//!    0.39 mm; the round's report), so it is off.
//!    [`BodySettings::internal_tendons`] turns the internal tendons off.
//! 6. **Tendon law.** Since tissue round T27 every tendon cube carries the
//!    tendon tissue's own measured law ([`TendonTissueLaw::Measured`],
//!    [`ToeLinearTendon`]: a toe, then a line of slope 785.6 MPa from
//!    `loren1995`), strained from the line tendon's length in the atlas
//!    pose, so its stiffness is the tissue's whatever force it carries.
//!    Before it ([`TendonTissueLaw::Force`], `TISSUE_TENDON_LAW=force`),
//!    tendon cubes carried the line model's tendon curve,
//!    stretched in the atlas pose as the line muscle's tendon is in that
//!    balance, with the stress at its reference strain equal to the line
//!    muscle's peak force over the station's cross-section, and the
//!    reference strain scaled so that the two tendons of the body together
//!    lengthen under any force by as much as the line muscle's tendon does:
//!    `ε_body = ε_line L_s ρ / L_t`, with `L_s` the line muscle's tendon
//!    slack length, `ρ` its tendon's normalised length in the atlas pose
//!    and `L_t` the body's tendon length along its fibres (the tendon curve
//!    lengthens in proportion to its reference strain at every force). A
//!    muscle and its line muscle then share their series compliance, which
//!    sets where on the force–length curve the fibres of a muscle held at
//!    both ends come to rest when it contracts.
//! 7. **Energy over the tissue.** A cube the surface cuts takes its energy
//!    from the tissue it holds, each Gauss point standing for the tissue in
//!    its eighth of the cube ([`Lattice::material_shares`]), not from its
//!    filled fraction spread over the whole cube. Spread over the whole
//!    cube, the part outside the body carries active fibres whose outer
//!    corners nothing else holds; they shorten freely and pull the body's
//!    surface layer short with them. On 8 mm cubes that layer is most of a
//!    muscle (82 % of brachialis's muscle volume lies in cut cubes), and it
//!    was the larger part of a body's shortfall in force against its line
//!    muscle (`tests/tissue_muscles.rs`, `biomech/tests/tissue_belly.rs`).
//! 8. **Outer nodes tied.** The corners of the cut cubes that belong to no
//!    whole cube are not unknowns: each follows the trilinear map of a whole
//!    cube beside it, continued outward (the aggregated unfitted finite
//!    element method, [`biomech::tissue::extension`]). Left free, they form
//!    strands along the fibres that end, where the body tapers, with
//!    nothing beyond them; the strands slide until the fibres beside them
//!    are slack, and the body loses force in proportion to the size of the
//!    cubes. The bound nodes are never tied, and a part of a body further
//!    than two face steps from any whole cube (a thin tendon, much of a
//!    thin muscle on coarse cubes) keeps its nodes free. Measured on
//!    brachialis and the long heads of biceps and triceps at 12° and 90°,
//!    fully active on 8 mm cubes, this took a body's pull from 0.61–0.70 of
//!    its line muscle's to 0.78–1.09; on 6 and 5 mm cubes brachialis gives
//!    0.87 and 0.88 at 12°, where it gave 0.76 and 0.77
//!    (`tests/tissue_muscles.rs`). [`BodySettings::tie_outer_nodes`] turns
//!    the step off. Each whole cube and the cut cubes tied to it share one
//!    volume law ([`BodySettings::aggregate_volume`], lane S1 after R34a):
//!    with one law per cube the tied cut cubes carried a pressure no load
//!    set, held by hidden tie reactions, and the stress at every cut surface
//!    was wrong whatever the cubes' size. That over-constraint also stiffened
//!    the cut layer: on 7.5 mm cubes a tied spindle's pull fell from 0.93 to
//!    0.85 of its line muscle's with one law per aggregate (0.93 on 5 mm), so
//!    part of the ties' measured gain above was the fault's
//!    (`reports/tissue-s1-stress.md`).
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
use biomech::tissue::anchor::{AnchoredPoint, BoneAnchor};
use biomech::tissue::attached::Attachment;
use biomech::tissue::belly::{BellyArchitecture, BellyError, BellyFibre};
use biomech::tissue::contact::{ContactSettings, DEFAULT_PENETRATION_FRACTION};
use biomech::tissue::coupled::{
    points_away_from_nodes, Augmentation, BodyTie, CoupledError, CoupledTissue, CouplingSettings,
    LinkObstacle, NodeForces, PairZone, TissueBody, TouchSurface, ZonePoints,
};
use biomech::tissue::embedded_sheet::{self, EmbeddedSheet, EmbeddedSheetLaw, SheetTriangle};
use biomech::tissue::extension::Aggregation;
use biomech::tissue::fibre::{TendonFibre, ToeLinearTendon};
use biomech::tissue::fibre_field::{FibreField, FibreFieldError, OriginCondition, Stations};
use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::internal_tendon::{self, Band, InternalTendonError};
use biomech::tissue::lattice::{
    CellTissue, CubeFill, EmbeddedSurface, Lattice, LatticeError, LatticeSettings,
};
use biomech::tissue::overlap::{DeformedSurface, SurfaceOverlap};
use biomech::tissue::regions::{Region, RegionError, Regions, DEFAULT_TENDON_AREA_FRACTION};
use biomech::tissue::solid::{Material, NewtonOptions, DEFAULT_MIN_FILL};
use biomech::tissue::tendon_line::{TendonLaw, TendonLine, TendonLineError};
use nalgebra::{DVector, Vector3};

use crate::definition::ArmDefinition;
use crate::grasp::{Hold, GRASP};
use crate::tissue_binding::nodes_of_vertices;
use crate::tissue_definition::{
    AponeurosisDefinition, AttachedTo, AttachmentDefinition, FasciaDefinition,
    InternalTendonDefinition, InternalTendonFace, PairLaw, PairLawDefinition, TissueDefinition,
    TissueDefinitionError, TissueMuscleDefinition,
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
    /// Whether the outer nodes of the cubes the surface cuts (the corners
    /// that belong to no whole cube) follow the whole cubes beside them
    /// instead of being unknowns ([`biomech::tissue::extension`], step 8 of
    /// the module description). The bound nodes are never tied. On in
    /// [`Self::with_spacing`]; off builds the bodies as before.
    pub tie_outer_nodes: bool,
    /// With [`Self::tie_outer_nodes`], whether each whole cube and the cut
    /// cubes tied to it share one volume law
    /// ([`biomech::tissue::solid::Solid::with_aggregates`], lane S1 after
    /// R34a): with one law per cube, the tied cut cubes carry a pressure no
    /// load sets, held by hidden tie reactions, which spoils the stress at
    /// every cut surface (`reports/r34a-traction-recovery.md`,
    /// `reports/tissue-s1-stress.md`). On in [`Self::with_spacing`] since
    /// lane S1 (the default curl met its checks with it); off gives each
    /// cube its own law, as before. Ignored without ties.
    pub aggregate_volume: bool,
    /// Whether each muscle cube's fibres take the change of length of the
    /// fibre path through it (its gain `κ` is that path's length through
    /// the belly over the optimal fibre length) rather than the belly's
    /// length along its stations (step 5 of the module description). On in
    /// [`Self::with_spacing`]; off builds the bodies as before.
    pub path_gain: bool,
    /// Whether each muscle cube's strength follows the density of the fibre
    /// field at the cube ([`FibreField::bundle_areas`]), so that a bundle of
    /// fibres carries one force along its whole length, rather than the mean
    /// cross-section of the cube's station, which gives every fibre of a
    /// station one stress and a bundle a force that changes along it (issue
    /// I50). The force through each station is the muscle's either way. Off
    /// in [`Self::with_spacing`].
    pub bundle_strength: bool,
    /// Whether the fibre field onto an internal tendon is given an even
    /// inflow over a fleshy origin ([`FLESHY_ORIGINS`];
    /// [`OriginCondition::Inflow`], after Choi & Blemker 2013) rather than
    /// one potential, which makes every fibre leave the bone square to it.
    /// It needs [`Self::bundle_strength`]. Off in [`Self::with_spacing`].
    pub origin_inflow: bool,
    /// Whether the cubes of an internal tendon that meet along an edge only
    /// are joined through a face ([`internal_tendon::joined`]). Off in
    /// [`Self::with_spacing`].
    pub joined_tendon: bool,
    /// Whether a body with an internal tendon has straight fibres: each
    /// muscle cube's fibre along the straight line between the two ends of
    /// the field's line through it, and as long as that line
    /// ([`FibreField::chords`]). Off in [`Self::with_spacing`].
    pub straight_fibres: bool,
    /// Whether the bodies carry their fibres and tendons' laws. Off, every
    /// cube is the ground substance alone (muscle cubes the muscle's, tendon
    /// cubes the tendon's shear and bulk moduli): the builder relaxes the
    /// atlas's overlaps on such bodies, so that what it removes is overlap
    /// alone (`crates/arm_builder/src/tissue_overlap.rs`). On in
    /// [`Self::with_spacing`].
    pub fibres: bool,
    /// Whether a muscle whose definition describes an internal tendon gets
    /// it: its fibres then run from the origin onto that tendon and each
    /// takes its own path's length as its resting length (step 4 of the
    /// module description). On in [`Self::with_spacing`]; off, every body's
    /// fibres run from origin to insertion. The builder makes the shapes
    /// free of overlap with it off.
    pub internal_tendons: bool,
    /// With an internal tendon, whether each muscle cube's fibres take
    /// their own path's length as their resting length (an optimal length
    /// of that length over the line muscle's normalised fibre length in the
    /// atlas pose, so that their normalised length moves with their own
    /// stretch); off, they keep the line muscle's optimal length and take
    /// their path's change of length, as without one (step 5). Off in
    /// [`Self::with_spacing`] (step 5 gives the reason).
    pub own_fibre_lengths: bool,
    /// Tissue round 13: bind an attachment on bone by the area of its
    /// footprint in each cube (the corners of every cube holding at least
    /// this share of a cube face of it, [`crate::tissue_binding`]) instead
    /// of by the cubes its vertices fall in. `None` (the default in
    /// [`Self::with_spacing`]) builds the bodies as before. Tissue round 14
    /// tried it as the default, at [`crate::tissue_binding::DEFAULT_SHARE`],
    /// with the builder's relaxation binding the same way: the 2 kg curl
    /// did not hold (it peaked at 107.0° and ended 8.5° short on the atlas
    /// sizes, where the vertex rule meets the claim), and extensor carpi
    /// radialis longus, alone and fully active, pulled 0.15 of its line
    /// muscle, against 0.44–0.48 with the vertex rule (on the scaled shapes)
    /// (`docs/plans/accurate-arm-baseline/reports/tissue-round14-defaults.md`).
    pub bind_by_area: Option<f64>,
    /// Tissue round 17: bind an insertion the definition holds at its
    /// enthesis (`AttachmentDefinition::enthesis`, brachialis's) only at
    /// the corners, of the cubes the rule above chooses, that lie within
    /// this many cube edges of the footprint's surface; the cubes' other
    /// corners stay free ([`crate::tissue_binding::nodes_near_footprint`]).
    /// `None` binds every corner of those cubes, as before tissue round 17.
    /// [`ENTHESIS_REACH`] in [`Self::with_spacing`] (the round's 2 kg curl
    /// met: 0.09° off at the end against 1.06°).
    pub bind_reach: Option<f64>,
    /// With [`Self::bind_reach`], whether it applies to every insertion on
    /// bone, marked or not (a measurement's choice; off by default).
    pub bind_reach_everywhere: bool,
    /// Tissue round T29: which origins on bone [`Self::bind_reach`] applies
    /// to, so that the bone holds the muscle at the surface where it arises
    /// rather than through the whole of each cube that holds a piece of it,
    /// as tissue round 17 did for brachialis's insertion
    /// ([`OriginBinding`]). [`OriginBinding::FleshyAtSurface`] in
    /// [`Self::with_spacing`] since tissue round T30 (the owner's decision
    /// of 2026-12-15; [`OriginBinding::WholeCubes`] before);
    /// `TISSUE_ORIGIN_REACH=off` in the measurements gives the rule before.
    pub bind_reach_origins: OriginBinding,
    /// Tissue round T30: the muscles whose insertion on bone is held by an
    /// anchor over its footprint ([`biomech::tissue::anchor`]) instead of
    /// by bound nodes: points spread over the footprint's triangles, each
    /// held to its place on the bone with the share of the tendon's load
    /// its area takes. [`ANCHORED_INSERTIONS`] in [`Self::with_spacing`]
    /// since tissue round T30; `TISSUE_INSERTION=nodes` in the measurements
    /// gives bound nodes, the rule before.
    pub anchored_insertions: &'static [&'static str],
    /// Tissue round T30: the anchors' stiffness, stress per metre of
    /// separation (pascals per metre); `None` takes [`anchor_penalty`] (the
    /// tendon tissue's modulus over a twentieth of a cube), or the ties'
    /// penalty where the definition states no tendon modulus.
    pub anchor_stiffness: Option<f64>,
    /// Tissue round 18: the deep fascia, the septa and the bicipital
    /// aponeurosis as membranes on nodes of their own
    /// ([`crate::tissue_fascia`]), built only when every body of the
    /// definition is. [`crate::tissue_fascia::DEFAULT_PARTS`] in
    /// [`Self::with_spacing`]: the brachial sleeve and the septa (tissue
    /// round 18's 2 kg curls with them met: 0.08° and 0.06° off at the end);
    /// none builds the bodies as before.
    pub fascia: crate::tissue_fascia::FasciaParts,
    /// Lane T, stage F0: whether a body whose definition gives it cubes of
    /// its own ([`TissueMuscleDefinition::cube_edge`], a body thinner than
    /// the arm's cubes) is built on them ([`Self::spacing_for`]). On in
    /// [`Self::with_spacing`]; no committed body has its own.
    pub own_cube_edges: bool,
    /// Soft-tissue round ST1 (report R25a section 3.1): whether the pairs
    /// of the definition's own bodies take the intermuscular filler's laws
    /// ([`TissueDefinition::filler`]); off, they keep contact alone, as
    /// before. On in [`Self::with_spacing`] since round ST1: its 2 kg curl met
    /// (0.15° off, stray 1.19°, contact 0.40 / 0.48 / 0.37 mm) and the passive
    /// moment moved by 4.7–10.7 mN·m, within R14f's 12 mN·m bound
    /// (`docs/plans/accurate-arm-baseline/reports/soft-tissue-st1.md`).
    pub filler: bool,
    /// Soft-tissue rounds ST2/ST3: the skin and subcutaneous fat, and the
    /// elbow's fat pads, as layer bodies ([`crate::tissue_soft`]), built
    /// only when every body of the definition is. Staged:
    /// [`crate::tissue_soft::DEFAULT_SOFT`] (none) in [`Self::with_spacing`].
    pub soft: crate::tissue_soft::SoftParts,
    /// Tissue round T26: the force an internal tendon's cubes in each
    /// station are scaled to ([`InternalTendonForce`]).
    /// [`InternalTendonForce::Inserted`] in [`Self::with_spacing`] since that
    /// round (`docs/plans/accurate-arm-baseline/reports/t26-tendon-force-and-cut-cubes.md`).
    pub internal_tendon_force: InternalTendonForce,
    /// Tissue round T27: the law of the tendon cubes' fibres
    /// ([`TendonTissueLaw`]). [`TendonTissueLaw::Measured`] in
    /// [`Self::with_spacing`] since that round, on the owner's decision
    /// (`docs/plans/accurate-arm-baseline/reports/t27-tendon-modulus.md`);
    /// [`TendonTissueLaw::Force`] is the law before it.
    pub tendon_law: TendonTissueLaw,
    /// Tissue round T26 (task B, a prototype): the smallest weight a body's
    /// cube is given however little tissue it holds, the finite cell
    /// method's α ([`biomech::tissue::solid::Solid::with_min_fill`]).
    /// [`DEFAULT_MIN_FILL`] (0.02) in [`Self::with_spacing`], as before the
    /// round; other values were measured and not adopted.
    pub min_fill: f64,
    /// Lane F1: how each body's cubes' filled fractions and their eighths'
    /// (the Gauss-point shares, [`Lattice::material_shares`]) are found.
    /// [`CubeFill::Exact`] in [`Self::with_spacing`] since tissue round T30
    /// (the owner's decision of 2026-12-15): the 3³-sample fills
    /// ([`CubeFill::Sampled`], the rule before) put the bodies 0.79 % too
    /// large (`v1-gpu-verification.md`, section 3). With whole-cube origins
    /// the triceps' three heads did not balance at 120° in Murray's measured
    /// test with exact fills (lane F1, `reports/f1-exact-fills.md`); with
    /// the fleshy origins at their surface they do (T29, section 4).
    /// `TISSUE_FILL=sampled` selects the rule before in the arm's tests.
    pub fill: CubeFill,
}

/// The force an internal tendon carries in each station along the muscle,
/// which over the tendon's cross-section there is its cubes' reference
/// stress. (Lane SOLVE3's cap on that stress was removed in tissue round
/// T26: the owner regards a cap as a patch, and with
/// [`InternalTendonForce::Inserted`] it bound nowhere.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InternalTendonForce {
    /// The line muscle's whole peak force in every station, over the
    /// internal tendon's own cross-section there (before tissue round T26):
    /// as if every fibre had inserted by the tendon's tip.
    Whole,
    /// The part of the peak force carried by the fibres that have ended on
    /// the tendon nearer the origin, on average over the station's slab
    /// ([`FibreArrangement::internal_force`]), over the tendon's whole
    /// cross-section there ([`FibreArrangement::tendon_area`]): in a pennate
    /// muscle the fibres insert along the tendon one after another, so its
    /// force builds from nothing at its tip towards the whole where it
    /// leaves the belly.
    Inserted,
}

/// The law of a body's tendon cubes along their fibres (tissue round T27,
/// `docs/plans/accurate-arm-baseline/reports/t27-tendon-modulus.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TendonTissueLaw {
    /// The line model's tendon curve with its stress at the reference
    /// strain a force over an area (before tissue round T27; step 6 of the
    /// module description): each station's stiffness is its force over its
    /// cross-section, so a station carrying little stretches easily.
    Force,
    /// The tendon tissue's own measured stress–strain law
    /// ([`ToeLinearTendon`], [`TendonTissue`]) on every tendon cube,
    /// internal, origin and insertion: its stiffness is the tissue's and
    /// does not depend on the force a station carries or on its
    /// cross-section.
    Measured,
    /// [`Self::Measured`] on the internal tendons only, the tendons of
    /// origin and insertion keeping [`Self::Force`]: a comparison, to
    /// separate the two.
    MeasuredInternal,
}

impl TendonTissueLaw {
    /// Whether the internal tendons and the tendons of origin and
    /// insertion take the tissue's own law.
    fn measured(self) -> (bool, bool) {
        match self {
            Self::Force => (false, false),
            Self::Measured => (true, true),
            Self::MeasuredInternal => (true, false),
        }
    }
}

/// The tendon tissue's own stress–strain law (tissue round T27): the
/// constants of [`ToeLinearTendon`], from the tissue definition's
/// `tendon_modulus`, `tendon_toe_strain` and `tendon_toe_shape`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TendonTissue {
    /// The linear region's modulus, in pascals.
    pub modulus: f64,
    /// The strain at which the toe region ends.
    pub toe_strain: f64,
    /// The toe's shape (its slope rises by `e^shape` over it).
    pub toe_shape: f64,
}

impl TendonTissue {
    /// The law from the definition's constants; `None` when it states none.
    pub fn from_constants(constants: &crate::tissue_definition::TissueConstants) -> Option<Self> {
        Some(Self {
            modulus: constants.tendon_modulus.as_ref()?.value,
            toe_strain: constants.tendon_toe_strain.as_ref()?.value,
            toe_shape: constants.tendon_toe_shape.as_ref()?.value,
        })
    }

    /// The fibre law of a tendon cube whose reference shape is
    /// `reference_norm_length` of its slack length.
    pub fn law(&self, reference_norm_length: f64) -> ToeLinearTendon {
        ToeLinearTendon {
            modulus: self.modulus,
            toe_strain: self.toe_strain,
            toe_shape: self.toe_shape,
            reference_norm_length,
        }
    }
}

/// Tissue round T29: how an origin on bone is bound
/// ([`BodySettings::bind_reach_origins`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OriginBinding {
    /// Every corner of every cube the rule chooses (the rule before T29).
    #[default]
    WholeCubes,
    /// Only the corners within [`BodySettings::bind_reach`] of the
    /// footprint's surface, for the muscles of [`FLESHY_ORIGINS`]; the
    /// tendons of origin as before.
    FleshyAtSurface,
    /// Only the corners within the reach, for every origin on bone. A
    /// small tendon of origin can then be held by a single node, about
    /// which the body is free to turn: with it the whole arm's move to
    /// 110° did not balance (T29, section 3).
    AllAtSurface,
}

impl OriginBinding {
    /// Whether the origin of muscle `name` is held at its footprint's
    /// surface.
    pub fn at_surface(self, name: &str) -> bool {
        match self {
            Self::WholeCubes => false,
            Self::FleshyAtSurface => FLESHY_ORIGINS.contains(&name),
            Self::AllAtSurface => true,
        }
    }
}

/// Tissue round T29: the muscles of the arm whose origin on bone is
/// fleshy, the fibres arising from the bone's surface over an area rather
/// than from a tendon of origin (`gray1918`, pp. 444-452): brachialis from
/// the lower half of the front of the humerus; the lateral and medial
/// heads of triceps from the back of the shaft; the humeral head of
/// pronator teres immediately above the medial epicondyle;
/// brachioradialis and extensor carpi radialis longus from the lateral
/// supracondylar ridge. The heads of biceps (the supraglenoid tubercle and
/// the coracoid process) and the long head of triceps (the infraglenoid
/// tubercle) arise by tendons; extensor carpi radialis brevis is held by
/// its tendon of origin.
pub const FLESHY_ORIGINS: [&str; 6] = [
    "brachialis",
    "brachioradialis",
    "extensor_carpi_radialis_longus",
    "pronator_teres",
    "triceps_lateral",
    "triceps_medial",
];

/// How far from an enthesis's footprint, in cube edges, its tendon's cube
/// corners are bound ([`BodySettings::bind_reach`]): half an edge keeps the
/// layer of corners next to the footprint, so that as the cubes shrink the
/// bound set closes on the footprint itself. On brachialis at 90° fully
/// active, it gives the same elbow moment and lever on 8, 6 and 5 mm cubes
/// (12.0, 12.0 and 12.4 N·m; 26.3, 25.6 and 24.6 mm), where binding whole
/// cubes gives 9.8, 10.4 and 11.5 N·m (tissue round 17, section 1).
pub const ENTHESIS_REACH: f64 = 0.5;

/// Tissue round T30: the insertions held by an anchor over their footprint
/// ([`BodySettings::anchored_insertions`]): the long head of biceps, whose
/// tendon (with the short head's) inserts on the radial tuberosity over a
/// footprint the 8 mm cubes cannot resolve with bound nodes (T29, section
/// 2). Its footprint in the model is 113 mm², against 108 mm² (`athwal2007`)
/// to 219 ± 60 mm² (`bachoura2013`) measured. **Not converged** (T30,
/// section 2.3, on the final defaults, with tolerances of 3 % in pull and
/// moment and 2 mm in lever declared before the runs): alone, 0.59 active,
/// 8 against 6 mm cubes differ by 11 % in pull and 12-21 % in moment
/// (137.4 against 153.7 N at 90°), and 6 against 5 mm by 4-6 % in pull.
/// An earlier 7.5-8.4 % ran on the sampled fills under a 10 % tolerance
/// chosen after its runs, and is withdrawn. Its lever stays 35-37 mm at
/// 90° on every spacing (`murray2002`'s specimens about 41-54 mm, forearm
/// neutral): see the report.
pub const ANCHORED_INSERTIONS: [&str; 1] = ["biceps_long"];

/// Tissue round T30: the stiffness of an anchor
/// ([`BodySettings::anchor_stiffness`] unset), in pascals per metre: the
/// tendon tissue's modulus over a twentieth of a cube edge, the contact
/// penalty's rule ([`ContactSettings::for_pressure`]) with the modulus as
/// the stress. An anchor stands for the bound nodes it replaces, which hold
/// rigidly: on the long head of biceps alone at 90° on 8 mm cubes the pull
/// rose 120.7 → 128.8 → 131.7 N as the stiffness rose 2.5 × 10⁹ → 10¹⁰ →
/// 10¹¹ Pa/m, toward the rigid hold (T30, section 2). `None` when the
/// definition states no tendon modulus.
pub fn anchor_penalty(
    constants: &crate::tissue_definition::TissueConstants,
    spacing: f64,
) -> Option<f64> {
    constants
        .tendon_modulus
        .as_ref()
        .map(|modulus| modulus.value / (DEFAULT_PENETRATION_FRACTION * spacing))
}

/// Tissue round T30: points per edge of each footprint triangle in an
/// anchor (`ANCHOR_SAMPLES²` per triangle,
/// [`crate::tissue_binding::footprint_samples`]): a sub-triangle of a
/// footprint triangle of the atlas's size (about 7 mm²) is under half a
/// square millimetre, well below a cube face at any spacing used.
pub const ANCHOR_SAMPLES: usize = 4;

/// Lane T, round 20: the length of a tendon of origin's path beyond its
/// place on the bone, a stub on the same bone that gives the path a
/// direction and adds a constant length (numerical; any length gives the
/// same forces, since the stub's pulls on the bone cancel).
pub const ORIGIN_TENDON_STUB: f64 = 1e-3;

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
            tie_outer_nodes: true,
            aggregate_volume: true,
            path_gain: true,
            bundle_strength: false,
            origin_inflow: false,
            joined_tendon: false,
            straight_fibres: false,
            fibres: true,
            internal_tendons: true,
            own_fibre_lengths: false,
            bind_by_area: None,
            bind_reach: Some(ENTHESIS_REACH),
            bind_reach_everywhere: false,
            bind_reach_origins: OriginBinding::FleshyAtSurface,
            anchored_insertions: &ANCHORED_INSERTIONS,
            anchor_stiffness: None,
            fascia: crate::tissue_fascia::DEFAULT_PARTS,
            own_cube_edges: true,
            filler: true,
            soft: crate::tissue_soft::DEFAULT_SOFT,
            internal_tendon_force: InternalTendonForce::Inserted,
            tendon_law: TendonTissueLaw::Measured,
            min_fill: DEFAULT_MIN_FILL,
            fill: CubeFill::Exact,
        }
    }

    /// The edge of the cubes `muscle`'s body is built on: its own where its
    /// definition gives one finer than [`Self::spacing`] and
    /// [`Self::own_cube_edges`] is on, else [`Self::spacing`]. Each body has
    /// its own lattice and bodies meet at their surfaces, so a body on finer
    /// cubes needs no tie to the lattices beside it (lane T, stage F0).
    pub fn spacing_for(&self, muscle: &TissueMuscleDefinition) -> f64 {
        match (self.own_cube_edges, muscle.cube_edge) {
            (true, Some(edge)) => edge.min(self.spacing),
            _ => self.spacing,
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
    #[error("muscle `{muscle}`: its tendon line: {source}")]
    TendonLine {
        muscle: String,
        source: TendonLineError,
    },
    #[error(
        "muscle `{muscle}`: its tendon line would start at path point {first}, but its line has {points} points and a line must leave its origin first"
    )]
    TendonLineStart {
        muscle: String,
        first: usize,
        points: usize,
    },
    #[error(
        "muscle `{muscle}`: its tendon line's slack length, {line} m, leaves nothing of the line muscle's {whole} m tendon to the body"
    )]
    TendonLineTooLong {
        muscle: String,
        line: f64,
        whole: f64,
    },
    #[error("`{owner}`: its distance grid could not be built: {source}")]
    Distance { owner: String, source: SdfError },
    #[error("muscle `{muscle}`: its origin binds no vertex")]
    NoOrigin { muscle: String },
    #[error(
        "muscle `{muscle}` joins `{other}`, but none of its attachment lies inside that body's lattice"
    )]
    NothingToTie { muscle: String, other: String },
    #[error("muscle `{muscle}` joins `{other}`, which is not among the bodies being built")]
    JoinsAbsentBody { muscle: String, other: String },
    #[error("muscle `{muscle}`: its belly's fibres: {source}")]
    Belly { muscle: String, source: BellyError },
    #[error(
        "the tendon law {law:?} needs the tissue definition's tendon_modulus, \
         tendon_toe_strain and tendon_toe_shape, which it does not state"
    )]
    NoTendonTissue { law: TendonTissueLaw },
    #[error("muscle `{muscle}`: its internal tendon: {source}")]
    InternalTendon {
        muscle: String,
        source: InternalTendonError,
    },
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
    /// Length of the body along its fibres, from origin to insertion, in
    /// metres.
    pub length: f64,
    /// Area fraction that divides tendon from muscle.
    pub area_fraction: f64,
    /// `κ`: the belly's length over the line muscle's optimal fibre length,
    /// the optimal lengths of fibre extent gained per unit of stretch of
    /// the body's fibres ([`biomech::tissue::belly`]).
    pub length_gain: f64,
    /// Strain of the body's tendon at the line muscle's peak force: the
    /// line model's reference strain scaled to the body's tendon length.
    pub tendon_strain: f64,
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
    /// With [`BodySettings::tie_outer_nodes`] (zero without): the whole
    /// cubes, the cubes further than two face steps from any whole cube,
    /// the outer nodes tied, and the outer nodes left free (bound, or held
    /// only by unreached cubes).
    pub interior_cubes: usize,
    pub unreached_cubes: usize,
    pub tied_nodes: usize,
    pub free_outer_nodes: usize,
    /// Lengths through the belly of the fibre paths of its muscle cubes, in
    /// metres: the tenth, fiftieth and ninetieth percentiles by muscle
    /// volume ([`biomech::tissue::fibre_field::FibreField::line_lengths`]).
    pub path_lengths: [f64; 3],
    /// Optimal lengths the muscle cubes' fibres would have, were each as
    /// long as its path at the line muscle's normalised fibre length in the
    /// atlas pose, in metres: the tenth, fiftieth and ninetieth percentiles
    /// by muscle volume, to set beside the line muscle's measured optimal
    /// length. They are the fibres' optimal lengths with
    /// [`BodySettings::own_fibre_lengths`]; the line muscle's for every cube
    /// of a body without an internal tendon.
    pub optimal_lengths: [f64; 3],
    /// Cubes of the internal tendon and the tissue they hold, in cubic
    /// metres (zero without one).
    pub internal_tendon_cubes: usize,
    pub internal_tendon_volume: f64,
    /// [`FibreArrangement::conduction_ratio`]; zero without an internal
    /// tendon.
    pub conduction_ratio: f64,
}

/// The fibres of a body with an internal tendon: the field from the
/// origin's set onto the tendons, its stations, the station of each cube in
/// it, and the cross-section of the internal tendon in each station of the
/// field from origin to insertion (step 4 of the module description).
pub struct FibreArrangement {
    pub field: FibreField,
    pub stations: Stations,
    pub station_of_cube: Vec<usize>,
    pub internal_area: Vec<f64>,
    /// Tissue round T26: the tendon's whole cross-section in each station
    /// of the field from origin to insertion: the tissue of the internal
    /// tendon and of the tendon of insertion within the station's slab,
    /// each cube counted in every station it reaches (where the two join,
    /// they are one tendon).
    pub tendon_area: Vec<f64>,
    /// Tissue round T26: the share of the muscle's force its tendon carries
    /// in each station of the field from origin to insertion, on average
    /// over the station's slab: that of the fibres that end, on the internal
    /// tendon or the tendon of insertion, nearer the origin. Each muscle cube's
    /// fibres carry its share of its station's cross-section of the fibre
    /// field ([`FibreField::crossing_shares`]) and end where the field's
    /// flux carries that share ([`FibreField::carried_to_ends`]).
    pub internal_force: Vec<f64>,
    /// Where the fibres end, as shares of the muscle's force.
    pub fibre_ends: FibreEnds,
    /// How many times more the field conducts along the muscle than across
    /// it: the ratio at which the median fibre path through the belly is as
    /// long as the line muscle's fibres in the atlas pose (step 4).
    pub conduction_ratio: f64,
}

/// Where a muscle's fibres end, as shares of its force
/// ([`FibreArrangement::fibre_ends`]): on the internal tendon, on the rest
/// of the insertion's set (the tendon of insertion and the bound or tied
/// nodes), and not found (a path that stopped short).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FibreEnds {
    pub internal_tendon: f64,
    pub elsewhere: f64,
    pub not_found: f64,
}

/// Small cubes along each edge of a lattice cube when the tendon's
/// cross-section is sorted into stations ([`FibreArrangement::tendon_area`]):
/// four, so that a cube of 8 mm is sorted in steps of 2 mm, finer than the
/// stations (about 4 mm along the muscles with internal tendons).
const TENDON_AREA_SAMPLES: usize = 4;

/// The largest conduction ratio tried when a body's fibre field is fitted
/// to its measured fibre length ([`FibreArrangement::conduction_ratio`]):
/// along a muscle a thousand times more than across, the paths are within
/// a percent or so of their longest (a bound of the search, not a value of
/// the model).
pub const CONDUCTION_RATIO_LIMIT: f64 = 1000.0;

/// Bisections of the logarithm of the conduction ratio: 16 bring it within
/// a 1.0001th part of its range's logarithm, finer than the lattice resolves.
const CONDUCTION_FIT_STEPS: usize = 16;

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
    /// The fibres onto the internal tendon, for a body that has one.
    pub fibres: Option<FibreArrangement>,
    /// Reference fibre direction of each cube: the muscle cubes' from
    /// [`Self::fibres`] when there is one, otherwise and for tendon from
    /// [`Self::field`].
    pub directions: Vec<Vector3<f64>>,
    /// Nodes bound to bones.
    pub attachments: Vec<Attachment>,
    /// Nodes of the cubes that hold the vertices of an end tied to another
    /// muscle.
    pub tied_nodes: Vec<usize>,
    /// Materials of the body's solid: the muscle of each muscle cube, then
    /// the tendon of each station.
    materials: Vec<Material>,
    /// The material of each cube, an index into `materials`.
    material_of_cube: Vec<usize>,
    /// The station each cube's centre lies in.
    pub station_of_cube: Vec<usize>,
    /// The belly law of each cube that is muscle (`None` for tendon).
    pub laws: Vec<Option<BellyFibre>>,
    /// Lane T, stage F0: the tendon that runs on from the body's cut end
    /// as a line ([`biomech::tissue::tendon_line`]), its body index not yet
    /// set; `None` for a body that reaches its insertion.
    pub tendon_line: Option<TendonLine>,
    /// Lane T, round 20: the tendon of origin from the origin's bone to the
    /// origin's vertices ([`crate::tissue_definition::OriginTendonDefinition`]),
    /// its body index not yet set; `None` for a body bound at its origin.
    pub origin_tendon: Option<TendonLine>,
    /// The thin sheets the body carries (tissue round 11), in its own
    /// numbering of nodes: an aponeurosis in place of a slab of cubes
    /// ([`AponeurosisDefinition::membrane`]) and the deep fascia over its
    /// free surface ([`FasciaDefinition`]).
    pub sheets: Vec<EmbeddedSheet>,
    /// Tissue round T30: the insertion's footprint held by an anchor
    /// ([`BodySettings::anchored_insertions`]), its body index and
    /// stiffness not yet set; `None` for an insertion held by bound nodes.
    pub anchor: Option<BoneAnchor>,
    /// Tissue round T30: the nodes of the anchored footprint's cubes
    /// within the enthesis reach of it, which bound the fibre field and
    /// are kept out of contact as bound nodes are, but are not bound.
    pub anchored_nodes: Vec<usize>,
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
    line_definition_keeping(arm, tissue, muscles, &[])
}

/// [`line_definition`] that also keeps the muscles `kept`, which have no
/// body, as the arm definition gives them (tissue round 15: the line
/// muscles beside the bodies, [`forearm_line_muscles`]). With `kept` empty
/// it is [`line_definition`].
pub fn line_definition_keeping(
    arm: &ArmDefinition,
    tissue: &TissueDefinition,
    muscles: &[&str],
    kept: &[&str],
) -> Result<ArmDefinition, TissueArmError> {
    let mut definition = arm.clone();
    definition
        .muscles
        .retain(|line| muscles.contains(&line.name.as_str()) || kept.contains(&line.name.as_str()));
    for name in kept {
        if !definition.muscles.iter().any(|line| line.name == *name) {
            return Err(TissueArmError::UnknownMuscle((*name).into()));
        }
    }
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

/// The held-object coupling of the tissue arm: [`line_definition`] for the
/// muscles `muscles`, with the joints `held` held and `load` kilograms in
/// the hand as `hold` says (grasp round 2).
///
/// In the grasp (the default), the lumped grasp is added to the whole arm
/// and closed on the handle, the object is carried at the handle's two
/// contacts ([`ArmDefinition::grasping`]), and the grasp is held with the
/// other joints: the fingers ride with the hand, curled round the handle,
/// and the object's weight comes to the hand through them. The muscles
/// without tissue bodies are not in this definition; since tissue round 15
/// the tissue elbow adds the forearm's as line muscles beside the bodies
/// ([`grasped_line_definition`], [`forearm_line_muscles`]). Welded, the
/// object is fixed to the hand at `grip`, as before.
pub fn held_line_definition(
    arm: &ArmDefinition,
    tissue: &TissueDefinition,
    muscles: &[&str],
    held: &[&str],
    load: f64,
    hold: Hold,
) -> Result<ArmDefinition, TissueArmError> {
    let definition = grasped_line_definition(arm, tissue, muscles, &[], held, load, hold)?;
    Ok(match hold {
        Hold::Welded => definition,
        Hold::Grasp => definition.holding(&[GRASP]),
    })
}

/// [`held_line_definition`] keeping the muscles `kept` as well
/// ([`line_definition_keeping`]) and, in the grasp, with the grasp left
/// free: the line model of tissue round 15's controller, which holds the
/// grasp closed on the handle with the finger muscles as the line model's
/// own curl does (`tests/atlas_lift.rs`). Hold [`GRASP`] as well for the
/// skeleton the tissue moves.
pub fn grasped_line_definition(
    arm: &ArmDefinition,
    tissue: &TissueDefinition,
    muscles: &[&str],
    kept: &[&str],
    held: &[&str],
    load: f64,
    hold: Hold,
) -> Result<ArmDefinition, TissueArmError> {
    Ok(match hold {
        Hold::Welded => line_definition_keeping(arm, tissue, muscles, kept)?
            .holding(held)
            .carrying("grip", load)?,
        Hold::Grasp => {
            let grasped = arm.clone().grasping(load)?;
            line_definition_keeping(&grasped, tissue, muscles, kept)?.holding(held)
        }
    })
}

/// The coordinate of the joint that carries the forearm.
pub const ELBOW: &str = "elbow_flexion";

/// Tissue round 15: the muscles of `arm` that have no body in `tissue` and
/// attach to the forearm or the hand, in the order of `arm`: those with a
/// point of their path on the body the elbow's joint moves (the ulna) or on
/// a body beyond it. In the atlas arm with the grasp they are the other
/// muscles of the forearm (the ulnar head of pronator teres, pronator
/// quadratus, supinator, anconeus, the wrist's flexors and extensors,
/// palmaris longus, the long muscles of the fingers and the thumb) and the
/// grasp's intrinsic muscle. The tissue elbow adds them as line muscles
/// beside the bodies; the shoulder's muscles, which cross no joint the
/// tissue elbow moves, are left out, and no muscle with a body is a line
/// muscle as well.
pub fn forearm_line_muscles(arm: &ArmDefinition, tissue: &TissueDefinition) -> Vec<String> {
    let moved_by_elbow = |name: &str| {
        // Up the chain of parents; a chain longer than the bodies would be
        // a loop and is cut.
        let mut at = Some(name.to_owned());
        for _ in 0..=arm.bodies.len() {
            let Some(body) = at.and_then(|name| arm.bodies.iter().find(|body| body.name == name))
            else {
                return false;
            };
            if body.joints.iter().any(|joint| joint.coordinate == ELBOW) {
                return true;
            }
            at = body.parent.clone();
        }
        false
    };
    arm.muscles
        .iter()
        .filter(|line| tissue.muscle(&line.name).is_none())
        .filter(|line| line.points.iter().any(|point| moved_by_elbow(&point.body)))
        .map(|line| line.name.clone())
        .collect()
}

/// Facts about the line muscle `name` of `arm` in the atlas pose, with its
/// peak force computed from the atlas volume.
fn line_facts(
    arm: &Arm,
    tissue: &TissueDefinition,
    muscle: &TissueMuscleDefinition,
    resting_activation: f64,
) -> Result<LineFacts, TissueArmError> {
    let optimal = arm
        .muscle(&muscle.name)
        .map(|index| arm.model.muscles()[index].parameters.optimal_fiber_length)
        .ok_or_else(|| TissueArmError::UnknownMuscle(muscle.name.clone()))?;
    line_facts_with_force(
        arm,
        &muscle.name,
        line_peak_force(tissue, muscle, optimal),
        resting_activation,
    )
}

/// Facts about the line muscle `name` of `arm` in the atlas pose, in
/// balance at `resting_activation`, with `peak_force` as its greatest
/// isometric force. The builder of the tissue definition uses its fibre
/// span to choose the part of a broad origin that is bound
/// (`crates/arm_builder/src/tissue.rs`).
pub fn line_facts_with_force(
    arm: &Arm,
    name: &str,
    peak_force: f64,
    resting_activation: f64,
) -> Result<LineFacts, TissueArmError> {
    let index = arm
        .muscle(name)
        .ok_or_else(|| TissueArmError::UnknownMuscle(name.into()))?;
    let line = &arm.model.muscles()[index];
    let mut parameters = line.parameters;
    parameters.max_isometric_force = peak_force;
    let path = line
        .path
        .state(arm.model.skeleton(), &arm.reference_pose())
        .map_err(|source| TissueArmError::Path {
            muscle: name.into(),
            source,
        })?;
    let state = parameters
        .equilibrium(path.length, 0.0, resting_activation)
        .map_err(|source| TissueArmError::Line {
            muscle: name.into(),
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

impl MuscleBody {
    /// Tissue round T27: the device form of cube `cube`'s fibre law
    /// (which law, with its numbers), or `None` for a cube without fibres
    /// or out of range.
    pub fn device_law_of(&self, cube: usize) -> Option<biomech::tissue::material::DeviceFibreLaw> {
        let material = self.materials.get(*self.material_of_cube.get(cube)?)?;
        material.fibre_law.as_ref()?.device_law()
    }

    /// Builds the body of `muscle` for the assembled `arm`; see the module
    /// description for the steps.
    pub fn build(
        arm: &Arm,
        tissue: &TissueDefinition,
        muscle: &TissueMuscleDefinition,
        settings: &BodySettings,
    ) -> Result<Self, TissueArmError> {
        let name = &muscle.name;
        // Lane T, stage F0: a thin body on cubes of its own.
        let own = BodySettings {
            spacing: settings.spacing_for(muscle),
            ..*settings
        };
        let settings = &own;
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
        let lattice = Lattice::from_surface(
            &mesh,
            &LatticeSettings {
                fill: settings.fill,
                ..LatticeSettings::with_spacing(settings.spacing)
            },
        )
        .map_err(lattice_error)?;
        let surface = lattice.embed_surface(&mesh).map_err(lattice_error)?;

        // The origin as the definition gives it: the builder has already
        // chosen the part that is bound (`models/arm/tissue-spec.toml`).
        if muscle.origin.vertices.is_empty() {
            return Err(TissueArmError::NoOrigin {
                muscle: name.clone(),
            });
        }
        // An end on bone is bound by area when the settings ask (tissue
        // round 13); an end on another muscle is tied through the cubes
        // its vertices fall in, as before.
        let bind = |end: &crate::tissue_definition::AttachmentDefinition, enthesis: bool| {
            let nodes = match (settings.bind_by_area, &end.on) {
                (Some(share), AttachedTo::Bone { .. }) => {
                    crate::tissue_binding::nodes_by_area(&lattice, &mesh, &end.vertices, share)
                }
                _ => nodes_of_vertices(&lattice, &surface, &end.vertices),
            };
            match (settings.bind_reach.filter(|_| enthesis), &end.on) {
                (Some(reach), AttachedTo::Bone { .. }) => {
                    crate::tissue_binding::nodes_near_footprint(
                        &lattice,
                        &mesh,
                        &end.vertices,
                        &nodes,
                        reach * settings.spacing,
                    )
                }
                _ => nodes,
            }
        };
        // The reach applies to an insertion's tendon held at its enthesis
        // (tissue round 17); a fleshy origin is held over its whole area,
        // through every corner of the cubes chosen, unless the settings
        // hold origins at their surface too (tissue round T29).
        let origin = bind(&muscle.origin, settings.bind_reach_origins.at_surface(name));
        // Tissue round T30: an anchored insertion bounds the fibre field
        // at the corners next to its footprint, as an enthesis does, but
        // they are not bound: the anchor holds the footprint itself.
        let anchored = settings.anchored_insertions.contains(&name.as_str())
            && matches!(muscle.insertion.on, AttachedTo::Bone { .. });
        let insertion = bind(
            &muscle.insertion,
            anchored || muscle.insertion.enthesis || settings.bind_reach_everywhere,
        );
        let field_error = |source| TissueArmError::FibreField {
            muscle: name.clone(),
            source,
        };
        let field = FibreField::solve(&lattice, &origin, &insertion, DEFAULT_MIN_FILL)
            .map_err(field_error)?;
        let stations = field
            .stations(&lattice, settings.stations)
            .map_err(field_error)?;

        // Tendon where the body has narrowed to a quarter of its largest
        // cross-section. (The belly used to be cut to the line muscle's
        // fibre span instead, so that the belly's strain would be the
        // fibres'; the belly law now maps the belly's strain onto the fibres
        // whatever its length, and that cut turned up to a third of some
        // muscles' fleshy volume into tendon.)
        let area_fraction = DEFAULT_TENDON_AREA_FRACTION;
        let regions =
            Regions::from_area(&lattice, &field, &stations, area_fraction).map_err(|source| {
                TissueArmError::Regions {
                    muscle: name.clone(),
                    source,
                }
            })?;
        // The internal tendon and the fibres onto it (step 4).
        // A thin aponeurosis in place of the slab of tendon cubes (tissue
        // round 11), when the definition describes one.
        let aponeurosis = muscle
            .internal_tendon
            .as_ref()
            .filter(|_| settings.internal_tendons)
            .and_then(|tendon| tendon.aponeurosis.as_ref());
        let (regions, fibres) = match (&muscle.internal_tendon, settings.internal_tendons) {
            (Some(definition), true) => {
                let (regions, fibres) = Self::internal_tendon(
                    tissue,
                    definition,
                    (&lattice, &field, &stations, &regions),
                    (&origin, &insertion),
                    (
                        settings.stations,
                        line.norm_fibre_length * line.parameters.optimal_fiber_length,
                        settings.spacing,
                        if settings.origin_inflow
                            && settings.bundle_strength
                            && FLESHY_ORIGINS.contains(&name.as_str())
                        {
                            OriginCondition::Inflow
                        } else {
                            OriginCondition::Potential
                        },
                        settings.joined_tendon,
                    ),
                )
                .map_err(|source| TissueArmError::InternalTendon {
                    muscle: name.clone(),
                    source,
                })?;
                (regions, Some(fibres))
            }
            _ => (regions, None),
        };
        let chords = fibres
            .as_ref()
            .filter(|_| settings.straight_fibres)
            .map(|fibres| fibres.field.chords(&lattice));
        let chord = |cell: usize| chords.as_ref().and_then(|chords| chords[cell]);
        let directions: Vec<Vector3<f64>> = (0..lattice.cells().len())
            .map(|cell| match (&fibres, regions.cells[cell]) {
                (Some(fibres), Region::Muscle) => chord(cell).map_or_else(
                    || fibres.field.directions()[cell],
                    |chord| chord.normalize(),
                ),
                _ => field.directions()[cell],
            })
            .collect();

        // Bound nodes and tied nodes.
        let mut attachments = Vec::new();
        let mut tied_nodes = Vec::new();
        let (mut origin_bound, mut insertion_bound) = (0, 0);
        for (end, nodes, bound) in [
            (&muscle.origin, &origin, &mut origin_bound),
            (&muscle.insertion, &insertion, &mut insertion_bound),
        ] {
            // Lane T, round 20: an origin held by its tendon is not bound.
            if std::ptr::eq(end, &muscle.origin) && muscle.origin_tendon.is_some() {
                continue;
            }
            // Tissue round T30: an anchored insertion binds no node.
            if std::ptr::eq(end, &muscle.insertion) && anchored {
                continue;
            }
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
                // Lane T, stage F0: the cut end is pulled by its tendon line
                // (below); nothing binds it.
                AttachedTo::TendonLine { .. } => {}
            }
        }

        // Places bound to a bone that are not ends of the muscle: where the
        // body is tendon only. The definition names such places for a tendon
        // that lies in a groove (`models/arm/tissue-spec.toml`); muscle
        // binds to bone at its attachments and nowhere else, and active
        // fibres pulling on rigidly held nodes beside them keep the search
        // from balance (a stall of 9 mN at the top of the long head's belly,
        // which reaches into the drawn contact with the humerus).
        // With `held_tendon_of_origin_only` (round P18) only the tendon on
        // the origin's side of the belly: before the first station that
        // holds a muscle cube.
        let belly_start = muscle.held_tendon_of_origin_only.then(|| {
            (0..lattice.cells().len())
                .filter(|&cell| regions.cells[cell] == Region::Muscle)
                .map(|cell| stations.station_of(field.potential_at_centre(&lattice, cell)))
                .min()
                .unwrap_or(0)
        });
        for area in &muscle.held {
            let AttachedTo::Bone { body, .. } = &area.on else {
                continue;
            };
            let carrier = arm.body(body).ok_or_else(|| TissueArmError::UnknownBody {
                owner: name.clone(),
                body: body.clone(),
            })?;
            let tendon: Vec<u32> = area
                .vertices
                .iter()
                .copied()
                .filter(|&vertex| {
                    let cell = surface.points[vertex as usize].cell;
                    regions.cells[cell] != Region::Muscle
                        && belly_start.is_none_or(|first| {
                            stations.station_of(field.potential_at_centre(&lattice, cell)) < first
                        })
                })
                .collect();
            let held_nodes = match settings.bind_by_area {
                Some(share) => {
                    crate::tissue_binding::nodes_by_area(&lattice, &mesh, &tendon, share)
                }
                None => nodes_of_vertices(&lattice, &surface, &tendon),
            };
            for node in held_nodes {
                if attachments.iter().all(|bound| bound.node != node) {
                    attachments.push(Attachment {
                        node,
                        link: carrier.link,
                        location: lattice.nodes()[node] - carrier.reference_origin,
                    });
                }
            }
        }

        // Lane T, stage F0: the tendon beyond a cut end, and the share of the
        // line muscle's tendon it takes.
        let tendon_line = match &muscle.tendon_line {
            Some(definition) => Some(Self::tendon_line(
                arm,
                muscle,
                definition,
                &line,
                (&mesh, &surface),
            )?),
            None => None,
        };
        let origin_tendon = match &muscle.origin_tendon {
            Some(definition) => Some(Self::origin_tendon(
                arm,
                muscle,
                definition,
                &line,
                (&mesh, &surface),
            )?),
            None => None,
        };
        // The body's own tendons carry the rest of the line muscle's
        // tendon: its slack length less the lines' (step 6 of the module
        // description, with `L_s` the remainder).
        let lines_slack: f64 = tendon_line
            .iter()
            .chain(&origin_tendon)
            .map(|tendon| tendon.law.slack_length)
            .sum();
        let body_line = if lines_slack > 0.0 {
            let mut remainder = line;
            remainder.parameters.tendon_slack_length -= lines_slack;
            if remainder.parameters.tendon_slack_length <= 0.0 {
                return Err(TissueArmError::TendonLineTooLong {
                    muscle: name.clone(),
                    line: lines_slack,
                    whole: line.parameters.tendon_slack_length,
                });
            }
            remainder
        } else {
            line
        };
        let facts = Self::facts(
            muscle,
            &lattice,
            &directions,
            &field,
            &stations,
            &regions,
            (origin_bound, insertion_bound),
            area_fraction,
        );
        let mut facts = facts;
        let station_of_cube: Vec<usize> = (0..lattice.cells().len())
            .map(|cell| stations.station_of(field.potential_at_centre(&lattice, cell)))
            .collect();
        // The belly length each muscle cube's fibres take their change of
        // length over: that of the fibre path through the cube (step 5), or
        // the belly's along its stations; with an internal tendon, the path
        // from where the belly begins onto the first tendon it meets, and
        // no shorter than a cube (step 4).
        let path_lengths = match (&fibres, settings.path_gain) {
            (Some(fibres), _) => fibres
                .field
                .line_lengths(&lattice, &fibres.stations, 0.0, 1.0)
                .into_iter()
                .enumerate()
                .map(|(cell, length)| {
                    chord(cell)
                        .map_or(length, |chord| chord.norm())
                        .max(settings.spacing)
                })
                .collect(),
            (None, true) => field.line_lengths(
                &lattice,
                &stations,
                regions.origin_boundary,
                regions.insertion_boundary,
            ),
            (None, false) => vec![regions.belly_length; lattice.cells().len()],
        };
        facts.path_lengths = Self::percentiles(&lattice, &regions, &path_lengths);
        let optimal = line.parameters.optimal_fiber_length;
        let optimal_lengths: Vec<f64> = match &fibres {
            Some(_) => path_lengths
                .iter()
                .map(|length| length / line.norm_fibre_length)
                .collect(),
            _ => vec![optimal; lattice.cells().len()],
        };
        facts.optimal_lengths = Self::percentiles(&lattice, &regions, &optimal_lengths);
        facts.conduction_ratio = fibres.as_ref().map_or(0.0, |f| f.conduction_ratio);
        let cube = settings.spacing.powi(3);
        for (cell, region) in lattice.cells().iter().zip(&regions.cells) {
            if *region == Region::InternalTendon {
                facts.internal_tendon_cubes += 1;
                facts.internal_tendon_volume += cell.fill * cube;
            }
        }
        let tendon_tissue = {
            let (internal, external) = settings.tendon_law.measured();
            let law = TendonTissue::from_constants(&tissue.constants);
            if (internal || external) && law.is_none() {
                return Err(TissueArmError::NoTendonTissue {
                    law: settings.tendon_law,
                });
            }
            (law, internal, external)
        };
        let bundles = settings.bundle_strength.then(|| match &fibres {
            Some(fibres) => fibres.field.bundle_areas(&lattice),
            None => field.bundle_areas(&lattice),
        });
        let (mut materials, material_of_cube, mut laws) = Self::materials(
            &body_line,
            &tissue.constants,
            &stations,
            &regions,
            &station_of_cube,
            &path_lengths,
            (
                bundles.as_deref(),
                fibres.as_ref(),
                settings.own_fibre_lengths,
                aponeurosis,
                settings.spacing,
                settings.internal_tendon_force,
                tendon_tissue,
            ),
        )
        .map_err(|source| TissueArmError::Belly {
            muscle: name.clone(),
            source,
        })?;
        if !settings.fibres {
            for material in &mut materials {
                material.fibre_law = None;
            }
            laws.iter_mut().for_each(|law| *law = None);
        }
        facts.length_gain = regions.belly_length / line.parameters.optimal_fiber_length;
        facts.tendon_strain = Self::tendon_strain(&body_line, &regions);
        let mut sheets: Vec<EmbeddedSheet> = aponeurosis
            .filter(|a| a.membrane)
            .map(|a| aponeurosis_sheet(a, &mesh, &lattice, &surface, &regions, field.directions()))
            .into_iter()
            .collect();
        if let Some(fascia) = &muscle.fascia {
            let shoulder = arm.body("humerus").map(|b| b.reference_origin);
            let elbow = arm.body("ulna").map(|b| b.reference_origin);
            if let (Some(shoulder), Some(elbow)) = (shoulder, elbow) {
                sheets.push(fascia_sheet(
                    fascia,
                    (&mesh, &lattice, &surface, &regions),
                    (shoulder, elbow),
                ));
            }
        }
        let anchor = match (&muscle.insertion.on, anchored) {
            (AttachedTo::Bone { body, .. }, true) => {
                let carrier = arm.body(body).ok_or_else(|| TissueArmError::UnknownBody {
                    owner: name.clone(),
                    body: body.clone(),
                })?;
                let points = crate::tissue_binding::footprint_samples(
                    &lattice,
                    &mesh,
                    &muscle.insertion.vertices,
                    ANCHOR_SAMPLES,
                )
                .into_iter()
                .map(|(point, at, area)| AnchoredPoint {
                    point,
                    location: at - carrier.reference_origin,
                    area,
                })
                .collect();
                Some(BoneAnchor {
                    body: 0,
                    link: carrier.link,
                    points,
                    stiffness: 0.0,
                })
            }
            _ => None,
        };
        let anchored_nodes = if anchor.is_some() {
            insertion.clone()
        } else {
            Vec::new()
        };
        Ok(Self {
            anchor,
            anchored_nodes,
            name: name.clone(),
            line,
            facts,
            mesh,
            lattice,
            surface,
            field,
            stations,
            regions,
            fibres,
            directions,
            attachments,
            tied_nodes,
            materials,
            material_of_cube,
            station_of_cube,
            laws,
            tendon_line,
            origin_tendon,
            sheets,
        })
    }

    /// Lane T, round 20: the tendon of origin of `muscle`, from
    /// `definition.at` on the origin's bone to the centre (by area) of the
    /// origin's vertices. Its path beyond is a millimetre on the same bone,
    /// so that it pulls the bone only at its place. It takes the line
    /// muscle's tendon curve and peak force, and the line muscle's tendon
    /// strain in its atlas-pose balance, as [`Self::tendon_line`] does.
    fn origin_tendon(
        arm: &Arm,
        muscle: &TissueMuscleDefinition,
        definition: &crate::tissue_definition::OriginTendonDefinition,
        line: &LineFacts,
        (mesh, surface): (&TriangleMesh, &EmbeddedSurface),
    ) -> Result<TendonLine, TissueArmError> {
        let AttachedTo::Bone { body, .. } = &muscle.origin.on else {
            return Err(TissueArmError::NoOrigin {
                muscle: muscle.name.clone(),
            });
        };
        let carrier = arm.body(body).ok_or_else(|| TissueArmError::UnknownBody {
            owner: muscle.name.clone(),
            body: body.clone(),
        })?;
        let path_error = |source| TissueArmError::Path {
            muscle: muscle.name.clone(),
            source,
        };
        let at = Vector3::new(definition.at[0], definition.at[1], definition.at[2]);
        let area: f64 = muscle
            .origin
            .vertices
            .iter()
            .map(|&v| surface.areas[v as usize])
            .sum();
        let end: Vec<_> = muscle
            .origin
            .vertices
            .iter()
            .map(|&v| (surface.points[v as usize], surface.areas[v as usize] / area))
            .collect();
        let centre: Vector3<f64> = muscle
            .origin
            .vertices
            .iter()
            .map(|&v| mesh.vertices()[v as usize] * (surface.areas[v as usize] / area))
            .sum();
        // The path's second point a millimetre further from the end, on the
        // same bone: the path's length is then constant and its forces on
        // the bone cancel.
        let away = (at - centre)
            .try_normalize(1e-12)
            .ok_or_else(|| TissueArmError::NoOrigin {
                muscle: muscle.name.clone(),
            })?;
        let point = |p: Vector3<f64>| biomech::path::PathPoint {
            link: carrier.link,
            location: p - carrier.reference_origin,
        };
        let path = biomech::path::MusclePath::with_wraps(
            vec![point(at), point(at + away * ORIGIN_TENDON_STUB)],
            Vec::new(),
        )
        .map_err(path_error)?;
        let tendon = TendonLine {
            body: 0,
            end,
            path,
            law: TendonLaw {
                peak_force: line.parameters.max_isometric_force,
                slack_length: ((centre - at).norm() + ORIGIN_TENDON_STUB) / line.norm_tendon_length,
                strain_at_peak_force: line.parameters.tendon_strain_at_one_norm_force,
            },
        };
        Ok(tendon)
    }

    /// Lane T, stage F0: the tendon of a body cut at its junction, carried
    /// on as a line from the cut face (`muscle.insertion`'s vertices, each by
    /// the area it stands for) to the line muscle's path point
    /// `definition.first_point` and along the rest of that path. It takes
    /// the line muscle's tendon curve and peak force, and the line
    /// muscle's tendon strain in its atlas-pose balance: its slack length is
    /// its atlas-pose length over the line's normalised tendon length.
    fn tendon_line(
        arm: &Arm,
        muscle: &TissueMuscleDefinition,
        definition: &crate::tissue_definition::TendonLineDefinition,
        line: &LineFacts,
        (mesh, surface): (&TriangleMesh, &EmbeddedSurface),
    ) -> Result<TendonLine, TissueArmError> {
        let path_error = |source| TissueArmError::Path {
            muscle: muscle.name.clone(),
            source,
        };
        let whole = &arm.model.muscles()[line.index].path;
        let first = definition.first_point;
        if first == 0 || first >= whole.points().len() {
            return Err(TissueArmError::TendonLineStart {
                muscle: muscle.name.clone(),
                first,
                points: whole.points().len(),
            });
        }
        let wraps = whole
            .wraps()
            .iter()
            .filter(|wrap| wrap.after_point >= first)
            .map(|wrap| biomech::path::PathWrap {
                after_point: wrap.after_point - first,
                ..*wrap
            })
            .collect();
        // Issue I51: a tendon that runs straight from the cut end to the
        // insertion has one point left; the path needs two, so it is given
        // the stub a tendon of origin has ([`ORIGIN_TENDON_STUB`]).
        let mut points = whole.points()[first..].to_vec();
        if let [insertion] = points[..] {
            points.push(biomech::path::PathPoint {
                location: insertion.location + Vector3::x() * ORIGIN_TENDON_STUB,
                ..insertion
            });
        }
        let path = biomech::path::MusclePath::with_wraps(points, wraps).map_err(path_error)?;
        let area: f64 = muscle
            .insertion
            .vertices
            .iter()
            .map(|&v| surface.areas[v as usize])
            .sum();
        let end: Vec<_> = muscle
            .insertion
            .vertices
            .iter()
            .map(|&v| (surface.points[v as usize], surface.areas[v as usize] / area))
            .collect();
        let centre: Vector3<f64> = muscle
            .insertion
            .vertices
            .iter()
            .map(|&v| mesh.vertices()[v as usize] * (surface.areas[v as usize] / area))
            .sum();
        let kinematics = arm
            .model
            .skeleton()
            .kinematics(&arm.reference_pose())
            .map_err(|source| path_error(source.into()))?;
        let mut tendon = TendonLine {
            body: 0,
            end,
            path,
            law: TendonLaw {
                peak_force: line.parameters.max_isometric_force,
                slack_length: 1.0,
                strain_at_peak_force: line.parameters.tendon_strain_at_one_norm_force,
            },
        };
        let (anchor, beyond) =
            tendon
                .anchor(&kinematics)
                .map_err(|source| TissueArmError::TendonLine {
                    muscle: muscle.name.clone(),
                    source,
                })?;
        tendon.law.slack_length = ((centre - anchor).norm() + beyond) / line.norm_tendon_length;
        Ok(tendon)
    }

    /// The tenth, fiftieth and ninetieth percentiles, by muscle volume, of
    /// `lengths` over the muscle cubes.
    fn percentiles(lattice: &Lattice, regions: &Regions, lengths: &[f64]) -> [f64; 3] {
        let mut weighted: Vec<(f64, f64)> = lattice
            .cells()
            .iter()
            .zip(&regions.cells)
            .zip(lengths)
            .filter(|((_, region), _)| **region == Region::Muscle)
            .map(|((cell, _), &length)| (length, cell.fill))
            .collect();
        weighted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = weighted.iter().map(|(_, weight)| weight).sum();
        [0.1, 0.5, 0.9].map(|share| {
            let mut running = 0.0;
            weighted
                .iter()
                .find(|(_, weight)| {
                    running += weight;
                    running >= share * total
                })
                .map_or(0.0, |(length, _)| *length)
        })
    }

    /// Strain of the body's tendon at the line muscle's peak force; see the
    /// module description (step 6).
    fn tendon_strain(line: &LineFacts, regions: &Regions) -> f64 {
        let strain = line.parameters.tendon_strain_at_one_norm_force;
        let body = regions.tendon_length();
        if body > 0.0 {
            strain * line.parameters.tendon_slack_length * line.norm_tendon_length / body
        } else {
            strain
        }
    }

    /// The materials of the body's solid (one for each muscle cube, then
    /// one tendon material for each station), the material of each cube,
    /// and the belly law of each muscle cube; see the module description
    /// (steps 5 and 6). A muscle cube's law has its station's cross-section
    /// and the gain of `belly_lengths[cube]`, the belly length its fibres
    /// take their change of length over. A station with no cross-section
    /// (no cube's centre lies in it) borrows its nearest neighbour's.
    ///
    /// With an internal tendon (`fibres`, step 4) a muscle cube's law has
    /// the cross-section of its station of the field onto the tendons, its
    /// fibre path's length as its resting length (an optimal length of that
    /// length over the line muscle's normalised fibre length in the atlas
    /// pose; with `own_lengths` off, the line muscle's) and no pennation of
    /// its own, the fibres' angle being drawn by
    /// the field; and the internal tendon's cubes carry the line model's
    /// tendon curve at its own reference strain, with the stress at that
    /// strain the line muscle's peak force over the internal tendon's
    /// cross-section in their station.
    #[allow(clippy::type_complexity)]
    fn materials(
        line: &LineFacts,
        constants: &crate::tissue_definition::TissueConstants,
        stations: &Stations,
        regions: &Regions,
        station_of_cube: &[usize],
        belly_lengths: &[f64],
        (bundles, fibres, own_lengths, aponeurosis, spacing, tendon_force, tendon_tissue): (
            Option<&[f64]>,
            Option<&FibreArrangement>,
            bool,
            Option<&AponeurosisDefinition>,
            f64,
            InternalTendonForce,
            (Option<TendonTissue>, bool, bool),
        ),
    ) -> Result<(Vec<Material>, Vec<usize>, Vec<Option<BellyFibre>>), BellyError> {
        let parameters = &line.parameters;
        let architecture = BellyArchitecture {
            peak_force: parameters.max_isometric_force,
            optimal_fibre_length: parameters.optimal_fiber_length,
            pennation_at_optimal: parameters.pennation_at_optimal,
            reference_norm_length: line.norm_fibre_length,
            belly_length: regions.belly_length,
            // The line muscle's own passive curve (`spec.toml`'s
            // `[fibre_dynamics.passive]`, `persad2021`'s since passive round
            // M1): it is stress against sarcomere length, so it is the
            // continuum fibres' quantity as well as the line's (the lead's
            // decision, tissue round 21; before it the bodies kept the
            // published shape 4, strain 0.6, and a relaxed body pulled up to
            // twenty times its line, `reports/tissue-round21.md`).
            passive: parameters.passive_force_length,
            max_shortening_velocity: parameters.max_contraction_velocity,
            force_velocity: parameters.force_velocity,
        };
        // A station's cross-section, or its nearest neighbour's with one.
        let nearest = |areas: &[f64], station: usize| {
            (0..areas.len())
                .filter(|&other| areas[other] > 0.0)
                .min_by_key(|&other| other.abs_diff(station))
                .map_or(0.0, |other| areas[other])
        };
        let count = stations.count();
        let area = |station: usize| nearest(&stations.area, station);
        // With `bundles`, the cross-section at the cube's own density of
        // fibres; its station's where the field has none (inside an
        // attachment).
        let area_at = |cube: usize, station: f64| {
            bundles
                .and_then(|areas| areas.get(cube).copied())
                .filter(|area| area.is_finite())
                .unwrap_or(station)
        };
        let laws = regions
            .cells
            .iter()
            .enumerate()
            .zip(station_of_cube.iter().zip(belly_lengths))
            .map(|((cube, region), (&station, &belly_length))| {
                (*region == Region::Muscle)
                    .then(|| match fibres {
                        Some(fibres) => BellyArchitecture {
                            belly_length,
                            optimal_fibre_length: if own_lengths {
                                belly_length / line.norm_fibre_length
                            } else {
                                architecture.optimal_fibre_length
                            },
                            pennation_at_optimal: 0.0,
                            ..architecture
                        }
                        .fibre(area_at(
                            cube,
                            nearest(&fibres.stations.area, fibres.station_of_cube[cube]),
                        )),
                        None => BellyArchitecture {
                            belly_length,
                            ..architecture
                        }
                        .fibre(area_at(cube, area(station))),
                    })
                    .transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;
        let tendon_strain = Self::tendon_strain(line, regions);
        let mut materials: Vec<Material> = Vec::new();
        let mut material_of_cube = vec![0; laws.len()];
        for (cube, law) in laws.iter().enumerate() {
            if let Some(law) = law {
                material_of_cube[cube] = materials.len();
                materials.push(Material {
                    shear_modulus: constants.muscle_shear_modulus.value,
                    bulk_modulus: constants.muscle_bulk_modulus.value,
                    fibre_law: Some(Box::new(*law)),
                });
            }
        }
        // Tissue round T27: with the tissue's own law (`tendon_tissue`:
        // the law, and whether the internal tendons and the tendons of
        // origin and insertion take it) a tendon cube's stiffness is the
        // tissue's, whatever force and cross-section its station has. Its
        // reference shape stays the line muscle's tendon stretch in the
        // atlas-pose balance, as before.
        let (tissue_law, internal_measured, external_measured) = tendon_tissue;
        let tendon = |force: f64, area: f64, strain: f64, measured: bool| Material {
            shear_modulus: constants.tendon_shear_modulus.value,
            bulk_modulus: constants.tendon_bulk_modulus.value,
            fibre_law: Some(match tissue_law.filter(|_| measured) {
                Some(tissue) => Box::new(tissue.law(line.norm_tendon_length))
                    as Box<dyn biomech::tissue::material::FibreLaw + Send + Sync>,
                None => Box::new(TendonFibre {
                    reference_stress: force / area,
                    strain_at_reference_stress: strain,
                    reference_norm_length: line.norm_tendon_length,
                }),
            }),
        };
        let first_tendon = materials.len();
        for station in 0..count {
            materials.push(tendon(
                parameters.max_isometric_force,
                area(station),
                tendon_strain,
                external_measured,
            ));
        }
        let first_internal = materials.len();
        if let Some(fibres) = fibres {
            for station in 0..count {
                let (force, area) = match tendon_force {
                    InternalTendonForce::Whole => (
                        parameters.max_isometric_force,
                        nearest(&fibres.internal_area, station),
                    ),
                    InternalTendonForce::Inserted => (
                        parameters.max_isometric_force * fibres.internal_force[station],
                        nearest(&fibres.tendon_area, station),
                    ),
                };
                let mut material = tendon(
                    force,
                    area,
                    parameters.tendon_strain_at_one_norm_force,
                    internal_measured,
                );
                // A thin aponeurosis (tissue round 11): one layer keeps the
                // tendon curve along the muscle and spreads the sheet's
                // stiffness across, E t, over the cube (a ground substance
                // of shear modulus E t / 3h); a membrane leaves the layer
                // ground substance of muscle without fibres.
                match aponeurosis {
                    Some(sheet) if sheet.membrane => {
                        material = Material {
                            shear_modulus: constants.muscle_shear_modulus.value,
                            bulk_modulus: constants.muscle_bulk_modulus.value,
                            fibre_law: None,
                        };
                    }
                    Some(sheet) => {
                        material.shear_modulus =
                            sheet.across_modulus * sheet.thickness / (3.0 * spacing);
                    }
                    None => {}
                }
                materials.push(material);
            }
        }
        for (cube, law) in laws.iter().enumerate() {
            if law.is_none() {
                let first = if regions.cells[cube] == Region::InternalTendon {
                    first_internal
                } else {
                    first_tendon
                };
                material_of_cube[cube] = first + station_of_cube[cube];
            }
        }
        Ok((materials, material_of_cube, laws))
    }

    /// The internal tendon of a body (step 4 of the module description):
    /// its cubes, from the definition and the body's field from origin to
    /// insertion, made internal tendon in the regions returned, and the
    /// fibres onto it. `origin` and `insertion` are the nodes bound or tied
    /// at the two ends.
    fn internal_tendon(
        tissue: &TissueDefinition,
        definition: &InternalTendonDefinition,
        (lattice, field, stations, regions): (&Lattice, &FibreField, &Stations, &Regions),
        (origin, insertion): (&[usize], &[usize]),
        (station_count, target, floor, condition, join): (usize, f64, f64, OriginCondition, bool),
    ) -> Result<(Regions, FibreArrangement), InternalTendonError> {
        let band = match &definition.face {
            InternalTendonFace::Core { width } => Band::Core { width: *width },
            InternalTendonFace::AwayFromBone { bone } => Band::AwayFrom {
                points: tissue
                    .bones
                    .iter()
                    .filter(|known| &known.name == bone)
                    .flat_map(|known| {
                        known
                            .surface
                            .vertices
                            .iter()
                            .map(|v| Vector3::new(v[0], v[1], v[2]))
                    })
                    .collect(),
                half_angle: definition
                    .aponeurosis
                    .as_ref()
                    .and_then(|a| a.half_angle)
                    .unwrap_or(AWAY_HALF_ANGLE),
                depth: definition
                    .aponeurosis
                    .as_ref()
                    .map_or(AWAY_DEPTH_CUBES, |a| a.depth_cubes)
                    * lattice.spacing(),
            },
        };
        let start = internal_tendon::origin_set(lattice, regions, origin);
        let cells = internal_tendon::cells(
            lattice,
            field,
            stations,
            regions,
            definition.from_insertion,
            &band,
            &start,
        )?;
        let cells = if join {
            internal_tendon::joined(lattice, regions, &cells, &start)
        } else {
            cells
        };
        // The field conducting `ratio` times more along the muscle (the
        // field from origin to insertion) than across it, its stations, and
        // the median length of its fibre paths through the belly by tissue.
        let solve = |ratio: f64| -> Result<_, InternalTendonError> {
            let (regions, fibre_field) = internal_tendon::fibre_field(
                lattice,
                regions,
                &cells,
                (origin, insertion),
                DEFAULT_MIN_FILL,
                Some((field.directions(), ratio)),
                condition,
            )?;
            let fibre_stations = fibre_field.stations(lattice, station_count)?;
            let lengths: Vec<f64> = fibre_field
                .line_lengths(lattice, &fibre_stations, 0.0, 1.0)
                .into_iter()
                .map(|length| length.max(floor))
                .collect();
            let median = Self::percentiles(lattice, &regions, &lengths)[1];
            Ok((regions, fibre_field, fibre_stations, median))
        };
        // The ratio at which that median is the measured fibre length
        // (`target`), by bisection of its logarithm between 1 and
        // `CONDUCTION_RATIO_LIMIT`; the bound where the target lies beyond.
        let mut low = solve(1.0)?;
        let ratio = if low.3 >= target {
            1.0
        } else {
            let mut high = solve(CONDUCTION_RATIO_LIMIT)?;
            if high.3 <= target {
                low = high;
                CONDUCTION_RATIO_LIMIT
            } else {
                let (mut a, mut b) = (0.0_f64, CONDUCTION_RATIO_LIMIT.ln());
                for _ in 0..CONDUCTION_FIT_STEPS {
                    let middle = 0.5 * (a + b);
                    let found = solve(middle.exp())?;
                    if found.3 < target {
                        (a, low) = (middle, found);
                    } else {
                        (b, high) = (middle, found);
                    }
                }
                // The nearer of the two ends.
                if (high.3 - target).abs() < (low.3 - target).abs() {
                    low = high;
                    b.exp()
                } else {
                    a.exp()
                }
            }
        };
        let (regions, fibre_field, fibre_stations, _) = low;
        let station_of_cube = (0..lattice.cells().len())
            .map(|cell| fibre_stations.station_of(fibre_field.potential_at_centre(lattice, cell)))
            .collect();
        // The internal tendon's cross-section in each station along the
        // muscle: the tissue its cubes there hold over the station's length
        // (each cube counted in the station of its centre).
        let mut internal_area = vec![0.0; stations.count()];
        let cube = lattice.spacing().powi(3);
        for &cell in &cells {
            let station = stations.station_of(field.potential_at_centre(lattice, cell));
            internal_area[station] += lattice.cells()[cell].fill * cube;
        }
        for (area, thickness) in internal_area.iter_mut().zip(&stations.thickness) {
            *area = if *thickness > 0.0 {
                *area / thickness
            } else {
                0.0
            };
        }
        let tendon_area = Self::tendon_area(lattice, field, stations, &regions);
        let (internal_force, fibre_ends) = Self::inserted_force(
            lattice,
            (field, stations),
            &cells,
            (&fibre_field, &fibre_stations),
        );
        Ok((
            regions,
            FibreArrangement {
                field: fibre_field,
                stations: fibre_stations,
                station_of_cube,
                internal_area,
                tendon_area,
                internal_force,
                fibre_ends,
                conduction_ratio: ratio,
            },
        ))
    }

    /// The tendon's whole cross-section in each of `stations` (of `field`,
    /// from origin to insertion): the tissue of the cubes of the internal
    /// tendon and of the tendon of insertion that lies in the station's slab
    /// of the potential, over the station's length. Each cube is cut into
    /// [`TENDON_AREA_SAMPLES`]³ small cubes, each in the station of the
    /// potential at its centre, so that a cube longer than a station counts
    /// in every station it reaches, as the stations' own cross-sections
    /// count the body ([`FibreField::stations`]); a station is then never
    /// left with only the sliver of a cube whose centre happens to fall in
    /// it while whole cubes of the same tendon reach across it. Where the
    /// internal tendon joins the tendon of insertion, the two are one tendon.
    fn tendon_area(
        lattice: &Lattice,
        field: &FibreField,
        stations: &Stations,
        regions: &Regions,
    ) -> Vec<f64> {
        let mut area = vec![0.0; stations.count()];
        let samples = TENDON_AREA_SAMPLES;
        let part = lattice.spacing().powi(3) / (samples * samples * samples) as f64;
        let potential = field.potential();
        for (cell, region) in regions.cells.iter().enumerate() {
            if !matches!(region, Region::InternalTendon | Region::InsertionTendon) {
                continue;
            }
            let nodes = lattice.cells()[cell].nodes;
            let tissue = lattice.cells()[cell].fill * part;
            let at = |index: usize| (index as f64 + 0.5) / samples as f64;
            for sample in 0..samples * samples * samples {
                let local = Vector3::new(
                    at(sample % samples),
                    at((sample / samples) % samples),
                    at(sample / (samples * samples)),
                );
                let weights = biomech::tissue::lattice::trilinear_weights(&local);
                let value: f64 = nodes
                    .iter()
                    .zip(weights)
                    .map(|(&node, weight)| weight * potential[node])
                    .sum();
                area[stations.station_of(value)] += tissue;
            }
        }
        for (area, thickness) in area.iter_mut().zip(&stations.thickness) {
            *area = if *thickness > 0.0 {
                *area / thickness
            } else {
                0.0
            };
        }
        area
    }

    /// The share of the muscle's force its tendon carries, on average over
    /// the slab of each of `stations` (of `field`, from origin to insertion), and where
    /// the fibres of `fibre_field` end ([`FibreArrangement::internal_force`]).
    /// Each muscle cube's share of the force
    /// ([`FibreField::crossing_shares`]) is carried along the fibre field's
    /// flux to the nodes of the insertion's set
    /// ([`FibreField::carried_to_ends`]), and ends there, at the place along
    /// the muscle that `field`'s potential gives the node. The tendon at a
    /// station carries the force of every fibre that has ended nearer the
    /// origin: on the internal tendon of cubes `tendon`, which runs on from
    /// the insertion (it is chosen within a reach of the insertion's end),
    /// or on the tendon of insertion.
    fn inserted_force(
        lattice: &Lattice,
        (field, stations): (&FibreField, &Stations),
        tendon: &[usize],
        (fibre_field, fibre_stations): (&FibreField, &Stations),
    ) -> (Vec<f64>, FibreEnds) {
        let mut on_tendon = vec![false; lattice.nodes().len()];
        for &cell in tendon {
            for &node in &lattice.cells()[cell].nodes {
                on_tendon[node] = true;
            }
        }
        let shares = fibre_field.crossing_shares(lattice, fibre_stations);
        let carried = fibre_field.carried_to_ends(lattice, DEFAULT_MIN_FILL, &shares);
        let along = field.potential();
        let mut fibre_ends = FibreEnds {
            not_found: carried.lost,
            ..FibreEnds::default()
        };
        let mut ends: Vec<(f64, f64)> = Vec::new();
        for (node, &amount) in carried.arrived.iter().enumerate() {
            if amount <= 0.0 {
                continue;
            }
            if on_tendon[node] {
                fibre_ends.internal_tendon += amount;
            } else {
                fibre_ends.elsewhere += amount;
            }
            ends.push((along[node], amount));
        }
        // The tendon's force rises across a station's slab as fibres end in
        // it; the slab's cubes take one stress, so they take the force's
        // mean over the slab: a fibre that ends before the slab counts
        // whole, one that ends within it by the part of the slab beyond it.
        let count = stations.count() as f64;
        let force = (0..stations.count())
            .map(|station| {
                let far = (station as f64 + 1.0) / count;
                ends.iter().fold(0.0, |sum, (at, amount)| {
                    sum + amount * ((far - at) * count).clamp(0.0, 1.0)
                })
            })
            .collect();
        (force, fibre_ends)
    }

    #[allow(clippy::too_many_arguments)]
    fn facts(
        muscle: &TissueMuscleDefinition,
        lattice: &Lattice,
        directions: &[Vector3<f64>],
        field: &FibreField,
        stations: &Stations,
        regions: &Regions,
        (origin_nodes, insertion_nodes): (usize, usize),
        area_fraction: f64,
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
                let cosine = directions[index].dot(&along).clamp(-1.0, 1.0);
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
            length: stations.length(),
            area_fraction,
            length_gain: 0.0,
            tendon_strain: 0.0,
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
            interior_cubes: 0,
            unreached_cubes: 0,
            tied_nodes: 0,
            free_outer_nodes: 0,
            path_lengths: [0.0; 3],
            optimal_lengths: [0.0; 3],
            internal_tendon_cubes: 0,
            internal_tendon_volume: 0.0,
            conduction_ratio: 0.0,
        }
    }
}

/// Half the angle, about the direction across the muscle away from a bone,
/// within which the cubes cut by the surface are an internal tendon on the
/// side away from that bone ([`InternalTendonFace::AwayFromBone`]): the face
/// a quarter of the way round the body on either side of that direction.
/// A construction: no source gives how far round a muscle its aponeurosis
/// reaches.
pub const AWAY_HALF_ANGLE: f64 = std::f64::consts::FRAC_PI_4;

/// Depth of an internal tendon on the side away from a bone, in cubes of
/// the lattice: the outer layer of cut cubes and the whole cubes under it.
/// A construction: measured aponeuroses are 1 to 3 mm thick
/// (`rehorn-blemker-2010`), thinner than any cube; a sheet of cut cubes
/// alone, whose outer corners follow the whole cubes beside them (step 8),
/// cannot carry the fibres' pull to the insertion (the long head of triceps
/// half active on 8 mm cubes pulled 0.36 of its line muscle, against 0.81
/// without an internal tendon; `tests/tissue_muscles.rs`).
pub const AWAY_DEPTH_CUBES: f64 = 1.5;

/// The membrane of a thin aponeurosis ([`AponeurosisDefinition::membrane`];
/// tissue round 11): the triangles of the body's surface with at least two
/// corners in cubes of the internal tendon, each carried by the cubes that
/// hold its corners, its fibres along the field from origin to insertion
/// (`along`, one direction per cube) at its first corner. The matrix
/// constant is the across modulus over six (the plane-stress neo-Hookean
/// sheet's small-strain modulus is `6 C₁`), the fibres' modulus the along
/// modulus less that, so that the sheet's modulus along is the along one.
fn aponeurosis_sheet(
    aponeurosis: &AponeurosisDefinition,
    mesh: &TriangleMesh,
    lattice: &Lattice,
    surface: &EmbeddedSurface,
    regions: &Regions,
    along: &[Vector3<f64>],
) -> EmbeddedSheet {
    let matrix_c1 = aponeurosis.across_modulus / 6.0;
    let law = EmbeddedSheetLaw {
        thickness: aponeurosis.thickness,
        matrix_c1,
        fibre_modulus: (aponeurosis.along_modulus - 6.0 * matrix_c1).max(0.0),
    };
    let vertices = mesh.vertices();
    let triangles = mesh
        .triangles()
        .iter()
        .filter(|corners| {
            corners
                .iter()
                .filter(|&&v| {
                    regions.cells[surface.points[v as usize].cell] == Region::InternalTendon
                })
                .count()
                >= 2
        })
        .filter_map(|corners| {
            let points = corners.map(|v| &surface.points[v as usize]);
            SheetTriangle::new(
                corners.map(|v| vertices[v as usize]),
                points.map(|p| lattice.cells()[p.cell].nodes),
                points.map(|p| p.weights()),
                &along[points[0].cell],
                embedded_sheet::ALONG,
            )
        })
        .collect();
    EmbeddedSheet { law, triangles }
}

/// The deep fascia over a muscle's free surface ([`FasciaDefinition`];
/// tissue round 11): the definition's triangles that lie over the belly
/// (at least two corners in cubes of muscle or internal tendon), with two
/// crossed families at `±crossed_angle` to the humerus's axis (`shoulder` to
/// `elbow`), or, within `distal_reach` above the elbow's centre, one along
/// the axis and one round it.
fn fascia_sheet(
    fascia: &FasciaDefinition,
    (mesh, lattice, surface, regions): (&TriangleMesh, &Lattice, &EmbeddedSurface, &Regions),
    (shoulder, elbow): (Vector3<f64>, Vector3<f64>),
) -> EmbeddedSheet {
    let axis = (elbow - shoulder).normalize();
    let elbow_level = (elbow - shoulder).dot(&axis);
    let vertices = mesh.vertices();
    let belly =
        |cell: usize| matches!(regions.cells[cell], Region::Muscle | Region::InternalTendon);
    let triangles = fascia
        .triangles
        .iter()
        .filter_map(|&t| mesh.triangles().get(t as usize))
        .filter(|corners| {
            corners
                .iter()
                .filter(|&&v| belly(surface.points[v as usize].cell))
                .count()
                >= 2
        })
        .filter_map(|corners| {
            let points = corners.map(|v| &surface.points[v as usize]);
            let at = corners.map(|v| vertices[v as usize]);
            let centre = (at[0] + at[1] + at[2]) / 3.0;
            let families = if (centre - shoulder).dot(&axis) > elbow_level - fascia.distal_reach {
                [
                    (0.0, fascia.distal_shares[0]),
                    (std::f64::consts::FRAC_PI_2, fascia.distal_shares[1]),
                ]
            } else {
                [(fascia.crossed_angle, 0.5), (-fascia.crossed_angle, 0.5)]
            };
            SheetTriangle::new(
                at,
                points.map(|p| lattice.cells()[p.cell].nodes),
                points.map(|p| p.weights()),
                &axis,
                families,
            )
        })
        .collect();
    EmbeddedSheet {
        law: EmbeddedSheetLaw {
            thickness: fascia.thickness,
            matrix_c1: fascia.matrix_c1,
            fibre_modulus: fascia.fibre_modulus,
        },
        triangles,
    }
}

/// Lane T, stage F0: the zones of the interface `law` gives a pair whose
/// first body arises at `origin`, each paired within `reach` of the second
/// body's surface: none for contact; bonded within the law's distance of
/// the origin, where it gives one, and its own law beyond.
pub fn pair_zones(law: &PairLawDefinition, origin: &[Vector3<f64>], reach: f64) -> Vec<PairZone> {
    let held = match law.law {
        PairLaw::Contact => return Vec::new(),
        PairLaw::Bonded => InterfaceLaw::Bonded,
        PairLaw::Sliding => InterfaceLaw::Sliding(Tangential::Free),
        PairLaw::SlidingLoose => InterfaceLaw::Sliding(Tangential::loose_tissue()),
        PairLaw::Touching => InterfaceLaw::Touching,
        PairLaw::LooseTether => InterfaceLaw::loose_tether(),
    };
    match law.bonded_near_origin {
        Some(distance) => vec![
            PairZone {
                law: InterfaceLaw::Bonded,
                reach,
                points: ZonePoints::Within(origin.to_vec(), distance),
            },
            PairZone {
                law: held,
                reach,
                points: ZonePoints::Beyond(origin.to_vec(), distance),
            },
        ],
        None => vec![PairZone {
            law: held,
            reach,
            points: ZonePoints::All,
        }],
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
    /// Every pair [`Self::Near`] keeps apart (with the fascia, every pair of
    /// the whole arm) less the named pairs, which then have neither contact
    /// nor a law of their own (tissue round T29: one pair dropped at a time
    /// from the whole arm, every other pair as built by default).
    NearExcept(&'a [(&'a str, &'a str)]),
}

impl MuscleContact<'_> {
    /// Whether the pair of bodies named `first` and `second` may be kept
    /// apart: not for [`Self::None`], only a named pair for
    /// [`Self::Between`], any but a named pair for [`Self::NearExcept`].
    fn allows(&self, first: &str, second: &str) -> bool {
        let names = |list: &[(&str, &str)]| {
            list.iter().any(|&(one, other)| {
                (one == first && other == second) || (one == second && other == first)
            })
        };
        match self {
            Self::None => false,
            Self::Near => true,
            Self::Between(wanted) => names(wanted),
            Self::NearExcept(dropped) => !names(dropped),
        }
    }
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
    /// The fascia's membranes, when [`BodySettings::fascia`] builds any.
    pub fascia: crate::tissue_fascia::FasciaFacts,
    /// The skin and fat, when [`BodySettings::soft`] builds any.
    pub soft: crate::tissue_soft::SoftFacts,
}

/// What is kept of a body once it is part of a [`TissueArm`].
pub struct BodyInfo {
    pub name: String,
    pub line: LineFacts,
    pub facts: BodyFacts,
    /// The belly law of each cube that is muscle (`None` for tendon).
    pub fibres: Vec<Option<BellyFibre>>,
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
    /// The station each node of the body's lattice lies in, by the
    /// potential at the node.
    pub station_of_node: Vec<usize>,
    /// First and last station that hold muscle; `None` for a body with none.
    pub belly_stations: Option<(usize, usize)>,
    pub stations: Stations,
    /// Direction of the field from origin to insertion in each cube: along
    /// the muscle, and along an internal tendon where there is one.
    pub line_directions: Vec<Vector3<f64>>,
    /// The ground substance's cross-fibre over along-fibre shear modulus the
    /// definition states for this muscle
    /// ([`TissueMuscleDefinition::transverse_ratio`]), for the anisotropic
    /// matrix law; `None` when it states none.
    pub matrix_transverse_ratio: Option<f64>,
}

/// Iterations allowed to each solve that removes the starting overlap. With
/// the fibres held still and nearly relaxed the tangent stiffness is
/// indefinite for most of such a search, which then advances slowly; a
/// hundred or two iterations are common, once, before a run begins. Tissue
/// round 20: a body held only by its tendons (ECRB with its tendon of
/// origin) first slides to its place in the coupled arm, which took 1,261
/// iterations; 2,000 leaves room, and a search that balances sooner is
/// unchanged (the default's first balance takes 197).
pub const SETTLING_ITERATIONS: usize = 2000;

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
    /// Most updates of the contact pressures in one solve
    /// ([`biomech::tissue::coupled::Augmentation`]): while a contact point
    /// lies deeper in bone than the penalty allows at its design pressure
    /// (a twentieth of a cube), the pressures are updated and the balance
    /// sought again. Zero leaves the plain penalty.
    pub max_contact_updates: usize,
    /// How paired muscles are kept apart: against each other's surface
    /// reconstructed from its triangles, with weights reaching this many
    /// times the square root of the surface's mean triangle area
    /// ([`biomech::tissue::surface_contact`]); `None` cube by cube
    /// ([`biomech::tissue::contact::BodyContact`]), whose force jumps where
    /// a point crosses from one of the other body's cubes to the next.
    /// Two (a construction): on the atlas's surfaces of the six bodies kept
    /// apart in the curl the radius is then 5.8 to 8.9 mm, and the contact
    /// fades beyond 0.57 of it (3.3 to 5.1 mm). The deepest overlap of
    /// paired muscles in the atlas pose, 3.6 mm (the long head of triceps in
    /// the lateral, whose radius is 5.8 mm), is just beyond that; settling
    /// still takes it to 1.7 mm (`tests/tissue_muscles.rs`,
    /// `measure_overlap_in_the_atlas_pose`). Three made the radius larger
    /// than the medial head of triceps is thick (about 8 mm), and settling
    /// then pushed the long head 7 mm into it.
    pub pair_surface_radius: Option<f64>,
    /// When set, paired muscles are kept apart against each other's
    /// deformed triangles instead ([`biomech::tissue::mesh_contact`]),
    /// looking at points within this many cubes of the surface pressed on.
    /// One cube by default (a construction: a cube is the finest the
    /// lattice resolves, and a point deeper than half the other body's
    /// thickness would be read against its far side). Held against planes
    /// with pressures updated after each balance ([`Self::pair_planes`]),
    /// all nine bodies with their 20 neighbouring pairs settle in the atlas
    /// pose on 8 mm cubes in 584 s (deepest overlap afterwards 0.30 mm by
    /// the independent measure; `tests/tissue_muscles.rs`,
    /// `measure_overlap_in_the_atlas_pose`), and the curls of
    /// `tests/tissue_lift.rs` run with it.
    pub pair_mesh_reach: Option<f64>,
    /// Penalty of the contact between paired muscles, in pascals per metre
    /// of penetration; `None` for [`pair_penalty`]'s rule.
    pub pair_stiffness: Option<f64>,
    /// Whether muscles kept apart against each other's triangles are held
    /// against planes taken at the start of each solve and at each update
    /// of the contact pressures ([`biomech::tissue::coupled::CoupledTissue::pair_planes`]).
    pub pair_planes: bool,
}

/// Scale factor of [`pair_penalty`]: the default of the penalty formulation
/// of LS-DYNA (Theory Manual R14, section 29.7.1, below eq. 29.19:
/// "normally defaulted to .10"; `lsdyna-theory-r14`, read in that
/// section), and the scale factor Webb et al. 2014 give for the penalty
/// contact of their finite-element shoulder muscles (`webb2014`).
pub const PAIR_PENALTY_SCALE: f64 = 0.1;

/// The penalty of contact between two muscles on cubes of edge `spacing`,
/// from the muscle's bulk modulus `bulk`, in pascals per metre: the rule of
/// the penalty contact of NIKE3D and DYNA3D as the LS-DYNA Theory Manual
/// states it (section 29.7.1, eq. 29.18), `k = f K A² / V` (a force per
/// metre of penetration) for a brick element of face area `A` and volume
/// `V`, here a cube of the lattice (`A² / V` is its edge), and divided by
/// the area a contact point stands for, as the contact here is a pressure:
/// `f K / h`. On 8 mm cubes with the muscle's bulk modulus (1.0e8 Pa,
/// `models/arm/tissue-spec.toml`) it is 1.25e9 Pa/m, half the penalty of
/// contact with bone.
pub fn pair_penalty(bulk: f64, spacing: f64) -> f64 {
    PAIR_PENALTY_SCALE * bulk / spacing
}

impl Default for SolveSettings {
    /// Ten millinewtons of imbalance: muscle forces are tens to hundreds of
    /// newtons, so this is 10⁻⁵ of them and 10⁻⁴ N·m at the elbow. (With
    /// the belly law the search of the two heads of biceps comes to rest a
    /// few millinewtons from balance, 2 to 5 mN in the measurements, and a
    /// millinewton is not reached however many iterations it is given.) A
    /// contact pressure of 1 MPa, about twice the fibres' peak stress, which
    /// is what a muscle can press on its neighbours with. Four hundred
    /// iterations (as [`SETTLING_ITERATIONS`]): beside the bound origin of
    /// brachioradialis, with the outer nodes tied, a step of activation from
    /// 0.877 to 0.902 at 12° takes 73 iterations however small the step is
    /// made, and the relaxed body turning from 101° to 102° on 8 mm cubes,
    /// sliding over the radius on surface points of cubes with tied corners,
    /// takes 261, almost all with the positive stiffness, the energy falling
    /// all the way (issue I35: with 150 it stopped there with 15 to 24 N
    /// unbalanced; `tests/tissue_muscles.rs` with `TISSUE_TRACE`, and a
    /// trace of the search kept outside the code); most solves take three or
    /// four. A search that
    /// finishes later gives the same balance, so the limit changes only
    /// whether a run goes on.
    fn default() -> Self {
        Self {
            force_tolerance: 1e-2,
            max_iterations: 400,
            contact_pressure: 1.0e6,
            max_halvings: 4,
            max_contact_updates: 10,
            pair_surface_radius: Some(2.0),
            pair_mesh_reach: Some(1.0),
            pair_stiffness: None,
            pair_planes: true,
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
        // Bonds between bodies that are not ends of either (the definition's
        // `ties`; none in the committed definition): kept only when both
        // bodies are built, and their tied nodes, like an end's, take no
        // part in contact.
        let mut sheet_tied: Vec<Vec<usize>> = vec![Vec::new(); built.len()];
        for tie in &tissue.ties {
            let position = |name: &str| chosen.iter().position(|m| m.name == name);
            let (Some(index), Some(into)) = (position(&tie.from), position(&tie.into)) else {
                continue;
            };
            let body = &built[index];
            let points: Vec<_> = tie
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
                    muscle: tie.from.clone(),
                    other: tie.into.clone(),
                });
            }
            sheet_tied[index].extend(nodes_of_vertices(
                &body.lattice,
                &body.surface,
                &tie.vertices,
            ));
            ties.push(BodyTie {
                from: index,
                into,
                points,
            });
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
        // Each body's grid at half its own cube edge (lane T, stage F0: a
        // thin body's cubes may be finer than the arm's).
        let distances: Vec<Option<SignedDistanceGrid>> = built
            .iter()
            .map(|body| {
                with_contact
                    .then(|| grid(&body.name, &body.mesh, 0.5 * body.lattice.spacing()))
                    .transpose()
            })
            .collect::<Result<_, _>>()?;
        let mut pairs = Vec::new();
        if contact.muscles != MuscleContact::None {
            for a in 0..built.len() {
                for b in a + 1..built.len() {
                    if !contact
                        .muscles
                        .allows(built[a].name.as_str(), built[b].name.as_str())
                    {
                        continue;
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
        // Lane T, stage F0: the pairs the definition gives a law of their
        // own (`models/arm/tissue-interfaces.toml`) are paired whether or
        // not they come within a cube of each other.
        let interface_reach = tissue.contact_reach;
        // Soft-tissue round ST1: with the filler, its laws come too.
        let filler: &[PairLawDefinition] = if settings.filler { &tissue.filler } else { &[] };
        let laws: Vec<(usize, usize, &PairLawDefinition)> = tissue
            .interfaces
            .iter()
            .chain(filler)
            .filter(|law| law.law != PairLaw::Contact)
            .filter_map(|law| {
                let a = chosen.iter().position(|m| m.name == law.first)?;
                let b = chosen.iter().position(|m| m.name == law.second)?;
                Some((a, b, law))
            })
            // Tissue round T29: a pair left out has no law either (for
            // `Near` and `Between` every pair with a law is allowed, as
            // before).
            .filter(|&(a, b, _)| {
                !matches!(contact.muscles, MuscleContact::NearExcept(_))
                    || contact.muscles.allows(&chosen[a].name, &chosen[b].name)
            })
            .filter(|_| contact.muscles != MuscleContact::None && solve.pair_mesh_reach.is_some())
            .collect();
        for &(a, b, _) in &laws {
            let key = (a.min(b), a.max(b));
            if !pairs.contains(&key) {
                pairs.push(key);
            }
        }
        // Tissue round 18: the fascia's sleeve presses the arm's bodies
        // together, so pairs that lie more than a cube apart in the atlas
        // pose can meet (the short head of biceps went 4.5-5.3 mm into the
        // triceps's medial head, 10.4 mm apart as built). With the fascia,
        // every pair of the whole arm's bodies is kept apart.
        if settings.fascia.any()
            && chosen.len() == tissue.muscles.len()
            && matches!(
                contact.muscles,
                MuscleContact::Near | MuscleContact::NearExcept(_)
            )
        {
            for a in 0..built.len() {
                for b in a + 1..built.len() {
                    if !pairs.contains(&(a, b))
                        && contact
                            .muscles
                            .allows(built[a].name.as_str(), built[b].name.as_str())
                    {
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
        let mut sheets = Vec::new();
        // Lane T, stage F0: each body's tendon line with its lattice, and
        // where each body's origin lies (for a pair bonded near it).
        let mut lines = Vec::new();
        let mut anchors = Vec::new();
        let mut origin_lines = Vec::new();
        let mut origins: Vec<Vec<Vector3<f64>>> = Vec::new();
        for (((muscle, body), distance), sheet_tied) in
            chosen.iter().zip(built).zip(distances).zip(sheet_tied)
        {
            let link_of = |end: &AttachmentDefinition| match &end.on {
                AttachedTo::Bone { body, .. } | AttachedTo::TendonLine { body, .. } => {
                    arm.body(body).map(|carrier| carrier.link)
                }
                AttachedTo::Muscle { .. } => None,
            };
            let field = &body.field;
            let regions = &body.regions;
            let station_of_cube = body.station_of_cube.clone();
            let material_of_cube = &body.material_of_cube;
            let solid = body
                .lattice
                .solid(body.materials, |cell| CellTissue {
                    material: material_of_cube[cell],
                    fibre: body.directions[cell],
                    activation_group: 0,
                })
                .and_then(|solid| {
                    // Each cube's energy over the tissue it holds (step 7 of
                    // the module description).
                    let shares = body.lattice.material_shares(&body.mesh)?;
                    Ok(solid
                        .with_point_shares(shares)?
                        .with_min_fill(settings.min_fill)?)
                })
                .map_err(|source| TissueArmError::Lattice {
                    muscle: body.name.clone(),
                    source,
                })?;
            // The outer nodes tied to the whole cubes beside them (step 8).
            let mut facts = body.facts;
            let solid = if settings.tie_outer_nodes {
                let bound: Vec<usize> = body
                    .attachments
                    .iter()
                    .map(|attachment| attachment.node)
                    .collect();
                let aggregation = Aggregation::of(&body.lattice, &bound).map_err(|source| {
                    TissueArmError::Lattice {
                        muscle: body.name.clone(),
                        source: source.into(),
                    }
                })?;
                facts.interior_cubes = aggregation.interior_count();
                facts.unreached_cubes = aggregation.unreached_count();
                facts.tied_nodes = aggregation.extension.tied().len();
                facts.free_outer_nodes = aggregation.free_outer.len();
                let lattice_error =
                    |source: biomech::tissue::solid::SolidError| TissueArmError::Lattice {
                        muscle: body.name.clone(),
                        source: source.into(),
                    };
                let solid = solid
                    .with_extension(aggregation.extension)
                    .map_err(lattice_error)?;
                if settings.aggregate_volume {
                    solid
                        .with_aggregates(&aggregation.roots)
                        .map_err(lattice_error)?
                } else {
                    solid
                }
            } else {
                solid
            };
            let bound = body
                .attachments
                .iter()
                .map(|attachment| attachment.node)
                .chain(body.tied_nodes.iter().copied())
                .chain(body.anchored_nodes.iter().copied())
                .chain(sheet_tied);
            let active = points_away_from_nodes(
                &body.lattice,
                &body.surface,
                bound,
                settings.contact_free_layers,
            );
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
                facts,
                fibres: body.laws,
                triangles: body.mesh.triangles().to_vec(),
                origin_link: link_of(&muscle.origin),
                insertion_link: link_of(&muscle.insertion),
                regions: body.regions.cells.clone(),
                station_of_cube,
                station_of_point,
                station_of_node: field
                    .potential()
                    .iter()
                    .map(|&potential| body.stations.station_of(potential))
                    .collect(),
                belly_stations,
                stations: body.stations,
                line_directions: field.directions().to_vec(),
                matrix_transverse_ratio: muscle.transverse_ratio(&tissue.constants),
            });
            let start = body.lattice.nodes().to_vec();
            lines.push(body.tendon_line.map(|line| (line, body.lattice.clone())));
            anchors.push(body.anchor.map(|anchor| (anchor, body.lattice.clone())));
            origin_lines.push(body.origin_tendon.map(|line| (line, body.lattice.clone())));
            origins.push(
                muscle
                    .origin
                    .vertices
                    .iter()
                    .map(|&v| body.mesh.vertices()[v as usize])
                    .collect(),
            );
            sheets.push(body.sheets);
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
        let anchor_penalty = anchor_penalty(&tissue.constants, settings.spacing).unwrap_or(penalty);
        let bones = &tissue.bones;
        // The fascia wraps the whole arm: it is built only when every body
        // of the definition is (a measurement of some bodies alone has none).
        let whole_arm = chosen.len() == tissue.muscles.len();
        let mut tissue = CoupledTissue::new(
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
                body_stiffness: solve.pair_stiffness.unwrap_or_else(|| {
                    pair_penalty(tissue.constants.muscle_bulk_modulus.value, settings.spacing)
                }),
                tie_stiffness: penalty,
                max_halvings: solve.max_halvings,
            },
        )?;
        if let Some(factor) = solve.pair_surface_radius {
            tissue = tissue.with_surface_pairs(factor);
        }
        if let Some(cubes) = solve.pair_mesh_reach {
            tissue = tissue.with_mesh_pairs(cubes * settings.spacing);
            tissue.pair_planes = solve.pair_planes;
        }
        tissue.augmentation = Augmentation {
            tolerance: DEFAULT_PENETRATION_FRACTION * settings.spacing,
            max_updates: solve.max_contact_updates,
        };
        // Lane T, stage F0: tendons carried on as lines, and the pairs with
        // laws of their own.
        // The insertions' lines first, so that a body's first tendon state
        // is its insertion's (its pull, `balance_cap::body_pulls`).
        // Tissue round T30: the anchored insertions, held as the contact
        // penalty is sized but with the tendon tissue's modulus as the
        // stress: under a stress equal to the modulus a point would part
        // from its place by a twentieth of a cube, so under any stress a
        // tendon carries it parts by a small fraction of what the tendon
        // itself stretches over a cube ([`anchor_penalty`]).
        for (index, entry) in anchors.into_iter().enumerate() {
            if let Some((mut anchor, lattice)) = entry {
                anchor.body = index;
                anchor.stiffness = settings.anchor_stiffness.unwrap_or(anchor_penalty);
                tissue.add_anchor(anchor, &lattice)?;
            }
        }
        for (index, (inserted, origin)) in lines.into_iter().zip(origin_lines).enumerate() {
            for (mut line, lattice) in inserted.into_iter().chain(origin) {
                line.body = index;
                tissue.add_tendon_line(line, &lattice)?;
            }
        }
        for &(a, b, law) in &laws {
            let zones = pair_zones(law, &origins[a], interface_reach);
            if !zones.is_empty() {
                tissue.set_pair_law(a, b, zones)?;
            }
        }
        for (index, list) in sheets.into_iter().enumerate() {
            for sheet in list {
                tissue.add_sheet(index, sheet)?;
            }
        }
        let fascia = if settings.fascia.any() && whole_arm {
            let carriers = infos
                .iter()
                .enumerate()
                .filter_map(|(index, info)| {
                    TriangleMesh::new(tissue.surface_positions(index), info.triangles.clone())
                        .ok()
                        .map(|mesh| crate::tissue_fascia::Carrier {
                            index,
                            name: info.name.as_str(),
                            mesh,
                        })
                })
                .collect::<Vec<_>>();
            crate::tissue_fascia::add_fascia(
                &mut tissue,
                arm,
                bones,
                &carriers,
                settings.fascia,
                settings.spacing,
            )?
        } else {
            crate::tissue_fascia::FasciaFacts::default()
        };
        // Soft-tissue rounds ST2/ST3 (staged): after the fascia, so that
        // the layer bodies come last.
        let soft = if settings.soft.any() && whole_arm {
            crate::tissue_soft::add_soft(
                &mut tissue,
                arm,
                bones,
                &infos,
                settings.soft,
                settings.spacing,
            )?
        } else {
            crate::tissue_soft::SoftFacts::default()
        };
        Ok(Self {
            tissue,
            bodies: infos,
            obstacles: obstacle_names,
            pairs,
            settings: *settings,
            fascia,
            soft,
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

    /// The first balance of the bodies as built, with the skeleton in pose
    /// `q` and the bodies at `activations`: the reference state every run
    /// starts from (issue I46). The builder makes the bodies' surfaces free
    /// of overlap with the bones and with each other outside their
    /// attachments (`crates/arm_builder/src/tissue_overlap.rs`), so nothing
    /// is pushed apart: this is one balance of the bodies' own fibres and
    /// tendons from their built shape, with the fibres held still, allowed
    /// [`SETTLING_ITERATIONS`] iterations. Returns the deepest contact
    /// point in a bone and in a paired body before the balance, as the
    /// contacts measure it (zero when the shapes are free of overlap), and
    /// the load after it.
    pub fn start(
        &mut self,
        skeleton: &biomech::multibody::Multibody,
        q: &DVector<f64>,
        activations: &[f64],
    ) -> Result<(f64, f64, biomech::tissue::coupled::TissueLoad), CoupledError> {
        let (in_bone, in_body) = self.tissue.deepest_overlap(skeleton, q)?;
        let usual = self.tissue.settings.newton.max_iterations;
        self.tissue.settings.newton.max_iterations = usual.max(SETTLING_ITERATIONS);
        let outcome = self
            .tissue
            .hold(skeleton, q, &self.activations(activations));
        self.tissue.settings.newton.max_iterations = usual;
        let load = outcome?;
        // The skin sleeve's membranous slide, bonded through this balance
        // (`membranous:settled`, soft-tissue round ST9), is paired where it
        // left the layers.
        if let Some(facts) = self.soft.skin.as_mut() {
            crate::tissue_soft::release_membranous(&mut self.tissue, facts)?;
        }
        Ok((in_bone, in_body, load))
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
        // The fascia's membranes (tissue round 18) come after the bodies
        // and have no bricks: an empty list each.
        per_body
            .iter()
            .map(|&value| vec![value])
            .chain((per_body.len()..self.tissue.body_count()).map(|_| Vec::new()))
            .collect()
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

    /// Length of body `index` along its fibres now, from origin to
    /// insertion, tendons included, in metres: for each station, its
    /// thickness in the reference shape times the volume-weighted mean
    /// stretch along the fibres of its cubes (at their centres). Its change
    /// with a joint angle is the body's moment arm by length change, as a
    /// tendon's excursion is a line muscle's.
    pub fn length_along_fibres(&self, index: usize) -> Option<f64> {
        let info = self.bodies.get(index)?;
        let body = self.tissue.body(index)?;
        let touch = body.touch.as_ref()?;
        let x = self.tissue.positions(index);
        let count = info.stations.count();
        let h = touch.lattice.spacing();
        let mut stretch = vec![0.0; count];
        let mut weight = vec![0.0; count];
        for (cube, cell) in touch.lattice.cells().iter().enumerate() {
            let mut gradient = nalgebra::Matrix3::zeros();
            for (corner, &node) in cell.nodes.iter().enumerate() {
                let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
                let shape = Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
                gradient += x[node] * shape.transpose();
            }
            let station = info.station_of_cube[cube];
            stretch[station] += cell.fill * (gradient * body.solid.elements()[cube].fibre).norm();
            weight[station] += cell.fill;
        }
        Some(
            (0..count)
                .filter(|&station| weight[station] > 0.0)
                .map(|station| {
                    info.stations.thickness[station] * stretch[station] / weight[station]
                })
                .sum(),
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

    /// How the cubes of body `index` are deformed now, and the angle of its
    /// muscle cubes' fibres to the muscle's line (issue I44's measures);
    /// see [`CubeDeformation`]. `None` for a body that does not exist.
    pub fn cube_deformation(&self, index: usize) -> Option<CubeDeformation> {
        let info = self.bodies.get(index)?;
        let body = self.tissue.body(index)?;
        let touch = body.touch.as_ref()?;
        let x = self.tissue.positions(index);
        let lattice = &touch.lattice;
        let h = lattice.spacing();
        let count = info.stations.count();
        let offset = 0.5 / 3.0_f64.sqrt();
        // Deformation gradient at local point `local` of cube `cube`, and
        // where that point is now.
        let at = |cube: usize, local: &Vector3<f64>| {
            let nodes = &lattice.cells()[cube].nodes;
            let shapes = biomech::tissue::lattice::trilinear_gradients(local);
            let weights = biomech::tissue::lattice::trilinear_weights(local);
            let mut gradient = nalgebra::Matrix3::zeros();
            let mut place = Vector3::zeros();
            for corner in 0..8 {
                gradient += x[nodes[corner]] * (shapes[corner] / h).transpose();
                place += x[nodes[corner]] * weights[corner];
            }
            (gradient, place)
        };
        // Centres of the muscle cubes of each station, reference and now,
        // weighted by the tissue they hold: the muscle's line.
        let mut reference_centre = vec![Vector3::zeros(); count];
        let mut present_centre = vec![Vector3::zeros(); count];
        let mut weight = vec![0.0; count];
        let centre = Vector3::repeat(0.5);
        for (cube, cell) in lattice.cells().iter().enumerate() {
            if info.regions[cube] != Region::Muscle {
                continue;
            }
            let station = info.station_of_cube[cube];
            reference_centre[station] +=
                (lattice.cell_corner(cube) + Vector3::repeat(0.5 * h)) * cell.fill;
            present_centre[station] += at(cube, &centre).1 * cell.fill;
            weight[station] += cell.fill;
        }
        for station in 0..count {
            if weight[station] > 0.0 {
                reference_centre[station] /= weight[station];
                present_centre[station] /= weight[station];
            }
        }
        let axis = |centres: &[Vector3<f64>], station: usize| {
            let filled = |k: usize| weight[k] > 0.0;
            let before = (0..station).rev().find(|&k| filled(k)).unwrap_or(station);
            let after = (station + 1..count).find(|&k| filled(k)).unwrap_or(station);
            (centres[after] - centres[before]).try_normalize(1e-12)
        };
        let mut found = CubeDeformation {
            cubes: lattice.cells().len(),
            inverted: 0,
            near_inverted: 0,
            smallest_volume_ratio: f64::INFINITY,
            distortion: [0.0; 3],
            distorted: 0,
            fibre_angle_reference: 0.0,
            fibre_angle_now: 0.0,
            fibre_angle_spread_now: [0.0; 3],
            tendon_angle_reference: 0.0,
            tendon_angle_now: 0.0,
        };
        let (mut tendon_reference, mut tendon_present) = (0.0, 0.0);
        let mut distortions: Vec<(f64, f64)> = Vec::new();
        let mut angles: Vec<(f64, f64)> = Vec::new();
        let (mut reference_sum, mut present_sum, mut angle_weight) = (0.0, 0.0, 0.0);
        for (cube, cell) in lattice.cells().iter().enumerate() {
            let mut smallest = f64::INFINITY;
            let mut worst = 1.0_f64;
            for point in 0..8 {
                let sign = |axis: usize| {
                    if (point >> axis) & 1 == 1 {
                        offset
                    } else {
                        -offset
                    }
                };
                let local = Vector3::new(0.5 + sign(0), 0.5 + sign(1), 0.5 + sign(2));
                let gradient = at(cube, &local).0;
                let j = gradient.determinant();
                smallest = smallest.min(j);
                if j > 0.0 {
                    // Ratio of the largest to the smallest principal stretch
                    // of the shape change, volume change left out.
                    let squares = (gradient.transpose() * gradient)
                        .symmetric_eigenvalues()
                        .iter()
                        .copied()
                        .collect::<Vec<f64>>();
                    let (low, high) = squares
                        .iter()
                        .fold((f64::INFINITY, 0.0_f64), |(l, u), &s| (l.min(s), u.max(s)));
                    if low > 0.0 {
                        worst = worst.max((high / low).sqrt());
                    }
                } else {
                    worst = f64::INFINITY;
                }
            }
            found.smallest_volume_ratio = found.smallest_volume_ratio.min(smallest);
            if smallest <= 0.0 {
                found.inverted += 1;
            } else if smallest < NEAR_INVERTED {
                found.near_inverted += 1;
            }
            if worst > DISTORTED {
                found.distorted += 1;
            }
            distortions.push((worst, cell.fill));
            if info.regions[cube] != Region::Muscle {
                continue;
            }
            let station = info.station_of_cube[cube];
            let fibre = body.solid.elements()[cube].fibre;
            let (gradient, _) = at(cube, &centre);
            let angle = |direction: Vector3<f64>, along: Option<Vector3<f64>>| {
                let direction = direction.try_normalize(1e-12)?;
                Some(direction.dot(&along?).abs().clamp(0.0, 1.0).acos())
            };
            if let (Some(before), Some(now)) = (
                angle(fibre, axis(&reference_centre, station)),
                angle(gradient * fibre, axis(&present_centre, station)),
            ) {
                reference_sum += before * cell.fill;
                present_sum += now * cell.fill;
                angle_weight += cell.fill;
                angles.push((now, cell.fill));
                let tendon = info.line_directions[cube];
                tendon_reference += angle(fibre, Some(tendon)).unwrap_or(0.0) * cell.fill;
                tendon_present += angle(gradient * fibre, (gradient * tendon).try_normalize(1e-12))
                    .unwrap_or(0.0)
                    * cell.fill;
            }
        }
        found.distortion = weighted_percentiles(&mut distortions, [0.5, 0.99, 1.0]);
        if angle_weight > 0.0 {
            found.fibre_angle_reference = reference_sum / angle_weight;
            found.fibre_angle_now = present_sum / angle_weight;
            found.fibre_angle_spread_now = weighted_percentiles(&mut angles, [0.1, 0.5, 0.9]);
            found.tendon_angle_reference = tendon_reference / angle_weight;
            found.tendon_angle_now = tendon_present / angle_weight;
        }
        Some(found)
    }
}

/// The values of `(value, weight)` pairs below which the given shares of the
/// whole weight lie (a share of 1 gives the largest value); zeros for an
/// empty list. Sorts the list.
fn weighted_percentiles<const N: usize>(list: &mut [(f64, f64)], shares: [f64; N]) -> [f64; N] {
    list.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = list.iter().map(|(_, weight)| weight).sum();
    shares.map(|share| {
        let mut running = 0.0;
        list.iter()
            .find(|(_, weight)| {
                running += weight;
                running >= share * total * (1.0 - 1e-12)
            })
            .or(list.last())
            .map_or(0.0, |(value, _)| *value)
    })
}

/// A cube whose smallest volume ratio at a Gauss point lies below this is
/// counted as nearly inverted by [`TissueArm::cube_deformation`] (a
/// threshold of this report, not of the solver, which fails only at zero).
pub const NEAR_INVERTED: f64 = 0.2;

/// A cube whose largest ratio of principal stretches (volume change left
/// out) at a Gauss point exceeds this is counted as distorted by
/// [`TissueArm::cube_deformation`]: a cube sheared into a rhombus of
/// diagonals two to one or worse (a threshold of this report).
pub const DISTORTED: f64 = 2.0;

/// How the cubes of one body are deformed, and the angle of its fibres to
/// the muscle's line; see [`TissueArm::cube_deformation`]. The muscle's line
/// at a station runs from the centre of the muscle cubes of the station
/// before to that of the station after, weighted by the tissue each holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubeDeformation {
    pub cubes: usize,
    /// Cubes with a Gauss point whose volume ratio is zero or less.
    pub inverted: usize,
    /// Cubes not inverted whose smallest volume ratio at a Gauss point is
    /// below [`NEAR_INVERTED`].
    pub near_inverted: usize,
    /// Smallest volume ratio at any Gauss point of any cube.
    pub smallest_volume_ratio: f64,
    /// The largest ratio of principal stretches (volume change left out)
    /// at a cube's Gauss points: the median, the 99th percentile and the
    /// largest, by the tissue each cube holds; infinite for an inverted cube.
    pub distortion: [f64; 3],
    /// Cubes whose ratio exceeds [`DISTORTED`].
    pub distorted: usize,
    /// Mean angle of the muscle cubes' fibres (at their centres) to the
    /// muscle's line, by the tissue each holds, in the reference shape and
    /// now, in radians.
    pub fibre_angle_reference: f64,
    pub fibre_angle_now: f64,
    /// The tenth, fiftieth and ninetieth percentiles of that angle now.
    pub fibre_angle_spread_now: [f64; 3],
    /// Mean angle of the muscle cubes' fibres to the direction of the field
    /// from origin to insertion in the same cube (which runs along an
    /// internal tendon where there is one, so that this is the pennation
    /// against the tendon as ultrasound measures it), in the reference
    /// shape and now (both directions carried by the cube's deformation),
    /// in radians; zero for a body whose fibres are that field's.
    pub tendon_angle_reference: f64,
    pub tendon_angle_now: f64,
}

impl TissueArm {
    /// Where body `index`'s force goes, station by station, from the node
    /// forces of [`CoupledTissue::node_forces`] for this body: the force its
    /// material carries across each station and the external forces on the
    /// slab of each station. `None` for a body that does not exist or
    /// forces of the wrong size.
    ///
    /// A node belongs to the station of the potential at it
    /// ([`BodyInfo::station_of_node`]); the cut after station `k` separates
    /// the nodes of stations `0..=k` from the rest. The sum of the `solid`
    /// forces over the nodes before the cut is the force the cut elements
    /// carry (every other element's forces cancel within that side), and it
    /// is also the sum of the external forces on those nodes, to the
    /// imbalance left at the free nodes. Each slab is measured along its own
    /// axis: the direction of the force carried across its insertion-side
    /// face (the direction in which the rest of the body pulls on it), or,
    /// where that force vanishes, the direction from the centre of the nodes
    /// of the station before it to that of the station after it.
    pub fn slab_account(&self, index: usize, forces: &NodeForces) -> Option<Vec<SlabForce>> {
        let info = self.bodies.get(index)?;
        let x = self.tissue.positions(index);
        let count = info.stations.count();
        if forces.solid.len() != x.len() || info.station_of_node.len() != x.len() {
            return None;
        }
        let mut centre = vec![Vector3::zeros(); count];
        let mut members = vec![0_usize; count];
        for (position, &station) in x.iter().zip(&info.station_of_node) {
            centre[station] += position;
            members[station] += 1;
        }
        let filled: Vec<usize> = (0..count).filter(|&k| members[k] > 0).collect();
        for &k in &filled {
            centre[k] /= members[k] as f64;
        }
        let mut slabs: Vec<SlabForce> = Vec::with_capacity(filled.len());
        let mut upstream = Vector3::zeros();
        for (place, &station) in filled.iter().enumerate() {
            let before = filled[place.saturating_sub(1)];
            let after = filled[(place + 1).min(filled.len() - 1)];
            let nodes: Vec<usize> = (0..x.len())
                .filter(|&node| info.station_of_node[node] == station)
                .collect();
            let downstream =
                upstream + nodes.iter().map(|&n| forces.solid[n]).sum::<Vector3<f64>>();
            let axis = (-downstream)
                .try_normalize(1e-6)
                .or_else(|| (centre[after] - centre[before]).try_normalize(1e-12))
                .unwrap_or_else(Vector3::zeros);
            let mut slab = SlabForce {
                station,
                axis,
                centre: centre[station],
                carried_before: -upstream.dot(&axis),
                carried_after: 0.0,
                carried_vector: Vector3::zeros(),
                obstacles: vec![0.0; forces.obstacles.len()],
                bodies: 0.0,
                ties: 0.0,
                binding: 0.0,
                residual: 0.0,
                bound_nodes: 0,
            };
            // Forces toward the origin count positive: they add to the
            // tension carried across the slab's insertion-side face.
            let toward_origin = |force: &Vector3<f64>| -force.dot(&axis);
            for node in nodes {
                let solid = forces.solid[node];
                upstream += solid;
                let mut applied = forces.bodies[node] + forces.ties[node];
                for (sum, by_obstacle) in slab.obstacles.iter_mut().zip(&forces.obstacles) {
                    *sum += toward_origin(&by_obstacle[node]);
                    applied += by_obstacle[node];
                }
                slab.bodies += toward_origin(&forces.bodies[node]);
                slab.ties += toward_origin(&forces.ties[node]);
                // What the binding (or, at a free node, nothing) must supply
                // for the node to balance.
                if forces.bound[node] {
                    slab.binding += toward_origin(&(solid - applied));
                    slab.bound_nodes += 1;
                } else {
                    slab.residual += toward_origin(&(solid - applied));
                }
            }
            slab.carried_after = -upstream.dot(&axis);
            slab.carried_vector = -upstream;
            slabs.push(slab);
        }
        Some(slabs)
    }
}

/// The force a body carries across one station and the forces on the slab
/// of that station; see [`TissueArm::slab_account`]. Forces in newtons;
/// those on the slab are measured along its axis, toward the origin
/// positive, so that `carried_after = carried_before + obstacles + bodies +
/// ties + binding + residual`.
#[derive(Clone, Debug, PartialEq)]
pub struct SlabForce {
    pub station: usize,
    /// Unit direction of the muscle at the slab, from origin to insertion.
    pub axis: Vector3<f64>,
    /// Centre of the slab's nodes now, in metres.
    pub centre: Vector3<f64>,
    /// Tension carried across the slab's origin-side and insertion-side
    /// faces, along its axis.
    pub carried_before: f64,
    pub carried_after: f64,
    /// The whole force carried across the insertion-side face: what the
    /// part of the body beyond the cut pulls the part before it with.
    pub carried_vector: Vector3<f64>,
    /// Contact with each obstacle, in the order of the tissue's obstacles.
    pub obstacles: Vec<f64>,
    /// Contact with other bodies.
    pub bodies: f64,
    /// Ties to other bodies.
    pub ties: f64,
    /// What the slab's bound nodes are held with.
    pub binding: f64,
    /// Force left unbalanced at the slab's free nodes (the solver's
    /// tolerance, and the fibres' speed, which these forces leave out).
    pub residual: f64,
    pub bound_nodes: usize,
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
    let assembled = Arm::assemble_as_drawn(line_definition(arm, tissue, &names)?, Tendon::Rigid)?;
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
         insertion) | line: peak force | line: norm. fibre length in the atlas pose | line: \
         fibre span | line: tendon slack | body: length along fibres | body: origin tendon | \
         body: belly | body: insertion tendon | area fraction | κ: belly ÷ optimal fibre length | \
         body: tendon strain at peak force | line: volume ÷ optimal fibre length | body: mean belly \
         area | body: smallest belly area | body: largest area | muscle volume ÷ atlas volume | \
         mean fibre angle to the muscle's line | body: fibre paths through the belly, 10th, 50th, \
         90th percentile by volume |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut fibre_rows = String::new();
    for muscle in &tissue.muscles {
        let body = MuscleBody::build(&assembled, tissue, muscle, &settings)?;
        let (line, facts) = (&body.line, &body.facts);
        if let Some(tendon) = &muscle.internal_tendon {
            let _ = writeln!(
                fibre_rows,
                "| {} | {} | {:.1} | {} | {} | {:.2} | {:.1} | {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, \
                 {:.1} | {:.1} | {:.1}° | `{}` |",
                muscle.name,
                match &tendon.face {
                    InternalTendonFace::Core { width } => format!("core, {:.1} mm", width * 1e3),
                    InternalTendonFace::AwayFromBone { bone } => format!("away from the {bone}"),
                },
                tendon.from_insertion * 1e3,
                facts.internal_tendon_cubes,
                body.regions
                    .cells
                    .iter()
                    .filter(|region| **region == Region::Muscle)
                    .count(),
                facts.internal_tendon_volume * 1e6,
                facts.conduction_ratio,
                facts.path_lengths[0] * 1e3,
                facts.path_lengths[1] * 1e3,
                facts.path_lengths[2] * 1e3,
                facts.optimal_lengths[0] * 1e3,
                facts.optimal_lengths[1] * 1e3,
                facts.optimal_lengths[2] * 1e3,
                line.parameters.optimal_fiber_length * 1e3,
                facts.mean_fibre_angle.to_degrees(),
                tendon.source,
            );
        }
        let _ = writeln!(
            text,
            "| {} | {} | {} | {:.4} | {}, {} | {:.1} | {:.3} | {:.1} | {:.1} | {:.1} | {:.1} | \
             {:.1} | {:.1} | {:.3} | {:.3} | {:.4} | {:.2} | {:.2} | {:.2} | {:.2} | {:.3} | {:.1}° | {:.1}, {:.1}, \
             {:.1} |",
            muscle.name,
            facts.nodes,
            facts.cubes,
            facts.volume_ratio,
            facts.origin_nodes,
            facts.insertion_nodes,
            line.parameters.max_isometric_force,
            line.norm_fibre_length,
            line.fibre_span * 1e3,
            line.parameters.tendon_slack_length * 1e3,
            facts.length * 1e3,
            facts.origin_tendon * 1e3,
            facts.belly * 1e3,
            facts.insertion_tendon * 1e3,
            facts.area_fraction,
            facts.length_gain,
            facts.tendon_strain,
            muscle.volume / line.parameters.optimal_fiber_length * 1e4,
            facts.mean_belly_area * 1e4,
            facts.smallest_belly_area * 1e4,
            facts.largest_area * 1e4,
            facts.muscle_volume / muscle.volume,
            facts.mean_fibre_angle.to_degrees(),
            facts.path_lengths[0] * 1e3,
            facts.path_lengths[1] * 1e3,
            facts.path_lengths[2] * 1e3,
        );
    }
    text.push_str(
        "\nThe belly is where the body is at least a quarter as thick as at its thickest; its \
         fibres carry the line muscle's peak force over each station's cross-section, so every \
         station is as strong as the line muscle, and their normalised length changes by κ per \
         unit of stretch, so that the change of length of each fibre path through the belly is \
         the line muscle's fibres' (`biomech::tissue::belly`). The table's κ is the belly's length \
         along its stations over the optimal fibre length; each muscle cube's own κ is the length \
         of the fibre path through it over the optimal fibre length, and the last column gives \
         the spread of those lengths. The tendons are the rest of the body's length; their \
         strain at the peak force is the line model's 0.049 times the line muscle's tendon \
         length in the atlas pose over the body's tendon length, so that together they lengthen \
         under any force as the line muscle's tendon does. A line muscle whose path runs from the centre of a broad origin \
         can have almost no tendon (the medial head of triceps: 3.8 mm) while its body has a \
         thin end of tendon region: that region is then nearly inextensible, as the line \
         muscle's tendon is. The measured forces are in \
         `crates/biomech_arm/tests/tissue_muscles.rs`.\n",
    );
    if !fibre_rows.is_empty() {
        let _ = write!(
            text,
            "\n### Fibres onto the internal tendons\n\nThe muscles whose `internal_tendon` \
             `tissue-spec.toml` describes (tissue round 10, R10b stage 4): the tendon of \
             insertion runs on into the belly, and the fibres run from where the belly begins \
             onto the first tendon they meet (`biomech::tissue::internal_tendon`); each muscle \
             cube's fibres take the change of length of their own path over the line muscle's \
             optimal length, and their angle to the muscle's line is drawn by the field, not \
             added by the belly law. The field conducts more along the muscle than across it, by the ratio at which \
             the median fibre path through the belly is as long as the line muscle's fibres in \
             the atlas pose (its measured optimal fibre length times its normalised length \
             there): fitted to the measured fibre length, which sets how far along the muscle a \
             fibre runs between origin and tendon (1 where the paths are that long or longer \
             already). The fibre paths in the table above and here are of these fibres; beside \
             them, the optimal lengths the fibres would have were each as long as its path at \
             the line muscle's normalised fibre length in the atlas pose, to set against the \
             measured optimal length (tissue round 10 tried them as the fibres' own; \
             `BodySettings::own_fibre_lengths`). The three heads of triceps keep fibres from \
             origin to insertion (`tissue-spec.toml` says why). Lengths in mm, volumes in \
             cm³.\n\n| muscle | where it lies | reach \
             from the insertion | cubes of the internal tendon | cubes of muscle | the tissue \
             they hold | conduction along ÷ across | fibre paths, 10th, 50th, 90th percentile by \
             volume | path ÷ normalised fibre length, the same | line muscle's optimal fibre length \
             (measured) | mean fibre angle to the muscle's line | source |\n\
             |---|---|---|---|---|---|---|---|---|---|---|---|\n\
             {fibre_rows}"
        );
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_internal_tendons_carry_the_fibres_that_have_ended_by_default() {
        // Tissue round T26: the force of the fibres that have ended, over
        // the tendon's whole cross-section, is the default; the smallest
        // weight stays the solid's.
        let settings = BodySettings::with_spacing(0.008);
        assert_eq!(
            settings.internal_tendon_force,
            InternalTendonForce::Inserted
        );
        assert_eq!(settings.min_fill, DEFAULT_MIN_FILL);
        // Lane F1 kept the sampled fills until the triceps' heads balanced
        // at 120° with the exact ones; lane T30's suite balanced them there
        // (Murray's test passes, 14.3 mm at 120°), so the exact fills are
        // the default.
        assert_eq!(settings.fill, CubeFill::Exact);
    }

    #[test]
    fn the_tendon_tissue_law_carries_the_measured_stress_at_its_measured_strain(
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Tissue round T27: the committed definition's tendon law against
        // the measurements it was fitted to (loren1995, Table 1, five
        // human wrist tendons; tools/research/t27/fit_toe.py): at the mean
        // strain at the muscles' peak force, 2.456 %, the mean stress there,
        // 3.264 MPa, within 10 %, with a slope inside the tendons' measured
        // 438-726 MPa; a linear modulus inside their 541-1021 MPa; and the
        // stiffness the same however much force a station carries.
        let tissue = TissueDefinition::atlas()?;
        let law = TendonTissue::from_constants(&tissue.constants)
            .ok_or("the definition states no tendon law")?
            .law(1.0);
        let (stress, slope) = law.stress_at_strain(0.02456);
        assert!((stress / 3.264e6 - 1.0).abs() < 0.1, "stress {stress}");
        assert!((438e6..=726e6).contains(&slope), "slope {slope}");
        assert!((541e6..=1021e6).contains(&law.modulus));
        assert_eq!(law.stress_at_strain(0.06).1, law.modulus);
        Ok(())
    }
}
