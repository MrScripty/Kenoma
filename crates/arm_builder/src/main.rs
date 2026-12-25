//! Builds `models/arm/arm.json`, the definition of the arm model, from the
//! anatomy atlas (`models/atlas/bodyparts3d`) and the hand-written
//! specification (`models/arm/spec.toml`).
//!
//! ```text
//! cargo run -p arm_builder                 # rewrite models/arm/arm.json and build-report.md
//! cargo run -p arm_builder -- --check      # fail if the committed files differ from a fresh build
//! cargo run -p arm_builder -- --look DIR   # write the bones and muscle paths in several poses to DIR, to look at
//! cargo run -p arm_builder -- --variants   # build the variants of models/arm/variants.toml into models/arm/variants/
//! cargo run -p arm_builder -- --volume     # only tissue-volume.json, from models/arm/volume/arm-surfaces.json (with --check: compare)
//! ```

// See the `biomech` crate root: element access on vectors and matrices is the
// basic operation of this code.
#![allow(clippy::indexing_slicing)]

mod atlas;
mod bicipital_groove;
mod borrowed;
mod capsule_membrane;
mod carpus;
mod cartilage;
mod clearance;
mod elbow;
mod finger_anchor;
mod forearm_mass;
mod forearm_soft;
mod girdle;
mod girdle_muscles;
mod grasp;
mod hand;
mod hand_seat;
mod ligaments;
mod look;
mod mean_bones;
mod muscle_parts;
mod muscles;
mod olecranon;
mod pisiform;
mod report;
mod scapulothoracic;
mod sites;
#[cfg(test)]
mod size_shares;
mod skeleton;
mod spec;
mod surface;
mod tissue;
mod tissue_forearm;
mod tissue_overlap;
mod ulna_length;
mod ulna_shape;
mod variants;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use biomech::model::Tendon;
use biomech::muscle::curves::ForceVelocity;
use biomech_arm::definition::{
    ActivationDefinition, ArmDefinition, FibreDynamicsDefinition, PassiveCurveDefinition, Subject,
    SCHEMA,
};
use biomech_arm::{Arm, ArmError};

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{path} is not valid JSON: {source}")]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("the specification is not valid: {0}")]
    SpecFormat(#[from] toml::de::Error),
    #[error("specification: {0}")]
    Spec(String),
    #[error("atlas: {0}")]
    Atlas(String),
    #[error("the built definition does not assemble: {0}")]
    Assemble(#[from] ArmError),
    #[error("cannot write the definition as JSON: {0}")]
    Serialize(serde_json::Error),
    #[error(
        "{0} differs from a fresh build; run `cargo run -p arm_builder` and commit the result"
    )]
    Stale(PathBuf),
    #[error("unknown argument `{0}`")]
    Argument(String),
}

fn read(path: &Path) -> Result<String, BuildError> {
    std::fs::read_to_string(path).map_err(|source| BuildError::Read {
        path: path.to_path_buf(),
        source,
    })
}

