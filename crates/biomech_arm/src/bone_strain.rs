//! Strain in the humerus, ulna and radius after a run, and how far their
//! bending moves the hand: [`biomech::bone`] applied to the arm.
//!
//! The arm's bones stay rigid in the dynamics (R18f's recommendation,
//! approved by the owner on 2026-11-18). After a run, each state is taken
//! again: the muscles' pulls where their paths touch the bones, the weight
//! and the inertial force of every body, and from them the force and moment
//! across a row of sections along each long bone. Beam theory then gives the
//! axial, bending and shear strain at each section and the hand's
//! displacement from where rigid bones put it.
//!
//! Two segments are analysed:
//!
//! - the **humerus**, from the shoulder to the elbow, carrying the forearm
//!   and the hand;
//! - the **forearm**, the ulna and radius side by side from the elbow to the
//!   wrist, carrying the hand. It needs the forearm's pronation to be held,
//!   as it is in the curls: the two bones are cut by the same planes and
//!   must keep their places relative to each other.
//!
//! The bone surfaces are the atlas files themselves (BodyParts3D release
//! 4.0: humerus `FJ3368`, ulna `FJ3391`, radius `FJ3349`, CC BY 4.0), the
//! closed meshes R18f measured, except the ulna, which is the model's
//! corrected one (`crate::bone_surfaces`, joint round 14). The caller reads
//! them and passes their text; nothing here reads files.
//!
//! The muscle forces enter on the line model's paths: for a tissue
//! recording, the pull each body put on its insertion is applied along the
//! line muscle of the same name. A fleshy origin spread along the shaft
//! (brachialis on the humerus) is then one point, which overstates the
//! bending near it (R18f section 4.3).

use biomech::bone::beam::{BeamSettings, SectionLoad, StationStrain};
use biomech::bone::frame::{ForearmFrame, Joining, PronationHold};
use biomech::bone::loads::{
    muscle_point_loads, Accelerations, BoneSegment, SegmentLinks, SegmentState,
};
use biomech::bone::material::{CorticalBone, IN_VIVO_CEILING};
use biomech::bone::section::{station_fractions, Member, SegmentGeometry, Torsion, Wall};
use biomech::bone::BoneError;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::{parse_obj, ObjError};
use nalgebra::{DVector, Vector3};
use serde::{Deserialize, Serialize};

use crate::tissue_recording::Recording;
use crate::Arm;

/// The atlas files of the three long bones.
pub const HUMERUS_FILE: &str = "FJ3368";
pub const ULNA_FILE: &str = "FJ3391";
pub const RADIUS_FILE: &str = "FJ3349";

/// Vertices this close are one (R18f welds at 1e-4 mm): metres.
const WELD: f64 = 1e-7;

/// How finely a segment is cut: 61 sections, from 2 to 98 % of its length,
/// as R18f's profiles.
pub const STATIONS: usize = 60;

/// Pieces each body's mass is spread over along its bone.
const MASS_SLICES: usize = 200;

/// Diaphysis range over which peak strains are reported: the shaft, where
/// a hollow beam is a fair picture (R18f reports 25–75 %).
pub const SHAFT: [f64; 2] = [0.25, 0.75];

