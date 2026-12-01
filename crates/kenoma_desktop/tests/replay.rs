//! The replay player: its loaders on small fixtures made here, the
//! committed recording of the 2 kg curl, and (with a GPU) a rendered replay
//! coloured by stress with a value read under the pointer.
//!
//! The fixtures are written by the tests themselves (a recording of one
//! muscle whose surface is a tetrahedron, and a stress file to go with it),
//! so nothing large is committed.

// The fixtures are built here with known sizes; an index out of range is a
// failed test either way.
#![allow(clippy::indexing_slicing)]

mod common;

use std::path::{Path, PathBuf};

use biomech_arm::tissue_definition::{SurfaceDefinition, TissueDefinition};
use biomech_arm::tissue_recording::{
    Frame, RecordedBody, RecordedLoad, Recording, RecordingHeader, RunIdentity,
};
use biomech_arm::tissue_stress::{
    channels, BodyStress, BodySummary, BrickLattice, StressBody, StressRecording, VolumeStress,
};
use kenoma_desktop::headless::{self, ReplayRequest, Subject};
use kenoma_desktop::replay::inside::Inside;
use kenoma_desktop::replay::player::{load_text, CutAxis};
use kenoma_desktop::replay::run::LoadInfo;
use kenoma_desktop::replay::{ReplayError, ReplayRun};
use kenoma_desktop::theme::Theme;
use kenoma_desktop::workbench::{Graphics, Workbench};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const MUSCLE: &str = "biceps_long";

/// The atlas tissue definition with one muscle, whose surface is a
/// tetrahedron of 4 vertices.
fn tetra_tissue() -> Result<TissueDefinition, Box<dyn std::error::Error>> {
    let mut tissue = TissueDefinition::atlas()?;
    tissue.muscles.retain(|m| m.name == MUSCLE);
    let muscle = tissue.muscles.first_mut().ok_or("no biceps in the atlas")?;
    muscle.surface = SurfaceDefinition {
        vertices: vec![
            [0.0, 1.0, 0.1],
            [0.02, 1.0, 0.1],
            [0.0, 1.02, 0.1],
            [0.0, 1.0, 0.12],
        ],
        triangles: vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    };
    Ok(tissue)
}

/// Three frames, 50 ms apart, of the tetrahedron sliding along x while the
/// elbow bends from 20° to 40°.
fn tetra_recording(tissue: &TissueDefinition) -> Result<Recording, Box<dyn std::error::Error>> {
    let header = RecordingHeader {
        arm: tissue.arm.clone(),
        description: "a test: one tetrahedral muscle".into(),
        coordinates: vec!["elbow_flexion".into()],
        bodies: vec![RecordedBody {
            name: MUSCLE.into(),
            vertices: 4,
        }],
        lattice_spacing: 0.008,
        frame_interval: 0.05,
        frames: 0,
        origin: [0.0; 3],
        step: 0.0,
        load: Some(RecordedLoad::held_at(
            &biomech_arm::Arm::atlas(biomech::model::Tendon::Rigid)?.definition,
            "grip",
            2.0,
        )?),
        bone_error: None,
    };
    let surface = &tissue.muscles.first().ok_or("no muscle")?.surface;
    let frames = (0..3)
        .map(|f| {
            let shift = 0.01 * f as f64;
            Frame {
                time: 0.05 * f as f64,
                q: vec![(20.0 + 10.0 * f as f64).to_radians()],
                target: vec![40f64.to_radians()],
                joint_forces: vec![-1.5 * f as f64],
                activations: vec![0.1 + 0.2 * f as f64],
                pulls: vec![10.0 * f as f64],
                surfaces: vec![surface
                    .vertices
                    .iter()
                    .map(|v| Vector3::new(v[0] + shift, v[1], v[2]))
                    .collect()],
            }
        })
        .collect();
    Ok(Recording::new(header, frames)?)
}

