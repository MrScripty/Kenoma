//! The internal stress of the tissue arm's bodies, frame by frame, and a
//! companion file to a run's recording ([`crate::tissue_recording`]) that
//! holds it.
//!
//! The stress is computed after each solve from the shape found, by
//! [`biomech::tissue::stress`]: raw Cauchy stress at the Gauss points,
//! recovered on the lattice's nodes (pressure averaged, the patch extended
//! inward at the boundary; the rest by superconvergent patch recovery),
//! then interpolated to every vertex of the body's surface. Contact
//! pressures come straight from the solver
//! ([`biomech::tissue::coupled::CoupledTissue::contact_pressures`]). Nothing
//! here changes the run: a run with the stress recorded is the same, bit for
//! bit, as one without.
//!
//! # Layout
//!
//! All numbers are little-endian.
//!
//! ```text
//! 8 bytes   the magic "KENSTRS\0"
//! u32       format version (3; versions 1 and 2 are still read)
//! u32       length of the header in bytes
//! header    JSON: `StressHeader`
//! lattice   version 3 only: for every body in turn (`header.volume`),
//!             u32 × 8 × bricks    each brick's corner nodes, numbered by the
//!                                 bits of the corner (x, then y, then z)
//!             f32 × bricks        each brick's share of tissue (its fill)
//! frames    `header.frames` frames, each: for every body in turn,
//!           for every channel in turn (the surface):
//!             f32 low, f32 high   the channel's range on this body in this frame, Pa
//!             u8 × vertices       value = low + n / 255 × (high − low)
//!           then, version 3 only, the lattice (`header.volume`):
//!             f32 × 3 low, f32 × 3 high   the nodes' bounding box, m
//!             u16 × 3 × nodes     node positions, x = low + n / 65535 × (high − low)
//!             for every volume channel: f32 low, f32 high, u8 × nodes
//!                                 (recovered, at the nodes)
//!             for every volume channel: f32 low, f32 high, u8 × bricks
//!                                 (raw, one value per brick)
//! ```
//!
//! A value is kept to 1/255 of its body's range in that frame: enough for a
//! colour map, which is all the file is for. The precise numbers that
//! checks need (means, percentiles and peaks of fibre stress in muscle and
//! tendon, pressures, contact) are in the header's `summaries`, as doubles.
//!
//! The file is written once by the run that it accompanies and read by
//! viewers built from the same source.
//!
//! # Versions
//!
//! - **3** (round P17, written by a run that records the lattice): version 2
//!   with the lattice: the bricks' corner nodes once, and per frame the
//!   node positions, the recovered stress at the nodes and the raw stress
//!   of each brick ([`VolumeHeader`]). A viewer can then show the raw stress
//!   beside the recovered one and colour a cut through the bodies. Writing
//!   a file without the lattice still gives version 2.
//! - **2**: the header may name the recording it accompanies
//!   ([`StressHeader::run`], a [`RunIdentity`]: the recording's format
//!   version and the SHA-256 of its bytes), so that a viewer can refuse a
//!   stress file opened beside another run. The run writes it.
//! - **1**: the same layout without `run`; such a file can be matched to a
//!   recording only by its muscles, vertex counts and frame times.
//!
//! A file of any other version is refused.

use biomech::multibody::Multibody;
use biomech::tissue::coupled::{CoupledError, SurfacePressures};
use biomech::tissue::solid::SolidError;
use biomech::tissue::stress::{self, Quantity, Recovery, StressError};
use nalgebra::DVector;
use serde::{Deserialize, Serialize};

use crate::tissue_arm::TissueArm;
pub use crate::tissue_recording::RunIdentity;

/// The first eight bytes of a stress file.
pub const MAGIC: [u8; 8] = *b"KENSTRS\0";
/// The format version this crate writes when the lattice is recorded
/// (version 2 without it).
pub const STRESS_VERSION: u32 = 3;
/// The format versions this crate reads (see the module's "Versions").
pub const READ_VERSIONS: [u32; 3] = [1, 2, 3];

/// The recovered quantities recorded at each surface vertex, in the order
/// of the file's channels; the two contact pressures follow them.
pub const RECORDED: [Quantity; 9] = [
    Quantity::FibreActive,
    Quantity::FibrePassive,
    Quantity::Pressure,
    Quantity::FibreShear,
    Quantity::FibreNormal,
    Quantity::PrincipalMax,
    Quantity::PrincipalMin,
    Quantity::VonMises,
    Quantity::Error,
];

#[derive(Debug, thiserror::Error)]
pub enum TissueStressError {
    #[error(transparent)]
    Stress(#[from] StressError),
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error(transparent)]
    Coupled(#[from] CoupledError),
    #[error("body {0} has no surface")]
    NoSurface(usize),
    #[error("expected {expected} {what} but received {found}")]
    WrongLength {
        what: &'static str,
        expected: usize,
        found: usize,
    },
    #[error("not a stress file: the file does not begin with its magic bytes")]
    NotAStressFile,
    #[error("the stress file is version {found}; this build reads versions 1, 2 and 3")]
    Version { found: u32 },
    #[error("the stress file is cut short: {needed} bytes are needed, {found} are there")]
    Truncated { needed: usize, found: usize },
    #[error("the stress file has {found} bytes after its last frame")]
    TrailingBytes { found: usize },
    #[error("the stress file's header is not valid: {0}")]
    Header(String),
}

/// One recorded channel: what its numbers are.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Channel {
    pub key: String,
    pub label: String,
    pub unit: String,
    pub definition: String,
    /// Whether it takes both signs (a diverging colour scale suits it).
    pub signed: bool,
}