/// Writes `text` to `path`, or with `check` compares it with what is there.
fn emit(path: &Path, text: &str, check: bool) -> Result<(), BuildError> {
    if check {
        return if read(path)? == text {
            Ok(())
        } else {
            Err(BuildError::Stale(path.to_path_buf()))
        };
    }
    std::fs::write(path, text).map_err(|source| BuildError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// The force–velocity curve of the published form fitted to the stated Hill
/// curvature, keeping the published curve's multiplier at the maximum
/// lengthening velocity.
fn fibre_dynamics(spec: &spec::FibreDynamics) -> Result<FibreDynamicsDefinition, BuildError> {
    let lengthening = ForceVelocity::DE_GROOTE_2016.value(1.0).0;
    let fitted = ForceVelocity::fitted_to_hill(spec.hill_curvature, lengthening)
        .map_err(|error| BuildError::Spec(format!("fibre dynamics: {error}")))?;
    Ok(FibreDynamicsDefinition {
        force_velocity: fitted.constants.map(skeleton::round),
        note: format!(
            "The muscle model's form fitted to Hill's hyperbola with a/F0 = {} over the \
             shortening side, with the published curve's {lengthening:.3} at the maximum \
             lengthening velocity. {}",
            spec.hill_curvature, spec.note
        ),
        source: spec.source.clone(),
        passive: PassiveCurveDefinition {
            shape: spec.passive.shape,
            strain_at_peak_force: spec.passive.strain_at_peak_force,
            note: match spec.passive.measured_to {
                Some(to) => format!(
                    "{} ({}). {} Measured to l = {to}: {}",
                    spec.passive.kind,
                    spec.passive.source,
                    spec.passive.note,
                    spec.passive.measured_to_note
                ),
                None => format!(
                    "{} ({}). {}",
                    spec.passive.kind, spec.passive.source, spec.passive.note
                ),
            },
            source: spec.passive.source.clone(),
            measured_to: spec.passive.measured_to,
        },
    })
}

/// The atlas as `spec` builds from it: the hand seated (carpus round 2,
/// from `[carpus] seating`) and the ulna shortened, its head seated and its
/// olecranon extended (joint rounds 13–16), each checked against the
/// seating file's record of the ulna it was solved against.
fn prepared_atlas(root: &Path, spec: &spec::Spec) -> Result<atlas::Atlas, BuildError> {
    let atlas = atlas::Atlas::open(&root.join("models").join("atlas").join("bodyparts3d"))?;
    // Carpus round 2: the hand where the seated wrist puts it.
    let seat = hand_seat::HandSeat::from_spec(
        root,
        spec,
        |name| atlas.landmark(name),
        atlas.mesh_directory(),
    )?;
    let atlas = atlas.seated(seat);
    // Own-mesh stage 3 (staged): the measured mean bones in place of the
    // atlas's. The ulna's corrections (joint rounds 13-16) were fitted to
    // the atlas ulna's faults and are not carried over; the carpal seat,
    // solved against the corrected atlas ulna, moves with the hand onto the
    // mean radius (`crate::mean_bones`).
    if let Some(geometry) = spec
        .bone_geometry
        .as_ref()
        .filter(|g| g.source == "multis-mean")
    {
        if spec.ulna.as_ref().is_some_and(|u| u.correct_variance) {
            return Err(BuildError::Spec(
                "[bone_geometry] multis-mean: the atlas ulna's corrections ([ulna] correct_variance) \
                 do not apply to the mean ulna; turn them off"
                    .into(),
            ));
        }
        if spec.ulna_shape.as_ref().is_some_and(|s| s.on) {
            return Err(BuildError::Spec(
                "[bone_geometry] multis-mean and [ulna_shape] on: the reshape is of the atlas ulna"
                    .into(),
            ));
        }
        let (fixed, hand) = carried_groups(&atlas, spec)?;
        let bones = mean_bones::MeanBones::read(root, &geometry.directory, fixed, hand)?;
        let atlas = atlas.with_bones(Some(bones))?;
        // Own-mesh stage 8: the head's sphere fitted on the mean humerus by
        // the head frame's rule, as the head frame itself is, in place of
        // the atlas's sphere carried by the map's local scale (own-mesh
        // stage 7: 24.3 mm carried against 24.87 mm fitted).
        if geometry.refit_head {
            let (frame, _) = sites::HeadFrame::of_model(&atlas, spec)?;
            return atlas.with_head(frame.centre, frame.radius);
        }
        return Ok(atlas);
    }
    // Joint round 13: the ulna shortened to the measured ulnar variance.
    let ulna = match spec.ulna.as_ref().filter(|u| u.correct_variance) {
        Some(_) => Some(
            ulna_length::UlnaLength::new(
                atlas.landmark("olecranon_tip")?,
                atlas.landmark("ulnar_styloid_tip")?,
                biomech_arm::forearm_paths::ULNAR_VARIANCE_CORRECTION,
            )
            .seated(nalgebra::Vector3::from(
                biomech_arm::forearm_paths::ULNAR_HEAD_SEAT,
            ))
            // Joint round 16: the olecranon's tip region extended (R24b).
            .with_olecranon(
                biomech_arm::forearm_paths::OLECRANON_EXTENSION,
                atlas.landmark("trochlea_centre")?,
                atlas.landmark("capitellum_centre")?,
            )
            // The muscles that arise from the ulna follow it where they lie
            // on it. Those that insert on the olecranon (the triceps,
            // anconeus) keep their surfaces as drawn (joint round 16):
            // carried, the beak's extension deformed the triceps' surface
            // near its insertion and its enclosed volume, from which the
            // tissue body and the line muscle both take their strength,
            // parted by 0.06 %.
            .carrying(
                &atlas.mesh(ulna_length::ULNA)?,
                spec.muscles
                    .iter()
                    .filter(|muscle| muscle.origin.bone == "ulna")
                    .filter_map(|muscle| muscle.mesh.clone()),
                spec.contact_reach_mm * 1e-3,
            ),
        ),
        None => None,
    };
    // Joint round 15: the carpus is seated against the ulna as shortened;
    // the two are one solution and must not drift apart.
    if let Some(seated) = atlas.seat().and_then(|seat| seat.ulna_shortening()) {
        let built = ulna.as_ref().map_or(0.0, |u| u.shortening());
        if (seated - built).abs() > 1e-9 {
            return Err(BuildError::Atlas(format!(
                "the carpus is seated against the ulna shortened {:.2} mm, but the ulna is shortened {:.2} mm",
                seated * 1e3,
                built * 1e3
            )));
        }
    }
    if let Some(seated) = atlas.seat().and_then(|seat| seat.ulna_olecranon()) {
        let built = ulna.as_ref().map_or(0.0, |u| u.olecranon_extension());
        if (seated - built).abs() > 1e-9 {
            return Err(BuildError::Atlas(format!(
                "the joint fit chose the olecranon extended {:.2} mm, but the ulna's is extended {:.2} mm",
                seated * 1e3,
                built * 1e3
            )));
        }
    }
    if let Some(seated) = atlas.seat().and_then(|seat| seat.ulna_seat()) {
        let built = ulna
            .as_ref()
            .map_or(nalgebra::Vector3::zeros(), |u| u.seat());
        if (seated - built).norm() > 1e-9 {
            return Err(BuildError::Atlas(format!(
                "the carpus is seated against the ulnar head moved {seated:?} m, but the ulna's is moved {built:?} m"
            )));
        }
    }
    let atlas = atlas.with_ulna(ulna);
    // Joint round J28 (staged, `[ulna_shape]`): the ulna as built, its shaft
    // turned to the measured angle against the elbow's axis, the radius and
    // the hand turned with it, and every other surface and landmark carried
    // (`crate::ulna_shape`).
    match spec.ulna_shape.as_ref().filter(|s| s.on) {
        Some(shape) => {
            let (fixed, hand) = carried_groups(&atlas, spec)?;
            let bones = ulna_shape::bones(&atlas, shape, fixed, hand)?;
            atlas.with_bones(Some(bones))
        }
        None => Ok(atlas),
    }
}

/// The surfaces of the thorax's bones (which stay) and the hand's (which
/// move rigidly) when the atlas is carried onto other bones.
type Surfaces = Vec<(String, biomech::geometry::mesh::TriangleMesh)>;

fn carried_groups(
    atlas: &atlas::Atlas,
    spec: &spec::Spec,
) -> Result<(Surfaces, Surfaces), BuildError> {
    let files = |names: &[String]| -> Result<Surfaces, BuildError> {
        names
            .iter()
            .map(|f| Ok((f.clone(), atlas.mesh(f)?)))
            .collect()
    };
    let mut fixed: Vec<String> = spec.meshes.get("thorax").cloned().unwrap_or_default();
    for bone in spec.bones.values().filter(|b| b.body == "thorax") {
        fixed.extend(bone.files.iter().cloned());
    }
    fixed.sort();
    fixed.dedup();
    let hand: Vec<String> = spec.meshes.get("hand").cloned().unwrap_or_default();
    Ok((files(&fixed)?, files(&hand)?))
}

fn run() -> Result<(), BuildError> {
    let mut check = false;
    let mut variants = false;
    let mut volume = false;
    let mut look: Option<PathBuf> = None;
    let mut volume_options = tissue::Options::new();
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--check" => check = true,
            "--variants" => variants = true,
            "--volume" => volume = true,
            "--options" => {
                let list = arguments.next().ok_or_else(|| {
                    BuildError::Argument("--options needs a list of tissue options".into())
                })?;
                volume_options.extend(list.split(',').map(|o| o.trim().to_owned()));
            }
            "--look" => {
                look = Some(PathBuf::from(arguments.next().ok_or_else(|| {
                    BuildError::Argument("--look needs a directory".into())
                })?));
            }
            other => return Err(BuildError::Argument(other.to_string())),
        }
    }
    // The repository root is two levels above this crate.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let arm_directory = root.join("models").join("arm");
    let mut spec: spec::Spec = toml::from_str(&read(&arm_directory.join("spec.toml"))?)?;
    // Staged muscles are built only by the variants that name them.
    spec.stage(&[]).map_err(BuildError::Spec)?;
    let atlas = prepared_atlas(&root, &spec)?;
    if variants {
        return variants::build(&atlas, &root, &arm_directory);
    }
    if volume {
        // Only the tissue bodies from the labelled volume's shared surfaces
        // (round P13), from the committed arm definition.
        let path = arm_directory.join("arm.json");
        let arm: ArmDefinition = serde_json::from_str(&read(&path)?)
            .map_err(|source| BuildError::Json { path, source })?;
        if volume_options.is_empty() {
            return tissue::build_volume(
                &atlas,
                &arm_directory,
                &arm_directory,
                &arm,
                &volume_options,
                check,
            );
        }
        // Tissue round 16: the volume's bodies with tissue options, as a
        // variant (`KENOMA_VARIANT=volume+<options>`): its tissue.json and
        // the committed arm.json, in models/arm/variants/ (not committed).
        let name = format!(
            "volume+{}",
            volume_options.iter().cloned().collect::<Vec<_>>().join("+")
        );
        let out = arm_directory.join("variants").join(&name);
        std::fs::create_dir_all(&out).map_err(|source| BuildError::Write {
            path: out.clone(),
            source,
        })?;
        tissue::build_volume(&atlas, &arm_directory, &out, &arm, &volume_options, check)?;
        for (from, to) in [
            (out.join("tissue-volume.json"), out.join("tissue.json")),
            (arm_directory.join("arm.json"), out.join("arm.json")),
        ] {
            std::fs::copy(&from, &to).map_err(|source| BuildError::Write { path: from, source })?;
        }
        println!("variant {name}: built in {}", out.display());
        return Ok(());
    }

    let (definition, skeleton, built) = arm_definition(&atlas, &spec)?;
    // The definition must assemble before it is written.
    let arm = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
    let looking = look.is_some();
    write_arm(
        &arm_directory,
        &root,
        &definition,
        &spec,
        &skeleton,
        &built,
        &arm,
        &atlas,
        look,
        check,
    )?;
    if looking {
        return Ok(());
    }
    write_drawn_ulna(&atlas, &arm_directory, check)?;
    elbow::build(&atlas, &arm_directory, &definition, &skeleton.frames, check)?;
    // The tissue bodies at the line muscles' measured sizes (tissue round
    // 14's scaling; the default since the owner's ruling of 2026-11-19,
    // after tissue round 16's curls on them were met). Variant
    // `sizes-atlas` keeps the atlas sizes.
    tissue::build(
        &atlas,
        &arm_directory,
        &definition,
        &spec::sizes(&spec),
        check,
    )?;
    // Lane T, stage F0: the staged forearm bodies beside tissue.json.
    tissue_forearm::build(
        &atlas,
        &arm_directory,
        &definition,
        &spec::sizes(&spec),
        check,
    )
}