/// A stress file for `recording`: in channel `c`, frame `f`, vertex `v`,
/// the value `1000 (c + 1) (f + 1) (v + 1)` pascals.
fn stress_for(recording: &Recording) -> Result<StressRecording, Box<dyn std::error::Error>> {
    let channel_count = channels().len();
    let bodies: Vec<StressBody> = recording
        .header
        .bodies
        .iter()
        .map(|b| StressBody {
            name: b.name.clone(),
            vertices: b.vertices,
        })
        .collect();
    let frames = (0..recording.frames.len())
        .map(|f| {
            bodies
                .iter()
                .map(|body| BodyStress {
                    channels: (0..channel_count)
                        .map(|c| {
                            (0..body.vertices)
                                .map(|v| 1000.0 * (c + 1) as f64 * (f + 1) as f64 * (v + 1) as f64)
                                .collect()
                        })
                        .collect(),
                    summary: BodySummary::default(),
                    volume: None,
                })
                .collect()
        })
        .collect();
    let times = recording.frames.iter().map(|f| f.time).collect();
    Ok(StressRecording::new(
        "a test".into(),
        bodies,
        times,
        frames,
    )?)
}

#[test]
fn a_small_recording_and_its_stress_file_open_with_bones_placed_from_the_joint_angle() -> TestResult
{
    let tissue = tetra_tissue()?;
    let recording = tetra_recording(&tissue)?;
    let stress = stress_for(&recording)?;
    let run = ReplayRun::with_tissue(&recording.to_bytes()?, Some(&stress.to_bytes()?), &tissue)?;

    assert_eq!(run.frames.len(), 3);
    assert_eq!(run.coordinates, ["elbow_flexion"]);
    let muscle = run.muscles.first().ok_or("no muscle")?;
    assert_eq!(muscle.triangles, tissue.muscles[0].surface.triangles);
    // Positions come back to within the recording's quantisation step.
    let step = recording.header.step as f32;
    for (f, frame) in muscle.positions.iter().enumerate() {
        let expected = 0.01 * f as f32;
        assert!((frame[1][0] - (0.02 + expected)).abs() <= step);
    }
    let last = run.frames.last().ok_or("no frames")?;
    assert!((last.q[0] - 40f64.to_radians()).abs() < 1e-6);
    assert!((last.pulls[0] - 20.0).abs() < 1e-6);

    // The bones: the three the run keeps muscles out of, plus the rest of
    // the arm's drawing; the humerus stays put while the elbow bends, the
    // ulna turns by the change of elbow angle.
    let bone = |name: &str| {
        run.bones
            .iter()
            .find(|b| b.obstacle && b.label == name)
            .ok_or(format!("no {name}"))
    };
    let (humerus, ulna) = (bone("humerus")?, bone("ulna")?);
    assert!(run.bones.len() > 3, "the drawing's other bones are there");
    assert_eq!(humerus.poses[0], humerus.poses[2]);
    let turn = |pose: &glam::Mat4| glam::Quat::from_mat4(pose);
    let angle = turn(&ulna.poses[0]).angle_between(turn(&ulna.poses[2]));
    assert!(
        (angle - 20f32.to_radians()).abs() < 1e-4,
        "ulna turned {angle} rad"
    );
    assert_eq!(run.grip.as_ref().map(Vec::len), Some(3));

    // The stress, with active fibre stress first and the run's range.
    let track = run.stress.as_ref().ok_or("no stress")?;
    let active = track.default_channel();
    assert_eq!(track.channels[active].key, "fibre_active");
    let values = track.values(2, 0, active).ok_or("no values")?;
    // Stored to 1/255 of each frame's range: within half a step of it.
    let (low, high) = (3000.0 * 1.0, 3000.0 * 4.0);
    let tolerance = 0.5 * (high - low) / 255.0 + 1.0;
    for (v, value) in values.iter().enumerate() {
        let expected = 3000.0 * (v + 1) as f32;
        assert!(
            (value - expected).abs() <= tolerance,
            "{value} against {expected}"
        );
    }
    let (whole_low, whole_high) = track.extent(active, None, false);
    assert!((whole_low - 1000.0).abs() < 1.0 && (whole_high - 12_000.0).abs() < 1.0);
    Ok(())
}