#[derive(Debug, thiserror::Error)]
pub enum BoneStrainError {
    #[error("bone surface `{file}`: {source}")]
    Obj { file: String, source: ObjError },
    #[error("bone surface `{0}` is not a valid mesh")]
    Mesh(String),
    #[error("the arm has no body `{0}`")]
    NoBody(String),
    #[error("the arm has no landmark `{0}`")]
    NoLandmark(String),
    #[error("the arm has no line muscle `{0}` for a recorded body")]
    NoMuscle(String),
    #[error("`{file}`: {reason}")]
    File { file: String, reason: String },
    #[error(transparent)]
    Bone(#[from] BoneError),
    #[error(transparent)]
    Skeleton(#[from] biomech::multibody::MultibodyError),
}

/// How the ulna's cortical wall varies along its diaphysis, measured on the
/// CT of nine MULTIS donors (bone round 2; `multis-simtk`, CC BY 4.0;
/// `tools/research/bone2/multis_walls_summary.csv`): the donors' mean
/// model-equivalent wall in each tenth of the length from 0.2 to 0.8, at the
/// tenth's middle, over the mean of the six. It thins distally: 3.25 mm at a
/// quarter of the length, 2.51 mm at three quarters.
pub const ULNA_WALL_PROFILE: [(f64, f64); 6] = [
    (0.25, 1.106),
    (0.35, 1.076),
    (0.45, 1.021),
    (0.55, 0.982),
    (0.65, 0.958),
    (0.75, 0.857),
];

/// The radius's, as [`ULNA_WALL_PROFILE`]: nearly uniform (2.91–3.07 mm)
/// until it thins towards the distal metaphysis (2.62 mm at 0.75).
pub const RADIUS_WALL_PROFILE: [(f64, f64); 6] = [
    (0.25, 0.998),
    (0.35, 1.004),
    (0.45, 1.006),
    (0.55, 1.052),
    (0.65, 1.043),
    (0.75, 0.898),
];

/// How the forearm carries a torque about its axis: for the twist in the
/// hand-position error and, since bone round 4, for the strains.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ForearmTorsion {
    /// The ulna and radius as two tubes in parallel, `T / (G Σ J)` at each
    /// station, each bone's share of the torque in proportion to its
    /// torsion constant (bone rounds 1–2).
    Tubes,
    /// The two bones as a joined frame (`biomech::bone::frame`, bone round
    /// 2; built into the budget in bone round 3): ulna clamped at the elbow,
    /// radial head held in place, the DRUJ and the membrane's central band
    /// as springs (N/m), and pronation held where the model's pronation
    /// joint is (its centre, at the radial head). Each station's torque is
    /// applied to the bone that carries it (the hand's to the radius), and
    /// the hand turns with the radius. Since bone round 4 each bone's
    /// strain takes what the frame puts in it: its own torsion, and the
    /// bending, stretch and shear with which the pivots make the two bones
    /// share the torque, in place of the tubes' shares.
    Frame { druj: f64, membrane: f64 },
}

/// The frame's joint stiffnesses, N/m: the DRUJ's transverse stiffness
/// (`lamas2023` Table 1, 18–24 N/mm, R18d) and the membrane's central band
/// (`carrillo2020`, 34–44 N/mm on its linear branch, R18d); the middle of
/// each range for the central set, its ends for the soft and stiff sets.
pub const FRAME_CENTRAL: ForearmTorsion = ForearmTorsion::Frame {
    druj: 21e3,
    membrane: 39e3,
};
pub const FRAME_SOFT: ForearmTorsion = ForearmTorsion::Frame {
    druj: 18e3,
    membrane: 34e3,
};
pub const FRAME_STIFF: ForearmTorsion = ForearmTorsion::Frame {
    druj: 24e3,
    membrane: 44e3,
};

/// Wall thicknesses and material: one end of the range of what is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneAssumptions {
    /// Humerus diaphyseal cortex: 3.86 mm (SD 0.84, 2.46–5.07), measured on
    /// the CT of nine MULTIS donors 60–200 mm above the distal end (bone
    /// round 2), the central value since the owner's ruling of 2026-11-19;
    /// `tingart2003`'s 4.4 ± 1.0 mm (radiographs, proximal diaphysis, 19
    /// cadaver humeri; abstract only) is the cross-check and agrees within
    /// its SD. Since bone round 3 the soft and stiff ends are the CT's
    /// thinnest and thickest, 2.46 and 5.07 mm, as the forearm walls are;
    /// Tingart's ±1 SD (3.4–5.4 mm) is the cross-check.
    pub humerus_wall: f64,
    /// Ulna and radius diaphyseal cortex, the mean over 20–80 % of the
    /// length. Measured in bone round 2 (MULTIS CT, nine donors); R18f's
    /// judgement was 2.5 mm for both.
    pub ulna_wall: f64,
    pub radius_wall: f64,
    /// Whether the forearm walls follow the measured profiles along the
    /// shaft ([`ULNA_WALL_PROFILE`], [`RADIUS_WALL_PROFILE`]) or are uniform.
    pub forearm_profiles: bool,
    /// Shell round the trabecular ends (R18f judgement, 1 mm, 0.5–2).
    pub end_wall: f64,
    pub beam: BeamSettings,
    /// How the forearm carries a torque: the joined frame
    /// ([`ForearmTorsion::Frame`]), for the hand's twist since bone round 3
    /// and for the strains since bone round 4.
    pub forearm_torsion: ForearmTorsion,
}

impl BoneAssumptions {
    /// The central values. Forearm walls as measured in bone round 2: the
    /// mean of nine donors' model-equivalent walls over 20–80 % of each
    /// bone, ulna 2.94 mm (SD 0.49), radius 2.92 mm (SD 0.51), with the
    /// measured profiles. Humerus 3.86 mm (MULTIS CT; `tingart2003` 4.4 mm
    /// as the cross-check). Bredt's (softer)
    /// torsion constant.
    pub const fn central() -> Self {
        Self {
            humerus_wall: 3.86e-3,
            ulna_wall: 2.94e-3,
            radius_wall: 2.92e-3,
            forearm_profiles: true,
            end_wall: 1.0e-3,
            beam: BeamSettings {
                material: CorticalBone::central(),
                torsion: Torsion::Bredt,
            },
            forearm_torsion: FRAME_CENTRAL,
        }
    }

    /// Everything at its soft end: thin walls, E 14 GPa, Bredt. The walls
    /// are the thinnest donor's: humerus 2.46 mm, ulna 2.20, radius 2.07 mm
    /// (forearm: donor 004). The frame's springs at the soft end of their
    /// ranges.
    pub const fn soft() -> Self {
        Self {
            humerus_wall: 2.46e-3,
            ulna_wall: 2.20e-3,
            radius_wall: 2.07e-3,
            forearm_profiles: true,
            end_wall: 0.5e-3,
            beam: BeamSettings {
                material: CorticalBone::soft(),
                torsion: Torsion::Bredt,
            },
            forearm_torsion: FRAME_SOFT,
        }
    }

    /// Everything at its stiff end: thick walls, E 22 GPa, G 6.07 GPa, the
    /// polar moment. The walls are the thickest donor's: humerus 5.07 mm,
    /// ulna 3.67, radius 3.76 mm (forearm: donor 012). The frame's springs
    /// at the stiff end of their ranges.
    pub const fn stiff() -> Self {
        Self {
            humerus_wall: 5.07e-3,
            ulna_wall: 3.67e-3,
            radius_wall: 3.76e-3,
            forearm_profiles: true,
            end_wall: 2.0e-3,
            beam: BeamSettings {
                material: CorticalBone::stiff(),
                torsion: Torsion::Polar,
            },
            forearm_torsion: FRAME_STIFF,
        }
    }

