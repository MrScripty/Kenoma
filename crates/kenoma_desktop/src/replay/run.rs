//! A recorded run made ready to replay: the recording (`.kenrun`,
//! [`biomech_arm::tissue_recording`]), the tissue definition that gives its
//! surfaces' triangles, the bones placed frame by frame from the recorded
//! joint coordinates, and, when given, the stress file written beside it
//! (`.kenstress`, [`biomech_arm::tissue_stress`]).
//!
//! Everything a frame needs is worked out here, once, when the files are
//! opened; the player only looks values up. The files are read as untrusted
//! input: each is checked against the other and against the model this
//! build carries, and a mismatch is refused with the reason, not drawn.
//!
//! A stress file of format version 2 names the recording it was written
//! with ([`biomech_arm::tissue_recording::RunIdentity`]: the recording's
//! format version and the SHA-256 of its bytes); one that names another
//! recording is refused. A version 1 stress file names none: it opens, after
//! the checks of muscles, vertex counts and frame times, with a warning.
//! A recording of version 2 states the load the arm carried; one of version
//! 1 does not, and the player says so.

use std::path::{Path, PathBuf};

use biomech::model::Tendon;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_recording::{RecordedLoad, Recording, RecordingError, RunIdentity};
use biomech_arm::tissue_stress::{StressHeader, StressRecording, TissueStressError};
use biomech_arm::Arm;
use glam::{Mat3, Mat4, Vec3};
use nalgebra::DVector;

use super::stress::StressTrack;

/// Why a run could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("could not read {path}: {reason}")]
    Read { path: PathBuf, reason: String },
    #[error("the recording could not be read: {0}")]
    Recording(#[from] RecordingError),
    #[error("the stress file could not be read: {0}")]
    Stress(#[from] TissueStressError),
    #[error("the model this build carries could not be prepared: {0}")]
    Model(String),
    #[error("the recording does not fit the model this build carries: {0}")]
    NotThisModel(String),
    #[error("the stress file does not belong to this recording: {0}")]
    NotThisRun(String),
}

/// What happened at one recorded instant, besides the shapes.
#[derive(Clone, Debug, PartialEq)]
pub struct RunFrame {
    /// Seconds since the run began.
    pub time: f64,
    /// Joint coordinates, their targets and the joint forces of the tissue,
    /// in the order of [`ReplayRun::coordinates`] (radians; N·m).
    pub q: Vec<f64>,
    pub target: Vec<f64>,
    pub joint_forces: Vec<f64>,
    /// One per muscle, in the order of [`ReplayRun::muscles`].
    pub activations: Vec<f64>,
    /// Pull on the insertion, newtons.
    pub pulls: Vec<f64>,
}

/// A muscle's surface through the run.
#[derive(Clone, Debug, PartialEq)]
pub struct MuscleTrack {
    pub name: String,
    pub triangles: Vec<[u32; 3]>,
    /// `positions[frame][vertex]`, world metres.
    pub positions: Vec<Vec<[f32; 3]>>,
}

/// A bone surface, rigid, and where it is in each frame.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneTrack {
    /// The atlas file the surface comes from.
    pub name: String,
    /// What to call it: the bone's name for the obstacles, otherwise the
    /// body it moves with and its atlas file.
    pub label: String,
    /// The body of the arm that carries it.
    pub body: String,
    /// Positions in the body's frame (origin at its joint centre, axes
    /// parallel to the world's in the atlas pose), metres.
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// Whether the surface is the one the run kept the muscles out of
    /// (`tissue.json`), rather than the drawing the labs use.
    pub obstacle: bool,
    /// Body frame to world, frame by frame.
    pub poses: Vec<Mat4>,
}

/// What the recording says about the load the arm carried.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadInfo {
    /// A version 1 recording: the load is named only in its description.
    NotRecorded,
    /// A version 2 recording that carried nothing.
    None,
    /// The load the run carried.
    Held(RecordedLoad),
}