/// The arm definition built from `spec` and the atlas, with the skeleton
/// and the muscles' build notes.
fn arm_definition(
    atlas: &atlas::Atlas,
    spec: &spec::Spec,
) -> Result<(ArmDefinition, skeleton::Skeleton, muscles::Built), BuildError> {
    let mut skeleton = skeleton::build(atlas, spec)?;
    if let Some(bones) = atlas.mean_bones() {
        skeleton.notes.extend(bones.notes.iter().cloned());
        if let Some(geometry) = &spec.bone_geometry {
            skeleton.notes.push(geometry.note.clone());
        }
    }
    let mut definition = ArmDefinition {
        schema: SCHEMA,
        name: spec.name.clone(),
        subject: Subject {
            stature_m: spec.subject.stature_m,
            body_mass_kg: spec.subject.body_mass_kg,
            description: spec.subject.description.clone(),
        },
        gravity: [0.0, -9.80665, 0.0],
        activation: ActivationDefinition {
            activation_time_s: spec.activation.activation_time_s,
            deactivation_time_s: spec.activation.deactivation_time_s,
            smoothing: spec.activation.smoothing,
            source: spec.activation.source.clone(),
        },
        fibres: fibre_dynamics(&spec.fibre_dynamics)?,
        bodies: skeleton.bodies.clone(),
        landmarks: skeleton.landmarks.clone(),
        muscles: Vec::new(),
        grasp: None,
        hand: None,
        girdle: None,
        carpus: None,
    };
    // The two-row wrist before the muscles (carpus round 2): with the
    // pisiform as its own body and the hand in series, the muscles' paths,
    // wraps and slack lengths are measured on the arm as assembled.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    definition.carpus = carpus::build(
        &root,
        spec.carpus.as_ref(),
        &definition,
        atlas,
        &skeleton.frames,
    )?;
    let mut built = muscles::build(atlas, spec, &definition, &skeleton.frames)?;
    definition.muscles = std::mem::take(&mut built.muscles);
    definition.grasp = grasp::build(
        atlas,
        spec,
        &definition,
        &skeleton.frames,
        &mut skeleton.notes,
    )?;
    definition.hand = hand::build(
        atlas,
        spec,
        &root,
        &definition,
        &skeleton.frames,
        &mut skeleton.notes,
    )?;
    // Hand round H2r: the slack lengths that need the digits.
    finger_anchor::apply(
        spec,
        &mut definition,
        &skeleton.frames.wrist_flexion_axis,
        &mut built.notes,
    )?;
    if let Some(found) = &spec.girdle {
        let (girdle, notes) = girdle::build(atlas, spec, found, &definition)?;
        definition.girdle = Some(girdle);
        skeleton.notes.extend(notes);
        girdle::living_poses(spec, &mut definition, &mut built.notes)?;
    }
    Ok((definition, skeleton, built))
}