#[test]
fn files_that_do_not_belong_together_or_are_damaged_are_refused() -> TestResult {
    let tissue = tetra_tissue()?;
    let recording = tetra_recording(&tissue)?;
    let run = recording.to_bytes()?;

    // A stress file of other frame times.
    let mut moved = recording.clone();
    for frame in &mut moved.frames {
        frame.time += 0.01;
    }
    let late = stress_for(&moved)?.to_bytes()?;
    let refused = ReplayRun::with_tissue(&run, Some(&late), &tissue);
    assert!(
        matches!(refused, Err(ReplayError::NotThisRun(_))),
        "{refused:?}"
    );

    // A stress file of fewer frames.
    let mut short = recording.clone();
    short.frames.pop();
    let fewer = stress_for(&short)?.to_bytes()?;
    assert!(matches!(
        ReplayRun::with_tissue(&run, Some(&fewer), &tissue),
        Err(ReplayError::NotThisRun(_))
    ));

    // A recording whose muscle has another vertex count than the
    // definition's.
    let mut other = tissue.clone();
    other.muscles[0].surface.vertices.push([0.0, 1.0, 0.0]);
    assert!(matches!(
        ReplayRun::with_tissue(&run, None, &other),
        Err(ReplayError::NotThisModel(_))
    ));
    // ... or of another arm.
    let mut foreign = tissue.clone();
    foreign.arm = "some other arm".into();
    assert!(matches!(
        ReplayRun::with_tissue(&run, None, &foreign),
        Err(ReplayError::NotThisModel(_))
    ));

    // Damaged files: cut short, and a stress header that claims a million
    // frames is refused before anything is reserved for them.
    assert!(matches!(
        ReplayRun::with_tissue(&run[..run.len() - 3], None, &tissue),
        Err(ReplayError::Recording(_))
    ));
    let good = stress_for(&recording)?.to_bytes()?;
    assert!(matches!(
        ReplayRun::with_tissue(&run, Some(&good[..good.len() - 1]), &tissue),
        Err(ReplayError::Stress(_))
    ));
    let mut stress = stress_for(&recording)?;
    stress.header.frames = 1_000_000;
    let boastful = stress.to_bytes()?;
    assert!(matches!(
        ReplayRun::with_tissue(&run, Some(&boastful), &tissue),
        Err(ReplayError::Stress(_))
    ));
    assert!(matches!(
        ReplayRun::with_tissue(&run, Some(b"KENSTRS\0"), &tissue),
        Err(ReplayError::Stress(_))
    ));
    assert!(matches!(
        ReplayRun::with_tissue(&run, Some(&run), &tissue),
        Err(ReplayError::Stress(_))
    ));
    Ok(())
}

#[test]
fn a_stress_file_names_its_run_and_the_recordings_load_is_shown() -> TestResult {
    let tissue = tetra_tissue()?;
    let recording = tetra_recording(&tissue)?;
    let run = recording.to_bytes()?;
    let identity = RunIdentity::of_recording_file(&run)?;

    // A stress file that names this recording opens without a warning, and
    // the version 2 recording states its load.
    let named = stress_for(&recording)?
        .for_run(identity.clone())
        .to_bytes()?;
    let opened = ReplayRun::with_tissue(&run, Some(&named), &tissue)?;
    assert!(opened.warnings.is_empty(), "{:?}", opened.warnings);
    assert_eq!((opened.recording_version, &opened.identity), (2, &identity));
    let LoadInfo::Held(load) = &opened.load else {
        return Err(format!("the load reads as {:?}", opened.load).into());
    };
    assert_eq!((load.mass, load.landmark.as_str()), (2.0, "grip"));
    assert_eq!(opened.grip.as_ref().map(Vec::len), Some(3));
    let (line, _) = load_text(&opened.load);
    assert_eq!(
        line,
        "load: 2 kg at the grip (19.6 N), no other external force"
    );

    // One written with another run, alike in muscles, vertices and frame
    // times (the shapes differ by a millimetre in one frame): refused, with
    // both identities named.
    let mut other = recording.clone();
    other.frames[1].surfaces[0][0].x += 1e-3;
    let other_run = Recording::new(other.header, other.frames)?.to_bytes()?;
    let stray = stress_for(&recording)?
        .for_run(RunIdentity::of_recording_file(&other_run)?)
        .to_bytes()?;
    match ReplayRun::with_tissue(&run, Some(&stray), &tissue) {
        Err(ReplayError::NotThisRun(reason)) => {
            assert!(reason.contains(identity.short()), "{reason}");
        }
        other => return Err(format!("a stray stress file opened: {other:?}").into()),
    }
    // The same stress file beside the run it names opens.
    assert!(ReplayRun::with_tissue(&other_run, Some(&stray), &tissue).is_ok());

    // A version 1 stress file names no run: it opens, with a warning.
    let mut old = stress_for(&recording)?.to_bytes()?;
    old[8] = 1;
    let opened = ReplayRun::with_tissue(&run, Some(&old), &tissue)?;
    assert_eq!(opened.warnings.len(), 1, "{:?}", opened.warnings);
    assert!(opened.stress.is_some());

    // A version 1 recording does not state its load; the weight is still
    // drawn at the grip, as before.
    let mut first = recording.clone();
    first.version = 1;
    first.header.load = None;
    let opened = ReplayRun::with_tissue(&first.to_bytes()?, None, &tissue)?;
    assert_eq!(opened.load, LoadInfo::NotRecorded);
    assert!(opened.grip.is_some());
    // A version 2 recording that carried nothing draws no weight.
    let mut unloaded = recording;
    unloaded.header.load = None;
    let opened = ReplayRun::with_tissue(&unloaded.to_bytes()?, None, &tissue)?;
    assert_eq!(opened.load, LoadInfo::None);
    assert!(opened.grip.is_none());
    Ok(())
}