/// A run, ready to replay.
#[derive(Debug)]
pub struct ReplayRun {
    /// Where the files came from, when they came from files.
    pub run_path: Option<PathBuf>,
    pub stress_path: Option<PathBuf>,
    /// The arm definition the run names.
    pub arm: String,
    /// What was recorded, in the recording's own words.
    pub description: String,
    pub coordinates: Vec<String>,
    /// The recording's format version.
    pub recording_version: u32,
    /// The recording's identity, as a stress file names it.
    pub identity: RunIdentity,
    /// The load the arm carried, as far as the recording states it.
    pub load: LoadInfo,
    /// What the reader should know about the files that did not stop them
    /// opening (for example, a stress file that does not name its run).
    pub warnings: Vec<String>,
    pub frame_interval: f64,
    pub lattice_spacing: f64,
    pub frames: Vec<RunFrame>,
    pub muscles: Vec<MuscleTrack>,
    pub bones: Vec<BoneTrack>,
    /// Where the held weight is in each frame: at the landmark the
    /// recording's load names, or, in a recording that does not state its
    /// load, at the landmark `grip`, when the arm has it. `None` when the
    /// run carried nothing.
    pub grip: Option<Vec<Vec3>>,
    pub stress: Option<StressTrack>,
    /// The smallest box holding every muscle and bone vertex in every frame.
    pub bounds: (Vec3, Vec3),
    /// The same for the muscles alone: the box a cut is placed across.
    pub muscle_bounds: (Vec3, Vec3),
}

fn read(path: &Path) -> Result<Vec<u8>, ReplayError> {
    std::fs::read(path).map_err(|error| ReplayError::Read {
        path: path.to_owned(),
        reason: error.to_string(),
    })
}

fn vec3(v: &nalgebra::Vector3<f64>) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

impl ReplayRun {
    /// Opens a recording and, when `stress` names one, its stress file.
    pub fn open(run: &Path, stress: Option<&Path>) -> Result<Self, ReplayError> {
        let run_bytes = read(run)?;
        let stress_bytes = stress.map(read).transpose()?;
        let mut replay = Self::from_bytes(&run_bytes, stress_bytes.as_deref())?;
        replay.run_path = Some(run.to_owned());
        replay.stress_path = stress.map(Path::to_owned);
        Ok(replay)
    }

    /// A run from the bytes of a recording and, optionally, of its stress
    /// file, with the tissue definition and arm this build carries.
    pub fn from_bytes(run: &[u8], stress: Option<&[u8]>) -> Result<Self, ReplayError> {
        let tissue = TissueDefinition::atlas()
            .map_err(|error| ReplayError::Model(format!("the tissue definition: {error}")))?;
        Self::with_tissue(run, stress, &tissue)
    }