/// The arm's build report.
fn arm_report(
    root: &Path,
    definition: &ArmDefinition,
    spec: &spec::Spec,
    skeleton: &skeleton::Skeleton,
    built: &muscles::Built,
    arm: &Arm,
    atlas: &atlas::Atlas,
) -> Result<String, BuildError> {
    let mut report = String::from(
        "# Arm model build report\n\nWritten by `cargo run -p arm_builder`. Do not edit.\n\n## Skeleton\n\n",
    );
    for note in &skeleton.notes {
        report.push_str("- ");
        report.push_str(note);
        report.push('\n');
    }
    report.push_str(&format!(
        "- Activation: time constants {} s and {} s (source `{}`). {}\n- Force–velocity curve \
         (source `{}`): constants {:?}. {}\n",
        spec.activation.activation_time_s,
        spec.activation.deactivation_time_s,
        spec.activation.source,
        spec.activation.note,
        definition.fibres.source,
        definition.fibres.force_velocity,
        definition.fibres.note
    ));
    report.push_str(&format!(
        "- Passive force–length curve (source `{}`): shape {}, strain {} at peak force{}. {}\n",
        definition.fibres.passive.source,
        definition.fibres.passive.shape,
        definition.fibres.passive.strain_at_peak_force,
        definition
            .fibres
            .passive
            .measured_to
            .map_or(String::new(), |to| format!(
                ", measured to a normalised fibre length of {to}"
            )),
        definition.fibres.passive.note
    ));
    report.push_str("\n## Muscles\n\n");
    for note in &built.notes {
        report.push_str("- ");
        report.push_str(note);
        report.push('\n');
    }
    if !spec.findings.is_empty() {
        report.push_str(
            "\n## How the model compares with measurements\n\nWritten in the specification; \
             each statement is held by a test in `crates/biomech_arm/tests`.\n\n",
        );
        for finding in &spec.findings {
            report.push_str("- ");
            report.push_str(finding);
            report.push('\n');
        }
    }
    report.push_str(&report::strength(
        &built.strengths,
        spec,
        &root.join("reference").join("measurements"),
    )?);
    for pronation in [0.0, -75.0, 60.0] {
        report.push_str(&report::elbow_moment_arms(arm, pronation)?);
    }
    for sweep in report::SWEEPS {
        report.push_str(&report::moment_arms(arm, sweep)?);
    }
    report.push_str(&report::fibre_lengths(arm)?);
    report.push_str(&clearance::report(arm, atlas, spec)?);
    Ok(report)
}