    /// The three sets, softest first, with their names.
    pub const fn range() -> [(&'static str, Self); 3] {
        [
            ("soft", Self::soft()),
            ("central", Self::central()),
            ("stiff", Self::stiff()),
        ]
    }

    /// R18f's (bone round 1's) set, before the forearm walls were measured:
    /// both forearm walls a uniform 2.5 mm (judgement); `soft` and `stiff`
    /// had 1.5 and 3.5 mm. Kept to compare with.
    pub const fn r18f(set: Self, forearm_wall: f64) -> Self {
        Self {
            ulna_wall: forearm_wall,
            radius_wall: forearm_wall,
            forearm_profiles: false,
            ..set
        }
    }

    /// `set` with the forearm twisting as two parallel tubes (bone rounds
    /// 1–2), to compare with the joined frame.
    pub const fn tubes(set: Self) -> Self {
        Self {
            forearm_torsion: ForearmTorsion::Tubes,
            ..set
        }
    }

    /// `set` with bone round 2's humerus ends, `tingart2003`'s ±1 SD (3.4
    /// and 5.4 mm), for the cross-check.
    pub const fn tingart(set: Self, humerus_wall: f64) -> Self {
        Self {
            humerus_wall,
            ..set
        }
    }
}

/// The text of the three atlas files.
#[derive(Clone, Copy, Debug)]
pub struct BoneFiles<'a> {
    pub humerus: &'a str,
    pub ulna: &'a str,
    pub radius: &'a str,
}

/// An atlas bone in the frame of a link whose origin is `origin` (world
/// metres) and whose axes are the world's in the reference pose: atlas
/// millimetres (x to the body's left, y back, z up) to world metres (x
/// forward, y up, z to the right), vertices within 1e-4 mm welded, and
/// triangles that collapse dropped.
pub fn atlas_bone(
    text: &str,
    file: &str,
    origin: &Vector3<f64>,
) -> Result<TriangleMesh, BoneStrainError> {
    let atlas = parse_obj(text).map_err(|source| BoneStrainError::Obj {
        file: file.into(),
        source,
    })?;
    let snap = |x: f64| (x / WELD).round() * WELD;
    let vertices: Vec<Vector3<f64>> = atlas
        .vertices()
        .iter()
        .map(|v| {
            let world = Vector3::new(-v.y, v.z, -v.x) * 1e-3;
            world.map(snap) - origin
        })
        .collect();
    let mesh = TriangleMesh::new(vertices, atlas.triangles().to_vec())
        .map_err(|_| BoneStrainError::Mesh(file.into()))?
        .welded();
    let kept: Vec<[u32; 3]> = mesh
        .triangles()
        .iter()
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
        .copied()
        .collect();
    TriangleMesh::new(mesh.vertices().to_vec(), kept)
        .map_err(|_| BoneStrainError::Mesh(file.into()))
}

/// The humerus and forearm of an arm, ready to analyse.
#[derive(Clone, Debug)]
pub struct ArmBones {
    pub humerus: BoneSegment,
    pub forearm: BoneSegment,
    /// The point whose displacement is the error budget: the landmark
    /// `grip` on the hand (link, point in its frame).
    pub hand: (usize, Vector3<f64>),
    pub assumptions: BoneAssumptions,
    /// The forearm as a joined frame, factorised, when
    /// [`BoneAssumptions::forearm_torsion`] asks for it.
    pub forearm_frame: Option<ForearmFrame>,
}

/// One segment's peaks in one state, over the shaft ([`SHAFT`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentPeak {
    /// Largest tensile and compressive (negative) axial strain.
    pub tension: f64,
    pub compression: f64,
    /// Largest shear and principal strain.
    pub shear: f64,
    pub principal: f64,
    /// Where the largest axial strain in size is: member and its own
    /// fraction of length from the proximal end.
    pub member: usize,
    pub fraction: f64,
    /// Angle the distal end turns relative to the proximal end (bending and
    /// twist), radians, and the twist alone.
    pub rotation: f64,
    pub twist: f64,
    /// Size of the proximal joint's reaction force, N.
    pub joint_force: f64,
}

/// One state of the arm's bones.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneFrame {
    pub humerus: SegmentState,
    pub forearm: SegmentState,
    pub humerus_peak: SegmentPeak,
    pub forearm_peak: SegmentPeak,
    /// Displacement of the hand's grip from where rigid bones put it, world
    /// frame, m: the error budget.
    pub hand_error: Vector3<f64>,
}

/// Bodies whose chain of parents reaches `ancestor`.
fn descendants(arm: &Arm, ancestor: &str) -> Vec<String> {
    let parent = |name: &str| {
        arm.definition
            .bodies
            .iter()
            .find(|b| b.name == name)
            .and_then(|b| b.parent.clone())
    };
    arm.definition
        .bodies
        .iter()
        .filter(|body| {
            let mut at = body.parent.clone();
            let mut steps = 0;
            while let Some(name) = at {
                if name == ancestor {
                    return true;
                }
                steps += 1;
                if steps > arm.definition.bodies.len() {
                    return false;
                }
                at = parent(&name);
            }
            false
        })
        .map(|body| body.name.clone())
        .collect()
}