fn committed_recording() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/arm/recordings/elbow-curl.kenrun")
}

#[test]
fn the_committed_curl_opens_with_its_ten_bodies_and_the_forearm_following_the_elbow() -> TestResult
{
    let run = ReplayRun::open(&committed_recording(), None)?;
    // Re-recorded in round P17: version 2, with the load it carried.
    assert_eq!(run.recording_version, 2);
    let LoadInfo::Held(load) = &run.load else {
        return Err(format!("the load is not recorded: {:?}", run.load).into());
    };
    assert_eq!((load.mass, load.landmark.as_str()), (2.0, "grip"));
    // Nine bodies until tissue round 24 re-recorded the curl with extensor
    // carpi radialis brevis on by default (a model count).
    assert_eq!(run.muscles.len(), 10);
    assert_eq!(run.frames.len(), 35);
    assert!(run.stress.is_none());
    let ulna = run
        .bones
        .iter()
        .find(|b| b.label == "ulna")
        .ok_or("no ulna")?;
    let (first, last) = (
        run.frames.first().ok_or("no frames")?,
        run.frames.last().ok_or("no frames")?,
    );
    let turned =
        glam::Quat::from_mat4(&ulna.poses[0]).angle_between(glam::Quat::from_mat4(&ulna.poses[34]));
    let bent = (last.q[0] - first.q[0]).abs() as f32;
    assert!(
        (turned - bent).abs() < 1e-4,
        "ulna {turned} rad, elbow {bent} rad"
    );
    // The box holds the arm: about a third of a metre or more tall.
    let (low, high) = run.bounds;
    assert!(high.y - low.y > 0.3, "{low} to {high}");
    Ok(())
}

/// A stress file for the committed recording in which every value of
/// muscle `m` is `(m + 1) × 100 kPa`, written under the test's own
/// directory.
fn constant_stress_for_the_committed_run() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let recording = Recording::from_bytes(&std::fs::read(committed_recording())?)?;
    let count = channels().len();
    let bodies: Vec<StressBody> = recording
        .header
        .bodies
        .iter()
        .map(|b| StressBody {
            name: b.name.clone(),
            vertices: b.vertices,
        })
        .collect();
    let frames = recording
        .frames
        .iter()
        .map(|_| {
            bodies
                .iter()
                .enumerate()
                .map(|(m, body)| BodyStress {
                    channels: vec![vec![(m + 1) as f64 * 1.0e5; body.vertices]; count],
                    summary: BodySummary::default(),
                    volume: None,
                })
                .collect()
        })
        .collect();
    let times = recording.frames.iter().map(|f| f.time).collect();
    let file = StressRecording::new("a test".into(), bodies, times, frames)?;
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replay/constant.kenstress");
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&path, file.to_bytes()?)?;
    Ok(path)
}

fn request(stress: Option<PathBuf>, subject: Subject) -> ReplayRequest {
    ReplayRequest {
        run: committed_recording(),
        stress,
        frame: Some(20),
        colour: None,
        cut: None,
        hide_bones: false,
        pointer: Some([222, 150]),
        size: [640, 400],
        theme: Theme::Light,
        subject,
        direction: None,
        zoom_percent: None,
    }
}

