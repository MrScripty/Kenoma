//! A block of skin, fat and muscle on a rigid, bonded bone, built of the
//! solver's own soft-tissue parts (soft-tissue round ST4; R47a section
//! 4.4, stage A): the fat and the muscle as layers of wedges
//! ([`biomech::tissue::prism`]), the skin as a pre-stretched tension-field
//! membrane on the fat's outer face ([`biomech::tissue::skin`]), and the
//! layers held to each other by permanent interfaces
//! ([`biomech::tissue::interface`]) where they slide.
//!
//! x runs across the limb, y along it, z outward from the bone. The probe's
//! face is `2a` across by `2b` along, centred on x = y = 0, with its long
//! axis along the limb (R25b: the image plane runs along the limb).
//!
//! **Sections.**
//! - [`Section::Full`]: the whole block. The skin's fibres lie at an angle
//!   to the limb, so the block has no mirror symmetry (a reflection turns
//!   the fibres the other way); only the full block is exact.
//! - [`Section::PlaneStrain`]: one cell deep in y, every node held in y,
//!   the whole width in x: the section of ST3's strip (R25b's plane-strain
//!   model of the probe), built with the same parts and the same mesh
//!   rules, so that the two differ only by the third dimension.
//!
//! **Fat.** One layer (ST3: its inner face sliding on the muscle by S T1),
//! or two (ST4, R47a 2.4): the superficial fat (SAT) bonded to the skin,
//! sliding by the membranous layer's law on the deep fat (DAT), which is
//! bonded to the muscle's fascia.
//!
//! **Muscle** ([`MuscleModel`]; soft-tissue round ST5, R49a section 4).
//! Either ST4's isotropic neo-Hookean wedges of one shear modulus per
//! sublayer, or the solver's own muscle: bricks with mean dilatation
//! ([`biomech::tissue::element`]) whose ground substance is the
//! transversely isotropic matrix about fibres along the limb
//! ([`biomech::tissue::prony::MatrixShape`], ratio `r` across the fibres),
//! carried by the Prony term ([`biomech::tissue::prony::Viscoelastic`]) at
//! each step's own time step, with the passive fibre law of the arm's
//! bodies ([`biomech::tissue::belly::BellyFibre`]) at the muscle's length in
//! the trials' posture and the tissue's bulk modulus. The muscle may be cut
//! into sublayers through its depth (the biceps over brachialis at the
//! front of the upper arm), each with its own constants.
//!
//! **A limb's section** ([`LimbSection`]; ST5 step 4). In plane strain the
//! same layers can be laid round a section of the limb taken from the
//! volume model, on rays from the core's centroid: the bones' hull held,
//! the deep fascia and the septa as membranes, the table under the far
//! side, the flat probe meeting the curved skin by an active set, and the
//! section settled under its built tensions before the probe touches it
//! ([`Block::settle`]).
//!
//! **ST6** (why the anterior sections found no balance; `reports/
//! soft-tissue-st6.md` section 3):
//! - the ramp to the peak counts its failed steps in a row, not over the
//!   whole ramp, and after a failure lets the next step grow at most
//!   twofold (ST5 stopped after five failures in all, and aimed the step
//!   after a failure straight at the peak again);
//! - every reading checks, on the probe's centre line, that the
//!   superficial fat's bottom has not passed below the deep fat's top
//!   ([`Compliance::crossed`]); a reading with more than
//!   [`LAYERS_CROSSED`] is a fault, not counted;
//! - `ST6_CONTACT=present` (a sensitivity, not the default) puts the probe's
//!   contact where the nodes are now (its face and its side walls) and
//!   reads the layers where the probe's centre line now crosses them.
//!   ST5's contact (the default) holds the nodes built under the face
//!   wherever they slide.
//!
//! **ST7** (the fat's layers under large slide; MULTIS's probe face;
//! `reports/soft-tissue-st7.md`):
//! - the sliding interfaces' closest points are searched inside the energy
//!   ([`Pairing::InEnergy`], `ST7_PAIRING`), with the solver's stiffness at
//!   the faceted surface's folds (`SharedInterface`'s feature block): ST4–ST6
//!   held planes renewed once a balance, which drifted a millimetre from
//!   the surface under the anterior sections' slide and let points go;
//! - each sliding pair is guarded the other way by frictionless contact
//!   beyond [`LAYER_GUARD`] (`ST7_SIDES`), and the layers' crossing is read
//!   across the whole block, both ways ([`Block::crossed_anywhere`]);
//! - the probe's face may be MULTIS's own ([`ProbeProfile`], plane strain):
//!   a lens with edges rounded over several millimetres, not a flat face
//!   with square edges.
//!
//! Each cell of a face is cut into four triangles about a centre node (as
//! ST3's strip), so that the mesh is symmetric about each cell's middle, or
//! (with the solver's muscle, whose bricks need the cells whole) into two.
//! Spacing is `fine` near the probe's edges and ends and grows by
//! [`GROWTH`] away from them, out to the block's edge; inside the probe's
//! face along the limb it may coarsen to `along`.

#![allow(dead_code)]

use biomech::muscle::curves::{ForceVelocity, PassiveForceLength};
use biomech::tissue::belly::BellyArchitecture;
use biomech::tissue::contact::ContactPoint;
use biomech::tissue::embedded_sheet::{EmbeddedSheet, EmbeddedSheetLaw, Family};
use biomech::tissue::fallback::{Continuation, FallbackOptions};
use biomech::tissue::interface::{
    InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface, Tangential,
};
use biomech::tissue::membrane_body::{free_sheet, FreeTriangle};
use biomech::tissue::mesh_contact::SamplePoint;
use biomech::tissue::near_balance::NearBalanceOptions;
use biomech::tissue::newton::{
    minimise_with, Factorisation, LinearSolver, PathOptions, ShiftMetric,
};
use biomech::tissue::prism::{layer_between, PrismLayer, FAT_BULK_RATIO};
use biomech::tissue::prony::{
    advance, BodyLaw, BodyState, BodyStep, BranchStrain, MatrixLaw, MatrixShape, PronySeries,
    Viscoelastic, ViscoelasticBody,
};
use biomech::tissue::skin::{SkinLaw, SkinSheet, SkinTriangle};
use biomech::tissue::solid::{Curvature, Element, Material, NewtonOptions, Solid};
use biomech::tissue::system::System;
use nalgebra::Vector3;

/// Half the width of the table's contact under a limb's section, metres
/// (judged).
pub const TABLE_HALF_WIDTH: f64 = 10e-3;

/// The probe's force: normal, and tangential along x and y, newtons.
pub type ProbeForce = (f64, f64, f64);

/// A balance under the probe: its force, each face node's push on it and
/// each wall node's (along x, along z) ([`Block::load_with`]).
pub type Loaded = (ProbeForce, Vec<f64>, Vec<(f64, f64)>);

/// A limb's section (ST6): the largest share of the probe's force a node
/// held on its face may pull with, and the farthest a held node may lie
/// beyond the face's edge or a free one inside the face above it, metres,
/// for a contact set that cycles to be taken (the state of the cycle with
/// the least of them). Judged: a ten-thousandth of the probe's force, and
/// a twentieth of the finest spacing at the default 0.5 mm, against
/// readings of millimetres; each such acceptance is counted and its
/// worst violation reported.
pub const CONTACT_PULL_SHARE: f64 = 1e-4;
pub const CONTACT_GAP: f64 = 25e-6;

/// The most a sliding interface's held plane may lie from the surface's
/// true closest point at an accepted balance, metres (ST7; judged: a
/// quarter of [`LAYERS_CROSSED`], a twentieth of the finest spacing at the
/// default 0.5 mm). A point over a fold of the faceted surface can trade
/// one face's plane for the next's at every renewal (measured: 10–25 μm at
/// the anterior forearm's section), so the bound is not set at the
/// penalty's microns.
pub const PAIRING_DRIFT: f64 = 25e-6;

/// The most solves a balance may take for its sliding interfaces' pairing
/// to settle (ST7; judged).
pub const PAIRING_ROUNDS: usize = 8;

/// How far a node of the lower face of a sliding pair may pass up through
/// the upper face before the guard of the reverse pass pushes it back,
/// metres (ST7; judged: half [`LAYERS_CROSSED`], above the faceted faces'
/// own sag as they slide, `h²/8R`, 1–30 μm for cells of 0.5–3 mm on the
/// limb's 40 mm radius).
pub const LAYER_GUARD: f64 = 50e-6;

/// How the sliding interfaces' points find their closest point on the
/// surface they slide on (ST7; `ST7_PAIRING`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pairing {
    /// ST4–ST6 (`fixed`): held planes, renewed once between two solves
    /// (`ST4_SOLVES`), the second solve read whatever it slid.
    Fixed,
    /// `settled`: held planes, renewed and solved again until each point's
    /// held plane is within [`PAIRING_DRIFT`] of the surface.
    Settled,
    /// `energy`: the closest point searched in every evaluation of the
    /// energy ([`SharedInterface::held`] `None`): one potential, the
    /// surface's own shape seen by every Newton step.
    InEnergy,
}

/// The pairing `ST7_PAIRING` names.
pub fn pairing() -> Pairing {
    match std::env::var("ST7_PAIRING").as_deref() {
        Ok("fixed") => Pairing::Fixed,
        Ok("settled") => Pairing::Settled,
        _ => Pairing::InEnergy,
    }
}

/// The growth of the spacing away from the probe.
pub const GROWTH: f64 = 1.3;

/// Which part of the block is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// The whole block.
    Full,
    /// One cell deep along the limb, held there.
    PlaneStrain,
}

/// How the skin's far edges are held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinEdges {
    /// Held at the block's edge, as every layer is (ST3).
    Held,
    /// Free to draw in, pulled outward by a dead load equal to the skin's
    /// pre-tension (R47a 4.4's second bracket).
    DeadLoad,
}

/// One sublayer of the muscle, from the fat down: its share of the
/// muscle's thickness and its constants.
#[derive(Clone, Debug, PartialEq)]
pub struct MuscleLayer {
    pub name: String,
    pub share: f64,
    /// The wedges' shear modulus, or the solver's along-fibre one (μ_L),
    /// pascals.
    pub shear: f64,
    /// The solver's cross-fibre over along-fibre ratio `r` (1 for wedges).
    pub transverse_ratio: f64,
    /// The solver's fibres' normalised length in the block's built shape
    /// (the muscle's relaxed length in the trials' posture).
    pub norm_length: f64,
}

impl MuscleLayer {
    /// One isotropic layer of shear modulus `shear` (ST4's wedges).
    pub fn whole(shear: f64) -> Vec<Self> {
        vec![Self {
            name: "muscle".into(),
            share: 1.0,
            shear,
            transverse_ratio: 1.0,
            norm_length: 1.0,
        }]
    }
}

/// How the solver's matrix answers in time ([`MuscleModel::Solver`]).
#[derive(Clone, Debug, PartialEq)]
pub enum MatrixRate {
    /// A Prony series per unit of μ_L (R14c's, `matrix=prony`), run over the
    /// steps' own time steps: the balances up to the preload are taken
    /// without a step (fully relaxed, the probe settled), and the ramp from
    /// the preload to the peak lasts `ramp` seconds, the trial's own, with
    /// the time proportional to the force above the preload (judged: the
    /// operator's hand raises the force steadily).
    Prony { series: PronySeries, ramp: f64 },
    /// Elastic, μ_L times this factor (R49a's stand-in for the ramp's
    /// secant modulus, 0.249).
    Elastic(f64),
}

/// The muscle's law under the probe.
#[derive(Clone, Debug, PartialEq)]
pub enum MuscleModel {
    /// ST4's: neo-Hookean wedges, bulk [`FAT_BULK_RATIO`] times each
    /// sublayer's shear modulus.
    Wedges,
    /// The solver's muscle ([`self`], Muscle).
    Solver {
        /// Bulk modulus, pascals (the tissue's, 1.0e8).
        bulk: f64,
        rate: MatrixRate,
        /// The passive fibre curve and the fibres' peak stress `F₀/A`
        /// (pascals), or no fibres.
        fibres: Option<(PassiveForceLength, f64)>,
    },
}

/// One ray of a limb's section ([`LimbSection`]): its angle from the
/// probe's direction (radians, toward +x) and its radii from the section's
/// centre, metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbRay {
    pub angle: f64,
    /// The core's edge: bone, or the interosseous membrane between the
    /// forearm's bones (held).
    pub core: f64,
    /// The deep fascia (the muscle's outer face).
    pub fascia: f64,
    /// The fat's outer face (the skin's inner face).
    pub fat: f64,
    /// The fascia lies on bone here and is bound to it (the ulna's
    /// subcutaneous border): the muscle's nodes on this ray are held.
    pub bound: bool,
    /// On the limb's front (for the fascia's law).
    pub front: bool,
}

/// The deep fascia of a limb's section: its law on the front and the back,
/// its fibre families about the limb's axis, and the resting pressure it is
/// built stretched round the limb to hold, pascals (as the arm's sleeve,
/// `biomech_arm::tissue_fascia`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbFascia {
    pub front: EmbeddedSheetLaw,
    pub back: EmbeddedSheetLaw,
    pub families: [Family; 2],
    pub pressure: f64,
}

/// A section across the limb (soft-tissue round ST5, step 4; R49a section
/// 4): the block's layers laid round the limb on rays from a centre, from
/// the volume model's geometry, in place of a flat block on a flat bone.
/// The probe's ray is angle 0, along +z; the block's flat heights are the
/// probe ray's (core at 0, fascia at `muscle`, fat's face at `muscle + fat`
/// above the core), and every other ray takes the same fractions of its own
/// layers. The section is closed round the limb: no edges.
#[derive(Clone, Debug, PartialEq)]
pub struct LimbSection {
    pub rays: Vec<LimbRay>,
    pub fascia: Option<LimbFascia>,
    /// The intermuscular septa: a membrane from the core to the fascia on
    /// the rays where the core reaches furthest either way across the
    /// limb (as the arm's septa run from the humerus's most medial and
    /// lateral points, `biomech_arm::tissue_fascia`), with their law, or
    /// none. Without them the incompressible muscle flows round the bone
    /// from one side of the limb to the other, which the septa and the
    /// fascia's attachments stop.
    pub septa: Option<(EmbeddedSheetLaw, [Family; 2])>,
    /// The table under the far side: the skin held there (ST5; `false`, a
    /// sensitivity of ST8, leaves the section held by its core alone).
    pub table: bool,
}