/// The channels of the file, in order.
pub fn channels() -> Vec<Channel> {
    let mut list: Vec<Channel> = RECORDED
        .iter()
        .map(|q| Channel {
            key: q.key().into(),
            label: q.label().into(),
            unit: q.unit().into(),
            definition: q.definition().into(),
            signed: q.signed(),
        })
        .collect();
    list.push(Channel {
        key: "contact_bone".into(),
        label: "Contact pressure on bone".into(),
        unit: "Pa".into(),
        definition: "max(0, λ − k g) at the surface point, from the solver's augmented-Lagrangian \
                     contact with the bones: multiplier λ, penalty k, gap g; the largest over the \
                     bones"
            .into(),
        signed: false,
    });
    list.push(Channel {
        key: "contact_muscle".into(),
        label: "Contact pressure between muscles".into(),
        unit: "Pa".into(),
        definition: "max(0, λ − k g) at the surface point where it presses on a neighbouring \
                     muscle kept apart from it, from the solver"
            .into(),
        signed: false,
    });
    list
}

/// Numbers that checks against data need, for one body in one frame.
/// Stresses in pascals; means are weighted by tissue volume. Fibre values
/// are over the Gauss points the recovery counts (those whose eighth of the
/// cube holds at least 2 % tissue, [`Recovery::counts`]).
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BodySummary {
    pub activation: f64,
    /// Mean peak stress `σ₀ = F₀ / A` of the muscle cubes' fibre laws: the
    /// specific tension the body was given.
    pub specific_tension: f64,
    /// Nominal active fibre stress `w′_act` over the muscle's Gauss points:
    /// mean, 95th percentile and largest.
    pub muscle_nominal_active_mean: f64,
    pub muscle_nominal_active_p95: f64,
    pub muscle_nominal_active_max: f64,
    /// Nominal passive fibre stress over the muscle: mean and largest.
    pub muscle_nominal_passive_mean: f64,
    pub muscle_nominal_passive_max: f64,
    /// Cauchy active fibre tension over the muscle: mean.
    pub muscle_active_mean: f64,
    /// Nominal tendon stress (force per reference cross-section) over the
    /// tendon's Gauss points: mean, 95th percentile and largest.
    pub tendon_nominal_mean: f64,
    pub tendon_nominal_p95: f64,
    pub tendon_nominal_max: f64,
    /// Recovered pressure at the nodes: 5th and 95th percentiles, smallest
    /// and largest.
    pub pressure_p05: f64,
    pub pressure_p95: f64,
    pub pressure_min: f64,
    pub pressure_max: f64,
    /// Contact pressure at the surface vertices: largest and 95th
    /// percentile of the vertices in contact, and how many are.
    pub contact_bone_max: f64,
    pub contact_bone_p95: f64,
    pub contact_bone_vertices: usize,
    pub contact_muscle_max: f64,
    pub contact_muscle_p95: f64,
    pub contact_muscle_vertices: usize,
    /// The body's relative Zienkiewicz–Zhu error indicator, and the root
    /// mean square of the bricks' checkerboard pressure, in pascals.
    pub zz_relative: f64,
    pub checkerboard_rms: f64,
}

/// One body of a stress file.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StressBody {
    pub name: String,
    pub vertices: usize,
}

/// What a stress file holds besides its frames.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StressHeader {
    /// The recording this file accompanies, in a sentence.
    pub description: String,
    /// How the stress was recovered, in a sentence.
    pub recovery: String,
    pub bodies: Vec<StressBody>,
    pub channels: Vec<Channel>,
    pub frames: usize,
    /// Time of each frame, in seconds: the recording's frame times.
    pub times: Vec<f64>,
    /// `summaries[frame][body]`.
    pub summaries: Vec<Vec<BodySummary>>,
    /// The recording this file was written with (version 2); `None` in a
    /// version 1 file, or when the writer did not name it (and then left
    /// out of the header, which is then as a version 1 header).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<RunIdentity>,
    /// The lattice recorded beside the surface (version 3); `None` in
    /// versions 1 and 2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<VolumeHeader>,
}

/// What a version 3 file holds of the bodies' lattices.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct VolumeHeader {
    /// Node and brick counts, one per body.
    pub bodies: Vec<VolumeBody>,
    /// The keys of the volume channels, in order: the recovered quantities
    /// of [`RECORDED`] (the first channels of the surface).
    pub channels: Vec<String>,
    /// How the nodal values were made, in a sentence.
    pub nodal: String,
    /// How the raw brick values were made, in a sentence.
    pub raw: String,
}

/// One body's lattice size.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct VolumeBody {
    pub nodes: usize,
    pub bricks: usize,
}

/// One body's lattice: its bricks' corner nodes and fills.
#[derive(Clone, Debug, PartialEq)]
pub struct BrickLattice {
    pub bricks: Vec<[u32; 8]>,
    pub fill: Vec<f32>,
}

/// One body's lattice in one frame: node positions (m), the recovered
/// value of each volume channel at each node and the raw value of each
/// brick (Pa).
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeStress {
    pub positions: Vec<[f64; 3]>,
    pub nodal: Vec<Vec<f64>>,
    pub raw: Vec<Vec<f64>>,
}

/// The stress of one body in one frame: one list of values per channel, one
/// value per surface vertex, in pascals; and with the lattice recorded,
/// its stress.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyStress {
    pub channels: Vec<Vec<f64>>,
    pub summary: BodySummary,
    pub volume: Option<VolumeStress>,
}

/// How the volume channels' nodal values are made (version 3).
pub const NODAL: &str = "the recovered stress at the lattice's nodes, as for the surface \
     (before its interpolation to the surface vertices)";

/// How the volume channels' raw brick values are made (version 3).
pub const RAW: &str = "each brick's own value: its mean-dilatation pressure; the principal \
     stresses and von Mises stress of the mean of its eight Gauss points' Cauchy stress; the \
     mean of its Gauss points' active and passive fibre tensions, and the normal and shear \
     stress of that mean Cauchy stress along their mean fibre direction; its recovery error \
     (zero for a brick without tissue)";