    /// [`Self::from_bytes`] with a given tissue definition, the source of
    /// every muscle's triangles.
    pub fn with_tissue(
        run: &[u8],
        stress: Option<&[u8]>,
        tissue: &TissueDefinition,
    ) -> Result<Self, ReplayError> {
        let recording = Recording::from_bytes(run)?;
        let identity = RunIdentity::of_recording_file(run)?;
        let header = &recording.header;
        let load = match (&header.load, recording.load_recorded()) {
            (_, false) => LoadInfo::NotRecorded,
            (None, true) => LoadInfo::None,
            (Some(load), true) => LoadInfo::Held(load.clone()),
        };
        let mut warnings = Vec::new();
        if header.arm != tissue.arm {
            return Err(ReplayError::NotThisModel(format!(
                "the recording is of `{}`, the tissue definition of `{}`",
                header.arm, tissue.arm
            )));
        }

        let mut muscles = Vec::with_capacity(header.bodies.len());
        for (index, body) in header.bodies.iter().enumerate() {
            let muscle = tissue.muscle(&body.name).ok_or_else(|| {
                ReplayError::NotThisModel(format!(
                    "the tissue definition has no muscle `{}`",
                    body.name
                ))
            })?;
            if muscle.surface.vertices.len() != body.vertices {
                return Err(ReplayError::NotThisModel(format!(
                    "`{}` has {} vertices in the recording and {} in the tissue definition",
                    body.name,
                    body.vertices,
                    muscle.surface.vertices.len()
                )));
            }
            let positions = recording
                .frames
                .iter()
                .map(|frame| {
                    frame
                        .surfaces
                        .get(index)
                        .map(|surface| surface.iter().map(|p| vec3(p).to_array()).collect())
                        .unwrap_or_default()
                })
                .collect();
            muscles.push(MuscleTrack {
                name: body.name.clone(),
                triangles: muscle.surface.triangles.clone(),
                positions,
            });
        }

        let frames: Vec<RunFrame> = recording
            .frames
            .iter()
            .map(|frame| RunFrame {
                time: frame.time,
                q: frame.q.clone(),
                target: frame.target.clone(),
                joint_forces: frame.joint_forces.clone(),
                activations: frame.activations.clone(),
                pulls: frame.pulls.clone(),
            })
            .collect();

        let landmark = match &load {
            LoadInfo::NotRecorded => Some("grip"),
            LoadInfo::None => None,
            LoadInfo::Held(load) => Some(load.landmark.as_str()),
        };
        let (bones, grip) = place_bones(tissue, &header.coordinates, &frames, landmark)?;
        if let (LoadInfo::Held(load), None) = (&load, &grip) {
            warnings.push(format!(
                "The recording's load is held at the landmark `{}`, which the arm this build \
                 carries does not have: the weight is not drawn.",
                load.landmark
            ));
        }

        let stress = match stress {
            Some(bytes) => {
                let file = read_stress(bytes)?;
                match &file.header.run {
                    Some(theirs) if *theirs != identity => {
                        return Err(ReplayError::NotThisRun(format!(
                            "it was written with the version {} recording whose SHA-256 begins \
                             {}, and this recording (version {}) begins {}",
                            theirs.recording_version,
                            theirs.short(),
                            identity.recording_version,
                            identity.short()
                        )));
                    }
                    Some(_) => {}
                    None => warnings.push(
                        "The stress file does not name the run it was written with (it was \
                         written before stress files did): it was matched to this recording \
                         only by its muscles, vertex counts and frame times, so it may belong \
                         to another run of the same model."
                            .to_owned(),
                    ),
                }
                Some(StressTrack::new(file, &recording)?)
            }
            None => None,
        };

        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = Vec3::splat(f32::NEG_INFINITY);
        for point in muscles
            .iter()
            .flat_map(|m| m.positions.iter().flatten())
            .map(|p| Vec3::from_array(*p))
        {
            low = low.min(point);
            high = high.max(point);
        }
        let muscle_bounds = (low, high);
        for bone in &bones {
            for pose in &bone.poses {
                for vertex in &bone.vertices {
                    let point = pose.transform_point3(Vec3::from_array(*vertex));
                    low = low.min(point);
                    high = high.max(point);
                }
            }
        }

        Ok(Self {
            run_path: None,
            stress_path: None,
            arm: header.arm.clone(),
            description: header.description.clone(),
            coordinates: header.coordinates.clone(),
            recording_version: recording.version,
            identity,
            load,
            warnings,
            frame_interval: header.frame_interval,
            lattice_spacing: header.lattice_spacing,
            frames,
            muscles,
            bones,
            grip,
            stress,
            bounds: (low, high),
            muscle_bounds,
        })
    }

    /// Index of the joint coordinate called `name`.
    pub fn coordinate(&self, name: &str) -> Option<usize> {
        self.coordinates.iter().position(|c| c == name)
    }
}