/// What the block is made of; lengths in metres, moduli in pascals.
#[derive(Clone, Debug)]
pub struct BlockSpec {
    pub muscle: f64,
    pub fat: f64,
    /// The skin's thickness as measured (built), metres; 0 for no skin.
    pub skin: f64,
    /// The superficial fat's share of the fat, when the fat is two layers.
    pub superficial_share: Option<f64>,
    /// The muscle's sublayers, from the fat down (their shares sum to 1).
    pub muscle_layers: Vec<MuscleLayer>,
    pub muscle_model: MuscleModel,
    /// The superficial (or only) fat's shear modulus.
    pub fat_shear: f64,
    /// The deep fat's shear modulus (two layers only).
    pub deep_fat_shear: f64,
    pub skin_law: SkinLaw,
    /// The skin's fibres' angle to y (the limb's axis), radians.
    pub fibre_angle: f64,
    /// The skin's pre-stretch along and across its fibres.
    pub prestretch: (f64, f64),
    /// How the (deep) fat's inner face is held to the muscle.
    pub fat_on_muscle: InterfaceLaw,
    /// How the superficial fat is held to the deep (two layers only).
    pub membranous: InterfaceLaw,
    /// Half the probe's width across the limb (x) and half its length
    /// along it (y).
    pub half_width: f64,
    pub half_length: f64,
    /// Finest spacing, near the probe's edges and ends.
    pub fine: f64,
    /// Spacing along the limb inside the probe's face, away from its ends.
    pub along: f64,
    /// Wedges per metre through the fat.
    pub fat_per_metre: f64,
    /// The muscle's top cell (at the fat) and the growth of its cells
    /// toward the bone.
    pub muscle_top_cell: f64,
    pub muscle_growth: f64,
    /// The block's half extent across, beyond the probe, in bulk
    /// thicknesses (and in multiples of the probe's half-width), and its
    /// half extent along beyond the probe's end in bulk thicknesses.
    pub across_extent: (f64, f64),
    pub along_extent: f64,
    pub section: Section,
    pub skin_edges: SkinEdges,
    /// Each cell cut into four triangles about a centre node (ST3's strip),
    /// or into two along diagonals alternating cell by cell.
    pub crossed: bool,
    /// The probe's edge radius, metres: 0 holds the face's nodes flat (a
    /// sharp-edged flat probe, ST3); above 0 the probe is a rigid, flat,
    /// frictionless body with rounded edges pressed on the skin by a penalty
    /// contact (R47a 4.4: about 1 mm, judged).
    pub edge_radius: f64,
    /// The probe's face as MULTIS's probe meshes give it (ST7,
    /// [`ProbeProfile`]): a rigid, frictionless, convex face pressed on the
    /// skin by a penalty contact, in place of the flat face (plane strain
    /// only). `None`: the flat face (or `edge_radius`'s rounded one).
    pub profile: Option<ProbeProfile>,
    /// The profiled probe free across the limb (ST8): `Some(share)` lets the
    /// probe translate across the limb (never turn: as MULTIS's own models
    /// moved it, `doherty2022`), its side force held at `share` of its
    /// normal force above the preload (0: the hand pushes along the probe's
    /// axis only); `None` holds it on the probe's ray (ST7).
    pub free_across: Option<f64>,
    /// A section of the limb in place of the flat block (plane strain).
    pub limb: Option<LimbSection>,
    /// The depth below the fascia to which the muscle's thinning is read
    /// (the trial's measured muscle, where its deep boundary is not the
    /// block's core); `None`: the whole muscle.
    pub muscle_readout: Option<f64>,
}

/// Node positions along one axis, from 0 outward: `fine` within `band` of
/// `edge` on both sides, growing by [`GROWTH`] toward 0 up to `inside`
/// (never past it) and away from the edge out to `extent`.
pub fn axis(edge: f64, extent: f64, fine: f64, inside: f64) -> Vec<f64> {
    let band = (2e-3_f64).max(4.0 * fine);
    let mut points = vec![edge];
    // Inward from the edge.
    let mut p = edge;
    let mut h = fine;
    let mut walked = 0.0;
    while p > 1e-12 {
        if walked >= band - 1e-12 {
            h = (h * GROWTH).min(inside.max(fine));
        }
        let next = p - h;
        p = if next < 0.5 * h { 0.0 } else { next };
        walked += h;
        points.push(p);
    }
    // Outward from the edge.
    let mut p = edge;
    let mut h = fine;
    let mut walked = 0.0;
    while p < extent - 1e-12 {
        if walked >= band - 1e-12 {
            h *= GROWTH;
        }
        p = (p + h).min(extent);
        walked += h;
        points.push(p);
    }
    points.sort_by(f64::total_cmp);
    points.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    points
}

/// The whole axis about 0 from its half.
fn mirrored(half: &[f64]) -> Vec<f64> {
    half.iter()
        .rev()
        .filter(|v| **v > 0.0)
        .map(|v| -v)
        .chain(half.iter().copied())
        .collect()
}

/// One layer's faces: the node numbers of each face, from inner to outer.
struct Faces {
    ids: Vec<Vec<usize>>,
}

/// A built block.
pub struct Block {
    pub spec: BlockSpec,
    pub x: Vec<Vector3<f64>>,
    pub built: Vec<Vector3<f64>>,
    /// The muscle's wedges, one layer per sublayer ([`MuscleModel::Wedges`];
    /// empty for the solver's muscle).
    pub muscle: Vec<PrismLayer>,
    /// The block's nodes as one solid: no elements, or the solver's muscle
    /// bricks.
    pub solid: Solid,
    /// The solver's muscle's Prony laws and their state.
    pub bricks: Option<BrickMuscle>,
    /// The next balance's time step, seconds (`None`: a balance without a
    /// step, the branches relaxed), and the shape the step starts from.
    pub time_step: Option<f64>,
    pub step_start: Vec<Vector3<f64>>,
    /// The fat's layers: the only one, or the deep then the superficial.
    pub fat: Vec<PrismLayer>,
    pub skin: Option<SkinSheet>,
    /// The deep fascia of a limb's section, one sheet per law.
    pub sheets: Vec<EmbeddedSheet>,
    /// The built height of the probe ray's core (0 for the flat block).
    pub base: f64,
    pub interfaces: Vec<SharedInterface>,
    /// Each sliding pair taken the other way round, as a monitor of the
    /// layers' crossing (never in the energy; ST7).
    pub monitors: Vec<SharedInterface>,
    pub held: Vec<[bool; 3]>,
    /// Constant loads (the skin's dead load at its free edges).
    pub loads: Vec<Vector3<f64>>,
    /// The top face's nodes with their built (x, y).
    pub top: Vec<(usize, f64, f64)>,
    /// The area each top node stands for, square metres (same order).
    pub top_areas: Vec<f64>,
    /// On the line x = y = 0: the muscle's top node, the (deep) fat's
    /// bottom node, the superficial fat's bottom and the deep fat's top
    /// (two layers; otherwise both the fat's bottom), and the top node.
    pub centre: Centre,
    /// The boundaries' rows through the centre nodes (a limb's section).
    pub centre_rows: CentreRows,
    /// The fat's nodes on the line x = y = 0, from its inner face to its
    /// outer, by layer.
    pub fat_column: Vec<usize>,
    /// The built height of the top face.
    pub surface: f64,
    /// Nodes per face, faces, and the counts of wedges.
    pub per_face: usize,
    pub faces: usize,
    /// The direct solver's analysis, kept from one balance to the next.
    pub factorisation: Factorisation,
    /// The interfaces' pairings the kept analysis was made with: a pairing
    /// changed by a renewal or by a restore changes the stiffness's
    /// pattern, which the direct solver's reuse test does not always see
    /// (its block counts can stay the same), so the analysis is redone.
    pub analysed_with: Option<Vec<SharedInterface>>,
    /// Newton iterations and balances so far (the solver's cost by counts).
    pub iterations: usize,
    pub balances: usize,
    /// A limb's section: the contact sets taken from a cycle (ST6) and the
    /// worst of their violations, (the pull's share of the probe's force,
    /// the gap in metres).
    pub contact_cycles: usize,
    pub contact_worst: (f64, f64),
    /// A limb's section: the nodes on the probe's side walls at the last
    /// balance, with the wall's x (ST6), and the largest push the walls
    /// took across the limb, as a share of the probe's normal force.
    pub wall_nodes: Vec<(usize, f64)>,
    pub wall_share: f64,
    /// The most solves any balance took for its pairing to settle (ST7).
    pub pairing_rounds: usize,
    /// The profiled probe's place across the limb (ST8): a node of its own,
    /// held along the limb and in depth, whose x is the probe's offset; free
    /// across only when the spec frees the probe and it bears on the skin
    /// ([`Self::probe_engaged`]).
    pub probe_node: Option<usize>,
    pub probe_engaged: bool,
}

/// The solver's muscle: one Prony law per sublayer on the block's solid
/// (each law's reference modulus is zero outside its sublayer), the
/// branches' state after the last accepted balance, and the steps of the
/// balance being found.
pub struct BrickMuscle {
    pub laws: Vec<BodyLaw>,
    pub states: Vec<BodyState>,
    steps: Vec<BodyStep>,
}

/// Nodes on the probe's centre line.
#[derive(Clone, Copy, Debug)]
pub struct Centre {
    pub muscle_top: usize,
    pub muscle_bottom: usize,
    pub fat_bottom: usize,
    pub deep_top: usize,
    pub superficial_bottom: usize,
    pub top: usize,
}

/// The rows of nodes across the block (x, at y = 0) on which the centre
/// nodes lie, in the order of [`Centre`]'s fields: a limb's section reads
/// each layer's boundary where the probe's centre line now crosses it
/// (ST6).
#[derive(Clone, Debug, Default)]
pub struct CentreRows {
    pub rows: [Vec<usize>; 6],
}

/// A sliding interface against the surface it lies on (ST7,
/// [`Block::interface_health`]): the solver's own monitor since ST8
/// ([`SharedInterface::health`]).
pub use biomech::tissue::interface::InterfaceHealth;

/// Thicknesses on the centre line, metres.
#[derive(Clone, Copy, Debug, Default)]
pub struct Column {
    pub muscle: f64,
    pub fat: f64,
    pub deep: f64,
    pub superficial: f64,
    /// How far the superficial fat's bottom lies below the deep fat's top
    /// where the probe's centre line (x = 0) crosses them now, metres (0
    /// with one fat layer; ST6): the membranous layer's sides passing
    /// through each other; since ST7 also the deepest crossing of either
    /// face of a sliding pair anywhere ([`Block::crossed_anywhere`]).
    pub crossed: f64,
}