/// A brick's own value of `quantity` from its Gauss points (see [`RAW`]);
/// `error` is its recovery error.
pub fn brick_value(element: &stress::ElementStress, quantity: Quantity, error: f64) -> f64 {
    let sigma: nalgebra::Matrix3<f64> = element
        .points
        .iter()
        .map(|p| p.cauchy)
        .sum::<nalgebra::Matrix3<f64>>()
        / 8.0;
    let fibres: Vec<&stress::FibreStress> = element
        .points
        .iter()
        .filter_map(|p| p.fibre.as_ref())
        .collect();
    let mean = |f: &dyn Fn(&stress::FibreStress) -> f64| {
        if fibres.is_empty() {
            0.0
        } else {
            fibres.iter().map(|x| f(x)).sum::<f64>() / fibres.len() as f64
        }
    };
    let direction = fibres
        .iter()
        .map(|f| f.direction)
        .sum::<nalgebra::Vector3<f64>>()
        .try_normalize(1e-12);
    match quantity {
        Quantity::FibreActive => mean(&|f| f.active),
        Quantity::FibrePassive => mean(&|f| f.passive),
        Quantity::FibreTotal => mean(&|f| f.active + f.passive),
        Quantity::Pressure => element.pressure,
        Quantity::FibreNormal => direction.map_or(0.0, |a| a.dot(&(sigma * a))),
        Quantity::FibreShear => direction.map_or(0.0, |a| {
            let traction = sigma * a;
            (traction - a * a.dot(&traction)).norm()
        }),
        Quantity::PrincipalMax => stress::principal(&sigma)[0].0,
        Quantity::PrincipalMin => stress::principal(&sigma)[2].0,
        Quantity::VonMises => stress::von_mises(&sigma),
        Quantity::Error => error,
    }
}

/// Computes the stress of a [`TissueArm`]'s bodies; built once, used for
/// every frame.
pub struct StressRecorder {
    recoveries: Vec<Recovery>,
    /// Whether each frame also records the lattice (version 3).
    lattice: bool,
}

/// The value below which a share `share` of `values` lies (nearest rank).
fn percentile(values: &mut [f64], share: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    let place = ((values.len() - 1) as f64 * share).round() as usize;
    values[place.min(values.len() - 1)]
}

/// Tissue-volume weighted mean of `(value, weight)` pairs (0 when empty).
fn weighted_mean(pairs: &[(f64, f64)]) -> f64 {
    let total: f64 = pairs.iter().map(|(_, w)| w).sum();
    if total > 0.0 {
        pairs.iter().map(|(v, w)| v * w).sum::<f64>() / total
    } else {
        0.0
    }
}

impl StressRecorder {
    /// The recovery operators of every body of `arm`.
    pub fn new(arm: &TissueArm) -> Result<Self, TissueStressError> {
        let recoveries = (0..arm.tissue.body_count())
            .map(|index| {
                let body = arm
                    .tissue
                    .body(index)
                    .ok_or(TissueStressError::NoSurface(index))?;
                Ok(Recovery::new(&body.solid)?)
            })
            .collect::<Result<_, TissueStressError>>()?;
        Ok(Self {
            recoveries,
            lattice: false,
        })
    }

    /// The same recorder recording each body's lattice too (version 3,
    /// round P17).
    pub fn with_lattice(mut self) -> Self {
        self.lattice = true;
        self
    }

    /// Each body's bricks and fills, for [`StressRecording::with_lattice`].
    pub fn lattices(arm: &TissueArm) -> Result<Vec<BrickLattice>, TissueStressError> {
        (0..arm.tissue.body_count())
            .map(|index| {
                let body = arm
                    .tissue
                    .body(index)
                    .ok_or(TissueStressError::NoSurface(index))?;
                let elements = body.solid.elements();
                Ok(BrickLattice {
                    bricks: elements.iter().map(|e| e.nodes.map(|n| n as u32)).collect(),
                    fill: elements.iter().map(|e| e.fill as f32).collect(),
                })
            })
            .collect()
    }