/// Writes the ulna's surface as the model has it
/// (`models/arm/bones/ulna.obj`, [`ulna_length::UlnaLength::obj`]), or with
/// `check` compares it: the bone the laboratories and the desktop draw
/// (joint round 14). Without the correction it is the atlas's as drawn.
fn write_drawn_ulna(
    atlas: &atlas::Atlas,
    arm_directory: &Path,
    check: bool,
) -> Result<(), BuildError> {
    let source = atlas
        .mesh_directory()
        .join(format!("{}.obj", ulna_length::ULNA));
    let as_drawn;
    let ulna = match atlas.ulna_length() {
        Some(ulna) => ulna,
        None => {
            as_drawn = ulna_length::UlnaLength::new(
                atlas.landmark("olecranon_tip")?,
                atlas.landmark("ulnar_styloid_tip")?,
                0.0,
            );
            &as_drawn
        }
    };
    let text = ulna.obj(&read(&source)?).map_err(BuildError::Atlas)?;
    let path = arm_directory.join(ulna_length::DRAWN);
    if let Some(directory) = path.parent().filter(|_| !check) {
        std::fs::create_dir_all(directory).map_err(|source| BuildError::Write {
            path: directory.to_path_buf(),
            source,
        })?;
    }
    emit(&path, &text, check)
}