impl Block {
    pub fn build(spec: &BlockSpec) -> Result<Self, String> {
        let bulk = spec.muscle + spec.fat + spec.skin;
        let across = (spec.across_extent.1 * spec.half_width + spec.across_extent.0 * bulk)
            .max(spec.half_width + 4.0 * bulk.min(10e-3));
        let limb = spec.limb.as_ref();
        if spec.profile.is_some() && spec.section != Section::PlaneStrain {
            return Err("the probe's profile is a face across the limb (plane strain only)".into());
        }
        if limb.is_some() && (spec.crossed || spec.skin_edges == SkinEdges::DeadLoad) {
            return Err("a limb's section has whole cells and held skin".into());
        }
        let xs: Vec<f64> = match limb {
            Some(section) => section.rays.iter().map(|r| r.angle).collect(),
            None => mirrored(&axis(spec.half_width, across, spec.fine, spec.fine)),
        };
        let ys = match spec.section {
            Section::Full => mirrored(&axis(
                spec.half_length,
                spec.half_length + spec.along_extent * bulk,
                spec.fine,
                spec.along,
            )),
            Section::PlaneStrain => vec![0.0, spec.fine],
        };
        let (nx, ny) = (xs.len(), ys.len());
        let ix0 = xs.iter().position(|v| v.abs() < 1e-15).ok_or("no x = 0")?;
        let iy0 = ys.iter().position(|v| v.abs() < 1e-15).ok_or("no y = 0")?;
        let crossed = spec.crossed;
        let per_face = nx * ny + if crossed { (nx - 1) * (ny - 1) } else { 0 };
        // A node's place: flat, or on its ray at the probe ray's fraction
        // of its layer.
        let place = |i: usize, x: f64, y: f64, z: f64| -> Vector3<f64> {
            match limb {
                None => Vector3::new(x, y, z),
                Some(section) => {
                    let ray = &section.rays[i];
                    let r = if z <= spec.muscle {
                        ray.core + (z / spec.muscle) * (ray.fascia - ray.core)
                    } else {
                        ray.fascia + ((z - spec.muscle) / spec.fat) * (ray.fat - ray.fascia)
                    };
                    Vector3::new(r * ray.angle.sin(), y, r * ray.angle.cos())
                }
            }
        };
        let face_points = |z: f64| -> Vec<Vector3<f64>> {
            let mut points = Vec::with_capacity(per_face);
            for &y in &ys {
                for (i, &x) in xs.iter().enumerate() {
                    points.push(place(i, x, y, z));
                }
            }
            if crossed {
                for j in 0..ny - 1 {
                    for i in 0..nx - 1 {
                        points.push(Vector3::new(
                            0.5 * (xs[i] + xs[i + 1]),
                            0.5 * (ys[j] + ys[j + 1]),
                            z,
                        ));
                    }
                }
            }
            points
        };
        // Cells across: open, or closed round a limb's section.
        let across_cells: Vec<(usize, usize)> = match limb {
            Some(_) => (0..nx).map(|i| (i, (i + 1) % nx)).collect(),
            None => (0..nx - 1).map(|i| (i, i + 1)).collect(),
        };
        let mut triangles = Vec::with_capacity(4 * across_cells.len() * (ny - 1));
        for j in 0..ny - 1 {
            for &(i, i1) in &across_cells {
                let a = j * nx + i;
                let b = j * nx + i1;
                let c = b + nx;
                let d = a + nx;
                if crossed {
                    let m = nx * ny + j * (nx - 1) + i;
                    triangles.extend([[a, b, m], [b, c, m], [c, d, m], [d, a, m]]);
                } else if (i + j) % 2 == 0 {
                    // Diagonals alternating cell by cell, so that the mesh
                    // leans neither way overall.
                    triangles.extend([[a, b, c], [a, c, d]]);
                } else {
                    triangles.extend([[a, b, d], [b, c, d]]);
                }
            }
        }
        let centre_vertex = iy0 * nx + ix0;

        // Face heights.
        let mut muscle_z = vec![spec.muscle];
        let mut h = spec.muscle_top_cell.min(spec.muscle);
        while *muscle_z.last().unwrap_or(&0.0) > 1e-12 {
            let last = *muscle_z.last().unwrap_or(&0.0);
            let next = last - h;
            muscle_z.push(if next < 0.5 * h { 0.0 } else { next });
            h *= spec.muscle_growth;
        }
        muscle_z.reverse();
        // The sublayers' boundaries, each a face: the nearest graded face
        // is moved onto it (or one is added where none is near).
        let mut boundaries = Vec::new();
        let mut from_top = 0.0;
        for layer in spec
            .muscle_layers
            .iter()
            .take(spec.muscle_layers.len().saturating_sub(1))
        {
            from_top += layer.share;
            boundaries.push(spec.muscle * (1.0 - from_top));
        }
        // The depth the muscle's thinning is read to, when not the whole
        // muscle: a face there too.
        let readout = spec
            .muscle_readout
            .map(|depth| spec.muscle - depth.min(spec.muscle));
        for &z in boundaries.iter().chain(readout.iter()) {
            let nearest = (1..muscle_z.len() - 1)
                .min_by(|&a, &b| (muscle_z[a] - z).abs().total_cmp(&(muscle_z[b] - z).abs()));
            match nearest {
                Some(k) if (muscle_z[k] - z).abs() < 0.4 * (muscle_z[k + 1] - muscle_z[k - 1]) => {
                    muscle_z[k] = z;
                }
                _ => {
                    muscle_z.push(z);
                    muscle_z.sort_by(f64::total_cmp);
                }
            }
        }
        // Which sublayer a cell between faces `k` and `k + 1` lies in.
        let sublayer_of = |k: usize| -> usize {
            let mid = 0.5 * (muscle_z[k] + muscle_z[k + 1]);
            boundaries.iter().filter(|&&z| mid < z).count()
        };
        let solver = matches!(spec.muscle_model, MuscleModel::Solver { .. });
        if solver && spec.crossed {
            return Err("the solver's muscle needs whole cells (crossed off)".into());
        }
        let uniform = |from: f64, thickness: f64| -> Vec<f64> {
            let n = ((thickness * spec.fat_per_metre).ceil() as usize).max(1);
            (0..=n)
                .map(|k| from + thickness * k as f64 / n as f64)
                .collect()
        };
        let (deep_z, superficial_z) = match spec.superficial_share {
            Some(share) => {
                let deep = spec.fat * (1.0 - share);
                (
                    uniform(spec.muscle, deep),
                    Some(uniform(spec.muscle + deep, spec.fat * share)),
                )
            }
            None => (uniform(spec.muscle, spec.fat), None),
        };

        let mut x: Vec<Vector3<f64>> = Vec::new();
        let new_face = |x: &mut Vec<Vector3<f64>>, z: f64| -> Vec<usize> {
            let start = x.len();
            x.extend(face_points(z));
            (start..start + per_face).collect()
        };
        let layer_faces =
            |x: &mut Vec<Vector3<f64>>, heights: &[f64], first: Option<Vec<usize>>| {
                let mut faces = Vec::new();
                for (k, &z) in heights.iter().enumerate() {
                    if k == 0 {
                        if let Some(ids) = &first {
                            faces.push(ids.clone());
                            continue;
                        }
                    }
                    faces.push(new_face(x, z));
                }
                Faces { ids: faces }
            };
        let muscle_faces = layer_faces(&mut x, &muscle_z, None);
        let muscle_top = muscle_faces.ids.last().cloned().unwrap_or_default();
        let deep_bonded = matches!(spec.fat_on_muscle, InterfaceLaw::Bonded);
        let deep_faces = layer_faces(&mut x, &deep_z, deep_bonded.then(|| muscle_top.clone()));
        let deep_top = deep_faces.ids.last().cloned().unwrap_or_default();
        let superficial_faces = superficial_z.as_ref().map(|heights| {
            let bonded = matches!(spec.membranous, InterfaceLaw::Bonded);
            layer_faces(&mut x, heights, bonded.then(|| deep_top.clone()))
        });
        let top = superficial_faces
            .as_ref()
            .and_then(|f| f.ids.last().cloned())
            .unwrap_or_else(|| deep_top.clone());

        let wedges_of = |faces: &Faces| -> Vec<[usize; 6]> {
            let mut wedges = Vec::new();
            for pair in faces.ids.windows(2) {
                let (w, extra) = layer_between(&triangles, &pair[0], &pair[1], &[], &[], 1, 0);
                debug_assert!(extra.is_empty());
                wedges.extend(w);
            }
            wedges
        };
        let layer = |faces: &Faces, shear: f64, name: &str| -> Result<PrismLayer, String> {
            PrismLayer::new(&x, wedges_of(faces), shear, shear * FAT_BULK_RATIO)
                .map_err(|(i, e)| format!("{name} wedge {i}: {e}"))
        };
        let mut muscle = Vec::new();
        let mut elements = Vec::new();
        let mut materials = Vec::new();
        match &spec.muscle_model {
            MuscleModel::Wedges => {
                for (index, sub) in spec.muscle_layers.iter().enumerate() {
                    let ids: Vec<Vec<usize>> = (0..muscle_faces.ids.len() - 1)
                        .filter(|&k| sublayer_of(k) == index)
                        .flat_map(|k| [k, k + 1])
                        .collect::<std::collections::BTreeSet<_>>()
                        .into_iter()
                        .map(|k| muscle_faces.ids[k].clone())
                        .collect();
                    muscle.push(layer(&Faces { ids }, sub.shear, &sub.name)?);
                }
            }
            MuscleModel::Solver { bulk, fibres, .. } => {
                for sub in &spec.muscle_layers {
                    let fibre_law = match fibres {
                        Some((passive, peak_stress)) => {
                            let law = BellyArchitecture {
                                peak_force: *peak_stress,
                                // Fibres the belly's length (pennation 0, as
                                // the arm's fibre field with its own lengths).
                                optimal_fibre_length: 1.0 / sub.norm_length,
                                pennation_at_optimal: 0.0,
                                reference_norm_length: sub.norm_length,
                                belly_length: 1.0,
                                passive: *passive,
                                max_shortening_velocity: 10.0,
                                force_velocity: ForceVelocity::DE_GROOTE_2016,
                            }
                            .fibre(1.0)
                            .map_err(|e| format!("{}: {e}", sub.name))?;
                            Some(Box::new(law) as Box<_>)
                        }
                        None => None,
                    };
                    materials.push(Material {
                        shear_modulus: sub.shear,
                        bulk_modulus: *bulk,
                        fibre_law,
                    });
                }
                for k in 0..muscle_faces.ids.len() - 1 {
                    let (lower, upper) = (&muscle_faces.ids[k], &muscle_faces.ids[k + 1]);
                    for j in 0..ny - 1 {
                        for &(i, i1) in &across_cells {
                            let (a, b) = (j * nx + i, j * nx + i1);
                            let corners = [a, b, a + nx, b + nx];
                            let mut nodes = [0; 8];
                            for (c, &v) in corners.iter().enumerate() {
                                nodes[c] = lower[v];
                                nodes[c + 4] = upper[v];
                            }
                            elements.push(Element {
                                nodes,
                                material: sublayer_of(k),
                                fibre: Vector3::y(),
                                activation_group: 0,
                                fill: 1.0,
                            });
                        }
                    }
                }
            }
        }
        let mut fat = Vec::new();
        match &superficial_faces {
            Some(sup) => {
                fat.push(layer(&deep_faces, spec.deep_fat_shear, "deep fat")?);
                fat.push(layer(sup, spec.fat_shear, "superficial fat")?);
            }
            None => fat.push(layer(&deep_faces, spec.fat_shear, "fat")?),
        }
        // The direction across the limb at a point: x, or round a limb's
        // section.
        let round = |p: &Vector3<f64>| -> Vector3<f64> {
            match limb {
                None => Vector3::x(),
                Some(_) => Vector3::new(p.z, 0.0, -p.x)
                    .try_normalize(1e-15)
                    .unwrap_or_else(Vector3::x),
            }
        };
        let skin = (spec.skin > 0.0).then(|| {
            let triangles = triangles
                .iter()
                .filter_map(|t| {
                    let nodes = t.map(|v| top[v]);
                    let centre = (x[nodes[0]] + x[nodes[1]] + x[nodes[2]]) / 3.0;
                    let fibre = round(&centre) * spec.fibre_angle.sin()
                        + Vector3::y() * spec.fibre_angle.cos();
                    SkinTriangle::new(
                        nodes.map(|n| x[n]),
                        nodes,
                        &fibre,
                        spec.prestretch,
                        spec.skin,
                    )
                })
                .collect();
            SkinSheet {
                law: spec.skin_law,
                triangles,
            }
        });

        // Each node's share of its face's area, from the face's built place.
        let areas_of = |ids: &[usize], x: &[Vector3<f64>]| -> Vec<f64> {
            let mut areas = vec![0.0; per_face];
            for t in &triangles {
                let p = t.map(|v| x[ids[v]]);
                let area = 0.5 * (p[1] - p[0]).cross(&(p[2] - p[0])).norm();
                for &v in t {
                    areas[v] += area / 3.0;
                }
            }
            areas
        };
        // Interfaces: samples on the upper face's nodes, the patch the lower
        // face's triangles.
        let interface = |upper: &[usize],
                         lower: &[usize],
                         law: InterfaceLaw,
                         stiffness: f64,
                         x: &[Vector3<f64>],
                         turned: bool| {
            let areas = areas_of(upper, x);
            let samples: Vec<SamplePoint> = upper
                .iter()
                .zip(&areas)
                .map(|(&n, &area)| SamplePoint {
                    nodes: vec![(n, 1.0)],
                    area,
                })
                .collect();
            let patch = InterfacePatch {
                vertices: lower
                    .iter()
                    .map(|&n| ContactPoint {
                        nodes: [n; 8],
                        weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                        area: 0.0,
                    })
                    .collect(),
                // Turned (the reverse pass): the upper face's triangles
                // looking down at the lower face's nodes.
                triangles: triangles
                    .iter()
                    .map(|t| {
                        let t = t.map(|v| v as u32);
                        if turned {
                            [t[0], t[2], t[1]]
                        } else {
                            t
                        }
                    })
                    .collect(),
                closed: false,
            };
            let mut interface = SharedInterface::pair(
                &samples,
                patch,
                x,
                InterfaceSettings {
                    law,
                    stiffness,
                    // `ST6_REACH` (m): a sensitivity of the pairing's
                    // reach (ST6).
                    reach: std::env::var("ST6_REACH")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1e-3),
                },
            )
            .map_err(|e| format!("{e}"))?;
            interface.renew(x).map_err(|e| format!("{e}"))?;
            if pairing() == Pairing::InEnergy && !matches!(law, InterfaceLaw::Bonded) {
                // The closest point searched in every evaluation, however
                // far (ST7): the tied normal never lets a point go.
                interface.held = None;
                interface.folds = true;
                interface.settings.reach = f64::INFINITY;
            }
            Ok::<_, String>(interface)
        };
        let mut interfaces = Vec::new();
        let mut monitors = Vec::new();
        // A penalty a thousand times the fat's stiffness over its
        // thickness: the normal gap under the probe stays microns (ST3).
        let penalty = 1e3 * spec.fat_shear / spec.fat.max(1e-4);
        // Each sliding pair is guarded both ways (ST7): the upper face's
        // nodes are held on the lower face's triangles by the pair's law,
        // and the lower face's nodes are kept from passing up through the
        // upper face's triangles by frictionless contact (`Touching`: it
        // acts only on a node that has crossed, so it adds no tie). One way
        // only, a fold of the lower face passed up between the upper face's
        // nodes under the square-edged probe (1.16 mm at the anterior
        // forearm's section; ST7 section 2). A second tied normal
        // (`ST7_SIDES=tied`) reads within 2–7 % of the guard on the
        // sections; `ST7_SIDES=one` keeps ST4–ST6's one way, which crosses
        // by 0.7–1.5 mm there. Both are sensitivities.
        let sides = std::env::var("ST7_SIDES").unwrap_or_default();
        let reverse = match sides.as_str() {
            "one" => None,
            "tied" => Some(InterfaceLaw::Sliding(Tangential::Free)),
            _ => Some(InterfaceLaw::Touching),
        };
        let mut slide = |upper: &[usize], lower: &[usize], law: InterfaceLaw| {
            interfaces.push(interface(upper, lower, law, penalty, &x, false)?);
            if let (Some(guard), InterfaceLaw::Sliding(_)) = (reverse, law) {
                let mut turned = interface(lower, upper, guard, penalty, &x, true)?;
                if guard == InterfaceLaw::Touching {
                    // Free until a node is [`LAYER_GUARD`] through: the
                    // faceted faces' own mismatch as they slide is left
                    // alone.
                    for point in &mut turned.points {
                        point.rest_gap = -LAYER_GUARD;
                    }
                }
                interfaces.push(turned);
            }
            // The reverse pass as a monitor only (never in the energy): the
            // lower face's nodes against the upper face, however far, for
            // [`Block::crossed_anywhere`].
            if matches!(law, InterfaceLaw::Sliding(_)) {
                let mut monitor =
                    interface(lower, upper, InterfaceLaw::Touching, penalty, &x, true)?;
                monitor.held = None;
                monitor.settings.reach = f64::INFINITY;
                monitors.push(monitor);
            }
            Ok::<_, String>(())
        };
        if !deep_bonded {
            slide(&deep_faces.ids[0], &muscle_top, spec.fat_on_muscle)?;
        }
        if let Some(sup) = &superficial_faces {
            if !matches!(spec.membranous, InterfaceLaw::Bonded) {
                slide(&sup.ids[0], &deep_top, spec.membranous)?;
            }
        }