    /// The stress of every body of `arm` in its current shape, the skeleton
    /// in pose `q` (where the tissue was last solved) and the bodies at
    /// `activations` (one per body). The fibres are evaluated over the last
    /// time step, as the solver evaluated them, when the last change was a
    /// time step.
    pub fn frame(
        &self,
        arm: &TissueArm,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[f64],
    ) -> Result<Vec<BodyStress>, TissueStressError> {
        let count = arm.tissue.body_count();
        if activations.len() != count {
            return Err(TissueStressError::WrongLength {
                what: "activations",
                expected: count,
                found: activations.len(),
            });
        }
        let groups = arm.activations(activations);
        let pressures: Vec<SurfacePressures> = arm.tissue.contact_pressures(skeleton, q)?;
        let mut bodies = Vec::with_capacity(count);
        for (index, recovery) in self.recoveries.iter().enumerate() {
            let body = arm
                .tissue
                .body(index)
                .ok_or(TissueStressError::NoSurface(index))?;
            let touch = body
                .touch
                .as_ref()
                .ok_or(TissueStressError::NoSurface(index))?;
            let solid = &body.solid;
            let x = arm.tissue.positions(index);
            let history = match arm.tissue.earlier_positions(index) {
                Some((earlier, step)) => Some(solid.fibre_history(earlier, step)?),
                None => None,
            };
            let sampled = stress::sample(solid, x, &groups[index], history.as_ref())?;
            let nodal = recovery.recover(&sampled)?;
            let mut channels = Vec::with_capacity(RECORDED.len() + 2);
            for quantity in RECORDED {
                channels.push(stress::at_points(
                    solid,
                    &nodal.values(quantity),
                    &touch.surface.points,
                )?);
            }
            let contact = pressures.get(index).cloned().unwrap_or(SurfacePressures {
                bone: Vec::new(),
                muscle: Vec::new(),
            });
            let vertices = touch.surface.points.len();
            for list in [&contact.bone, &contact.muscle] {
                if list.len() != vertices {
                    return Err(TissueStressError::WrongLength {
                        what: "contact pressures",
                        expected: vertices,
                        found: list.len(),
                    });
                }
            }

            // The summary.
            let info = arm.bodies.get(index);
            let is_muscle = |element: usize| {
                info.and_then(|info| info.fibres.get(element))
                    .is_some_and(Option::is_some)
            };
            let mut muscle_active = Vec::new();
            let mut muscle_active_cauchy = Vec::new();
            let mut muscle_passive = Vec::new();
            let mut tendon = Vec::new();
            let mut tension = Vec::new();
            for (element, (raw, made)) in sampled.elements.iter().zip(solid.elements()).enumerate()
            {
                let shares = solid.point_shares(element);
                for (g, point) in raw.points.iter().enumerate() {
                    // Eighths of a cube with almost no tissue are left out,
                    // as the recovery leaves them out.
                    let Some(fibre) = point.fibre.as_ref().filter(|_| recovery.counts(element, g))
                    else {
                        continue;
                    };
                    let weight = made.fill * shares[g];
                    if is_muscle(element) {
                        muscle_active.push((fibre.nominal_active, weight));
                        muscle_active_cauchy.push((fibre.active, weight));
                        muscle_passive.push((fibre.nominal_passive, weight));
                    } else {
                        tendon.push((fibre.nominal_passive, weight));
                    }
                }
                if let Some(Some(law)) = info.and_then(|info| info.fibres.get(element)) {
                    tension.push((law.peak_stress(), made.fill));
                }
            }
            let values =
                |pairs: &[(f64, f64)]| -> Vec<f64> { pairs.iter().map(|(v, _)| *v).collect() };
            let largest =
                |pairs: &[(f64, f64)]| pairs.iter().map(|(v, _)| *v).fold(0.0_f64, f64::max);
            let mut node_pressure = nodal.pressure.clone();
            let touching =
                |list: &[f64]| -> Vec<f64> { list.iter().copied().filter(|p| *p > 0.0).collect() };
            let (mut bone, mut muscle) = (touching(&contact.bone), touching(&contact.muscle));
            let checkerboard_rms = if nodal.checkerboard.is_empty() {
                0.0
            } else {
                (nodal.checkerboard.iter().map(|c| c * c).sum::<f64>()
                    / nodal.checkerboard.len() as f64)
                    .sqrt()
            };
            let summary = BodySummary {
                activation: activations[index],
                specific_tension: weighted_mean(&tension),
                muscle_nominal_active_mean: weighted_mean(&muscle_active),
                muscle_nominal_active_p95: percentile(&mut values(&muscle_active), 0.95),
                muscle_nominal_active_max: largest(&muscle_active),
                muscle_nominal_passive_mean: weighted_mean(&muscle_passive),
                muscle_nominal_passive_max: largest(&muscle_passive),
                muscle_active_mean: weighted_mean(&muscle_active_cauchy),
                tendon_nominal_mean: weighted_mean(&tendon),
                tendon_nominal_p95: percentile(&mut values(&tendon), 0.95),
                tendon_nominal_max: largest(&tendon),
                pressure_p05: percentile(&mut node_pressure, 0.05),
                pressure_p95: percentile(&mut node_pressure, 0.95),
                pressure_min: node_pressure.first().copied().unwrap_or(0.0),
                pressure_max: node_pressure.last().copied().unwrap_or(0.0),
                contact_bone_max: bone.iter().copied().fold(0.0, f64::max),
                contact_bone_p95: percentile(&mut bone, 0.95),
                contact_bone_vertices: bone.len(),
                contact_muscle_max: muscle.iter().copied().fold(0.0, f64::max),
                contact_muscle_p95: percentile(&mut muscle, 0.95),
                contact_muscle_vertices: muscle.len(),
                zz_relative: nodal.relative_error,
                checkerboard_rms,
            };
            channels.push(contact.bone);
            channels.push(contact.muscle);
            let volume = self.lattice.then(|| VolumeStress {
                positions: x.iter().map(|p| [p.x, p.y, p.z]).collect(),
                nodal: RECORDED.iter().map(|&q| nodal.values(q)).collect(),
                raw: RECORDED
                    .iter()
                    .map(|&q| {
                        sampled
                            .elements
                            .iter()
                            .enumerate()
                            .map(|(e, element)| {
                                let error = nodal.element_error.get(e).copied().unwrap_or(0.0);
                                brick_value(element, q, error)
                            })
                            .collect()
                    })
                    .collect(),
            });
            bodies.push(BodyStress {
                channels,
                summary,
                volume,
            });
        }
        Ok(bodies)
    }
}

/// A run's stress, frame by frame.
#[derive(Clone, Debug, PartialEq)]
pub struct StressRecording {
    pub header: StressHeader,
    /// `frames[frame][body]`.
    pub frames: Vec<Vec<BodyStress>>,
    /// Each body's lattice, when recorded (version 3).
    pub lattices: Option<Vec<BrickLattice>>,
}

/// A recovery sentence for the header.
pub const RECOVERY: &str = "Cauchy stress at the 2×2×2 Gauss points of each brick (isochoric \
     law) plus the brick's mean-dilatation pressure; pressure averaged to the nodes by tissue \
     volume, the patch extended inward and fitted linearly at nodes with fewer than eight \
     bricks; deviator and fibre tensions by superconvergent patch recovery (linear fit to the \
     Gauss points of the bricks around each node, points with under 2 % tissue left out); \
     trilinear interpolation to the surface vertices.";