impl ArmBones {
    /// Builds the segments of `arm` from the atlas files' text.
    pub fn new(
        arm: &Arm,
        files: &BoneFiles<'_>,
        assumptions: BoneAssumptions,
    ) -> Result<Self, BoneStrainError> {
        let body = |name: &str| {
            arm.body(name)
                .ok_or_else(|| BoneStrainError::NoBody(name.into()))
        };
        let centre = |name: &str| {
            arm.definition
                .bodies
                .iter()
                .find(|b| b.name == name)
                .map(|b| Vector3::from(b.joint_centre))
                .ok_or_else(|| BoneStrainError::NoBody(name.into()))
        };
        let (humerus, ulna, radius) = (body("humerus")?, body("ulna")?, body("radius")?);
        let skeleton = arm.model.skeleton();
        let reference = skeleton.kinematics(&arm.reference_pose())?;
        let wall = |shaft: f64, profile: &'static [(f64, f64)]| Wall {
            shaft,
            end: assumptions.end_wall,
            profile: assumptions.forearm_profiles.then_some(profile),
        };
        let fractions = station_fractions(STATIONS);
        let links_beyond = |of: &str, except: &[&str]| -> Result<Vec<usize>, BoneStrainError> {
            descendants(arm, of)
                .iter()
                .filter(|name| !except.contains(&name.as_str()))
                .map(|name| body(name).map(|b| b.link))
                .collect()
        };

        let humerus_geometry = SegmentGeometry::new(
            &[Member {
                mesh: atlas_bone(files.humerus, HUMERUS_FILE, &humerus.reference_origin)?,
                wall: Wall::uniform(assumptions.humerus_wall, assumptions.end_wall),
            }],
            &(centre("ulna")? - centre("humerus")?),
            &fractions,
        )?;
        let humerus_segment = BoneSegment::new(
            "humerus",
            humerus_geometry,
            SegmentLinks {
                members: vec![humerus.link],
                distal: links_beyond("humerus", &[])?,
            },
            skeleton,
            &reference,
            MASS_SLICES,
        )?;

        // Both forearm bones in the ulna's frame.
        let forearm_geometry = SegmentGeometry::new(
            &[
                Member {
                    mesh: atlas_bone(files.ulna, ULNA_FILE, &ulna.reference_origin)?,
                    wall: wall(assumptions.ulna_wall, &ULNA_WALL_PROFILE),
                },
                Member {
                    mesh: atlas_bone(files.radius, RADIUS_FILE, &ulna.reference_origin)?,
                    wall: wall(assumptions.radius_wall, &RADIUS_WALL_PROFILE),
                },
            ],
            &(centre("hand")? - centre("ulna")?),
            &fractions,
        )?;
        let forearm_segment = BoneSegment::new(
            "forearm",
            forearm_geometry,
            SegmentLinks {
                members: vec![ulna.link, radius.link],
                distal: links_beyond("ulna", &["radius"])?,
            },
            skeleton,
            &reference,
            MASS_SLICES,
        )?;
        let grip = arm
            .definition
            .landmarks
            .iter()
            .find(|mark| mark.name == "grip")
            .ok_or_else(|| BoneStrainError::NoLandmark("grip".into()))?;
        let grip_body = body(&grip.body)?;
        let forearm_frame = match assumptions.forearm_torsion {
            ForearmTorsion::Tubes => None,
            ForearmTorsion::Frame { druj, membrane } => {
                // The pronation joint's centre (at the radial head) along
                // the segment's axis.
                let geometry = &forearm_segment.geometry;
                let joint = centre("radius")? - ulna.reference_origin - geometry.origin;
                Some(ForearmFrame::new(
                    geometry,
                    &assumptions.beam,
                    &Joining::Anatomical {
                        druj,
                        membrane,
                        hold: PronationHold::Joint {
                            position: joint.dot(&geometry.axis),
                        },
                    },
                )?)
            }
        };
        Ok(Self {
            humerus: humerus_segment,
            forearm: forearm_segment,
            hand: (
                grip_body.link,
                Vector3::from(grip.at) - grip_body.reference_origin,
            ),
            assumptions,
            forearm_frame,
        })
    }

    /// The joined frame's answer to `state`'s carried torques: each
    /// carrier's torque increment between stations is applied as a moment
    /// about the axis to the node of its bone at the station's distal side
    /// (the links beyond, the hand, are carried by the radius). Returns the
    /// twist about the forearm's axis at each station (rad), the ulna's up
    /// to the radius's first node and the radius's from there, which the
    /// hand follows; and at each station what each bone carries of the
    /// torque (`[station][member]`, `None` where the plane misses the bone),
    /// for the strains (bone round 4).
    pub fn frame_response(
        &self,
        frame: &ForearmFrame,
        state: &SegmentState,
    ) -> Result<FrameAnswer, BoneStrainError> {
        let count = state.carried_torques.len();
        let nodes = [frame.stations(0), frame.stations(1)];
        let nearest = |bone: usize, station: usize| -> usize {
            nodes[bone]
                .iter()
                .enumerate()
                .min_by_key(|(_, &s)| s.abs_diff(station))
                .map_or(0, |(node, _)| node)
        };
        let mut moments = [vec![0.0; nodes[0].len()], vec![0.0; nodes[1].len()]];
        for (carrier, bone) in [(0, 0), (1, 1), (2, 1)] {
            for station in 0..count {
                let here = state.carried_torques[station]
                    .get(carrier)
                    .copied()
                    .unwrap_or(0.0);
                let next = state
                    .carried_torques
                    .get(station + 1)
                    .and_then(|t| t.get(carrier).copied())
                    .unwrap_or(0.0);
                // Loads between this station and the next are on the next
                // one's side; the last station carries all beyond it.
                let at = (station + 1).min(count - 1);
                moments[bone][nearest(bone, at)] += here - next;
            }
        }
        let response = frame.respond(&moments)?;
        let radius_start = nodes[1].first().copied().unwrap_or(0);
        let twist = (0..count)
            .map(|station| {
                let bone = usize::from(station >= radius_start);
                response.turns[bone][nearest(bone, station)]
            })
            .collect();
        let mut own = vec![vec![None; 2]; count];
        for (bone, loads) in response.loads.iter().enumerate() {
            for (&station, load) in nodes[bone].iter().zip(loads) {
                if let Some(slot) = own.get_mut(station) {
                    slot[bone] = Some(*load);
                }
            }
        }
        Ok(FrameAnswer { twist, own })
    }

    /// The bones in the state `(q, q̇, q̈)` of `arm` with muscle tensions
    /// `tensions` (newtons, in the order of `arm.model.muscles()`).
    pub fn analyse(
        &self,
        arm: &Arm,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        qdd: &DVector<f64>,
        tensions: &[f64],
    ) -> Result<BoneFrame, BoneStrainError> {
        let skeleton = arm.model.skeleton();
        let motion = Accelerations::new(skeleton, q, qd, qdd)?;
        let loads = muscle_point_loads(&arm.model, motion.kinematics(), tensions)?;
        let gravity = *skeleton.gravity();
        let settings = &self.assumptions.beam;
        let humerus = self
            .humerus
            .analyse(&motion, &gravity, &loads, settings, Some(self.hand))?;
        let mut forearm =
            self.forearm
                .analyse(&motion, &gravity, &loads, settings, Some(self.hand))?;
        if let Some(frame) = &self.forearm_frame {
            let answer = self.frame_response(frame, &forearm)?;
            self.forearm
                .strain_as_joined(&mut forearm, &answer.own, settings)?;
            self.forearm
                .redeflect(&motion, &mut forearm, self.hand, &answer.twist)?;
        }
        let hand_error = humerus.world_displacement + forearm.world_displacement;
        Ok(BoneFrame {
            humerus_peak: peak(&self.humerus, &humerus),
            forearm_peak: peak(&self.forearm, &forearm),
            humerus,
            forearm,
            hand_error,
        })
    }
}