        // The deep fascia on a limb's section: a membrane on the muscle's
        // outer face, built stretched round the limb so that it holds the
        // resting pressure by Laplace's law (as the arm's sleeve).
        let mut sheets = Vec::new();
        if let Some(fascia) = limb.and_then(|section| section.fascia.map(|f| (section, f))) {
            let (section, fascia) = fascia;
            let perimeter: f64 = (0..nx)
                .map(|i| {
                    let (a, b) = (&section.rays[i], &section.rays[(i + 1) % nx]);
                    let pa = Vector3::new(a.fascia * a.angle.sin(), 0.0, a.fascia * a.angle.cos());
                    let pb = Vector3::new(b.fascia * b.angle.sin(), 0.0, b.fascia * b.angle.cos());
                    (pb - pa).norm()
                })
                .sum();
            let radius = perimeter / (2.0 * std::f64::consts::PI);
            for front in [true, false] {
                let law = if front { fascia.front } else { fascia.back };
                // Its stiffness round the hoop, held along the axis
                // (`tissue_fascia::hoop_stiffness`).
                let fibres: f64 = fascia
                    .families
                    .iter()
                    .map(|(angle, share)| share * angle.sin().powi(4))
                    .sum();
                let hoop = law.thickness * (8.0 * law.matrix_c1 + law.fibre_modulus * fibres);
                let stretch = 1.0 + fascia.pressure * radius / hoop;
                let free: Vec<FreeTriangle> = triangles
                    .iter()
                    .filter(|t| {
                        let i = t[0] % nx;
                        section.rays[i].front == front
                    })
                    .map(|t| {
                        let nodes = t.map(|v| muscle_top[v]);
                        let centre = (x[nodes[0]] + x[nodes[1]] + x[nodes[2]]) / 3.0;
                        FreeTriangle {
                            nodes,
                            fibre: Vector3::y(),
                            families: fascia.families,
                            prestretch: Some((round(&centre), stretch)),
                        }
                    })
                    .collect();
                let (sheet, dropped) = free_sheet(&x, &free, law);
                if dropped > 0 {
                    return Err(format!("{dropped} fascia triangles left out"));
                }
                sheets.push(sheet);
            }
        }
        if let Some((law, families)) = limb.and_then(|section| section.septa) {
            let section = limb.ok_or("no section")?;
            // The rays where the core reaches furthest either way across.
            let across = |i: &usize| section.rays[*i].core * section.rays[*i].angle.sin();
            let rays = [
                (0..nx).max_by(|a, b| across(a).total_cmp(&across(b))),
                (0..nx).min_by(|a, b| across(a).total_cmp(&across(b))),
            ];
            let mut free = Vec::new();
            for i in rays.into_iter().flatten() {
                for pair in muscle_faces.ids.windows(2) {
                    for j in 0..ny - 1 {
                        let (a, b) = (j * nx + i, (j + 1) * nx + i);
                        let corners = [pair[0][a], pair[0][b], pair[1][b], pair[1][a]];
                        for nodes in [
                            [corners[0], corners[1], corners[2]],
                            [corners[0], corners[2], corners[3]],
                        ] {
                            free.push(FreeTriangle {
                                nodes,
                                fibre: Vector3::y(),
                                families,
                                prestretch: None,
                            });
                        }
                    }
                }
            }
            let (sheet, dropped) = free_sheet(&x, &free, law);
            if dropped > 0 {
                return Err(format!("{dropped} septum triangles left out"));
            }
            sheets.push(sheet);
        }

        // The profiled probe's place across the limb (ST8): a node of its
        // own, at the probe's axis.
        if spec.free_across.is_some() && spec.profile.is_none() {
            return Err("only the profiled probe can be free across the limb".into());
        }
        let probe_node = spec.profile.is_some().then(|| {
            x.push(Vector3::zeros());
            x.len() - 1
        });