impl StressRecording {
    /// A file of `frames` (`frames[frame][body]`) at `times`, for the bodies
    /// `bodies`, checked against each other.
    pub fn new(
        description: String,
        bodies: Vec<StressBody>,
        times: Vec<f64>,
        frames: Vec<Vec<BodyStress>>,
    ) -> Result<Self, TissueStressError> {
        let channel_list = channels();
        let check = |what, expected: usize, found: usize| {
            if expected == found {
                Ok(())
            } else {
                Err(TissueStressError::WrongLength {
                    what,
                    expected,
                    found,
                })
            }
        };
        check("frame times", frames.len(), times.len())?;
        for frame in &frames {
            check("bodies", bodies.len(), frame.len())?;
            for (body, stress) in bodies.iter().zip(frame) {
                check("channels", channel_list.len(), stress.channels.len())?;
                for channel in &stress.channels {
                    check("vertices", body.vertices, channel.len())?;
                }
            }
        }
        let summaries = frames
            .iter()
            .map(|frame| frame.iter().map(|body| body.summary).collect())
            .collect();
        Ok(Self {
            header: StressHeader {
                description,
                recovery: RECOVERY.into(),
                bodies,
                channels: channel_list,
                frames: frames.len(),
                times,
                summaries,
                run: None,
                volume: None,
            },
            frames,
            lattices: None,
        })
    }

    /// The same file with each body's lattice (version 3): `lattices` from
    /// [`StressRecorder::lattices`], and every frame's lattice stress
    /// recorded ([`StressRecorder::with_lattice`]).
    pub fn with_lattice(mut self, lattices: Vec<BrickLattice>) -> Result<Self, TissueStressError> {
        let check = |what, expected: usize, found: usize| {
            if expected == found {
                Ok(())
            } else {
                Err(TissueStressError::WrongLength {
                    what,
                    expected,
                    found,
                })
            }
        };
        check("lattices", self.header.bodies.len(), lattices.len())?;
        let mut sizes = Vec::with_capacity(lattices.len());
        for (b, lattice) in lattices.iter().enumerate() {
            check("brick fills", lattice.bricks.len(), lattice.fill.len())?;
            let nodes = lattice
                .bricks
                .iter()
                .flatten()
                .map(|&n| n as usize + 1)
                .max()
                .unwrap_or(0);
            let mut size = VolumeBody {
                nodes,
                bricks: lattice.bricks.len(),
            };
            for frame in &self.frames {
                let volume = frame.get(b).and_then(|body| body.volume.as_ref()).ok_or(
                    TissueStressError::WrongLength {
                        what: "lattice frames",
                        expected: self.frames.len(),
                        found: 0,
                    },
                )?;
                size.nodes = size.nodes.max(volume.positions.len());
                check("node positions", size.nodes, volume.positions.len())?;
                check("nodal channels", RECORDED.len(), volume.nodal.len())?;
                check("raw channels", RECORDED.len(), volume.raw.len())?;
                for channel in &volume.nodal {
                    check("nodal values", size.nodes, channel.len())?;
                }
                for channel in &volume.raw {
                    check("brick values", size.bricks, channel.len())?;
                }
            }
            sizes.push(size);
        }
        self.header.volume = Some(VolumeHeader {
            bodies: sizes,
            channels: RECORDED.iter().map(|q| q.key().to_string()).collect(),
            nodal: NODAL.into(),
            raw: RAW.into(),
        });
        self.lattices = Some(lattices);
        Ok(self)
    }

    /// The same file naming the recording it accompanies: `identity` is
    /// [`RunIdentity::of_recording_file`] of the recording's bytes as
    /// written.
    pub fn for_run(mut self, identity: RunIdentity) -> Self {
        self.header.run = Some(identity);
        self
    }