/// Writes `arm.json` and its build report (or with `check` compares them),
/// or with `look` the pictures instead.
#[allow(clippy::too_many_arguments)]
fn write_arm(
    arm_directory: &Path,
    root: &Path,
    definition: &ArmDefinition,
    spec: &spec::Spec,
    skeleton: &skeleton::Skeleton,
    built: &muscles::Built,
    arm: &Arm,
    atlas: &atlas::Atlas,
    look: Option<PathBuf>,
    check: bool,
) -> Result<(), BuildError> {
    // Capsule round C1: a staged (off) capsule membrane is written to its
    // own file, `capsule-membrane.json`, which the tests read, so that the
    // committed arm.json (embedded in every binary) does not carry it.
    let mut committed = definition.clone();
    let staged_membrane = match committed.girdle.as_mut() {
        Some(girdle) if girdle.capsule_membrane.as_ref().is_some_and(|m| !m.on) => {
            girdle.capsule_membrane.take()
        }
        _ => None,
    };
    // Capsule round C2: the staged fibre-reinforced membrane likewise, to
    // `capsule-fibre-membrane.json`.
    let staged_fibre = committed
        .girdle
        .as_mut()
        .and_then(|girdle| girdle.capsule_fibre_membrane.take());
    let mut json = serde_json::to_string_pretty(&committed).map_err(BuildError::Serialize)?;
    json.push('\n');
    let report = arm_report(root, definition, spec, skeleton, built, arm, atlas)?;
    if let Some(directory) = look {
        return look::write(arm, atlas, spec, &directory);
    }
    emit(&arm_directory.join("arm.json"), &json, check)?;
    if let Some(membrane) = &staged_membrane {
        let mut text = serde_json::to_string(membrane).map_err(BuildError::Serialize)?;
        text.push('\n');
        emit(&arm_directory.join("capsule-membrane.json"), &text, check)?;
    }
    if let Some(membrane) = &staged_fibre {
        let mut text = serde_json::to_string(membrane).map_err(BuildError::Serialize)?;
        text.push('\n');
        emit(
            &arm_directory.join("capsule-fibre-membrane.json"),
            &text,
            check,
        )?;
    }
    emit(&arm_directory.join("build-report.md"), &report, check)?;
    if !check {
        print!("{report}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("arm_builder: {error}");
            ExitCode::FAILURE
        }
    }
}