        // Holds: the bone face whole; the block's edges in their normal;
        // plane strain in y throughout; on a limb's section, the muscle on
        // the rays where the fascia is bound to bone.
        let x_edge = xs.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let y_edge = ys.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let mut held = vec![[false; 3]; x.len()];
        for &n in &muscle_faces.ids[0] {
            held[n] = [true; 3];
        }
        if let Some(section) = limb {
            for face in &muscle_faces.ids {
                for (v, &n) in face.iter().enumerate() {
                    if section.rays[v % nx].bound {
                        held[n] = [true; 3];
                    }
                }
            }
            // The table: the limb lies on the side opposite the probe
            // (supine for the front, prone for the back), so the skin there
            // is held, 10 mm either side of the far point (judged). It also
            // stops the layers that slide on each other turning round the
            // limb, which nothing else in a closed section does.
            for (v, &n) in top.iter().enumerate() {
                let ray = &section.rays[v % nx];
                if section.table
                    && ray.angle.abs() > std::f64::consts::PI - TABLE_HALF_WIDTH / ray.fat
                {
                    held[n] = [true; 3];
                }
            }
        }
        if let Some(p) = probe_node {
            // Free across only once engaged ([`Self::load_with`]).
            held[p] = [true; 3];
        }
        for (n, p) in x.iter().enumerate() {
            if limb.is_none() && (p.x.abs() - x_edge).abs() < 1e-12 {
                held[n][0] = true;
            }
            if spec.section == Section::PlaneStrain || (p.y.abs() - y_edge).abs() < 1e-12 {
                held[n][1] = true;
            }
        }
        let mut loads = vec![Vector3::zeros(); x.len()];
        if spec.skin_edges == SkinEdges::DeadLoad {
            if let Some(sheet) = &skin {
                let solid =
                    Solid::new(x.clone(), Vec::new(), Vec::new()).map_err(|e| format!("{e}"))?;
                let mut system = System::new();
                system.add_body(&solid, &[], None);
                let term = sheet.term(0);
                system.add_term(&term);
                let evaluation = system
                    .evaluate(&x, None, Curvature::Exact)
                    .map_err(|e| format!("{e}"))?;
                for &n in &top {
                    let p = x[n];
                    let on_x = (p.x.abs() - x_edge).abs() < 1e-12;
                    let on_y = spec.section == Section::Full && (p.y.abs() - y_edge).abs() < 1e-12;
                    if on_x || on_y {
                        // Balance the skin's pull at its built shape.
                        let g = evaluation.gradient[n];
                        if on_x {
                            held[n][0] = false;
                            loads[n].x = g.x;
                        }
                        if on_y {
                            held[n][1] = false;
                            loads[n].y = g.y;
                        }
                        if spec.section == Section::Full {
                            if !on_x {
                                loads[n].x = g.x;
                            }
                            if !on_y {
                                loads[n].y = g.y;
                            }
                        }
                    }
                }
            }
        }
        let top_list = top.iter().map(|&n| (n, x[n].x, x[n].y)).collect();
        let superficial_bottom = superficial_faces
            .as_ref()
            .map_or(deep_faces.ids[0][centre_vertex], |f| {
                f.ids[0][centre_vertex]
            });
        let deep_top_node = deep_top[centre_vertex];
        let mut fat_column: Vec<usize> = deep_faces.ids.iter().map(|f| f[centre_vertex]).collect();
        if let Some(sup) = &superficial_faces {
            fat_column.extend(sup.ids.iter().map(|f| f[centre_vertex]));
            fat_column.dedup();
        }
        let faces = muscle_faces.ids.len()
            + deep_faces.ids.len()
            + superficial_faces.as_ref().map_or(0, |f| f.ids.len());
        // The probe's ray's fat face (the flat block's top, or a limb's
        // section's apex) and its core.
        // (the highest point under the probe's face: on a curved section
        // the first it meets).
        let surface = top
            .iter()
            .map(|&n| x[n])
            .filter(|p| p.x.abs() <= spec.half_width + 1e-12 && p.z > 0.0)
            .fold(x[top[centre_vertex]].z, |m, p| m.max(p.z));
        let base = x[muscle_faces.ids[0][centre_vertex]].z;
        let top_areas = areas_of(&top, &x);
        let brick_materials = materials.len();
        let mut solid = Solid::new(x.clone(), elements, materials).map_err(|e| format!("{e}"))?;
        let bricks = match &spec.muscle_model {
            MuscleModel::Wedges => None,
            MuscleModel::Solver { rate, .. } => {
                let series = match rate {
                    MatrixRate::Prony { series, .. } => series.clone(),
                    MatrixRate::Elastic(scale) => PronySeries {
                        equilibrium: *scale,
                        terms: Vec::new(),
                    },
                };
                let count = solid.elements().len();
                let laws: Vec<BodyLaw> = spec
                    .muscle_layers
                    .iter()
                    .enumerate()
                    .map(|(index, sub)| BodyLaw {
                        matrix: Some(MatrixLaw {
                            series: series.clone(),
                            shape: MatrixShape {
                                transverse_ratio: sub.transverse_ratio,
                            },
                            branches: BranchStrain::Green,
                        }),
                        matrix_reference: solid
                            .elements()
                            .iter()
                            .map(|e| if e.material == index { sub.shear } else { 0.0 })
                            .collect(),
                        fibre: None,
                        fibre_modulus: vec![0.0; count],
                    })
                    .collect();
                if laws.iter().any(|law| !law.valid(count)) {
                    return Err("the muscle's Prony laws are not well formed".into());
                }
                // The matrix law carries the ground substance (as
                // `CoupledTissue::set_viscoelastic` does): the bricks' own
                // shape-changing energy is taken off; the bulk and the
                // fibres stay.
                for material in 0..brick_materials {
                    solid.set_shear_modulus(material, 0.0);
                }
                Some(BrickMuscle {
                    states: laws.iter().map(BodyState::relaxed).collect(),
                    laws,
                    steps: Vec::new(),
                })
            }
        };
        Ok(Self {
            spec: spec.clone(),
            built: x.clone(),
            step_start: x.clone(),
            x,
            muscle,
            solid,
            bricks,
            time_step: None,
            fat,
            skin,
            interfaces,
            monitors,
            held,
            loads,
            top: top_list,
            top_areas,
            base,
            sheets,
            centre_rows: {
                let row = |face: &[usize]| -> Vec<usize> {
                    (0..nx).map(|i| face[iy0 * nx + i]).collect()
                };
                let k = readout.map_or(0, |z| {
                    (0..muscle_z.len())
                        .min_by(|&a, &b| {
                            (muscle_z[a] - z).abs().total_cmp(&(muscle_z[b] - z).abs())
                        })
                        .unwrap_or(0)
                });
                CentreRows {
                    rows: [
                        row(&muscle_top),
                        row(&muscle_faces.ids[k]),
                        row(&deep_faces.ids[0]),
                        row(&deep_top),
                        row(superficial_faces
                            .as_ref()
                            .map_or(&deep_faces.ids[0], |f| &f.ids[0])),
                        row(&top),
                    ],
                }
            },
            centre: Centre {
                muscle_top: muscle_top[centre_vertex],
                muscle_bottom: {
                    let k = readout.map_or(0, |z| {
                        (0..muscle_z.len())
                            .min_by(|&a, &b| {
                                (muscle_z[a] - z).abs().total_cmp(&(muscle_z[b] - z).abs())
                            })
                            .unwrap_or(0)
                    });
                    muscle_faces.ids[k][centre_vertex]
                },
                fat_bottom: deep_faces.ids[0][centre_vertex],
                deep_top: deep_top_node,
                superficial_bottom,
                top: top[centre_vertex],
            },
            fat_column,
            surface,
            per_face,
            faces,
            factorisation: Factorisation::default(),
            analysed_with: None,
            iterations: 0,
            balances: 0,
            contact_cycles: 0,
            contact_worst: (0.0, 0.0),
            wall_nodes: Vec::new(),
            wall_share: 0.0,
            pairing_rounds: 0,
            probe_node,
            probe_engaged: false,
        })
    }

    /// The solver's muscle's branches carried to the end of the balance just
    /// accepted (from [`Self::step_start`] to the present shape).
    pub fn commit_muscle(&mut self) -> Result<(), String> {
        let Some(bricks) = self.bricks.as_mut() else {
            return Ok(());
        };
        if bricks.steps.len() != bricks.laws.len() {
            return Err("no step to commit".into());
        }
        for ((law, state), step) in bricks
            .laws
            .iter()
            .zip(&mut bricks.states)
            .zip(&bricks.steps)
        {
            *state = advance(law, state, step, &self.solid, &self.step_start, &self.x)
                .map_err(|e| format!("{e}"))?;
        }
        Ok(())
    }

    /// A limb's section settled before the probe touches it: the skin's and
    /// the fascia's built tensions squeeze the closed section, which finds
    /// its balance with the muscle relaxed (a balance without a step: the
    /// arm at rest long before the trial). The probe's surface is then the
    /// settled section's highest point under its face, and the readings are
    /// taken from there.
    pub fn settle(&mut self, options: &NewtonOptions) -> Result<(), String> {
        self.step_start.clone_from(&self.x);
        self.time_step = None;
        self.load_with(&[], &[], 0.0, None, options)?;
        self.commit_muscle()?;
        let (a, x) = (self.spec.half_width, &self.x);
        self.surface = self
            .top
            .iter()
            .filter(|(n, bx, _)| bx.abs() <= a + 1e-12 && self.built[*n].z > 0.0)
            .map(|(n, _, _)| x[*n].z)
            .fold(f64::NEG_INFINITY, f64::max);
        Ok(())
    }

    /// The ramp's length when the muscle runs at the trial's own rate.
    pub fn ramp(&self) -> Option<f64> {
        match &self.spec.muscle_model {
            MuscleModel::Solver {
                rate: MatrixRate::Prony { ramp, .. },
                ..
            } => Some(*ramp),
            _ => None,
        }
    }

    /// Nodes in the block.
    pub fn node_count(&self) -> usize {
        self.x.len()
    }

    /// The layers' thicknesses on the centre line: at the nodes built there
    /// (ST5's readout), or, under MULTIS's probe's face (ST7) or on a limb's
    /// section with `ST6_CONTACT=present`,
    /// where the probe's centre line (x = 0, on the probe's side) now
    /// crosses each boundary, as the trials' images were read on the
    /// probe's centre line whatever slid under it. Either way the layers'
    /// crossing ([`Column::crossed`]) is read on the centre line.
    pub fn column(&self) -> Column {
        // Each boundary's height where the probe's centre line now crosses
        // it (the highest crossing: the probe's side of a closed section).
        // The probe's centre line: x = 0, or the probe's offset when it is
        // free across the limb (ST8).
        let u = self.probe_offset();
        let height = |row: &[usize]| -> f64 {
            let n = row.len();
            let pairs = if self.spec.limb.is_some() { n } else { n - 1 };
            (0..pairs)
                .filter_map(|i| {
                    let (p, q) = (self.x[row[i]], self.x[row[(i + 1) % n]]);
                    let (px, qx) = (p.x - u, q.x - u);
                    if (px <= 0.0) == (qx <= 0.0) || (px - qx).abs() < 1e-15 {
                        return None;
                    }
                    let t = px / (px - qx);
                    Some(p.z + t * (q.z - p.z))
                })
                .fold(f64::NEG_INFINITY, f64::max)
        };
        let [muscle_top, muscle_bottom, fat_bottom, deep_top, superficial_bottom, top] =
            self.centre_rows.rows.each_ref().map(|r| height(r));
        let c = self.centre;
        let two_layers = c.superficial_bottom != c.fat_bottom;
        let crossed = if two_layers {
            (deep_top - superficial_bottom).max(0.0)
        } else {
            0.0
        }
        // And anywhere across the block, both ways round (ST7).
        .max(self.crossed_anywhere());
        if std::env::var("ST6_COLUMN").is_ok() {
            eprintln!(
                "  column at x = 0 (mm): muscle {:.3}–{:.3}, fat {:.3}, deep top {:.3}, superficial bottom {:.3}, top {:.3}; the centre nodes now at x {:.3} / {:.3} / {:.3} / {:.3} mm",
                muscle_bottom * 1e3,
                muscle_top * 1e3,
                fat_bottom * 1e3,
                deep_top * 1e3,
                superficial_bottom * 1e3,
                top * 1e3,
                self.x[c.muscle_top].x * 1e3,
                self.x[c.fat_bottom].x * 1e3,
                self.x[c.superficial_bottom].x * 1e3,
                self.x[c.top].x * 1e3,
            );
        }
        // MULTIS's probe's face (ST7) is frictionless and curved: the
        // skin slides under it, and the trials' images were read on the
        // probe's centre line, so the layers are read where it crosses them.
        if (self.spec.limb.is_some() && present_contact()) || self.spec.profile.is_some() {
            return Column {
                muscle: muscle_top - muscle_bottom,
                fat: top - fat_bottom,
                deep: deep_top - fat_bottom,
                superficial: top - superficial_bottom,
                crossed,
            };
        }
        let z = |n: usize| self.x[n].z;
        Column {
            muscle: z(c.muscle_top) - z(c.muscle_bottom),
            fat: z(c.top) - z(c.fat_bottom),
            deep: z(c.deep_top) - z(c.fat_bottom),
            superficial: z(c.top) - z(c.superficial_bottom),
            crossed,
        }
    }

    /// The probe's nodes: the top face's within its face.
    pub fn probe_nodes(&self) -> Vec<usize> {
        let (a, b) = (self.spec.half_width, self.spec.half_length);
        self.top
            .iter()
            .filter(|(n, x, y)| {
                x.abs() <= a + 1e-12
                    && (self.spec.section == Section::PlaneStrain || y.abs() <= b + 1e-12)
                    // A limb's section: the probe's side only.
                    && (self.spec.limb.is_none() || self.built[*n].z > 0.0)
            })
            .map(|&(n, _, _)| n)
            .collect()
    }

    /// The rounded probe's contact at face height `level`: the top nodes
    /// within reach of its face.
    pub fn contact(&self, level: f64) -> ProbeContact {
        let (a, b, r) = (
            self.spec.half_width,
            self.spec.half_length,
            self.spec.edge_radius,
        );
        let plane = self.spec.section == Section::PlaneStrain;
        let nodes = match &self.spec.profile {
            // The profiled face reaches across the whole head: every top
            // node on the probe's side.
            Some(_) => self
                .top
                .iter()
                .zip(&self.top_areas)
                .filter(|((n, _, _), _)| self.spec.limb.is_none() || self.built[*n].z > 0.0)
                .map(|((n, _, _), area)| (*n, *area))
                .collect(),
            None => self
                .top
                .iter()
                .zip(&self.top_areas)
                .filter(|((_, x, y), _)| {
                    x.abs() <= a + self.spec.fine && (plane || y.abs() <= b + self.spec.fine)
                })
                .map(|((n, _, _), area)| (*n, *area))
                .collect(),
        };
        ProbeContact {
            nodes,
            level,
            probe: self.probe_node,
            shape: match self.spec.profile {
                Some(profile) => ProbeShape::Profile(profile),
                None => ProbeShape::Rounded {
                    inner: (a - r, if plane { f64::INFINITY } else { b - r }),
                    radius: r,
                },
            },
            // A thousand times the fat's stiffness over the finest spacing:
            // the skin enters the probe by microns.
            stiffness: 1e3
                * self
                    .spec
                    .muscle_layers
                    .iter()
                    .fold(self.spec.fat_shear, |m, l| m.max(l.shear))
                / self.spec.fine,
        }
    }

    /// Each sliding interface's state against the surface it lies on, read
    /// by a closest-point search without the pairing's reach (ST7): how far
    /// its held pairing has drifted from the true one.
    pub fn interface_health(&self) -> Vec<InterfaceHealth> {
        self.health_of(&self.interfaces)
    }

    /// How far the layers of each sliding pair have passed through each
    /// other anywhere across the block, metres (ST7): the deepest node of
    /// either face below the other face, by the true closest point. ST6's
    /// check read only the probe's centre line.
    pub fn crossed_anywhere(&self) -> f64 {
        let forward: Vec<SharedInterface> = self
            .interfaces
            .iter()
            .filter(|i| matches!(i.settings.law, InterfaceLaw::Sliding(_)))
            .cloned()
            .collect();
        self.health_of(&forward)
            .iter()
            .chain(self.health_of(&self.monitors).iter())
            .map(|h| -h.deepest)
            .fold(0.0, f64::max)
    }

    fn health_of(&self, interfaces: &[SharedInterface]) -> Vec<InterfaceHealth> {
        interfaces
            .iter()
            .map(|interface| interface.health(&self.x).unwrap_or_default())
            .collect()
    }

    /// The probe's face area (the whole probe's; a plane-strain section
    /// stands for its whole length).
    pub fn probe_area(&self) -> f64 {
        4.0 * self.spec.half_width * self.spec.half_length
    }

    /// Solves with the probe's nodes held at `push` below the built surface
    /// (frictionless: free in-plane), and, when `slide` is given, also held
    /// moved by it from their built place (stuck, as R25b's sheet or a
    /// tilted probe). Returns the probe's force (normal, and tangential
    /// along x and y), in newtons, of the whole probe.
    pub fn load(
        &mut self,
        push: f64,
        slide: Option<Vector3<f64>>,
        options: &NewtonOptions,
    ) -> Result<(f64, f64, f64), String> {
        let rounded =
            (self.spec.edge_radius > 0.0 || self.spec.profile.is_some()) && slide.is_none();
        if rounded {
            return Ok(self.load_with(&[], &[], push, slide, options)?.0);
        }
        let candidates = self.probe_nodes();
        if self.spec.limb.is_none() || slide.is_some() {
            return Ok(self.load_with(&candidates, &[], push, slide, options)?.0);
        }
        if !present_contact() {
            return self.load_built(&candidates, push, slide, options);
        }
        // A curved surface (a section of the limb): the probe, a rigid
        // frictionless body 2a wide with a flat face and square edges,
        // holds the nodes that reach it and lets go of those that would
        // pull on it (an active set). ST5 held every node built under the
        // face at the face's level wherever it slid; the skin slides under a
        // frictionless face by millimetres on an uneven section, so it held
        // nodes up to twice the face's half-width out, and the set cycled.
        // Since ST6 the contact is where the nodes are:
        // - a node of the probe's side inside the probe (|x| < a, above the
        //   face) is put back on the nearer of its face (held at the face's
        //   level, free across) and its side wall (held at the wall's x, free
        //   up and down): the skin that wraps the edge and bulges up beside
        //   the probe rests on the wall;
        // - a node on the face is let go when it pulls on the probe or slides
        //   past the edge; one on a wall when it pulls away from it or slips
        //   below the face's level.
        let level = self.surface - push;
        let a = self.spec.half_width;
        let side: Vec<usize> = self
            .top
            .iter()
            .map(|(n, _, _)| *n)
            .filter(|&n| self.built[n].z > 0.0)
            .collect();
        let mut walls: Vec<(usize, f64)> = self.wall_nodes.clone();
        let mut face: Vec<usize> = side
            .iter()
            .copied()
            .filter(|&n| {
                !walls.iter().any(|w| w.0 == n)
                    && self.x[n].x.abs() <= a
                    && self.x[n].z >= level - 1e-12
            })
            .collect();
        face.sort_unstable();
        let start = (self.x.clone(), self.interfaces.clone());
        let verbose = std::env::var("ST4_VERBOSE").is_ok();
        // Each set tried, with its violation (the pull's share, the gap).
        type State = (Vec<usize>, Vec<(usize, f64)>);
        let mut tried: Vec<(State, (f64, f64))> = Vec::new();
        for _ in 0..16 {
            let (forces, reactions, wall_reactions) =
                self.load_with(&face, &walls, push, slide, options)?;
            let total: f64 = reactions.iter().map(|r| r.max(0.0)).sum::<f64>().max(1e-12);
            let mut pull: f64 = 0.0;
            let mut gap: f64 = 0.0;
            let mut across: f64 = 0.0;
            let mut next_face: Vec<usize> = Vec::new();
            let mut next_walls: Vec<(usize, f64)> = Vec::new();
            for (&n, &r) in face.iter().zip(&reactions) {
                pull = pull.max(-r / total);
                gap = gap.max(self.x[n].x.abs() - a);
                if r >= 0.0 && self.x[n].x.abs() <= a + 1e-9 {
                    next_face.push(n);
                }
            }
            for (&(n, wall), &(rx, _)) in walls.iter().zip(&wall_reactions) {
                // Its push on the probe toward the probe's inside (positive
                // when it presses on the wall).
                let inward = -rx * wall.signum();
                pull = pull.max(-inward / total);
                gap = gap.max(level - self.x[n].z);
                across += rx;
                if inward >= 0.0 && self.x[n].z >= level - 1e-9 {
                    next_walls.push((n, wall));
                }
            }
            for &n in &side {
                let held_now = face.contains(&n) || walls.iter().any(|w| w.0 == n);
                let p = self.x[n];
                let (into_face, into_wall) = (p.z - level, a - p.x.abs());
                if held_now || into_face <= 1e-9 || into_wall <= 1e-9 {
                    continue;
                }
                gap = gap.max(into_face.min(into_wall));
                if into_wall < into_face {
                    next_walls.push((n, a.copysign(p.x)));
                } else {
                    next_face.push(n);
                }
            }
            next_face.sort_unstable();
            next_walls.sort_by_key(|w| w.0);
            if verbose {
                eprintln!(
                    "  contact: {} on the face, {} on its walls (across {:.1e} of the force); pull {:.1e}, gap {:.1e} m; next {} and {}",
                    face.len(),
                    walls.len(),
                    across / total,
                    pull.max(0.0),
                    gap.max(0.0),
                    next_face.len(),
                    next_walls.len()
                );
            }
            if next_face == face && next_walls == walls {
                self.wall_nodes = walls;
                self.wall_share = self.wall_share.max((across / total).abs());
                return Ok(forces);
            }
            tried.push(((face.clone(), walls.clone()), (pull.max(0.0), gap.max(0.0))));
            let next = (next_face, next_walls);
            if let Some(first) = tried.iter().position(|(state, _)| *state == next) {
                // A cycle: the state in it with the least violation, if
                // within the bounds (counted and reported), solved again.
                let ((set, set_walls), worst) = tried[first..]
                    .iter()
                    .min_by(|p, q| {
                        let score =
                            |v: &(f64, f64)| (v.0 / CONTACT_PULL_SHARE).max(v.1 / CONTACT_GAP);
                        score(&p.1).total_cmp(&score(&q.1))
                    })
                    .cloned()
                    .ok_or("an empty cycle")?;
                if worst.0 > CONTACT_PULL_SHARE || worst.1 > CONTACT_GAP {
                    return Err(format!(
                        "the probe's contact cycles at push {push}: least violation pull {:.1e}, gap {:.1e} m",
                        worst.0, worst.1
                    ));
                }
                (self.x, self.interfaces) = start.clone();
                let (forces, _, _) = self.load_with(&set, &set_walls, push, slide, options)?;
                self.wall_nodes = set_walls;
                self.contact_cycles += 1;
                self.contact_worst = (
                    self.contact_worst.0.max(worst.0),
                    self.contact_worst.1.max(worst.1),
                );
                if verbose {
                    eprintln!(
                        "  contact: cycle of {} sets, taken with pull {:.1e}, gap {:.1e} m",
                        tried.len() - first,
                        worst.0,
                        worst.1
                    );
                }
                return Ok(forces);
            }
            (face, walls) = next;
            (self.x, self.interfaces) = start.clone();
        }
        Err(format!("the probe's contact did not settle at push {push}"))
    }

    /// ST5's contact on a limb's section (the default): the probe's flat
    /// face holds the nodes built under it (`candidates`) that reach it,
    /// wherever they have slid, and lets go of those that would pull on it
    /// (an active set, frictionless).
    fn load_built(
        &mut self,
        candidates: &[usize],
        push: f64,
        slide: Option<Vector3<f64>>,
        options: &NewtonOptions,
    ) -> Result<ProbeForce, String> {
        let level = self.surface - push;
        let mut active: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|&n| self.x[n].z >= level - 1e-12)
            .collect();
        let start = (self.x.clone(), self.interfaces.clone());
        for _ in 0..12 {
            let (forces, reactions, _) = self.load_with(&active, &[], push, slide, options)?;
            let mut next: Vec<usize> = active
                .iter()
                .zip(&reactions)
                .filter(|(_, r)| **r >= 0.0)
                .map(|(n, _)| *n)
                .collect();
            for &n in candidates {
                if !next.contains(&n) && !active.contains(&n) && self.x[n].z > level + 1e-9 {
                    next.push(n);
                }
            }
            next.sort_unstable();
            let mut sorted = active.clone();
            sorted.sort_unstable();
            if std::env::var("ST4_VERBOSE").is_ok() {
                let widest = active
                    .iter()
                    .map(|&n| self.x[n].x.abs())
                    .fold(0.0, f64::max);
                eprintln!(
                    "  contact (built): {} held, the widest now at {:.2} mm against the face's edge at {:.2}; next {}",
                    active.len(),
                    widest * 1e3,
                    self.spec.half_width * 1e3,
                    next.len()
                );
            }
            if next == sorted {
                return Ok(forces);
            }
            active = next;
            (self.x, self.interfaces) = start.clone();
        }
        Err(format!("the probe's contact did not settle at push {push}"))
    }

    /// [`Self::load`] with the probe holding the nodes `probe` on its face
    /// and the nodes `walls` on its side walls (held at the wall's x, free
    /// along z: a limb's section, ST6); also returns each face node's push
    /// on the probe (its normal reaction, newtons, of the solved part) and
    /// each wall node's (along x, along z).
    fn load_with(
        &mut self,
        probe: &[usize],
        walls: &[(usize, f64)],
        push: f64,
        slide: Option<Vector3<f64>>,
        options: &NewtonOptions,
    ) -> Result<Loaded, String> {
        let level = self.surface - push;
        let rounded =
            (self.spec.edge_radius > 0.0 || self.spec.profile.is_some()) && slide.is_none();
        let contact = rounded.then(|| self.contact(level));
        if std::env::var("ST4_VERBOSE").is_ok() {
            let moved = self
                .x
                .iter()
                .zip(&self.built)
                .map(|(a, b)| (a - b).norm())
                .fold(0.0, f64::max);
            eprintln!(
                "  load at push {:.4} mm: {} probe nodes, largest move so far {:.3} mm",
                push * 1e3,
                probe.len(),
                moved * 1e3
            );
        }
        let mut held = self.held.clone();
        if let (Some(p), Some(_)) = (self.probe_node, self.spec.free_across) {
            // The probe free across the limb once it bears on the skin (ST8):
            // before, nothing holds its node across.
            // Nor while no node is inside its face at the first guess: the
            // probe's node would have no stiffness across.
            let touching = contact.as_ref().is_some_and(|c| c.touching(&self.x) >= 3);
            held[p][0] = !(self.probe_engaged && touching);
        }
        for &n in probe {
            held[n][2] = true;
            if slide.is_some() {
                held[n][0] = true;
                held[n][1] = true;
            }
        }
        for &n in probe {
            self.x[n].z = level;
            if let Some(s) = slide {
                self.x[n].x = self.built[n].x + s.x;
                self.x[n].y = self.built[n].y + s.y;
            }
        }
        for &(n, wall) in walls {
            held[n][0] = true;
            self.x[n].x = wall;
        }
        // The solver's muscle's step from the shape the balance starts from.
        let steps: Vec<BodyStep> = match &self.bricks {
            Some(bricks) => bricks
                .laws
                .iter()
                .zip(&bricks.states)
                .map(|(law, state)| {
                    BodyStep::begin(law, state, &self.solid, &self.step_start, self.time_step)
                })
                .collect::<Result<_, _>>()
                .map_err(|e| format!("{e}"))?,
            None => Vec::new(),
        };
        let solid = &self.solid;
        // The sliding faces' pairing (ST7, [`Pairing`]). By default the closest
        // points are searched inside the energy: one solve. With held planes
        // (`ST7_PAIRING=settled`), solve, pair again and solve again until every
        // point is paired and its held plane within [`PAIRING_DRIFT`] of the
        // surface (it cycles under large slide; a sensitivity), failing after
        // [`PAIRING_ROUNDS`] so that the ramp takes a shorter step.
        // ST4–ST6 solved twice (`ST4_SOLVES`, still a sensitivity with
        // `ST7_PAIRING=fixed`) and read the second solve whatever it had
        // slid: under the anterior sections' slide the held planes drifted
        // a millimetre from the surface and the points beyond the reach were
        // let go (ST7 section 2).
        let mode = pairing();
        let settled = mode == Pairing::Settled;
        let solves = if settled {
            PAIRING_ROUNDS
        } else if mode == Pairing::InEnergy {
            1
        } else {
            std::env::var("ST4_SOLVES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2_usize)
                .max(1)
        };
        for round in 0..solves {
            if self.analysed_with.as_ref() != Some(&self.interfaces) {
                self.factorisation = Factorisation::default();
                self.analysed_with = Some(self.interfaces.clone());
            }
            let report = {
                let terms = Terms::of(&self.muscle, &self.fat, self.skin.as_ref(), &self.sheets);
                let visco = viscoelastic(solid, self.bricks.as_ref(), &steps);
                let mut system = assemble(solid, &terms, &self.interfaces, visco.as_ref());
                if let Some(c) = &contact {
                    system.add_term(c);
                }
                // A nested-dissection order suits the block's three
                // dimensions (round P3); the answer is the same to rounding.
                // `ST4_LINEAR=multigrid` solves each step by multigrid
                // conjugate gradients instead (round P4; inexact steps).
                let linear_solver = if std::env::var("ST4_LINEAR").as_deref() == Ok("multigrid") {
                    LinearSolver::Multigrid
                } else {
                    LinearSolver::Direct
                };
                // Options, each off unless asked: `ST4_ENERGY_STOP` (J)
                // stops a search when a Newton step promises less than that
                // (round P16, as the tissue arm's searches); `ST4_FALLBACK`
                // steps through indefinite stiffness by conjugate gradients
                // with a continuation shift (round P11, the arm's).
                let energy_stop: Option<f64> = std::env::var("ST4_ENERGY_STOP")
                    .ok()
                    .and_then(|v| v.parse().ok());
                let fallback = if std::env::var("ST4_FALLBACK").is_ok() {
                    FallbackOptions {
                        newton_cg: true,
                        continuation: Some(Continuation {
                            metric: ShiftMetric::Identity,
                            size: 100.0,
                        }),
                        ..FallbackOptions::default()
                    }
                } else {
                    FallbackOptions::default()
                };
                let path = PathOptions {
                    nested_dissection: true,
                    linear_solver,
                    near: NearBalanceOptions {
                        energy_stop,
                        ..NearBalanceOptions::default()
                    },
                    fallback,
                    ..PathOptions::default()
                };
                let started = std::time::Instant::now();
                let report = minimise_with(
                    &system,
                    &mut self.x,
                    &held,
                    &self.loads,
                    options,
                    &path,
                    &mut self.factorisation,
                )
                .map_err(|e| format!("{e}"))?;
                if std::env::var("ST4_VERBOSE").is_ok() {
                    eprintln!(
                        "  balance at push {:.3} mm: {} iterations, residual {:.1e} N, {:.1} s, probe across {:.3} mm",
                        push * 1e3,
                        report.iterations,
                        report.residual,
                        started.elapsed().as_secs_f64(),
                        self.probe_offset() * 1e3
                    );
                }
                self.iterations += report.iterations;
                self.balances += 1;
                report
            };
            if !report.converged {
                return Err(format!("no balance at push {push}: {report:?}"));
            }
            if std::env::var("ST7_TRACE").is_ok() {
                for (i, h) in self.interface_health().iter().enumerate() {
                    eprintln!(
                        "  interface {i} after solve {round} at push {:.3} mm: {} points, {} unpaired, deepest {:.3} mm, widest {:.3} mm, drift {:.3} mm",
                        push * 1e3,
                        h.points,
                        h.unpaired,
                        h.deepest * 1e3,
                        h.widest * 1e3,
                        h.drift * 1e3
                    );
                }
            }
            if settled {
                let health = self.interface_health();
                let drift = health.iter().map(|h| h.drift).fold(0.0, f64::max);
                if drift <= PAIRING_DRIFT {
                    self.pairing_rounds = self.pairing_rounds.max(round + 1);
                    break;
                }
                if round + 1 == solves {
                    return Err(format!(
                        "the sliding layers' pairing did not settle at push {push}: drift {drift:.2e} m after {solves} solves"
                    ));
                }
                // Paired again by the true closest point, however far: a
                // tied normal holds its point to the surface and never lets
                // it go.
                let positions = self.x.clone();
                for interface in &mut self.interfaces {
                    let reach = interface.settings.reach;
                    interface.settings.reach = f64::INFINITY;
                    let renewed = interface.renew(&positions);
                    interface.settings.reach = reach;
                    renewed.map_err(|e| format!("{e}"))?;
                }
                continue;
            }
            if round + 1 == solves {
                break;
            }
            let mut changed = 0;
            let positions = self.x.clone();
            for interface in &mut self.interfaces {
                changed += interface.renew(&positions).map_err(|e| format!("{e}"))?.0;
            }
            if changed == 0 {
                break;
            }
        }
        let mut force = Vector3::zeros();
        let mut reactions = Vec::with_capacity(probe.len());
        let mut edge_reactions = Vec::with_capacity(walls.len());
        {
            let terms = Terms::of(&self.muscle, &self.fat, self.skin.as_ref(), &self.sheets);
            let visco = viscoelastic(solid, self.bricks.as_ref(), &steps);
            let system = assemble(solid, &terms, &self.interfaces, visco.as_ref());
            let evaluation = system
                .evaluate(&self.x, None, Curvature::Exact)
                .map_err(|e| format!("{e}"))?;
            for &n in probe {
                let f = -(evaluation.gradient[n] - self.loads[n]);
                reactions.push(f.z);
                force += f;
            }
            for &(n, _) in walls {
                let f = -(evaluation.gradient[n] - self.loads[n]);
                edge_reactions.push((f.x, f.z));
                force += f;
            }
        }
        if let Some(c) = &contact {
            force += c.force(&self.x);
        }
        if let Some(bricks) = self.bricks.as_mut() {
            bricks.steps = steps;
        }
        let scale = match self.spec.section {
            Section::Full => 1.0,
            // The section stands for the probe's whole length.
            Section::PlaneStrain => 2.0 * self.spec.half_length / self.spec.fine,
        };
        Ok((
            (force.z * scale, force.x * scale, force.y * scale),
            reactions,
            edge_reactions,
        ))
    }

    /// The side force the hand puts on the profiled probe free across the
    /// limb (ST8): the probe's node is loaded so that, balanced, the tissue
    /// pushes the probe across by `side` newtons (the whole probe's; a
    /// plane-strain section carries its share).
    pub fn set_side_force(&mut self, side: f64) {
        if let Some(p) = self.probe_node {
            let scale = match self.spec.section {
                Section::Full => 1.0,
                Section::PlaneStrain => 2.0 * self.spec.half_length / self.spec.fine,
            };
            self.loads[p].x = -side / scale;
        }
    }

    /// The profiled probe's offset across the limb, metres (ST8; 0 when it
    /// is held on its ray).
    pub fn probe_offset(&self) -> f64 {
        self.probe_node.map_or(0.0, |p| self.x[p].x)
    }

    /// A first guess that keeps every wedge right side out (ST3's strip):
    /// a change of push `change` spread down each column in proportion to
    /// its built height, fading beyond the probe's edges over the block's
    /// thickness.
    pub fn spread(&mut self, change: f64) {
        let (a, b) = (self.spec.half_width, self.spec.half_length);
        let (surface, base) = (self.surface, self.base);
        let plane = self.spec.section == Section::PlaneStrain;
        for (n, p) in self.x.iter_mut().enumerate() {
            if self.held[n][2] {
                continue;
            }
            let q = self.built[n];
            let beyond = |v: f64, edge: f64| (v.abs() - edge).max(0.0);
            let fade =
                (-(beyond(q.x, a) + if plane { 0.0 } else { beyond(q.y, b) }) / surface).exp();
            p.z -= change * ((q.z - base) / (surface - base)).clamp(0.0, 1.0) * fade;
        }
    }

    /// A first guess for the next balance: the free nodes moved on along
    /// their last step, scaled to the next push.
    pub fn predict(&mut self, last: &[Vector3<f64>], ratio: f64) {
        for (n, p) in self.x.iter_mut().enumerate() {
            let step = *p - last[n];
            for k in 0..3 {
                if !self.held[n][k] {
                    p[k] += step[k] * ratio;
                }
            }
        }
    }

    /// The displacement along x, from its built place, of the point at
    /// `depth` below the skin's outer surface on the centre line, in the
    /// fat (depth in the built shape; the skin's built thickness above the
    /// fat), interpolated between the fat's nodes there. Where the depth
    /// falls on the membranous layer, the superficial side's node is read
    /// (the side the column is walked from, top down).
    pub fn slip_at_depth(&self, depth: f64) -> Option<f64> {
        let target = self.surface + self.spec.skin - depth;
        let column: Vec<usize> = self.fat_column.iter().rev().copied().collect();
        for pair in column.windows(2) {
            let (hi, lo) = (self.built[pair[0]].z, self.built[pair[1]].z);
            if target <= hi + 1e-12 && target >= lo - 1e-12 {
                let t = if hi > lo {
                    (hi - target) / (hi - lo)
                } else {
                    0.0
                };
                let u = |n: usize| self.x[n].x - self.built[n].x;
                return Some(u(pair[0]) * (1.0 - t) + u(pair[1]) * t);
            }
        }
        None
    }

    /// The displacement along x of a node, from its built place.
    pub fn slip_of(&self, node: usize) -> f64 {
        self.x[node].x - self.built[node].x
    }

    /// Reference volume of the fat, cubic metres.
    pub fn fat_volume(&self) -> f64 {
        self.fat.iter().map(PrismLayer::volume).sum()
    }
}