    /// The file's bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>, TissueStressError> {
        let header = serde_json::to_vec(&self.header)
            .map_err(|error| TissueStressError::Header(error.to_string()))?;
        let length = u32::try_from(header.len())
            .map_err(|_| TissueStressError::Header("the header is too long".into()))?;
        let lattices = match (&self.lattices, &self.header.volume) {
            (Some(lattices), Some(_)) => Some(lattices),
            (None, None) => None,
            _ => {
                return Err(TissueStressError::Header(
                    "the lattice and its header must be given together".into(),
                ))
            }
        };
        let version: u32 = if lattices.is_some() {
            STRESS_VERSION
        } else {
            2
        };
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&version.to_le_bytes());
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(&header);
        if let Some(lattices) = lattices {
            for lattice in lattices {
                for brick in &lattice.bricks {
                    for node in brick {
                        bytes.extend_from_slice(&node.to_le_bytes());
                    }
                }
                for fill in &lattice.fill {
                    bytes.extend_from_slice(&fill.to_le_bytes());
                }
            }
        }
        let channel = |bytes: &mut Vec<u8>, values: &[f64]| {
            let (low, high) = range(values);
            bytes.extend_from_slice(&(low as f32).to_le_bytes());
            bytes.extend_from_slice(&(high as f32).to_le_bytes());
            let (low, high) = (f64::from(low as f32), f64::from(high as f32));
            for &value in values {
                bytes.push(quantise(value, low, high));
            }
        };
        for frame in &self.frames {
            for body in frame {
                for values in &body.channels {
                    channel(&mut bytes, values);
                }
                let Some(volume) = body.volume.as_ref().filter(|_| lattices.is_some()) else {
                    continue;
                };
                let mut low = [f64::INFINITY; 3];
                let mut high = [f64::NEG_INFINITY; 3];
                for p in &volume.positions {
                    for axis in 0..3 {
                        low[axis] = low[axis].min(p[axis]);
                        high[axis] = high[axis].max(p[axis]);
                    }
                }
                let (low, high) = if volume.positions.is_empty() {
                    ([0.0_f32; 3], [0.0_f32; 3])
                } else {
                    (low.map(|v| v as f32), high.map(|v| v as f32))
                };
                for v in low.iter().chain(&high) {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
                for p in &volume.positions {
                    for axis in 0..3 {
                        let (lo, hi) = (f64::from(low[axis]), f64::from(high[axis]));
                        bytes.extend_from_slice(&quantise16(p[axis], lo, hi).to_le_bytes());
                    }
                }
                for values in volume.nodal.iter().chain(&volume.raw) {
                    channel(&mut bytes, values);
                }
            }
        }
        Ok(bytes)
    }

    /// Reads a file written by [`Self::to_bytes`]. Values come back to
    /// within half a step of 1/255 of their range.
    pub fn from_bytes(mut bytes: &[u8]) -> Result<Self, TissueStressError> {
        let bytes = &mut bytes;
        let mut take = |count: usize| -> Result<&[u8], TissueStressError> {
            if bytes.len() < count {
                return Err(TissueStressError::Truncated {
                    needed: count,
                    found: bytes.len(),
                });
            }
            let (head, tail) = bytes.split_at(count);
            *bytes = tail;
            Ok(head)
        };
        if take(MAGIC.len()).map_err(|_| TissueStressError::NotAStressFile)? != MAGIC {
            return Err(TissueStressError::NotAStressFile);
        }
        let word = |raw: &[u8]| u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        let version = word(take(4)?);
        if !READ_VERSIONS.contains(&version) {
            return Err(TissueStressError::Version { found: version });
        }
        let length = word(take(4)?) as usize;
        let header: StressHeader = serde_json::from_slice(take(length)?)
            .map_err(|error| TissueStressError::Header(error.to_string()))?;
        if version == 1 && header.run.is_some() {
            return Err(TissueStressError::Header(
                "a version 1 header cannot name its run".into(),
            ));
        }
        if (version == 3) != header.volume.is_some() {
            return Err(TissueStressError::Header(
                "a version 3 header, and only one, describes the lattice".into(),
            ));
        }
        let float = |raw: &[u8]| f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        let lattices = match &header.volume {
            None => None,
            Some(volume) => {
                if volume.bodies.len() != header.bodies.len()
                    || volume.channels.len() != RECORDED.len()
                {
                    return Err(TissueStressError::Header(
                        "the lattice does not fit the bodies or the channels".into(),
                    ));
                }
                let mut lattices = Vec::with_capacity(volume.bodies.len());
                for size in &volume.bodies {
                    let raw = take(32 * size.bricks)?;
                    let bricks: Vec<[u32; 8]> = raw
                        .chunks_exact(32)
                        .map(|brick| std::array::from_fn(|c| word(&brick[4 * c..4 * c + 4])))
                        .collect();
                    if bricks.iter().flatten().any(|&n| n as usize >= size.nodes) {
                        return Err(TissueStressError::Header(
                            "a brick names a node the lattice does not have".into(),
                        ));
                    }
                    let fill = take(4 * size.bricks)?.chunks_exact(4).map(float).collect();
                    lattices.push(BrickLattice { bricks, fill });
                }
                Some(lattices)
            }
        };
        let channel_count = header.channels.len();
        let mut frames = Vec::with_capacity(header.frames);
        for f in 0..header.frames {
            let mut frame = Vec::with_capacity(header.bodies.len());
            for (b, body) in header.bodies.iter().enumerate() {
                let mut channels = Vec::with_capacity(channel_count);
                for _ in 0..channel_count {
                    let raw = take(8)?;
                    let low = f64::from(f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]));
                    let high = f64::from(f32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]));
                    channels.push(
                        take(body.vertices)?
                            .iter()
                            .map(|&n| low + f64::from(n) / 255.0 * (high - low))
                            .collect(),
                    );
                }
                let summary = header
                    .summaries
                    .get(f)
                    .and_then(|list| list.get(b))
                    .copied()
                    .unwrap_or_default();
                let volume = match header.volume.as_ref().and_then(|v| v.bodies.get(b)) {
                    None => None,
                    Some(size) => {
                        let raw = take(24)?;
                        let low: [f64; 3] =
                            std::array::from_fn(|a| f64::from(float(&raw[4 * a..4 * a + 4])));
                        let high: [f64; 3] = std::array::from_fn(|a| {
                            f64::from(float(&raw[12 + 4 * a..12 + 4 * a + 4]))
                        });
                        let raw = take(6 * size.nodes)?;
                        let positions = raw
                            .chunks_exact(6)
                            .map(|p| {
                                std::array::from_fn(|a| {
                                    let n = u16::from_le_bytes([p[2 * a], p[2 * a + 1]]);
                                    low[a] + f64::from(n) / 65535.0 * (high[a] - low[a])
                                })
                            })
                            .collect();
                        let mut read = |count: usize| -> Result<Vec<f64>, TissueStressError> {
                            let raw = take(8)?;
                            let low = f64::from(float(&raw[0..4]));
                            let high = f64::from(float(&raw[4..8]));
                            Ok(take(count)?
                                .iter()
                                .map(|&n| low + f64::from(n) / 255.0 * (high - low))
                                .collect())
                        };
                        let nodal = (0..RECORDED.len())
                            .map(|_| read(size.nodes))
                            .collect::<Result<_, _>>()?;
                        let raw = (0..RECORDED.len())
                            .map(|_| read(size.bricks))
                            .collect::<Result<_, _>>()?;
                        Some(VolumeStress {
                            positions,
                            nodal,
                            raw,
                        })
                    }
                };
                frame.push(BodyStress {
                    channels,
                    summary,
                    volume,
                });
            }
            frames.push(frame);
        }
        if !bytes.is_empty() {
            return Err(TissueStressError::TrailingBytes { found: bytes.len() });
        }
        Ok(Self {
            header,
            frames,
            lattices,
        })
    }
}