/// The joined frame's answer for one state ([`ArmBones::frame_response`]).
#[derive(Clone, Debug, PartialEq)]
pub struct FrameAnswer {
    /// The twist the hand follows at each station, rad.
    pub twist: Vec<f64>,
    /// What each bone carries at each station, `[station][member]`
    /// ([`biomech::bone::frame::FrameResponse::loads`]).
    pub own: Vec<Vec<Option<SectionLoad>>>,
}

/// A segment's largest strains over the shaft.
pub fn peak(segment: &BoneSegment, state: &SegmentState) -> SegmentPeak {
    let mut found = SegmentPeak {
        tension: 0.0,
        compression: 0.0,
        shear: 0.0,
        principal: 0.0,
        member: 0,
        fraction: 0.0,
        rotation: state.deflection.map_or(0.0, |d| d.rotation.norm()),
        twist: state.deflection.map_or(0.0, |d| d.twist),
        joint_force: state.joint.force.norm(),
    };
    let mut largest = -1.0;
    for (station, strain) in segment.geometry.stations.iter().zip(&state.strains) {
        for (member, (section, member_strain)) in
            station.sections.iter().zip(&strain.members).enumerate()
        {
            let (Some(section), Some(s)) = (section, member_strain) else {
                continue;
            };
            if !(SHAFT[0]..=SHAFT[1]).contains(&section.fraction) {
                continue;
            }
            found.tension = found.tension.max(s.tension);
            found.compression = found.compression.min(s.compression);
            found.shear = found.shear.max(s.shear);
            found.principal = found.principal.max(s.principal);
            if s.extreme().abs() > largest {
                largest = s.extreme().abs();
                found.member = member;
                found.fraction = section.fraction;
            }
        }
    }
    found
}

/// Speeds and accelerations of recorded coordinates by central differences
/// (one-sided at the ends): `(q̇, q̈)` for each sample of `q` taken at
/// `times`.
pub fn differentiate(times: &[f64], q: &[f64]) -> Vec<(f64, f64)> {
    let count = times.len().min(q.len());
    (0..count)
        .map(|k| {
            if count < 3 {
                return (0.0, 0.0);
            }
            let k = k.clamp(1, count - 2);
            let (h0, h1) = (times[k] - times[k - 1], times[k + 1] - times[k]);
            let speed = (q[k + 1] - q[k - 1]) / (h0 + h1);
            let acceleration = 2.0 * ((q[k + 1] - q[k]) / h1 - (q[k] - q[k - 1]) / h0) / (h0 + h1);
            (speed, acceleration)
        })
        .collect()
}