/// A rigid, flat, frictionless probe with rounded edges, pressed on the
/// top face's nodes by a penalty: its solid is every point within `radius`
/// of the rectangle `|x| ≤ a − radius`, `|y| ≤ b − radius` (no limit in y
/// for a plane-strain section) at height `level + radius`, so that its face
/// lies at `level`, `2a` by `2b` across its rounded edges. A node at
/// distance `ρ` from the rectangle's nearest point stores
/// `½ k A min(0, ρ − radius)²`; the force is along the line to that point,
/// so the face carries no shear (gel).
pub struct ProbeContact {
    nodes: Vec<(usize, f64)>,
    level: f64,
    /// The node whose x is the profiled probe's offset across the limb
    /// (ST8), or none (the probe on x = 0).
    probe: Option<usize>,
    shape: ProbeShape,
    stiffness: f64,
}

/// The probe's solid ([`ProbeContact`]).
#[derive(Clone, Copy, Debug)]
enum ProbeShape {
    /// Every point within `radius` of the rectangle `inner` at the face's
    /// level plus `radius` (ST4).
    Rounded { inner: (f64, f64), radius: f64 },
    /// A MULTIS probe's face across the limb (ST7).
    Profile(ProbeProfile),
}

/// The face of a MULTIS probe across the limb (soft-tissue round ST7), as
/// MULTIS's own probe meshes give it (`multis-probe-stl`;
/// `tools/research/st7/probe_face.py`, `out/probe_face_fit.csv`): a lens,
/// a circle of radius `lens` about the probe's axis out to `lens_half`
/// either side, an edge arc of radius `edge` tangent to it, turning until
/// the face slopes at `flank` (radians), then a straight flank. It is
/// tangent-continuous, so a node sliding over it meets no corner. The
/// probe is the convex region above the face, extruded along the limb
/// (plane strain).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProbeProfile {
    pub lens: f64,
    pub lens_half: f64,
    pub edge: f64,
    pub flank: f64,
}