/// The smallest and largest finite value of `values` (zeros when none).
fn range(values: &[f64]) -> (f64, f64) {
    let finite = values.iter().copied().filter(|v| v.is_finite());
    let low = finite.clone().fold(f64::INFINITY, f64::min);
    let high = finite.fold(f64::NEG_INFINITY, f64::max);
    if low.is_finite() && high.is_finite() {
        (low, high)
    } else {
        (0.0, 0.0)
    }
}

/// `value` as a step from 0 to 65535 between `low` and `high`.
fn quantise16(value: f64, low: f64, high: f64) -> u16 {
    if high <= low || high.is_nan() || low.is_nan() || !value.is_finite() {
        return 0;
    }
    ((value - low) / (high - low) * 65535.0)
        .round()
        .clamp(0.0, 65535.0) as u16
}

/// `value` as a step from 0 to 255 between `low` and `high`.
fn quantise(value: f64, low: f64, high: f64) -> u8 {
    if high <= low || high.is_nan() || low.is_nan() || !value.is_finite() {
        return 0;
    }
    ((value - low) / (high - low) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(vertices: usize, shift: f64) -> BodyStress {
        let count = channels().len();
        BodyStress {
            channels: (0..count)
                .map(|c| {
                    (0..vertices)
                        .map(|v| (c as f64 - 3.0) * 1e4 + v as f64 * 250.0 + shift)
                        .collect()
                })
                .collect(),
            summary: BodySummary {
                activation: 0.5,
                muscle_nominal_active_mean: 1.25e5,
                ..BodySummary::default()
            },
            volume: None,
        }
    }

    /// [`body`] with a lattice of two bricks sharing a face (12 nodes).
    fn body_with_lattice(vertices: usize, shift: f64) -> BodyStress {
        let mut made = body(vertices, shift);
        made.volume = Some(VolumeStress {
            positions: (0..12)
                .map(|n| {
                    [
                        0.008 * (n % 3) as f64 + shift * 1e-4,
                        0.008 * ((n / 3) % 2) as f64,
                        0.008 * (n / 6) as f64 + 1.1,
                    ]
                })
                .collect(),
            nodal: (0..RECORDED.len())
                .map(|c| {
                    (0..12)
                        .map(|n| c as f64 * 1e3 + n as f64 * 10.0 + shift)
                        .collect()
                })
                .collect(),
            raw: (0..RECORDED.len())
                .map(|c| vec![c as f64 * 1e3 - 5.0, c as f64 * 1e3 + 5.0 + shift])
                .collect(),
        });
        made
    }

    fn two_bricks() -> BrickLattice {
        BrickLattice {
            bricks: vec![[0, 1, 3, 4, 6, 7, 9, 10], [1, 2, 4, 5, 7, 8, 10, 11]],
            fill: vec![1.0, 0.25],
        }
    }

    #[test]
    fn a_version_3_file_keeps_the_lattice_beside_the_surface() -> Result<(), TissueStressError> {
        let made = StressRecording::new(
            "two frames, one body with its lattice".into(),
            vec![StressBody {
                name: "one".into(),
                vertices: 4,
            }],
            vec![0.0, 0.05],
            vec![
                vec![body_with_lattice(4, 0.0)],
                vec![body_with_lattice(4, 2.0)],
            ],
        )?
        .with_lattice(vec![two_bricks()])?;
        let bytes = made.to_bytes()?;
        assert_eq!(bytes.get(8..12), Some(&3u32.to_le_bytes()[..]));
        let read = StressRecording::from_bytes(&bytes)?;
        assert_eq!(read.header, made.header);
        assert_eq!(read.lattices, made.lattices);
        for (a, b) in read
            .frames
            .iter()
            .flatten()
            .zip(made.frames.iter().flatten())
        {
            let (Some(a), Some(b)) = (&a.volume, &b.volume) else {
                panic!("the lattice is lost");
            };
            for (p, q) in a.positions.iter().zip(&b.positions) {
                for axis in 0..3 {
                    // 1/65535 of a 16 mm box: a quarter of a micrometre.
                    assert!((p[axis] - q[axis]).abs() < 2e-7, "{p:?} {q:?}");
                }
            }
            for (found, written) in a
                .nodal
                .iter()
                .chain(&a.raw)
                .zip(b.nodal.iter().chain(&b.raw))
            {
                let (low, high) = range(written);
                for (x, y) in found.iter().zip(written) {
                    assert!((x - y).abs() <= 0.5 / 255.0 * (high - low) * 1.0001 + 1e-6);
                }
            }
        }
        // Size: version 2's, the bricks once, and per frame the box, the
        // positions and the nine nodal and nine brick channels.
        let header = serde_json::to_vec(&made.header)
            .map_err(|error| TissueStressError::Header(error.to_string()))?;
        let surface = 11 * (8 + 4);
        let lattice = 24 + 6 * 12 + 9 * (8 + 12) + 9 * (8 + 2);
        assert_eq!(
            bytes.len(),
            16 + header.len() + 2 * (32 + 4) + 2 * (surface + lattice)
        );
        // A version 3 file cut short or claiming to be version 2 is refused.
        assert!(StressRecording::from_bytes(&bytes[..bytes.len() - 3]).is_err());
        let mut claimed = bytes;
        claimed[8] = 2;
        assert!(matches!(
            StressRecording::from_bytes(&claimed),
            Err(TissueStressError::Header(_))
        ));
        // Without the lattice the writer still writes version 2.
        let plain = StressRecording::new(
            String::new(),
            vec![StressBody {
                name: "one".into(),
                vertices: 4,
            }],
            vec![0.0],
            vec![vec![body(4, 0.0)]],
        )?;
        assert_eq!(plain.to_bytes()?.get(8..12), Some(&2u32.to_le_bytes()[..]));
        // A lattice that does not fit the frames is refused.
        let unfit = StressRecording::new(
            String::new(),
            vec![StressBody {
                name: "one".into(),
                vertices: 4,
            }],
            vec![0.0],
            vec![vec![body(4, 0.0)]],
        )?
        .with_lattice(vec![two_bricks()]);
        assert!(unfit.is_err());
        Ok(())
    }

    #[test]
    fn a_brick_s_raw_value_is_that_of_its_mean_stress() {
        use nalgebra::{Matrix3, Vector3};
        let point = |sxx: f64, active: f64| stress::PointStress {
            cauchy: Matrix3::new(sxx, 2.0, 0.0, 2.0, -1.0, 0.0, 0.0, 0.0, 3.0),
            volume_ratio: 1.0,
            fibre: Some(stress::FibreStress {
                direction: Vector3::x(),
                stretch: 1.0,
                active,
                passive: 1.0,
                nominal_active: active,
                nominal_passive: 1.0,
            }),
        };
        let element = stress::ElementStress {
            points: std::array::from_fn(|g| point(if g % 2 == 0 { 4.0 } else { 6.0 }, g as f64)),
            volume_ratio: 1.0,
            pressure: -7.0,
        };
        assert_eq!(brick_value(&element, Quantity::Pressure, 0.0), -7.0);
        assert!((brick_value(&element, Quantity::FibreActive, 0.0) - 3.5).abs() < 1e-12);
        // σxx averages to 5: the normal stress along x, and the shear along
        // it is the 2 Pa of σxy.
        assert!((brick_value(&element, Quantity::FibreNormal, 0.0) - 5.0).abs() < 1e-12);
        assert!((brick_value(&element, Quantity::FibreShear, 0.0) - 2.0).abs() < 1e-12);
        assert_eq!(brick_value(&element, Quantity::Error, 9.0), 9.0);
    }

    #[test]
    fn a_stress_file_survives_writing_and_reading() -> Result<(), TissueStressError> {
        let recording = StressRecording::new(
            "two frames of two bodies".into(),
            vec![
                StressBody {
                    name: "first".into(),
                    vertices: 5,
                },
                StressBody {
                    name: "second".into(),
                    vertices: 2,
                },
            ],
            vec![0.0, 0.05],
            vec![
                vec![body(5, 0.0), body(2, 10.0)],
                vec![body(5, 3.0), body(2, -7.0)],
            ],
        )?;
        let bytes = recording.to_bytes()?;
        let read = StressRecording::from_bytes(&bytes)?;
        assert_eq!(read.header, recording.header);
        for (a, b) in read
            .frames
            .iter()
            .flatten()
            .zip(recording.frames.iter().flatten())
        {
            assert_eq!(a.summary, b.summary);
            for (found, written) in a.channels.iter().zip(&b.channels) {
                let (low, high) = range(written);
                for (x, y) in found.iter().zip(written) {
                    assert!((x - y).abs() <= 0.5 / 255.0 * (high - low) * 1.0001 + 1e-6);
                }
            }
        }
        // Size: 16 bytes, the header, and per frame, body and channel 8
        // bytes of range and one byte per vertex.
        let header = serde_json::to_vec(&recording.header)
            .map_err(|error| TissueStressError::Header(error.to_string()))?;
        assert_eq!(bytes.len(), 16 + header.len() + 2 * 11 * (8 + 5 + 8 + 2));
        // Damaged files are refused.
        assert!(matches!(
            StressRecording::from_bytes(&bytes[..bytes.len() - 1]),
            Err(TissueStressError::Truncated { .. })
        ));
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(matches!(
            StressRecording::from_bytes(&longer),
            Err(TissueStressError::TrailingBytes { found: 1 })
        ));
        let mut other = bytes.clone();
        other[8] = 9;
        assert!(matches!(
            StressRecording::from_bytes(&other),
            Err(TissueStressError::Version { found: 9 })
        ));
        assert!(matches!(
            StressRecording::from_bytes(b"KENRUN\0\0...."),
            Err(TissueStressError::NotAStressFile)
        ));
        // Version 1 files, written before a stress file named its run, still
        // read: the frames are laid out the same and the header has no
        // `run`.
        let mut old = bytes;
        old[8] = 1;
        let read = StressRecording::from_bytes(&old)?;
        assert_eq!(read.header.run, None);
        assert_eq!(read.frames.len(), 2);
        Ok(())
    }

    #[test]
    fn a_stress_file_names_the_run_it_was_written_with() -> Result<(), TissueStressError> {
        let identity = RunIdentity {
            recording_version: 2,
            recording_sha256: "ab".repeat(32),
        };
        let file = StressRecording::new(
            "one frame".into(),
            vec![StressBody {
                name: "one".into(),
                vertices: 3,
            }],
            vec![0.0],
            vec![vec![body(3, 0.0)]],
        )?
        .for_run(identity.clone());
        let bytes = file.to_bytes()?;
        assert_eq!(bytes.get(8..12), Some(&2u32.to_le_bytes()[..]));
        let read = StressRecording::from_bytes(&bytes)?;
        assert_eq!(read.header.run, Some(identity));
        // A file that says it is version 1 cannot name a run.
        let mut claimed = bytes;
        claimed[8] = 1;
        assert!(matches!(
            StressRecording::from_bytes(&claimed),
            Err(TissueStressError::Header(_))
        ));
        Ok(())
    }

    #[test]
    fn frames_that_do_not_fit_the_bodies_are_refused() {
        let made = StressRecording::new(
            String::new(),
            vec![StressBody {
                name: "one".into(),
                vertices: 3,
            }],
            vec![0.0],
            vec![vec![body(4, 0.0)]],
        );
        assert!(matches!(
            made,
            Err(TissueStressError::WrongLength {
                what: "vertices",
                ..
            })
        ));
    }
}
