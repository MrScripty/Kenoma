//! A recorded run of the tissue-driven arm, in a compact form a viewer can
//! replay.
//!
//! A recording holds, at a steady frame rate: the time, the joint
//! coordinates and their targets, the joint forces of the tissue, each
//! muscle's activation and pull on its insertion, and the position of every
//! vertex of every muscle's surface. The surfaces' triangles are not
//! repeated: they are those of the tissue definition the run was made with
//! ([`crate::tissue_definition`]), which the header names by its muscles and
//! their vertex counts. Bones are rigid, so a viewer places them from the
//! joint coordinates.
//!
//! # Layout
//!
//! All numbers are little-endian.
//!
//! ```text
//! 8 bytes   the magic "KENRUN\0\0"
//! u32       format version (2; version 1 is still read)
//! u32       length of the header in bytes
//! header    JSON: `RecordingHeader`
//! frames    `header.frames` frames, each:
//!             f32 time, in seconds
//!             f32 × coordinates   joint coordinates
//!             f32 × coordinates   their targets
//!             f32 × coordinates   joint forces of the tissue
//!             f32 × bodies        activations
//!             f32 × bodies        pull on the insertion, in newtons
//!             u16 × 3 × vertices  surface positions of every body in turn
//! ```
//!
//! A position is stored as three whole numbers `n`; the coordinate is
//! `origin + n × step`, with `origin` and `step` in the header. The step is
//! the largest extent of the recorded motion divided by 65,535: about 10 µm
//! for an arm, far below the lattice spacing.
//!
//! # Versions
//!
//! - **2** (written now): the header also states the load the arm carried
//!   ([`RecordingHeader::load`]: the mass, where it was held, gravity, and
//!   any other external force), `null` when it carried none.
//! - **1**: the same layout without `load`; the load was named only in the
//!   description. Read as it is, with the load not recorded.
//!
//! The frames are laid out the same in both. A file of any other version is
//! refused, not converted.
//!
//! A stress file (`crate::tissue_stress`) names the recording it was written
//! with by [`RunIdentity`]: the recording's format version and the SHA-256 of
//! its bytes, so that a viewer can refuse a stress file beside the wrong run.

use nalgebra::Vector3;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::definition::ArmDefinition;

/// The first eight bytes of a recording.
pub const MAGIC: [u8; 8] = *b"KENRUN\0\0";
/// The format version this crate writes.
pub const RECORDING_VERSION: u32 = 2;
/// The format versions this crate reads (see the module's "Versions").
pub const READ_VERSIONS: [u32; 2] = [1, 2];

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RecordingError {
    #[error("not a recording: the file does not begin with the recording's magic bytes")]
    NotARecording,
    #[error("the recording is version {found}; this build reads versions 1 and 2")]
    Version { found: u32 },
    #[error("the recording is cut short: {needed} bytes are needed, {found} are there")]
    Truncated { needed: usize, found: usize },
    #[error("the recording's header is not valid: {0}")]
    Header(String),
    #[error("the recording has {found} bytes after its last frame")]
    TrailingBytes { found: usize },
    #[error("a frame has {found} values of {what}; the recording holds {expected}")]
    WrongLength {
        what: &'static str,
        expected: usize,
        found: usize,
    },
    #[error("the recording holds no frames")]
    Empty,
    #[error("a recorded value is not finite")]
    NotFinite,
}

/// One muscle of a recording.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RecordedBody {
    /// The muscle's name in the tissue definition.
    pub name: String,
    /// Number of vertices of its surface.
    pub vertices: usize,
}

/// The load an arm carried through a run (format version 2): a point mass
/// fixed at a landmark, under the arm's gravity, and any other force applied
/// there.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RecordedLoad {
    /// The mass held, in kilograms.
    pub mass: f64,
    /// The landmark it is held at (for the curls, `grip`).
    pub landmark: String,
    /// The body that landmark is fixed to.
    pub body: String,
    /// The landmark's place in the arm definition's reference pose, world
    /// metres (as [`crate::definition::LandmarkDefinition::at`]).
    pub at: [f64; 3],
    /// The arm's gravitational acceleration, world frame, m/s².
    pub gravity: [f64; 3],
    /// Any other force applied at the landmark, world frame, newtons; `None`
    /// when there was none.
    pub external_force: Option<[f64; 3]>,
}