/// One state of an arm for the post-processor: the coordinates, their
/// speeds and accelerations, and the muscles' tensions (newtons, in the
/// order of `arm.model.muscles()`).
#[derive(Clone, Debug, PartialEq)]
pub struct ArmState {
    pub time: f64,
    pub q: DVector<f64>,
    pub qd: DVector<f64>,
    pub qdd: DVector<f64>,
    pub tensions: Vec<f64>,
}

/// States from coordinates sampled at `times`, each coordinate's speed and
/// acceleration by central differences ([`differentiate`]).
pub fn states_from_samples(
    times: &[f64],
    q: &[DVector<f64>],
    tensions: &[Vec<f64>],
) -> Vec<ArmState> {
    let count = times.len().min(q.len()).min(tensions.len());
    let dimension = q.first().map_or(0, DVector::len);
    let mut qd = vec![DVector::zeros(dimension); count];
    let mut qdd = vec![DVector::zeros(dimension); count];
    for coordinate in 0..dimension {
        let values: Vec<f64> = q.iter().take(count).map(|v| v[coordinate]).collect();
        for (k, (speed, acceleration)) in differentiate(&times[..count], &values)
            .into_iter()
            .enumerate()
        {
            qd[k][coordinate] = speed;
            qdd[k][coordinate] = acceleration;
        }
    }
    (0..count)
        .map(|k| ArmState {
            time: times[k],
            q: q[k].clone(),
            qd: qd[k].clone(),
            qdd: qdd[k].clone(),
            tensions: tensions[k].clone(),
        })
        .collect()
}

/// The states of a tissue recording on `arm`, the line model the run was
/// made with: each frame's coordinates, and each body's pull applied along
/// the line muscle of the same name (`arm` must have one for every recorded
/// body, and the recording's coordinates must be `arm`'s free coordinates,
/// in order).
pub fn recording_states(
    arm: &Arm,
    recording: &Recording,
) -> Result<Vec<ArmState>, BoneStrainError> {
    let index: Vec<usize> = recording
        .header
        .bodies
        .iter()
        .map(|body| {
            arm.muscle(&body.name)
                .ok_or_else(|| BoneStrainError::NoMuscle(body.name.clone()))
        })
        .collect::<Result<_, _>>()?;
    let muscles = arm.model.muscles().len();
    let times: Vec<f64> = recording.frames.iter().map(|f| f.time).collect();
    let q: Vec<DVector<f64>> = recording
        .frames
        .iter()
        .map(|f| DVector::from_column_slice(&f.q))
        .collect();
    let tensions: Vec<Vec<f64>> = recording
        .frames
        .iter()
        .map(|frame| {
            let mut tensions = vec![0.0; muscles];
            for (&muscle, &pull) in index.iter().zip(&frame.pulls) {
                tensions[muscle] = pull;
            }
            tensions
        })
        .collect();
    Ok(states_from_samples(&times, &q, &tensions))
}

/// A run's largest values in one set of assumptions, each with the time it
/// happens. Strains are signed (compression negative); the hand error is
/// the size of the grip's displacement, m; rotations and twists in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunPeaks {
    pub humerus: (f64, f64),
    pub forearm: (f64, f64),
    /// Which forearm bone the forearm peak is in (0 ulna, 1 radius).
    pub forearm_member: usize,
    pub hand: (f64, f64),
    pub humerus_rotation: (f64, f64),
    pub forearm_rotation: (f64, f64),
    pub humerus_twist: (f64, f64),
    pub forearm_twist: (f64, f64),
    pub humerus_shear: f64,
    pub forearm_shear: f64,
}

fn larger(slot: &mut (f64, f64), value: f64, time: f64) -> bool {
    let grew = value.abs() > slot.0.abs();
    if grew {
        *slot = (value, time);
    }
    grew
}

fn signed_extreme(peak: &SegmentPeak) -> f64 {
    if peak.tension >= -peak.compression {
        peak.tension
    } else {
        peak.compression
    }
}

impl RunPeaks {
    /// Takes in one analysed state.
    pub fn add(&mut self, time: f64, frame: &BoneFrame) {
        let (h, f) = (frame.humerus_peak, frame.forearm_peak);
        larger(&mut self.humerus, signed_extreme(&h), time);
        if larger(&mut self.forearm, signed_extreme(&f), time) {
            self.forearm_member = f.member;
        }
        larger(&mut self.hand, frame.hand_error.norm(), time);
        larger(&mut self.humerus_rotation, h.rotation, time);
        larger(&mut self.forearm_rotation, f.rotation, time);
        larger(&mut self.humerus_twist, h.twist, time);
        larger(&mut self.forearm_twist, f.twist, time);
        self.humerus_shear = self.humerus_shear.max(h.shear);
        self.forearm_shear = self.forearm_shear.max(f.shear);
    }

    /// The name of the forearm bone the forearm peak is in.
    pub fn forearm_bone(&self) -> &'static str {
        if self.forearm_member == 0 {
            "ulna"
        } else {
            "radius"
        }
    }
}

/// A run's bone strain and hand-position error budget in each set of
/// [`BoneAssumptions::range`]: soft, central and stiff.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneRange {
    /// The sets' names, softest first, as [`BoneAssumptions::range`].
    pub names: Vec<&'static str>,
    pub peaks: Vec<RunPeaks>,
    /// The time of each state analysed.
    pub times: Vec<f64>,
    /// For each set, the grip's displacement in each state (world frame, m).
    pub hand_errors: Vec<Vec<Vector3<f64>>>,
}