impl ProbeProfile {
    /// MULTIS's 14L5 (the front of the upper arm and both forearm sites):
    /// fitted to the face's first 8 mm (rms 0.08 mm), metres (derived).
    pub const L14_5: Self = Self {
        lens: 28.37e-3,
        lens_half: 3.09e-3,
        edge: 5.57e-3,
        flank: 60.6 * std::f64::consts::PI / 180.0,
    };
    /// MULTIS's 9L4 (the back of the upper arm): fitted to the face's first
    /// 8 mm (rms 0.09 mm), metres (derived).
    pub const L9_4: Self = Self {
        lens: 43.54e-3,
        lens_half: 8.36e-3,
        edge: 2.99e-3,
        flank: 67.4 * std::f64::consts::PI / 180.0,
    };

    /// The same faces fitted to their first 4 mm only (rms 0.03 and
    /// 0.09 mm; a sensitivity, `ST7_PROFILE=shallow`), metres (derived).
    pub const L14_5_SHALLOW: Self = Self {
        lens: 25.30e-3,
        lens_half: 3.84e-3,
        edge: 3.95e-3,
        flank: 52.9 * std::f64::consts::PI / 180.0,
    };
    pub const L9_4_SHALLOW: Self = Self {
        lens: 43.3e-3,
        lens_half: 8.70e-3,
        edge: 2.05e-3,
        flank: 61.3 * std::f64::consts::PI / 180.0,
    };

    /// The edge arc's centre (across, up) and the lens's slope angle where
    /// the two meet.
    fn edge_centre(&self) -> (f64, f64, f64) {
        let a1 = (self.lens_half / self.lens).min(1.0).asin();
        let h1 = self.lens - (self.lens * self.lens - self.lens_half * self.lens_half).sqrt();
        (
            self.lens_half - self.edge * a1.sin(),
            h1 + self.edge * a1.cos(),
            a1,
        )
    }

    /// The face's height above its apex at `s` across, metres.
    pub fn height(&self, s: f64) -> f64 {
        let s = s.abs();
        if s <= self.lens_half {
            return self.lens - (self.lens * self.lens - s * s).sqrt();
        }
        let (cx, cy, _) = self.edge_centre();
        let s2 = cx + self.edge * self.flank.sin();
        if s <= s2 {
            return cy
                - (self.edge * self.edge - (s - cx) * (s - cx))
                    .max(0.0)
                    .sqrt();
        }
        let h2 = cy - self.edge * self.flank.cos();
        h2 + (s - s2) * self.flank.tan()
    }

    /// The signed gap of the point `s` across and `t` above the apex to the
    /// face (negative inside the probe), and the face's outward normal
    /// (across, up) at the point's closest point on it.
    pub fn gap(&self, s: f64, t: f64) -> (f64, (f64, f64)) {
        let sign = if s < 0.0 { -1.0 } else { 1.0 };
        let u = s.abs();
        let (cx, cy, a1) = self.edge_centre();
        // An arc about (ax, ay) of radius `rho` from angle `lo` to `hi`, its
        // point at angle θ at (ax + rho sin θ, ay − rho cos θ): the distance
        // to its nearest point, the signed gap and the normal there.
        let arc = |ax: f64, ay: f64, rho: f64, lo: f64, hi: f64| {
            let (vx, vy) = (u - ax, t - ay);
            let theta = vx.atan2(-vy).clamp(lo, hi);
            let n = (theta.sin(), -theta.cos());
            let (dx, dy) = (u - ax - rho * n.0, t - ay - rho * n.1);
            ((dx * dx + dy * dy).sqrt(), dx * n.0 + dy * n.1, n)
        };
        let lens = arc(0.0, self.lens, self.lens, 0.0, a1);
        let edge = arc(cx, cy, self.edge, a1, self.flank);
        let flank = {
            let n = (self.flank.sin(), -self.flank.cos());
            let (px, py) = (cx + self.edge * n.0, cy + self.edge * n.1);
            let (ex, ey) = (self.flank.cos(), self.flank.sin());
            let along = ((u - px) * ex + (t - py) * ey).max(0.0);
            let (dx, dy) = (u - px - along * ex, t - py - along * ey);
            ((dx * dx + dy * dy).sqrt(), dx * n.0 + dy * n.1, n)
        };
        let (_, gap, (nx, ny)) = [lens, edge, flank]
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((0.0, 0.0, (0.0, -1.0)));
        (gap, (sign * nx, ny))
    }
}

impl ProbeContact {
    /// The probe's offset across the limb (ST8; 0 on the probe's ray).
    fn offset(&self, x: &[Vector3<f64>]) -> f64 {
        self.probe.map_or(0.0, |p| x[p].x)
    }

    /// The gap (negative inside the probe) and the probe's outward unit
    /// normal at the point's closest point on it.
    fn gap(&self, p: &Vector3<f64>, offset: f64) -> (f64, Vector3<f64>) {
        match self.shape {
            ProbeShape::Rounded { inner, radius } => {
                let c = Vector3::new(
                    p.x.clamp(-inner.0, inner.0),
                    p.y.clamp(-inner.1, inner.1),
                    self.level + radius,
                );
                let d = p - c;
                let rho = d.norm();
                let n = if rho > 1e-15 { d / rho } else { -Vector3::z() };
                (rho - radius, n)
            }
            ProbeShape::Profile(profile) => {
                let (g, (nx, nz)) = profile.gap(p.x - offset, p.z - self.level);
                (g, Vector3::new(nx, 0.0, nz))
            }
        }
    }

    /// How many of its nodes are inside the probe's face at `x`.
    pub fn touching(&self, x: &[Vector3<f64>]) -> usize {
        let offset = self.offset(x);
        self.nodes
            .iter()
            .filter(|(node, _)| self.gap(&x[*node], offset).0 < 0.0)
            .count()
    }

    /// The force the tissue puts on the probe (newtons).
    pub fn force(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        let offset = self.offset(x);
        let mut f = Vector3::zeros();
        for &(node, area) in &self.nodes {
            let (g, n) = self.gap(&x[node], offset);
            if g < 0.0 {
                f += n * (self.stiffness * area * g);
            }
        }
        f
    }
}

impl biomech::tissue::system::EnergyTerm for ProbeContact {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut biomech::tissue::sparse::BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, biomech::tissue::solid::SolidError> {
        let offset = self.offset(x);
        let mut energy = 0.0;
        for &(node, area) in &self.nodes {
            let (g, n) = self.gap(&x[node], offset);
            if g >= 0.0 {
                continue;
            }
            let k = self.stiffness * area;
            energy += 0.5 * k * g * g;
            gradient[node] += n * (k * g);
            // The probe free across (ST8): the gap depends on the node's
            // place relative to the probe's, so the probe's node takes the
            // opposite (its held directions are dropped by the solver).
            if let Some(p) = self.probe {
                gradient[p] -= n * (k * g);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                // The normal part only (positive semi-definite; the
                // curvature of the rounded edge is left out).
                let block = n * n.transpose() * k;
                matrix.add(node, node, &block);
                if let Some(p) = self.probe {
                    matrix.add(node, p, &(-block));
                    matrix.add(p, node, &(-block));
                    matrix.add(p, p, &block);
                }
            }
        }
        Ok(energy)
    }
}

/// The block's terms, borrowed for one system.
struct Terms<'a> {
    muscle: Vec<biomech::tissue::prism::PrismTerm<'a>>,
    fat: Vec<biomech::tissue::prism::PrismTerm<'a>>,
    skin: Option<biomech::tissue::skin::SkinTerm<'a>>,
    sheets: Vec<biomech::tissue::embedded_sheet::SheetTerm<'a>>,
}

impl<'a> Terms<'a> {
    fn of(
        muscle: &'a [PrismLayer],
        fat: &'a [PrismLayer],
        skin: Option<&'a SkinSheet>,
        sheets: &'a [EmbeddedSheet],
    ) -> Self {
        Self {
            muscle: muscle.iter().map(|m| m.term(0)).collect(),
            fat: fat.iter().map(|f| f.term(0)).collect(),
            skin: skin.map(|s| s.term(0)),
            sheets: sheets.iter().map(|s| s.term(0)).collect(),
        }
    }
}

/// The solver's muscle's Prony term for the steps `steps` (one per law).
fn viscoelastic<'a>(
    solid: &'a Solid,
    bricks: Option<&'a BrickMuscle>,
    steps: &'a [BodyStep],
) -> Option<Viscoelastic<'a>> {
    let bricks = bricks?;
    Some(Viscoelastic {
        bodies: bricks
            .laws
            .iter()
            .zip(steps)
            .map(|(law, step)| ViscoelasticBody {
                solid,
                offset: 0,
                law,
                step,
            })
            .collect(),
    })
}

/// The muscle bricks' activation (relaxed).
const RELAXED: [f64; 1] = [0.0];

/// The block's system: its nodes (and the solver's muscle bricks), its
/// layers, its interfaces and the muscle's Prony term.
fn assemble<'a>(
    solid: &'a Solid,
    terms: &'a Terms<'a>,
    interfaces: &'a [SharedInterface],
    visco: Option<&'a Viscoelastic<'a>>,
) -> System<'a> {
    let mut system = System::new();
    system.add_body(solid, &RELAXED, None);
    if let Some(term) = visco {
        system.add_term(term);
    }
    for term in &terms.muscle {
        system.add_term(term);
    }
    for term in &terms.fat {
        system.add_term(term);
    }
    if let Some(term) = &terms.skin {
        system.add_term(term);
    }
    for term in &terms.sheets {
        system.add_term(term);
    }
    for interface in interfaces {
        system.add_term(interface);
    }
    system
}

/// Each layer's compliance (thinning on the centre line over the probe's
/// pressure, regressed through zero from the preloaded state, mm/MPa), as
/// R25b read the trials (`indent_table.py`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Compliance {
    pub fat: f64,
    pub deep: f64,
    pub superficial: f64,
    pub muscle: f64,
    /// Fat and muscle together (T-F3's "bulk" without the skin).
    pub bulk: f64,
    /// Points regressed.
    pub points: usize,
    /// The push at the preload and at the peak, metres.
    pub preload_push: f64,
    pub peak_push: f64,
    /// The probe's side force over its normal force (above the preload) at
    /// the peak, when a side load is applied.
    pub side_ratio: f64,
    /// The time the ramp from the preload to the peak took, seconds (0
    /// without a rate).
    pub ramp_time: f64,
    /// The most the superficial fat's bottom lay below the deep fat's top
    /// on the centre line, or of either face of a sliding pair below the
    /// other anywhere across the block (ST7), over the readings, metres:
    /// layers passing through each other, which no tissue does. A reading
    /// with more than [`LAYERS_CROSSED`] is a fault and is not counted.
    pub crossed: f64,
    /// The profiled probe's offset across the limb at the peak, metres
    /// (ST8; 0 when it is held on its ray).
    pub probe_offset: f64,
}

/// `ST6_CONTACT=present`: a limb's section's probe contact where the nodes
/// are now (face and side walls) and the readings on the probe's centre
/// line ([`Block::column`]), ST6's set-up; otherwise ST5's (the nodes built
/// under the face, read at the nodes built on the centre line).
pub fn present_contact() -> bool {
    std::env::var("ST6_CONTACT").as_deref() == Ok("present")
}

/// The most the layers may pass through each other (anywhere across the
/// block since ST7; on the centre line in ST6) for a reading to count,
/// metres: a tenth of a millimetre (judged).
pub const LAYERS_CROSSED: f64 = 0.1e-3;

/// How the probe is loaded.
#[derive(Clone, Copy, Debug)]
pub struct Loading {
    /// Force on the probe before the readings start, newtons (MULTIS's first
    /// analysed frame, R47a 4.2).
    pub preload: f64,
    /// Force above the preload at the peak, newtons.
    pub peak: f64,
    /// Steps from the preload to the peak.
    pub steps: usize,
    /// A side load across the limb, as a share of the normal force above
    /// the preload (the probe stuck to the skin and moved across), or none
    /// (frictionless gel).
    pub side: Option<f64>,
    /// Wall-clock budget, seconds.
    pub budget: f64,
    /// How the probe came to the preload, read when the muscle runs at the
    /// trial's own rate ([`MatrixRate::Prony`]).
    pub history: PreloadHistory,
}

/// How the probe came to the preload before the readings started.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PreloadHistory {
    /// Held there long: the muscle's branches relaxed (a balance without a
    /// step).
    Relaxed,
    /// Pressed there in `approach` seconds, the force rising steadily
    /// (four steps), then held at that force for `hold` seconds (three
    /// steps).
    Held { approach: f64, hold: f64 },
}