/// Why a load could not be described.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum LoadError {
    #[error("the arm has no landmark `{0}`")]
    UnknownLandmark(String),
    #[error("the held mass must be finite and not negative, not {0}")]
    Mass(f64),
}

impl RecordedLoad {
    /// A mass `mass` (kilograms) held at the landmark `landmark` of
    /// `definition`, with no other external force: what
    /// [`crate::ArmDefinition::carrying`] adds to an arm.
    pub fn held_at(
        definition: &ArmDefinition,
        landmark: &str,
        mass: f64,
    ) -> Result<Self, LoadError> {
        if !(mass.is_finite() && mass >= 0.0) {
            return Err(LoadError::Mass(mass));
        }
        let mark = definition
            .landmarks
            .iter()
            .find(|mark| mark.name == landmark)
            .ok_or_else(|| LoadError::UnknownLandmark(landmark.into()))?;
        Ok(Self {
            mass,
            landmark: mark.name.clone(),
            body: mark.body.clone(),
            at: mark.at,
            gravity: definition.gravity,
            external_force: None,
        })
    }

    /// The weight of the mass under the recorded gravity, newtons.
    pub fn weight(&self) -> f64 {
        self.mass * Vector3::from(self.gravity).norm()
    }
}

/// Which recording a companion file (a stress file) was written with: the
/// recording's format version and the SHA-256 of the recording file's bytes,
/// in lower-case hexadecimal.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct RunIdentity {
    pub recording_version: u32,
    pub recording_sha256: String,
}

impl RunIdentity {
    /// The identity of the recording file whose bytes are `bytes`. Only the
    /// magic and the version are read; the rest is hashed as it is.
    pub fn of_recording_file(bytes: &[u8]) -> Result<Self, RecordingError> {
        let mut rest = bytes;
        if take(&mut rest, MAGIC.len()).map_err(|_| RecordingError::NotARecording)? != MAGIC {
            return Err(RecordingError::NotARecording);
        }
        let recording_version = take_u32(&mut rest)?;
        let digest = Sha256::digest(bytes);
        let recording_sha256 = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(Self {
            recording_version,
            recording_sha256,
        })
    }

    /// The first twelve hexadecimal digits of the hash, for messages.
    pub fn short(&self) -> &str {
        self.recording_sha256
            .get(..12)
            .unwrap_or(&self.recording_sha256)
    }
}

/// What a recording holds besides its frames.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RecordingHeader {
    /// Name of the arm definition.
    pub arm: String,
    /// What was recorded, in a sentence.
    pub description: String,
    /// Names of the joint coordinates.
    pub coordinates: Vec<String>,
    pub bodies: Vec<RecordedBody>,
    /// Edge of the bodies' lattice cubes, in metres.
    pub lattice_spacing: f64,
    /// Time between frames, in seconds.
    pub frame_interval: f64,
    pub frames: usize,
    /// Positions are `origin + n × step`, in metres.
    pub origin: [f64; 3],
    pub step: f64,
    /// The load the arm carried (version 2), `None` when it carried none.
    /// Absent from version 1 headers, where it reads as `None`; there
    /// [`Recording::load_recorded`] is false.
    #[serde(default)]
    pub load: Option<RecordedLoad>,
    /// The bones' strain and the hand-position error budget of rigid bones
    /// beside the run, in its soft, central and stiff sets (bone round 2;
    /// [`crate::bone_strain::BoneRange::record`]). Optional in version 2:
    /// absent (and not written) when the run did not compute it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone_error: Option<crate::bone_strain::RecordedBoneBudget>,
}