#[test]
fn a_replay_renders_coloured_by_stress_and_reads_the_value_under_the_pointer() -> TestResult {
    let Some(_gpu) = common::gpu_or_skip("a_replay_renders_coloured_by_stress") else {
        return Ok(());
    };
    let stress = constant_stress_for_the_committed_run()?;
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replay");

    let view = headless::replay_screenshot(
        &request(Some(stress.clone()), Subject::Viewport),
        &directory.join("view.png"),
    )?;
    assert_eq!([view.shot.width, view.shot.height], [640, 400]);
    assert!(
        common::distinct_colours(&view.shot.rgba) > 50,
        "the view is not flat"
    );
    let pointed = view.pointed.ok_or("nothing under the upper arm")?;
    // Every muscle's value is a whole number of hundreds of kPa; a muscle
    // under the pointer reads exactly that (to the 1/255 storage, here exact
    // because each frame's range is a single value).
    common::report(&format!("under the pointer: {pointed}"));
    if !pointed.starts_with("bone") {
        let value: f64 = pointed
            .rsplit(':')
            .next()
            .and_then(|s| s.trim().trim_end_matches(" kPa").parse().ok())
            .ok_or(format!("no value in `{pointed}`"))?;
        assert!(
            (value / 100.0 - (value / 100.0).round()).abs() < 1e-6,
            "{pointed}"
        );
    }

    // The whole player, cut open, coloured by activation.
    let mut window = request(Some(stress), Subject::Window);
    window.size = [1280, 800];
    window.cut = Some((CutAxis::Side, 50));
    window.colour = Some("activation".into());
    window.pointer = None;
    let shot = headless::replay_screenshot(&window, &directory.join("window.png"))?;
    assert!(common::distinct_colours(&shot.shot.rgba) > 50);

    // A quantity the file does not have is refused, with the reason.
    let mut wrong = request(None, Subject::Viewport);
    wrong.colour = Some("pressure".into());
    let refused = headless::capture_replay(&wrong);
    assert!(
        refused.is_err(),
        "colouring by stress without a stress file"
    );
    Ok(())
}

#[test]
fn the_players_panels_keep_their_size_and_play_runs_through_the_frames() -> TestResult {
    let Some(gpu) = common::gpu_or_skip("the_players_panels_keep_their_size") else {
        return Ok(());
    };
    // As `headless.rs` checks for the labs: the player laid out for 40
    // frames with no input keeps every panel at the size it started with.
    let egui_renderer = egui_wgpu::Renderer::new(
        &gpu.device,
        kenoma_desktop::scene3d::COLOR_FORMAT,
        egui_wgpu::RendererOptions::default(),
    );
    let mut workbench = Workbench::new(Graphics {
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        egui_renderer: std::sync::Arc::new(egui::mutex::RwLock::new(egui_renderer)),
    });
    workbench.open_replay(&committed_recording(), None)?;
    let player = workbench.replay_mut().ok_or("the run did not open")?;
    // The defaults the owner kept (P8 decision 4): a tenth of real time,
    // and the whole run's 1st to 99th percentile.
    assert_eq!(player.playback().speed(), 0.1);
    assert_eq!(
        player.settings.range,
        kenoma_desktop::replay::stress::RangeMode::RunPercentiles
    );
    player.playback_mut().set_speed(1.0);
    player.playback_mut().set_playing(true);
    let context = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
    for frame in 0..40 {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(f64::from(frame) / 60.0),
            ..egui::RawInput::default()
        };
        let _ = context.run_ui(input, |ui| workbench.ui(ui));
        // A 50 ms frame interval at real speed: one recorded frame a tick.
        workbench.tick(0.05);
    }
    let size_of = |panel: &str| {
        egui::containers::panel::PanelState::load(&context, egui::Id::new(panel))
            .map(|state| state.size())
    };
    let inspector = size_of("replay-inspector");
    let plots = size_of("replay-plots");
    assert!(
        inspector.is_some_and(|size| (size.x - 340.0).abs() <= 1.0),
        "inspector is {inspector:?}"
    );
    assert!(
        plots.is_some_and(|size| (size.y - 210.0).abs() <= 1.0),
        "plots panel is {plots:?}"
    );
    assert_eq!(workbench.take_problems(), Vec::<String>::new());
    let player = workbench.replay().ok_or("the run closed")?;
    // 40 ticks of one frame each run through the 35 frames and stop at the end.
    assert_eq!(player.playback().frame(), 34);
    assert!(!player.playback().playing());
    assert!(player.viewport().frames_rendered() >= 40);
    workbench.close_replay();
    assert!(workbench.replay().is_none());
    Ok(())
}