impl BoneRange {
    /// Every state of a run in each set.
    pub fn of_run(
        arm: &Arm,
        files: &BoneFiles<'_>,
        states: &[ArmState],
    ) -> Result<Self, BoneStrainError> {
        Self::with_sets(arm, files, states, &BoneAssumptions::range())
    }

    /// Every state of a run in each of `sets`.
    pub fn with_sets(
        arm: &Arm,
        files: &BoneFiles<'_>,
        states: &[ArmState],
        sets: &[(&'static str, BoneAssumptions)],
    ) -> Result<Self, BoneStrainError> {
        let mut range = Self {
            names: Vec::with_capacity(sets.len()),
            peaks: Vec::with_capacity(sets.len()),
            times: states.iter().map(|s| s.time).collect(),
            hand_errors: Vec::with_capacity(sets.len()),
        };
        for (name, assumptions) in sets {
            let bones = ArmBones::new(arm, files, *assumptions)?;
            let mut peaks = RunPeaks::default();
            let mut errors = Vec::with_capacity(states.len());
            for state in states {
                let frame = bones.analyse(arm, &state.q, &state.qd, &state.qdd, &state.tensions)?;
                peaks.add(state.time, &frame);
                errors.push(frame.hand_error);
            }
            range.names.push(name);
            range.peaks.push(peaks);
            range.hand_errors.push(errors);
        }
        Ok(range)
    }

    /// The set named `name`.
    pub fn set(&self, name: &str) -> Option<&RunPeaks> {
        self.names
            .iter()
            .position(|n| *n == name)
            .and_then(|index| self.peaks.get(index))
    }

    /// A few lines for a run's summary: each quantity's soft, central and
    /// stiff values side by side, the central one's time, and the share of
    /// the in vivo ceiling.
    pub fn report(&self) -> String {
        use std::fmt::Write as _;
        let names = self.names.join(" / ");
        let row = |pick: &dyn Fn(&RunPeaks) -> f64, scale: f64, digits: usize| -> String {
            self.peaks
                .iter()
                .map(|p| format!("{:.*}", digits, pick(p) * scale))
                .collect::<Vec<_>>()
                .join(" / ")
        };
        let central = self.set("central").copied().unwrap_or_default();
        let mut out = String::new();
        let _ = writeln!(
            out,
            "Bone strain and hand-position error budget (rigid bones; beam post-processor, bone \
             rounds 1-4), {names}:"
        );
        let _ = writeln!(
            out,
            "  humerus peak shaft strain: {} µε (central at {:.2} s; {:.0} % of the {:.0} µε in \
             vivo ceiling)",
            row(&|p| p.humerus.0, 1e6, 0),
            central.humerus.1,
            100.0 * central.humerus.0.abs() / IN_VIVO_CEILING,
            IN_VIVO_CEILING * 1e6
        );
        let _ = writeln!(
            out,
            "  forearm peak shaft strain: {} µε (central in the {} at {:.2} s; {:.0} % of the \
             ceiling)",
            row(&|p| p.forearm.0, 1e6, 0),
            central.forearm_bone(),
            central.forearm.1,
            100.0 * central.forearm.0.abs() / IN_VIVO_CEILING
        );
        let _ = writeln!(
            out,
            "  hand error (grip displaced from where rigid bones put it), peak: {} mm (central at \
             {:.2} s)",
            row(&|p| p.hand.0, 1e3, 2),
            central.hand.1
        );
        if let Some(last) = self.times.len().checked_sub(1) {
            let at_end = self
                .hand_errors
                .iter()
                .map(|errors| format!("{:.2}", errors.get(last).map_or(0.0, |e| e.norm()) * 1e3))
                .collect::<Vec<_>>()
                .join(" / ");
            let _ = writeln!(
                out,
                "  hand error at the end ({:.2} s): {at_end} mm",
                self.times[last]
            );
        }
        let _ = writeln!(
            out,
            "  rotation across the humerus / forearm, peak: {} ° / {} °; forearm twist (the bones \
             joined as a frame, pronation held at its joint; bone rounds 3-4) {} °",
            row(&|p| p.humerus_rotation.0, 180.0 / std::f64::consts::PI, 2),
            row(&|p| p.forearm_rotation.0, 180.0 / std::f64::consts::PI, 2),
            row(&|p| p.forearm_twist.0, 180.0 / std::f64::consts::PI, 2),
        );
        out
    }

    /// The budget as it is written into a recording's header.
    pub fn record(&self) -> RecordedBoneBudget {
        RecordedBoneBudget {
            method: "Bone rounds 1-4 (docs/plans/accurate-arm-baseline/reports/bone-round2.md, \
                     round-bone3-grasp4-labs.md, bone-round4.md): bones rigid in the run; afterwards, \
                     Euler-Bernoulli beam strain in the humerus, ulna and radius from the \
                     section loads of each state (the recorded pulls applied along the line \
                     muscles), and the displacement of the landmark `grip` from where rigid \
                     bones put it. Walls measured on the MULTIS CT (nine donors; soft and \
                     stiff the thinnest and thickest). The forearm carries its torque as a \
                     joined frame (biomech::bone::frame: pivots, DRUJ, membrane, pronation \
                     held at its joint): the hand's twist and each forearm bone's share of \
                     the torque, with the bending the pivots add, come from it."
                .into(),
            times: self.times.clone(),
            sets: self
                .names
                .iter()
                .zip(&self.peaks)
                .zip(&self.hand_errors)
                .map(|((name, peaks), errors)| RecordedBoneSet {
                    name: (*name).into(),
                    humerus_peak_strain: peaks.humerus.0,
                    humerus_peak_time: peaks.humerus.1,
                    forearm_peak_strain: peaks.forearm.0,
                    forearm_peak_time: peaks.forearm.1,
                    forearm_peak_bone: peaks.forearm_bone().into(),
                    hand_error_peak: peaks.hand.0,
                    hand_error_peak_time: peaks.hand.1,
                    hand_error: errors.iter().map(|e| [e.x, e.y, e.z]).collect(),
                })
                .collect(),
        }
    }
}

/// The bone strain and hand-position error budget of a recorded run, as its
/// header carries it ([`crate::tissue_recording::RecordingHeader::bone_error`]).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RecordedBoneBudget {
    /// How the numbers were made, in a sentence or two.
    pub method: String,
    /// The time of each analysed state (the recording's frames), s.
    pub times: Vec<f64>,
    /// One per set of assumptions: soft, central, stiff.
    pub sets: Vec<RecordedBoneSet>,
}

/// One set of assumptions' results in a [`RecordedBoneBudget`]. Strains are
/// dimensionless and signed (compression negative), over the shaft (25–75 %
/// of each bone); lengths in metres; times in seconds.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RecordedBoneSet {
    pub name: String,
    pub humerus_peak_strain: f64,
    pub humerus_peak_time: f64,
    pub forearm_peak_strain: f64,
    pub forearm_peak_time: f64,
    /// "ulna" or "radius".
    pub forearm_peak_bone: String,
    /// Largest size of the grip's displacement, m.
    pub hand_error_peak: f64,
    pub hand_error_peak_time: f64,
    /// The grip's displacement in each state, world frame, m.
    pub hand_error: Vec<[f64; 3]>,
}