/// One instant of a run.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Seconds since the run began.
    pub time: f64,
    pub q: Vec<f64>,
    pub target: Vec<f64>,
    /// Joint forces the tissue applies.
    pub joint_forces: Vec<f64>,
    /// One activation per body.
    pub activations: Vec<f64>,
    /// Pull of each body on its insertion, in newtons.
    pub pulls: Vec<f64>,
    /// Surface positions of each body, in metres.
    pub surfaces: Vec<Vec<Vector3<f64>>>,
}

/// A run, frame by frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    /// The format version the recording was read in, or
    /// [`RECORDING_VERSION`] for one made here.
    pub version: u32,
    pub header: RecordingHeader,
    pub frames: Vec<Frame>,
}

fn take<'a>(bytes: &mut &'a [u8], count: usize) -> Result<&'a [u8], RecordingError> {
    if bytes.len() < count {
        return Err(RecordingError::Truncated {
            needed: count,
            found: bytes.len(),
        });
    }
    let (head, tail) = bytes.split_at(count);
    *bytes = tail;
    Ok(head)
}

fn take_u32(bytes: &mut &[u8]) -> Result<u32, RecordingError> {
    let mut raw = [0; 4];
    raw.copy_from_slice(take(bytes, 4)?);
    Ok(u32::from_le_bytes(raw))
}

fn take_f32s(bytes: &mut &[u8], count: usize) -> Result<Vec<f64>, RecordingError> {
    let raw = take(bytes, 4 * count)?;
    raw.chunks_exact(4)
        .map(|chunk| {
            let mut four = [0; 4];
            four.copy_from_slice(chunk);
            let value = f64::from(f32::from_le_bytes(four));
            if value.is_finite() {
                Ok(value)
            } else {
                Err(RecordingError::NotFinite)
            }
        })
        .collect()
}

impl Recording {
    /// Tissue round 23: this recording with only the coordinates `names`
    /// (each frame's coordinates, targets and joint forces; in the header's
    /// order), for a reader whose model moves fewer of them. The bone-strain
    /// budget is one: its forearm segment is the ulna and the radius as one
    /// beam, held together, so it reads a run that turned the forearm with
    /// the elbow alone, the rotation at its reference.
    pub fn keeping(&self, names: &[&str]) -> Recording {
        let kept: Vec<usize> = self
            .header
            .coordinates
            .iter()
            .enumerate()
            .filter(|(_, name)| names.contains(&name.as_str()))
            .map(|(index, _)| index)
            .collect();
        let pick = |values: &[f64]| -> Vec<f64> {
            kept.iter()
                .filter_map(|&i| values.get(i).copied())
                .collect()
        };
        let mut header = self.header.clone();
        header.coordinates = kept
            .iter()
            .map(|&i| self.header.coordinates[i].clone())
            .collect();
        Recording {
            version: self.version,
            header,
            frames: self
                .frames
                .iter()
                .map(|frame| Frame {
                    q: pick(&frame.q),
                    target: pick(&frame.target),
                    joint_forces: pick(&frame.joint_forces),
                    ..frame.clone()
                })
                .collect(),
        }
    }