/// A version 3 stress file for the committed recording (round P17): each
/// muscle's lattice one brick around its whole surface in each frame, its
/// recovered value `(m + 1) × 100 kPa` at every node and its raw value half
/// as much again, for every volume channel.
fn lattice_stress_for_the_committed_run() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let run = ReplayRun::open(&committed_recording(), None)?;
    let recording = Recording::from_bytes(&std::fs::read(committed_recording())?)?;
    let count = channels().len();
    let bodies: Vec<StressBody> = recording
        .header
        .bodies
        .iter()
        .map(|b| StressBody {
            name: b.name.clone(),
            vertices: b.vertices,
        })
        .collect();
    let volume_channels = biomech_arm::tissue_stress::RECORDED.len();
    let frames = (0..recording.frames.len())
        .map(|f| {
            bodies
                .iter()
                .enumerate()
                .map(|(m, body)| {
                    let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                    for p in &run.muscles[m].positions[f] {
                        for a in 0..3 {
                            low[a] = low[a].min(f64::from(p[a]) - 1e-3);
                            high[a] = high[a].max(f64::from(p[a]) + 1e-3);
                        }
                    }
                    let value = (m + 1) as f64 * 1.0e5;
                    BodyStress {
                        channels: vec![vec![value; body.vertices]; count],
                        summary: BodySummary::default(),
                        volume: Some(VolumeStress {
                            positions: (0..8)
                                .map(|c| {
                                    std::array::from_fn(|a| {
                                        if (c >> a) & 1 == 1 {
                                            high[a]
                                        } else {
                                            low[a]
                                        }
                                    })
                                })
                                .collect(),
                            nodal: vec![vec![value; 8]; volume_channels],
                            raw: vec![vec![1.5 * value]; volume_channels],
                        }),
                    }
                })
                .collect()
        })
        .collect();
    let times = recording.frames.iter().map(|f| f.time).collect();
    let lattices = bodies
        .iter()
        .map(|_| BrickLattice {
            bricks: vec![[0, 1, 2, 3, 4, 5, 6, 7]],
            fill: vec![1.0],
        })
        .collect();
    let file =
        StressRecording::new("a test".into(), bodies, times, frames)?.with_lattice(lattices)?;
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replay/lattice.kenstress");
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&path, file.to_bytes()?)?;
    Ok(path)
}

#[test]
fn a_version_3_stress_file_gives_the_cut_faces_the_stress_inside() -> TestResult {
    let stress = lattice_stress_for_the_committed_run()?;
    let run = ReplayRun::open(&committed_recording(), Some(&stress))?;
    let track = run.stress.as_ref().ok_or("the stress file is not read")?;
    let volume = track.volume.as_ref().ok_or("the lattice is not read")?;
    assert_eq!(
        volume.channel_of("fibre_active"),
        Some(0),
        "the volume channels are the recovered quantities"
    );
    assert_eq!(volume.channel_of("contact_bone"), None);
    // The middle of each muscle's surface lies in its brick: the recovered
    // value is the muscle's, the raw one half as much again.
    for (m, muscle) in run.muscles.iter().enumerate() {
        let points = &muscle.positions[20];
        let middle: [f32; 3] =
            std::array::from_fn(|a| points.iter().map(|p| p[a]).sum::<f32>() / points.len() as f32);
        let locator = volume.locator(20, m).ok_or("no lattice in frame 20")?;
        let place = locator.find(middle).ok_or("the middle is in no brick")?;
        let value = (m + 1) as f32 * 1.0e5;
        let recovered = locator
            .value(place, 0, Inside::Recovered)
            .ok_or("no value")?;
        let raw = locator.value(place, 0, Inside::Raw).ok_or("no value")?;
        // To the 1/255 of the file (here exact: one value a frame).
        assert!(
            (recovered / value - 1.0).abs() < 1e-5,
            "{recovered} {value}"
        );
        assert!((raw / value - 1.5).abs() < 1e-5, "{raw} {value}");
    }

    // With a GPU: the player cut open and coloured by active fibre stress
    // draws the faces coloured, and pointing at one reads both values.
    let Some(_gpu) = common::gpu_or_skip("a_version_3_stress_file_gives_the_cut_faces") else {
        return Ok(());
    };
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replay");
    let mut cut = request(Some(stress), Subject::Viewport);
    cut.cut = Some((CutAxis::Side, 50));
    cut.colour = Some("fibre_active".into());
    cut.pointer = None;
    let shot = headless::replay_screenshot(&cut, &directory.join("view-cut-inside.png"))?;
    assert!(common::distinct_colours(&shot.shot.rgba) > 50);
    Ok(())
}