/// sha256 of each atlas file, as `models/atlas/bodyparts3d/manifest.json`
/// lists them.
pub const ATLAS_SHA256: [(&str, &str); 3] = [
    (
        HUMERUS_FILE,
        "85f5445a11ecb029b027db0b9b34933982836d442b19ff531d1ca35a3bc3a237",
    ),
    (
        ULNA_FILE,
        "0aad73148e036c980ab24dfa675fcc1f109e5c60d82c12f3696420cf93cb4a98",
    ),
    (
        RADIUS_FILE,
        "0f824e639b13ea02959734a0d9bd8d7ca67d0b51f531a138d769e1d3b22e0c98",
    ),
];

/// The text of the three atlas files, owned.
#[derive(Clone, Debug)]
pub struct BoneTexts {
    pub humerus: String,
    pub ulna: String,
    pub radius: String,
}

impl BoneTexts {
    /// Reads the atlas files from the workspace at `root`
    /// (`models/atlas/bodyparts3d/original/release4.0_isa_obj99/`), each
    /// checked against [`ATLAS_SHA256`], with the ulna as the model has it
    /// (joint round 14, `crate::bone_surfaces`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read(root: &std::path::Path) -> Result<Self, BoneStrainError> {
        let mut texts = Self::read_atlas(root)?;
        texts.ulna = crate::bone_surfaces::ULNA_OBJ.to_string();
        Ok(texts)
    }

    /// The three atlas files as drawn, each checked against
    /// [`ATLAS_SHA256`]: R18f's inputs, for reproducing its numbers.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_atlas(root: &std::path::Path) -> Result<Self, BoneStrainError> {
        use sha2::{Digest, Sha256};
        let directory = root.join("models/atlas/bodyparts3d/original/release4.0_isa_obj99");
        let read = |id: &str| -> Result<String, BoneStrainError> {
            let path = directory.join(format!("{id}.obj"));
            let bytes = std::fs::read(&path).map_err(|error| BoneStrainError::File {
                file: path.display().to_string(),
                reason: error.to_string(),
            })?;
            let digest: String = Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            let want = ATLAS_SHA256
                .iter()
                .find(|(file, _)| *file == id)
                .map_or("", |(_, sha)| *sha);
            if digest != want {
                return Err(BoneStrainError::File {
                    file: path.display().to_string(),
                    reason: format!("sha256 {digest}, the manifest says {want}"),
                });
            }
            String::from_utf8(bytes).map_err(|error| BoneStrainError::File {
                file: path.display().to_string(),
                reason: error.to_string(),
            })
        };
        Ok(Self {
            humerus: read(HUMERUS_FILE)?,
            ulna: read(ULNA_FILE)?,
            radius: read(RADIUS_FILE)?,
        })
    }

    pub fn files(&self) -> BoneFiles<'_> {
        BoneFiles {
            humerus: &self.humerus,
            ulna: &self.ulna,
            radius: &self.radius,
        }
    }
}

/// The stations' strains of a state as rows for a table: own fraction of
/// the first member present, extreme axial strain of each member.
pub fn strain_rows(
    segment: &BoneSegment,
    strains: &[StationStrain],
) -> Vec<(f64, Vec<Option<f64>>)> {
    segment
        .geometry
        .stations
        .iter()
        .zip(strains)
        .map(|(station, strain)| {
            (
                station.fraction,
                strain
                    .members
                    .iter()
                    .map(|m| m.map(|m| m.extreme()))
                    .collect(),
            )
        })
        .collect()
}