    /// A recording of `frames`, with the header's frame count and position
    /// encoding worked out from them. `header.frames`, `origin` and `step`
    /// are overwritten.
    pub fn new(mut header: RecordingHeader, frames: Vec<Frame>) -> Result<Self, RecordingError> {
        if frames.is_empty() {
            return Err(RecordingError::Empty);
        }
        let mut low = Vector3::repeat(f64::INFINITY);
        let mut high = Vector3::repeat(f64::NEG_INFINITY);
        for frame in &frames {
            let check = |what, expected: usize, found: usize| {
                if expected == found {
                    Ok(())
                } else {
                    Err(RecordingError::WrongLength {
                        what,
                        expected,
                        found,
                    })
                }
            };
            let coordinates = header.coordinates.len();
            check("joint coordinates", coordinates, frame.q.len())?;
            check("targets", coordinates, frame.target.len())?;
            check("joint forces", coordinates, frame.joint_forces.len())?;
            check("activations", header.bodies.len(), frame.activations.len())?;
            check("pulls", header.bodies.len(), frame.pulls.len())?;
            check("surfaces", header.bodies.len(), frame.surfaces.len())?;
            for (body, surface) in header.bodies.iter().zip(&frame.surfaces) {
                check("surface vertices", body.vertices, surface.len())?;
                for position in surface {
                    if !position.iter().all(|value| value.is_finite()) {
                        return Err(RecordingError::NotFinite);
                    }
                    low = low.inf(position);
                    high = high.sup(position);
                }
            }
        }
        if !low.iter().all(|value| value.is_finite()) {
            // No vertices at all: any encoding will do.
            low = Vector3::zeros();
            high = Vector3::zeros();
        }
        header.frames = frames.len();
        header.origin = [low.x, low.y, low.z];
        header.step = ((high - low).max() / f64::from(u16::MAX)).max(f64::MIN_POSITIVE);
        Ok(Self {
            version: RECORDING_VERSION,
            header,
            frames,
        })
    }

    /// Whether the header states the load (format version 2 and later); in
    /// version 1 the load was not a recorded number.
    pub fn load_recorded(&self) -> bool {
        self.version >= 2
    }