/// Reads a stress file after checking that its header's sizes fit the
/// bytes there are, so that a damaged or hostile header cannot make the
/// reader reserve memory for frames the file does not hold.
fn read_stress(bytes: &[u8]) -> Result<StressRecording, ReplayError> {
    let prefix = bytes.get(..16).ok_or(TissueStressError::NotAStressFile)?;
    if prefix.get(..8) != Some(biomech_arm::tissue_stress::MAGIC.as_slice()) {
        return Err(TissueStressError::NotAStressFile.into());
    }
    let word = |at: usize| {
        prefix
            .get(at..at + 4)
            .and_then(|raw| <[u8; 4]>::try_from(raw).ok())
            .map(u32::from_le_bytes)
    };
    let version = word(8).ok_or(TissueStressError::NotAStressFile)?;
    if !biomech_arm::tissue_stress::READ_VERSIONS.contains(&version) {
        return Err(TissueStressError::Version { found: version }.into());
    }
    let length = word(12).ok_or(TissueStressError::NotAStressFile)? as usize;
    let text =
        bytes
            .get(16..16usize.saturating_add(length))
            .ok_or(TissueStressError::Truncated {
                needed: 16usize.saturating_add(length),
                found: bytes.len(),
            })?;
    let header: StressHeader = serde_json::from_slice(text)
        .map_err(|error| TissueStressError::Header(error.to_string()))?;
    let channels = header.channels.len();
    let surface = header.bodies.iter().try_fold(0usize, |sum, body| {
        channels
            .checked_mul(body.vertices.checked_add(8)?)
            .and_then(|size| sum.checked_add(size))
    });
    // Version 3: the lattice once, and each frame's lattice stress
    // (`biomech_arm::tissue_stress`, Layout).
    let (lattice, volume) = match &header.volume {
        None => (Some(0), Some(0)),
        Some(volume) => {
            let count = volume.channels.len();
            let once = volume.bodies.iter().try_fold(0usize, |sum, body| {
                body.bricks.checked_mul(36).and_then(|s| sum.checked_add(s))
            });
            let each = volume.bodies.iter().try_fold(0usize, |sum, body| {
                let nodes = count.checked_mul(body.nodes.checked_add(8)?)?;
                let bricks = count.checked_mul(body.bricks.checked_add(8)?)?;
                let positions = body.nodes.checked_mul(6)?.checked_add(24)?;
                sum.checked_add(nodes)?
                    .checked_add(bricks)?
                    .checked_add(positions)
            });
            (once, each)
        }
    };
    let per_frame = surface.zip(volume).and_then(|(a, b)| a.checked_add(b));
    let needed = per_frame
        .and_then(|size| size.checked_mul(header.frames))
        .and_then(|size| size.checked_add(16 + length))
        .zip(lattice)
        .and_then(|(size, once)| size.checked_add(once));
    match needed {
        Some(needed) if needed == bytes.len() => Ok(StressRecording::from_bytes(bytes)?),
        Some(needed) if needed > bytes.len() => Err(TissueStressError::Truncated {
            needed,
            found: bytes.len(),
        }
        .into()),
        Some(needed) => Err(TissueStressError::TrailingBytes {
            found: bytes.len() - needed,
        }
        .into()),
        None => Err(TissueStressError::Header("the sizes it gives are too large".into()).into()),
    }
}