/// The state a balance is taken from, to take a step again from it.
struct Snapshot {
    x: Vec<Vector3<f64>>,
    interfaces: Vec<SharedInterface>,
    states: Option<Vec<BodyState>>,
    walls: Vec<(usize, f64)>,
    path: Path,
}

impl Snapshot {
    fn take(block: &Block, path: &Path) -> Self {
        Self {
            x: block.x.clone(),
            interfaces: block.interfaces.clone(),
            states: block.bricks.as_ref().map(|b| b.states.clone()),
            walls: block.wall_nodes.clone(),
            path: path.clone(),
        }
    }

    fn restore(&self, block: &mut Block, path: &mut Path) {
        block.x.clone_from(&self.x);
        block.interfaces.clone_from(&self.interfaces);
        if let (Some(bricks), Some(states)) = (block.bricks.as_mut(), &self.states) {
            bricks.states.clone_from(states);
        }
        block.wall_nodes.clone_from(&self.walls);
        *path = self.path.clone();
    }
}

/// One balance `time_step` long from the last accepted one, at the push at
/// which the probe carries `target` newtons (secant on the push, each try
/// taken again from the same start). `stiffness` (N/m) is the first guess's
/// slope, updated.
fn step_to_force(
    block: &mut Block,
    path: &mut Path,
    target: f64,
    time_step: Option<f64>,
    stiffness: &mut f64,
    options: &NewtonOptions,
) -> Result<(), String> {
    let snapshot = Snapshot::take(block, path);
    let (push0, force0) = (path.push, path.force);
    let mut tries: Vec<(f64, f64)> = Vec::new();
    let mut push = push0 + (target - force0) / *stiffness;
    for _ in 0..16 {
        snapshot.restore(block, path);
        block.time_step = time_step;
        match balance(block, path, push.max(0.0), None, 0.0, options) {
            Ok((force, _)) => {
                if std::env::var("ST4_VERBOSE").is_ok() {
                    eprintln!(
                        "  step of {:?} s to {target:.4} N: push {:.4} mm carries {force:.4} N",
                        time_step,
                        push * 1e3
                    );
                }
                if (force - target).abs() <= 0.005 * target.abs().max(1e-3) {
                    // The slope from a step that changed the force (not a
                    // hold).
                    if push > push0 && (force - force0) > 0.05 * target.abs() {
                        *stiffness = ((force - force0) / (push - push0)).max(1e-6);
                    }
                    return Ok(());
                }
                tries.push((push, force));
                // Secant on the last two tries where its slope is positive.
                let slope = match tries.as_slice() {
                    [.., (p0, f0), (p1, f1)] if (p1 - p0).abs() > 1e-12 => (f1 - f0) / (p1 - p0),
                    _ => 0.0,
                };
                push += (target - force) / if slope > 0.0 { slope } else { *stiffness };
            }
            Err(e) => {
                if tries.len() > 12 {
                    return Err(e);
                }
                // Halfway back toward the start.
                tries.push((push, f64::NAN));
                tries.retain(|t| t.1.is_finite());
                push = 0.5 * (push + push0);
            }
        }
    }
    Err(format!("no push carries {target} N over the step"))
}

/// Where the press has got to: the balance before the last step (for the
/// next step's first guess), the push and force now and before.
#[derive(Clone)]
struct Path {
    before: Vec<Vector3<f64>>,
    push: f64,
    push_before: f64,
    force: f64,
    /// The probe's shift across the limb (side load only).
    shift: f64,
    /// The profiled probe free across the limb (ST8): the normal force from
    /// which its side force is reckoned (the preload, once reached); before
    /// it, no side force.
    side_base: Option<f64>,
}

/// One balance at `push` from a first guess carried on along the last
/// step. With a side load (`share`), the probe, stuck to the skin, is also
/// moved across until its side force is `share` of its normal force above
/// `preload`. Returns the normal and the side force; on failure the block
/// is left as it was.
fn balance(
    block: &mut Block,
    path: &mut Path,
    push: f64,
    share: Option<f64>,
    preload: f64,
    options: &NewtonOptions,
) -> Result<(f64, f64), String> {
    let saved = (block.x.clone(), block.interfaces.clone());
    let saved_walls = block.wall_nodes.clone();
    // The solver's muscle steps from the last accepted balance.
    block.step_start.clone_from(&saved.0);
    let span = path.push - path.push_before;
    if span > 0.0 {
        block.predict(&path.before, ((push - path.push) / span).clamp(0.0, 1.0));
    }
    let attempt = |block: &mut Block, shift: f64| {
        let slide = share.map(|_| Vector3::new(shift, 0.0, 0.0));
        block.load(push, slide, options)
    };
    let result = (|| {
        let first = match attempt(block, path.shift) {
            Ok(forces) => forces,
            Err(_) => {
                // Again from the last balance, with the column guess.
                (block.x, block.interfaces) = saved.clone();
                block.wall_nodes.clone_from(&saved_walls);
                block.spread(push - path.push);
                attempt(block, path.shift)?
            }
        };
        let (mut normal, mut side, _) = first;
        // The profiled probe free across (ST8): its side force follows the
        // normal force above the preload, set on its node and solved again
        // until the two agree (the side force is exact; the normal moves
        // with it).
        if let (Some(across), Some(base)) = (block.spec.free_across, path.side_base) {
            for _ in 0..8 {
                let target = across * (normal - base).max(0.0);
                if (side - target).abs() <= 0.01 * (normal - base).abs().max(1e-3) {
                    break;
                }
                block.set_side_force(target);
                (normal, side, _) = attempt(block, path.shift)?;
            }
        }
        if let Some(share) = share {
            // Secant on the shift for the side force.
            let mut shift = path.shift;
            let mut previous: Option<(f64, f64)> = None;
            for _ in 0..10 {
                let target = share * (normal - preload).max(0.0);
                if (side - target).abs() <= 0.02 * target.abs().max(1e-3) {
                    break;
                }
                let next = match previous {
                    Some((s0, f0)) if (side - f0).abs() > 1e-12 => {
                        shift + (target - side) * (shift - s0) / (side - f0)
                    }
                    _ => shift + 1e-5 * (target - side).signum(),
                };
                previous = Some((shift, side));
                shift = next;
                (normal, side, _) = attempt(block, shift)?;
            }
            path.shift = shift;
        }
        Ok::<_, String>((normal, side))
    })();
    let result = result.and_then(|forces| block.commit_muscle().map(|()| forces));
    match result {
        Ok(forces) => {
            path.before = saved.0;
            path.push_before = path.push;
            path.push = push;
            path.force = forces.0;
            Ok(forces)
        }
        Err(error) => {
            (block.x, block.interfaces) = saved;
            block.wall_nodes = saved_walls;
            Err(error)
        }
    }
}

/// Presses `block`'s probe through `loading` and reads each layer's
/// compliance.
pub fn indent(
    block: &mut Block,
    loading: &Loading,
    options: &NewtonOptions,
) -> Result<Compliance, String> {
    let started = std::time::Instant::now();
    let over = || started.elapsed().as_secs_f64() > loading.budget;
    let area = block.probe_area();
    if block.spec.limb.is_some() {
        block.settle(options)?;
    }
    let mut path = Path {
        before: block.x.clone(),
        push: 0.0,
        push_before: 0.0,
        force: 0.0,
        shift: 0.0,
        side_base: None,
    };
    // A first small push gives the starting stiffness.
    let mut small = 0.02e-3;
    let built = Snapshot::take(block, &path);
    balance(block, &mut path, small, None, 0.0, options)?;
    // On a curved section the probe may touch only a few nodes at first:
    // pressed further until it carries a hundredth of the preload.
    while path.force < 0.01 * loading.preload && small < 1e-3 {
        small *= 4.0;
        balance(block, &mut path, small, None, 0.0, options)?;
    }
    let mut stiffness = (path.force / small).max(1e-6);
    let history = if block.ramp().is_some() {
        loading.history
    } else {
        PreloadHistory::Relaxed
    };
    if let PreloadHistory::Held { approach, hold } = history {
        // From the built shape, relaxed: the probe pressed to the preload
        // with the force rising steadily, then held there.
        built.restore(block, &mut path);
        for k in 1..=4 {
            let target = loading.preload * k as f64 / 4.0;
            step_to_force(
                block,
                &mut path,
                target,
                Some(approach / 4.0),
                &mut stiffness,
                options,
            )?;
        }
        for _ in 0..3 {
            step_to_force(
                block,
                &mut path,
                loading.preload,
                Some(hold / 3.0),
                &mut stiffness,
                options,
            )?;
        }
    }
    // The preload, by secant on the push, never more than doubling it
    // (balances without a step: relaxed, or elastic).
    for _ in 0..16 {
        if history != PreloadHistory::Relaxed {
            break;
        }
        if (path.force - loading.preload).abs() <= 0.01 * loading.preload {
            break;
        }
        if over() {
            return Err("over the budget before the preload".into());
        }
        let mut next = (path.push + (loading.preload - path.force) / stiffness)
            .clamp(0.5 * path.push, 2.0 * path.push);
        let (push0, force0) = (path.push, path.force);
        let mut tries = 0;
        while let Err(e) = balance(block, &mut path, next, None, 0.0, options) {
            tries += 1;
            if tries > 5 {
                return Err(format!("to the preload: {e}"));
            }
            next = 0.5 * (push0 + next);
        }
        stiffness = ((path.force - force0) / (path.push - push0))
            .abs()
            .max(1e-6);
    }
    let preload_push = path.push;
    let preload_force = path.force;
    // The profiled probe free across the limb (ST8) from the preload on:
    // the operator placed it on the marked line (`multis-wiki-invivo`) and
    // pressed it there; from the first analysed frame the hand sets its
    // force, not its place. Free from the first touch, a frictionless
    // convex face on the convex limb slides off it (ST8 section 2).
    path.side_base = Some(preload_force);
    block.probe_engaged = true;
    let start = block.column();
    // Steps to the peak; a step that fails is taken again in halves.
    let target = preload_force + loading.peak;
    let mut points: Vec<(f64, Column)> = Vec::new();
    let mut step = (loading.peak / stiffness) / loading.steps as f64;
    let mut side_ratio = 0.0;
    // Failed steps in a row (ST5 counted them over the whole ramp), and,
    // after a failure, the longest step since taken: the next may be at
    // most twice it (ST6; ST5 aimed the next straight at the peak again).
    let mut halvings = 0;
    let mut recovering: Option<f64> = None;
    // At the trial's own rate: the time on the ramp so far, each step's
    // time from the force it is expected to reach (the time proportional to
    // the force above the preload), and the step that closes on the peak
    // taken again from the balance before it, so that the branches see
    // only the path the probe took.
    let ramp = block.ramp();
    let mut elapsed = 0.0;
    let time_at =
        |force: f64| ramp.map(|r| r * ((force - preload_force) / loading.peak).clamp(0.0, 1.0));
    while points.len() < 4 * loading.steps {
        if over() {
            return Err(format!("over the budget at {} points", points.len()));
        }
        let (push0, force0) = (path.push, path.force);
        let next = push0 + step;
        let snapshot = Snapshot::take(block, &path);
        block.time_step = time_at((force0 + stiffness * step).min(target))
            .map(|t| (t - elapsed).max(1e-3 * ramp.unwrap_or(0.0)));
        let forces = match balance(block, &mut path, next, loading.side, preload_force, options) {
            Ok(forces) => forces,
            Err(e) => {
                halvings += 1;
                if halvings > 5 {
                    return Err(e);
                }
                step *= 0.5;
                recovering = Some(0.0);
                continue;
            }
        };
        halvings = 0;
        if let Some(longest) = recovering.as_mut() {
            *longest = longest.max(next - push0);
        }
        if forces.0 > target {
            let back = push0 + (next - push0) * (target - force0) / (forces.0 - force0);
            if points.len() + 1 < loading.steps / 2 {
                // Past the peak too soon (the response stiffens): the step
                // taken again, shorter, so that the ramp has its points.
                snapshot.restore(block, &mut path);
                let left = (loading.steps / 2 - points.len()) as f64;
                step = (back - push0) / left;
                continue;
            }
            // Close on the peak and stop, from the balance before (with a
            // rate, the branches see only the path the probe took).
            if ramp.is_some() {
                snapshot.restore(block, &mut path);
                block.time_step = ramp.map(|r| (r - elapsed).max(1e-3 * r));
            }
            let forces = balance(block, &mut path, back, loading.side, preload_force, options)?;
            elapsed += block.time_step.unwrap_or(0.0);
            points.push(((forces.0 - preload_force) / area, block.column()));
            side_ratio = forces.1 / (forces.0 - preload_force).max(1e-12);
            break;
        }
        elapsed += block.time_step.unwrap_or(0.0);
        points.push(((forces.0 - preload_force) / area, block.column()));
        side_ratio = forces.1 / (forces.0 - preload_force).max(1e-12);
        stiffness = ((forces.0 - force0) / step).abs().max(1e-6);
        if points.len() >= loading.steps / 2 {
            // Aim the remaining steps at the peak.
            let remaining = loading.steps.saturating_sub(points.len()).max(1);
            step = ((target - forces.0) / stiffness / remaining as f64).max(0.25 * step);
        }
        if let Some(longest) = recovering {
            step = step.min(2.0 * longest);
        }
    }
    let through_zero = |read: &dyn Fn(&Column) -> f64| -> f64 {
        let (mut sxy, mut sxx) = (0.0, 0.0);
        for (p, c) in &points {
            let y = read(&start) - read(c);
            sxy += p * y;
            sxx += p * p;
        }
        // Metres per pascal into mm per MPa.
        sxy / sxx * 1e9
    };
    let crossed = points
        .iter()
        .map(|(_, c)| c.crossed)
        .fold(start.crossed, f64::max);
    Ok(Compliance {
        crossed,
        probe_offset: block.probe_offset(),
        fat: through_zero(&|c| c.fat),
        deep: through_zero(&|c| c.deep),
        superficial: through_zero(&|c| c.superficial),
        muscle: through_zero(&|c| c.muscle),
        bulk: through_zero(&|c| c.fat + c.muscle),
        points: points.len(),
        preload_push,
        peak_push: path.push,
        side_ratio,
        ramp_time: elapsed,
    })
}