    /// The recording as the bytes of a file, in its own version
    /// ([`Self::version`]): a recording read from a version 1 file is written
    /// back as version 1, without a load, so that it does not claim to have
    /// carried nothing.
    pub fn to_bytes(&self) -> Result<Vec<u8>, RecordingError> {
        let invalid = |error: serde_json::Error| RecordingError::Header(error.to_string());
        let header = match self.version {
            1 => {
                if self.header.load.is_some() {
                    return Err(RecordingError::Header(
                        "a version 1 header cannot state a load".into(),
                    ));
                }
                let mut value = serde_json::to_value(&self.header).map_err(invalid)?;
                if let Some(fields) = value.as_object_mut() {
                    fields.remove("load");
                }
                serde_json::to_vec(&value).map_err(invalid)?
            }
            RECORDING_VERSION => serde_json::to_vec(&self.header).map_err(invalid)?,
            found => return Err(RecordingError::Version { found }),
        };
        let length = u32::try_from(header.len())
            .map_err(|_| RecordingError::Header("the header is too long".into()))?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&self.version.to_le_bytes());
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(&header);
        let origin = Vector3::from(self.header.origin);
        for frame in &self.frames {
            let mut put = |value: f64| bytes.extend_from_slice(&(value as f32).to_le_bytes());
            put(frame.time);
            for list in [
                &frame.q,
                &frame.target,
                &frame.joint_forces,
                &frame.activations,
                &frame.pulls,
            ] {
                for &value in list {
                    put(value);
                }
            }
            for surface in &frame.surfaces {
                for position in surface {
                    for axis in 0..3 {
                        let steps = ((position[axis] - origin[axis]) / self.header.step).round();
                        let stored = steps.clamp(0.0, f64::from(u16::MAX)) as u16;
                        bytes.extend_from_slice(&stored.to_le_bytes());
                    }
                }
            }
        }
        Ok(bytes)
    }

    /// Reads a recording from the bytes of a file, checking its magic,
    /// version, header and length.
    pub fn from_bytes(mut bytes: &[u8]) -> Result<Self, RecordingError> {
        let bytes = &mut bytes;
        if take(bytes, MAGIC.len()).map_err(|_| RecordingError::NotARecording)? != MAGIC {
            return Err(RecordingError::NotARecording);
        }
        let version = take_u32(bytes)?;
        if !READ_VERSIONS.contains(&version) {
            return Err(RecordingError::Version { found: version });
        }
        let length = take_u32(bytes)? as usize;
        let header: RecordingHeader = serde_json::from_slice(take(bytes, length)?)
            .map_err(|error| RecordingError::Header(error.to_string()))?;
        if version == 1 && header.load.is_some() {
            return Err(RecordingError::Header(
                "a version 1 header cannot state a load".into(),
            ));
        }
        let usable = header.step.is_finite()
            && header.step > 0.0
            && header.origin.iter().all(|value| value.is_finite());
        if !usable {
            return Err(RecordingError::Header(
                "the position encoding is not finite and positive".into(),
            ));
        }
        let (coordinates, bodies) = (header.coordinates.len(), header.bodies.len());
        let vertices: usize = header.bodies.iter().map(|body| body.vertices).sum();
        let frame_bytes = 4 * (1 + 3 * coordinates + 2 * bodies) + 6 * vertices;
        let needed = header
            .frames
            .checked_mul(frame_bytes)
            .ok_or_else(|| RecordingError::Header("the frame count is too large".into()))?;
        if bytes.len() < needed {
            return Err(RecordingError::Truncated {
                needed,
                found: bytes.len(),
            });
        }
        if header.frames == 0 {
            return Err(RecordingError::Empty);
        }
        let origin = Vector3::from(header.origin);
        let mut frames = Vec::with_capacity(header.frames);
        for _ in 0..header.frames {
            let time = take_f32s(bytes, 1)?.first().copied().unwrap_or(0.0);
            let q = take_f32s(bytes, coordinates)?;
            let target = take_f32s(bytes, coordinates)?;
            let joint_forces = take_f32s(bytes, coordinates)?;
            let activations = take_f32s(bytes, bodies)?;
            let pulls = take_f32s(bytes, bodies)?;
            let mut surfaces = Vec::with_capacity(bodies);
            for body in &header.bodies {
                let raw = take(bytes, 6 * body.vertices)?;
                surfaces.push(
                    raw.chunks_exact(6)
                        .map(|chunk| {
                            let coordinate = |axis: usize| {
                                let stored =
                                    u16::from_le_bytes([chunk[2 * axis], chunk[2 * axis + 1]]);
                                origin[axis] + f64::from(stored) * header.step
                            };
                            Vector3::new(coordinate(0), coordinate(1), coordinate(2))
                        })
                        .collect(),
                );
            }
            frames.push(Frame {
                time,
                q,
                target,
                joint_forces,
                activations,
                pulls,
                surfaces,
            });
        }
        if !bytes.is_empty() {
            return Err(RecordingError::TrailingBytes { found: bytes.len() });
        }
        Ok(Self {
            version,
            header,
            frames,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Result<Recording, RecordingError> {
        let header = RecordingHeader {
            arm: "test arm".into(),
            description: "two frames of two small bodies".into(),
            coordinates: vec!["elbow_flexion".into()],
            bodies: vec![
                RecordedBody {
                    name: "first".into(),
                    vertices: 3,
                },
                RecordedBody {
                    name: "second".into(),
                    vertices: 1,
                },
            ],
            lattice_spacing: 0.005,
            frame_interval: 0.05,
            frames: 0,
            origin: [0.0; 3],
            step: 0.0,
            load: Some(RecordedLoad {
                mass: 2.0,
                landmark: "grip".into(),
                body: "hand".into(),
                at: [0.25, 0.75, 0.125],
                gravity: [0.0, -9.81, 0.0],
                external_force: None,
            }),
            bone_error: None,
        };
        let frame = |time: f64, shift: f64| Frame {
            time,
            q: vec![0.25 + shift],
            target: vec![0.5],
            joint_forces: vec![-3.5],
            activations: vec![0.125, 0.75],
            pulls: vec![40.0, 12.5],
            surfaces: vec![
                vec![
                    Vector3::new(0.1, 1.2 + shift, 0.3),
                    Vector3::new(0.11, 1.0, 0.25),
                    Vector3::new(0.05, 0.9, 0.2 - shift),
                ],
                vec![Vector3::new(0.07, 1.1, 0.22)],
            ],
        };
        Recording::new(header, vec![frame(0.0, 0.0), frame(0.05, 0.01)])
    }

    #[test]
    fn a_recording_survives_writing_and_reading() -> Result<(), RecordingError> {
        let recording = sample()?;
        let bytes = recording.to_bytes()?;
        let read = Recording::from_bytes(&bytes)?;
        assert_eq!(read.header, recording.header);
        assert_eq!(read.frames.len(), 2);
        // Positions come back to within half a step of the encoding; the
        // other numbers are exact here because they are short binary
        // fractions or within single precision of what was written.
        for (a, b) in read.frames.iter().zip(&recording.frames) {
            assert!((a.time - b.time).abs() < 1e-7);
            assert_eq!(a.activations, b.activations);
            assert_eq!(a.pulls, b.pulls);
            assert!((a.q[0] - b.q[0]).abs() < 1e-7);
            for (found, written) in a.surfaces.iter().flatten().zip(b.surfaces.iter().flatten()) {
                assert!((found - written).amax() <= 0.5 * recording.header.step * 1.000_001);
            }
        }
        // The motion spans 0.31 m, so a step is under five micrometres.
        assert!(recording.header.step < 5e-6);
        // Size: 16 bytes, the header, and per frame 4 × 8 numbers and 6 × 4 vertices.
        let header = serde_json::to_vec(&recording.header)
            .map_err(|error| RecordingError::Header(error.to_string()))?;
        assert_eq!(bytes.len(), 16 + header.len() + 2 * (4 * 8 + 6 * 4));
        Ok(())
    }

    #[test]
    fn the_load_is_recorded_in_version_2_and_version_1_files_still_read(
    ) -> Result<(), RecordingError> {
        // Version 2: the load comes back as written.
        let recording = sample()?;
        assert_eq!(recording.version, RECORDING_VERSION);
        let read = Recording::from_bytes(&recording.to_bytes()?)?;
        assert_eq!(read.version, 2);
        assert!(read.load_recorded());
        assert_eq!(read.header.load, recording.header.load);
        let weight = read.header.load.as_ref().map_or(0.0, RecordedLoad::weight);
        assert!((weight - 19.62).abs() < 1e-12);
        // Carrying nothing is `null`, and reads back as no load, recorded.
        let mut unloaded = recording.clone();
        unloaded.header.load = None;
        let bytes = unloaded.to_bytes()?;
        assert!(String::from_utf8_lossy(&bytes).contains("\"load\":null"));
        let read = Recording::from_bytes(&bytes)?;
        assert!(read.load_recorded() && read.header.load.is_none());
        // Version 1, as the files written before the load was recorded: no
        // `load` in the header; it reads with the load not recorded, and
        // writes back as version 1, byte for byte.
        let mut old = unloaded;
        old.version = 1;
        let bytes = old.to_bytes()?;
        assert_eq!(bytes.get(8..12), Some(&1u32.to_le_bytes()[..]));
        assert!(!String::from_utf8_lossy(&bytes).contains("load"));
        let read = Recording::from_bytes(&bytes)?;
        assert_eq!(read.version, 1);
        assert!(!read.load_recorded());
        assert_eq!(read.to_bytes()?, bytes);
        // A version 1 recording cannot be given a load.
        let mut wrong = read;
        wrong.header.load = recording.header.load.clone();
        assert!(matches!(wrong.to_bytes(), Err(RecordingError::Header(_))));
        Ok(())
    }

    #[test]
    fn a_run_identity_names_the_recording_files_bytes() -> Result<(), RecordingError> {
        let bytes = sample()?.to_bytes()?;
        let identity = RunIdentity::of_recording_file(&bytes)?;
        assert_eq!(identity.recording_version, 2);
        assert_eq!(identity.recording_sha256.len(), 64);
        assert_eq!(identity.short().len(), 12);
        // The same bytes, the same identity; one byte changed, another.
        assert_eq!(RunIdentity::of_recording_file(&bytes)?, identity);
        let mut changed = bytes.clone();
        if let Some(last) = changed.last_mut() {
            *last ^= 1;
        }
        assert_ne!(RunIdentity::of_recording_file(&changed)?, identity);
        // The SHA-256 of the empty input, as a check of the hash itself
        // (FIPS 180-4), through the same encoding: a file of the magic and
        // a version only is not empty, so compare a known digest directly.
        let empty: String = Sha256::digest(b"")
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            empty,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            RunIdentity::of_recording_file(b"KENSTRS\0\x02\0\0\0").err(),
            Some(RecordingError::NotARecording)
        );
        Ok(())
    }

    #[test]
    fn a_load_is_described_from_the_arm_definition() -> Result<(), Box<dyn std::error::Error>> {
        let definition: ArmDefinition = serde_json::from_str(crate::ATLAS_ARM_JSON)?;
        let load = RecordedLoad::held_at(&definition, "grip", 2.0)?;
        let mark = definition
            .landmarks
            .iter()
            .find(|mark| mark.name == "grip")
            .ok_or("the atlas arm has a grip")?;
        assert_eq!((load.body.as_str(), load.at), (mark.body.as_str(), mark.at));
        assert_eq!(load.gravity, definition.gravity);
        assert_eq!(load.external_force, None);
        assert_eq!(
            RecordedLoad::held_at(&definition, "nowhere", 2.0),
            Err(LoadError::UnknownLandmark("nowhere".into()))
        );
        assert!(matches!(
            RecordedLoad::held_at(&definition, "grip", f64::NAN),
            Err(LoadError::Mass(_))
        ));
        Ok(())
    }

    #[test]
    fn every_header_number_reads_back_exactly() -> Result<(), RecordingError> {
        // The 1 kg tissue curl once ended because its header's `origin` read
        // back one unit in the last place away from what was written (I34):
        // the JSON reader's fast path for decimals is not exact for every
        // double. With `serde_json`'s `float_roundtrip` it is. Ten thousand
        // origins and steps spread over the arm's range of coordinates, from
        // a fixed sequence.
        let mut recording = sample()?;
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        for _ in 0..10_000 {
            recording.header.origin = [next() - 0.5, 0.6 + next(), next() - 0.5];
            recording.header.step = 1e-6 + 1e-5 * next();
            let read = Recording::from_bytes(&recording.to_bytes()?)?;
            assert_eq!(read.header, recording.header);
        }
        Ok(())
    }

    #[test]
    fn damaged_or_foreign_files_are_refused() -> Result<(), RecordingError> {
        let bytes = sample()?.to_bytes()?;
        assert_eq!(
            Recording::from_bytes(b"not a recording at all").err(),
            Some(RecordingError::NotARecording)
        );
        assert_eq!(
            Recording::from_bytes(&bytes[..4]).err(),
            Some(RecordingError::NotARecording)
        );
        let mut newer = bytes.clone();
        newer[8] = 3;
        assert_eq!(
            Recording::from_bytes(&newer).err(),
            Some(RecordingError::Version { found: 3 })
        );
        // A version 1 file that states a load is not one this crate wrote.
        let mut claimed = bytes.clone();
        claimed[8] = 1;
        assert!(matches!(
            Recording::from_bytes(&claimed).err(),
            Some(RecordingError::Header(_))
        ));
        assert!(matches!(
            Recording::from_bytes(&bytes[..bytes.len() - 1]).err(),
            Some(RecordingError::Truncated { .. })
        ));
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(
            Recording::from_bytes(&longer).err(),
            Some(RecordingError::TrailingBytes { found: 1 })
        );
        let mut garbled = bytes;
        garbled[20] = b'!';
        assert!(matches!(
            Recording::from_bytes(&garbled).err(),
            Some(RecordingError::Header(_))
        ));
        // A frame that does not fit the header is refused when recording.
        let mut recording = sample()?;
        recording.frames[1].activations.pop();
        assert_eq!(
            Recording::new(recording.header, recording.frames).err(),
            Some(RecordingError::WrongLength {
                what: "activations",
                expected: 2,
                found: 1
            })
        );
        Ok(())
    }
}
