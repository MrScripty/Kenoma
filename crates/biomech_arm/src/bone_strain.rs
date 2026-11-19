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
//! closed meshes R18f measured. The caller reads them and passes their text;
//! nothing here reads files.
//!
//! The muscle forces enter on the line model's paths: for a tissue
//! recording, the pull each body put on its insertion is applied along the
//! line muscle of the same name. A fleshy origin spread along the shaft
//! (brachialis on the humerus) is then one point, which overstates the
//! bending near it (R18f section 4.3).

use biomech::bone::beam::{BeamSettings, StationStrain};
use biomech::bone::loads::{
    muscle_point_loads, Accelerations, BoneSegment, SegmentLinks, SegmentState,
};
use biomech::bone::material::CorticalBone;
use biomech::bone::section::{station_fractions, Member, SegmentGeometry, Torsion, Wall};
use biomech::bone::BoneError;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::{parse_obj, ObjError};
use nalgebra::{DVector, Vector3};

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
    #[error(transparent)]
    Bone(#[from] BoneError),
    #[error(transparent)]
    Skeleton(#[from] biomech::multibody::MultibodyError),
}

/// Wall thicknesses and material: one end of the range of what is known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneAssumptions {
    /// Humerus diaphyseal cortex (`tingart2003`, 4.4 ± 1.0 mm).
    pub humerus_wall: f64,
    /// Ulna and radius cortex (R18f judgement, 2.5 mm, range 1.5–3.5).
    pub forearm_wall: f64,
    /// Shell round the trabecular ends (R18f judgement, 1 mm, 0.5–2).
    pub end_wall: f64,
    pub beam: BeamSettings,
}

impl BoneAssumptions {
    /// R18f's central values; Bredt's (softer) torsion constant.
    pub const fn central() -> Self {
        Self {
            humerus_wall: 4.4e-3,
            forearm_wall: 2.5e-3,
            end_wall: 1.0e-3,
            beam: BeamSettings {
                material: CorticalBone::central(),
                torsion: Torsion::Bredt,
            },
        }
    }

    /// Everything at its soft end: thin walls, E 14 GPa, Bredt.
    pub const fn soft() -> Self {
        Self {
            humerus_wall: 3.4e-3,
            forearm_wall: 1.5e-3,
            end_wall: 0.5e-3,
            beam: BeamSettings {
                material: CorticalBone::soft(),
                torsion: Torsion::Bredt,
            },
        }
    }

    /// Everything at its stiff end: thick walls, E 22 GPa, G 6.07 GPa, the
    /// polar moment.
    pub const fn stiff() -> Self {
        Self {
            humerus_wall: 5.4e-3,
            forearm_wall: 3.5e-3,
            end_wall: 2.0e-3,
            beam: BeamSettings {
                material: CorticalBone::stiff(),
                torsion: Torsion::Polar,
            },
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
        let wall = |shaft: f64| Wall {
            shaft,
            end: assumptions.end_wall,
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
                wall: wall(assumptions.humerus_wall),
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
                    wall: wall(assumptions.forearm_wall),
                },
                Member {
                    mesh: atlas_bone(files.radius, RADIUS_FILE, &ulna.reference_origin)?,
                    wall: wall(assumptions.forearm_wall),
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
        Ok(Self {
            humerus: humerus_segment,
            forearm: forearm_segment,
            hand: (
                grip_body.link,
                Vector3::from(grip.at) - grip_body.reference_origin,
            ),
            assumptions,
        })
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
        let forearm = self
            .forearm
            .analyse(&motion, &gravity, &loads, settings, Some(self.hand))?;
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