/// The bones of the arm placed in every frame, and where the landmark
/// `landmark` (the held weight's) is.
///
/// The arm is the atlas arm with every joint held at its atlas angle except
/// the recorded coordinates, as the tissue runs are made
/// (`biomech_arm::tissue_elbow`). The humerus, ulna and radius are the
/// surfaces the run kept the muscles out of; the other bones are the
/// drawings the labs use.
#[allow(clippy::type_complexity, reason = "a private helper's pair of results")]
fn place_bones(
    tissue: &TissueDefinition,
    coordinates: &[String],
    frames: &[RunFrame],
    landmark: Option<&str>,
) -> Result<(Vec<BoneTrack>, Option<Vec<Vec3>>), ReplayError> {
    let model =
        |what: &str, error: &dyn std::fmt::Display| ReplayError::Model(format!("{what}: {error}"));
    let atlas = Arm::atlas_as_drawn(Tendon::Rigid).map_err(|e| model("the atlas arm", &e))?;
    if atlas.definition.name != tissue.arm {
        return Err(ReplayError::NotThisModel(format!(
            "the tissue definition is of `{}`, the arm this build carries is `{}`",
            tissue.arm, atlas.definition.name
        )));
    }
    for name in coordinates {
        if atlas.coordinate(name).is_none() {
            return Err(ReplayError::NotThisModel(format!(
                "the arm has no joint coordinate `{name}`"
            )));
        }
    }
    let held: Vec<&str> = atlas
        .coordinates
        .iter()
        .map(|c| c.name.as_str())
        .filter(|name| !coordinates.iter().any(|c| c == name))
        .collect();
    let arm = Arm::assemble_as_drawn(atlas.definition.clone().holding(&held), Tendon::Rigid)
        .map_err(|e| model("the arm with the unrecorded joints held", &e))?;
    // The order of the moving arm's coordinates, in terms of the recording's.
    let order: Vec<usize> = arm
        .coordinates
        .iter()
        .map(|c| coordinates.iter().position(|name| *name == c.name))
        .collect::<Option<_>>()
        .ok_or_else(|| ReplayError::Model("a held arm kept a coordinate not recorded".into()))?;

    let skeleton = arm.model.skeleton();
    let mut poses = Vec::with_capacity(frames.len());
    for frame in frames {
        let q = DVector::from_iterator(
            order.len(),
            order
                .iter()
                .map(|&i| frame.q.get(i).copied().unwrap_or(0.0)),
        );
        poses.push(
            skeleton
                .kinematics(&q)
                .map_err(|e| model("the skeleton's kinematics", &e))?,
        );
    }

    let surfaces =
        biomech_labs::arm_bone_surfaces(&atlas).map_err(|e| model("the bone surfaces", &e))?;
    let mut bones = Vec::with_capacity(surfaces.len());
    for (body_name, asset) in surfaces {
        // A recording made with the rigid wrist has no proximal row: its
        // bones ride with the hand (`Arm::carrier`).
        let body = arm
            .carrier(&body_name)
            .ok_or_else(|| ReplayError::Model(format!("the arm has no body `{body_name}`")))?;
        let obstacle = tissue
            .bones
            .iter()
            .find(|bone| bone.atlas_file == asset.name && bone.body == body.name);
        let (vertices, triangles) = match obstacle {
            Some(bone) => (
                bone.surface
                    .vertices
                    .iter()
                    .map(|v| {
                        let local = nalgebra::Vector3::from(*v) - body.reference_origin;
                        vec3(&local).to_array()
                    })
                    .collect(),
                bone.surface.triangles.clone(),
            ),
            None => (
                asset.vertices.iter().map(|v| v.map(|x| x as f32)).collect(),
                asset.triangles.clone(),
            ),
        };
        let mut placed = Vec::with_capacity(poses.len());
        for pose in &poses {
            let rotation = pose
                .rotation(body.link)
                .map_err(|e| model("a bone's pose", &e))?;
            let origin = pose
                .origin(body.link)
                .map_err(|e| model("a bone's pose", &e))?;
            let columns = [0, 1, 2].map(|c| {
                Vec3::new(
                    rotation[(0, c)] as f32,
                    rotation[(1, c)] as f32,
                    rotation[(2, c)] as f32,
                )
            });
            placed.push(
                Mat4::from_translation(vec3(origin))
                    * Mat4::from_mat3(Mat3::from_cols(columns[0], columns[1], columns[2])),
            );
        }
        bones.push(BoneTrack {
            label: obstacle.map_or_else(
                || format!("of the {body_name} ({})", asset.name),
                |bone| bone.name.clone(),
            ),
            name: asset.name,
            body: body_name,
            vertices,
            triangles,
            obstacle: obstacle.is_some(),
            poses: placed,
        });
    }

    let grip = landmark
        .and_then(|name| {
            arm.definition
                .landmarks
                .iter()
                .find(|mark| mark.name == name)
        })
        .and_then(|mark| {
            let body = arm.body(&mark.body)?;
            let at = nalgebra::Vector3::from(mark.at);
            poses
                .iter()
                .map(|pose| arm.carried(body, &at, pose).ok().map(|p| vec3(&p)))
                .collect::<Option<Vec<_>>>()
        });
    Ok((bones, grip))
}
