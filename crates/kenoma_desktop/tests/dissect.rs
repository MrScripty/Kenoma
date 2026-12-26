//! The dissection view on the real anatomy: that nothing the project has is
//! left out, that structures lie where their joints are, that the peel order
//! computed from the shapes agrees with the layers a dissection finds, and
//! that the view draws and points at what it says.

// Structures are looked up by numbers the catalogue gave out.
#![allow(clippy::indexing_slicing)]

mod common;

use std::error::Error;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use arm_volume::sources::world_to_atlas;
use arm_volume::superficial::Layers;
use arm_volume::voxels::VoxelFile;
use common::{distinct_colours, gpu_or_skip, report};
use kenoma_desktop::dissect::arrangement::Presence;
use kenoma_desktop::dissect::catalogue::{Region, Structure, System};
use kenoma_desktop::dissect::motion::{Motion, Pose, UnitPose};
use kenoma_desktop::dissect::near::Near;
use kenoma_desktop::dissect::peel::Step;
use kenoma_desktop::dissect::view::{Setup, Tool};
use kenoma_desktop::dissect::{Catalogue, Dissection};
use kenoma_desktop::gpu::Gpu;
use kenoma_desktop::headless::{capture_dissection, DissectRequest, Subject};
use kenoma_desktop::theme::{Palette, Theme};
use kenoma_desktop::workbench::{Graphics, Workbench};

type TestResult = Result<(), Box<dyn Error>>;

/// The catalogue and its peel order, read once for all the tests.
fn arm() -> Result<&'static (Catalogue, Vec<Step>), String> {
    static ARM: OnceLock<Result<(Catalogue, Vec<Step>), String>> = OnceLock::new();
    ARM.get_or_init(|| {
        let start = Instant::now();
        let catalogue = Catalogue::load().map_err(|error| error.to_string())?;
        let loaded = start.elapsed();
        let steps = catalogue.peel_order().map_err(|error| error.to_string())?;
        report(&format!(
            "dissection: catalogue read in {loaded:.1?}, peel order in {:.1?}",
            start.elapsed() - loaded
        ));
        Ok((catalogue, steps))
    })
    .as_ref()
    .map_err(Clone::clone)
}

fn named<'a>(catalogue: &'a Catalogue, name: &str) -> Result<&'a Structure, String> {
    catalogue
        .structures
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("no structure is named `{name}`"))
}

#[test]
fn everything_the_project_has_is_in_the_catalogue() -> TestResult {
    let (catalogue, _) = arm()?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models");
    let read = |path: &str| -> Result<serde_json::Value, Box<dyn Error>> {
        Ok(serde_json::from_str(&std::fs::read_to_string(
            root.join(path),
        )?)?)
    };
    let manifest = read("atlas/bodyparts3d/manifest.json")?;
    let atlas = manifest["elements"]
        .as_array()
        .ok_or("no elements")?
        .iter()
        .filter(|e| e["release"] == "release4.0_isa_obj99");
    let mut expected = 0;
    for element in atlas {
        expected += 1;
        let id = element["file_id"].as_str().ok_or("no file id")?;
        let structure = catalogue.structures.iter().find(|s| s.id == id);
        assert!(structure.is_some(), "{id} is missing");
    }
    let vessels = read("atlas/bodyparts3d/vessels_interim/manifest.json")?;
    expected += vessels["files"].as_array().ok_or("no vessels")?.len();
    expected += read("arm/ligaments.json")?["structures"]
        .as_array()
        .ok_or("no ligaments")?
        .len();
    expected += read("arm/cartilage.json")?["layers"]
        .as_array()
        .ok_or("no cartilage")?
        .len();
    expected += 8; // the nerve lines of models/arm/nerves
    for file in ["branches", "shoulder-nerves", "muscle-nerves"] {
        expected += read(&format!("arm/nerves/{file}.json"))?["branches"]
            .as_array()
            .ok_or("no nerve branches")?
            .len();
    }
    for file in [
        "shoulder-ligaments",
        "hand-ligaments",
        "wrist-ligaments",
        "collarbone-ligaments",
        "joint-cartilage",
        "bursae",
        "extensor-hoods",
        "finger-flexors",
        "finger-retinacula",
        "../volume/finger-nails",
    ] {
        expected += read(&format!("arm/ligaments/{file}.json"))?["bodies"]
            .as_array()
            .ok_or("no ligaments or cartilage of the shoulder or hand")?
            .len();
    }
    expected += read("arm/muscles/latissimus.json")?["bodies"]
        .as_array()
        .ok_or("no latissimus dorsi")?
        .len();
    expected += 6; // the skin, the fat and the deep fascia of models/arm/volume
    assert_eq!(catalogue.structures.len(), expected);

    // Names and ids are how structures are asked for, so none is shared.
    for (index, structure) in catalogue.structures.iter().enumerate() {
        for other in &catalogue.structures[..index] {
            assert_ne!(structure.id, other.id);
            assert_ne!(structure.name, other.name);
        }
        assert!(!structure.name.to_lowercase().starts_with("right "));
    }
    Ok(())
}

#[test]
fn every_muscle_of_the_model_is_described_or_owned_up_to() -> TestResult {
    let (catalogue, _) = arm()?;
    let units: usize = catalogue.structures.iter().map(|s| s.units.len()).sum();
    // 48 muscles of the arm and 10 of the shoulder blade.
    assert_eq!(units, 58);
    assert!(
        catalogue.unseen_muscles.is_empty(),
        "{:?}",
        catalogue.unseen_muscles
    );
    for structure in &catalogue.structures {
        let entries = structure
            .provenance
            .iter()
            .chain(structure.units.iter().flat_map(|u| &u.provenance));
        for entry in entries.filter(|e| !e.source.is_empty()) {
            assert!(
                catalogue.sources.contains_key(&entry.source),
                "{}: `{}` is not in the source registry",
                structure.name,
                entry.source
            );
        }
        for unit in &structure.units {
            assert!(unit.ends.iter().all(|end| !end.contains("thorax")));
        }
    }
    // The model's own numbers, in plain words.
    let brachialis = &named(catalogue, "Brachialis")?.units[0];
    assert_eq!(brachialis.ends, ["humerus", "ulna"]);
    let levers = brachialis.levers.as_ref().ok_or("no levers")?;
    assert_eq!(levers[0].action, "bends the elbow");
    let infraspinatus = &named(catalogue, "Infraspinatus")?.units[0];
    assert_eq!(infraspinatus.ends, ["scapula", "humerus"]);
    Ok(())
}

#[test]
fn structures_lie_where_the_body_has_them() -> TestResult {
    let (catalogue, _) = arm()?;
    let shoulder = catalogue.axis[0];
    let elbow = catalogue.axis[1];
    let wrist = catalogue.axis[2];
    let near = |name: &str, joint: glam::Vec3, reach: f32| -> TestResult {
        let centre = named(catalogue, name)?.centre;
        let apart = centre.distance(joint);
        assert!(apart < reach, "{name} is {apart} m from its joint");
        Ok(())
    };
    near("Annular ligament", elbow, 0.05)?;
    near("Cartilage of the trochlea (humerus)", elbow, 0.03)?;
    near("Supraspinatus", shoulder, 0.09)?;
    near("Scaphoid", wrist, 0.04)?;
    // Just above the elbow the ulnar nerve lies on the body's side of the
    // limb and behind it, the radial nerve on the outer side and in front.
    let level = |name: &str| -> Result<glam::Vec3, Box<dyn Error>> {
        // Where its surface crosses the level; the tube has rings only at
        // the points of the nerve's line, so its edges are followed.
        let structure = named(catalogue, name)?;
        let height = elbow.y + 0.02;
        let corner = |i: u32| glam::Vec3::from_array(structure.positions[i as usize]);
        let at: Vec<glam::Vec3> = structure
            .triangles
            .iter()
            .flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]])
            .map(|ends| ends.map(corner))
            .filter(|[a, b]| (a.y - height) * (b.y - height) < 0.0)
            .map(|[a, b]| a.lerp(b, (height - a.y) / (b.y - a.y)))
            .collect();
        if at.is_empty() {
            return Err(format!("{name} does not pass the elbow").into());
        }
        Ok(at.iter().sum::<glam::Vec3>() / at.len() as f32)
    };
    let (ulnar, radial, median) = (
        level("Ulnar nerve")?,
        level("Radial nerve")?,
        level("Median nerve")?,
    );
    assert!(ulnar.z < elbow.z && elbow.z < radial.z, "{ulnar} {radial}");
    assert!(ulnar.x < median.x && ulnar.x < radial.x, "{ulnar} {median}");
    Ok(())
}

#[test]
fn the_peel_order_agrees_with_the_layers_a_dissection_finds() -> TestResult {
    let (catalogue, steps) = arm()?;
    let place = |name: &str| -> Result<usize, String> {
        steps
            .iter()
            .position(|step| catalogue.structures[step.piece].name == name)
            .ok_or_else(|| format!("`{name}` is never peeled off"))
    };
    // Each is over the other in every arm; the order was computed without
    // being told so.
    for (over, under) in [
        ("Skin", "Fat under the skin"),
        ("Fat under the skin", "Deep fascia"),
        ("Deep fascia", "Biceps brachii: short head"),
        ("Deep fascia", "Brachioradialis"),
        ("Deltoid: acromial part", "Supraspinatus"),
        ("Deltoid: spinal part", "Teres minor"),
        ("Trapezius: transverse part", "Rhomboid major"),
        ("Pectoralis major: sternocostal part", "Pectoralis minor"),
        ("Biceps brachii: short head", "Brachialis"),
        ("Triceps brachii: lateral head", "Radial nerve"),
        ("Triceps brachii: long head", "Triceps brachii: medial head"),
        ("Brachioradialis", "Superficial radial nerve"),
        (
            "Palmaris longus",
            "Flexor digitorum superficialis: humero-ulnar head",
        ),
        (
            "Flexor digitorum superficialis: humero-ulnar head",
            "Flexor digitorum profundus",
        ),
        (
            "Flexor digitorum superficialis: humero-ulnar head",
            "Median nerve",
        ),
        ("Flexor digitorum profundus", "Pronator quadratus"),
        ("Pronator quadratus", "Interosseous membrane of forearm"),
        ("Extensor digitorum", "Extensor indicis"),
        ("Abductor pollicis brevis", "Opponens pollicis"),
        (
            "Radial collateral ligament",
            "Cartilage of the capitellum (humerus)",
        ),
    ] {
        assert!(
            place(over)? < place(under)?,
            "{over} should come off before {under}"
        );
    }
    // Everything but the skeleton comes off, once.
    let lifting = catalogue.structures.iter().filter(|s| s.lifts()).count();
    let mut peeled: Vec<usize> = steps.iter().map(|step| step.piece).collect();
    peeled.sort_unstable();
    peeled.dedup();
    assert_eq!((peeled.len(), steps.len()), (lifting, lifting));
    assert!(steps
        .iter()
        .all(|step| catalogue.structures[step.piece].system != System::Bone));
    Ok(())
}

fn request(setup: Setup) -> DissectRequest {
    DissectRequest {
        setup,
        pointer: Some([320, 240]),
        size: [640, 480],
        theme: Theme::Light,
        subject: Subject::Viewport,
        direction: None,
        zoom_percent: None,
        centre_mm: Some([80, 1200, 190]),
    }
}

#[test]
fn removing_what_is_pointed_at_bares_what_lies_under_it() -> TestResult {
    let Some(gpu) = gpu_or_skip("removing_what_is_pointed_at_bares_what_lies_under_it") else {
        return Ok(());
    };
    let whole = capture_dissection(&gpu, &request(Setup::default()))?;
    assert!(distinct_colours(&whole.shot.rgba) > 50);
    // From the outer side of the upper arm inwards to the bone.
    let mut removed: Vec<String> = Vec::new();
    let mut under = whole.pointed;
    while let Some(name) = under.take() {
        if name == "Humerus" {
            assert!(!removed.is_empty(), "nothing covered the humerus");
            return Ok(());
        }
        assert!(!removed.contains(&name), "{name} was removed already");
        removed.push(name);
        under = capture_dissection(
            &gpu,
            &request(Setup {
                remove: removed.clone(),
                ..Setup::default()
            }),
        )?
        .pointed;
    }
    Err(format!("the humerus was never reached under {removed:?}").into())
}

/// With the elbow bent the view closes in on the bent arm, also when the
/// skin that was peeled off is still as long as the hanging arm.
#[test]
fn the_view_fits_the_bent_arm_whatever_was_peeled_off() -> TestResult {
    let Some(gpu) = gpu_or_skip("the_view_fits_the_bent_arm_whatever_was_peeled_off") else {
        return Ok(());
    };
    let graphics = graphics_on(&gpu);
    let mut fitted = Vec::new();
    for (peel, bent) in [(None, false), (None, true), (Some(3), true)] {
        let mut arm = Dissection::new(&graphics)?;
        arm.configure(&Setup {
            peel,
            pose: if bent {
                vec![("elbow_flexion".into(), 90)]
            } else {
                Vec::new()
            },
            ..Setup::default()
        })?;
        fitted.push(arm.viewport().camera().target().y);
    }
    let [hanging, whole, peeled] = fitted[..] else {
        return Err("three views were asked for".into());
    };
    assert!(whole > hanging + 0.05, "{whole} m against {hanging} m");
    assert!(
        (peeled - whole).abs() < 0.03,
        "{peeled} m against {whole} m"
    );
    Ok(())
}

#[test]
fn a_cut_and_a_spread_change_what_is_drawn() -> TestResult {
    let Some(gpu) = gpu_or_skip("a_cut_and_a_spread_change_what_is_drawn") else {
        return Ok(());
    };
    let whole = capture_dissection(&gpu, &request(Setup::default()))?.shot;
    for setup in [
        Setup {
            cut: Some((kenoma_desktop::replay::player::CutAxis::UpDown, 60)),
            ..Setup::default()
        },
        Setup {
            spread: Some(60),
            ..Setup::default()
        },
        Setup {
            select: Some("biceps brachii: long head".into()),
            fade_rest: true,
            ..Setup::default()
        },
        Setup {
            pose: vec![("elbow_flexion".into(), 90)],
            ..Setup::default()
        },
    ] {
        let changed = capture_dissection(&gpu, &request(setup.clone()))?.shot;
        let differing = whole
            .rgba
            .chunks_exact(4)
            .zip(changed.rgba.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(differing > 640 * 480 / 50, "{setup:?} changed {differing}");
    }
    let window = capture_dissection(
        &gpu,
        &DissectRequest {
            subject: Subject::Window,
            size: [1280, 800],
            ..request(Setup {
                select: Some("Brachialis".into()),
                ..Setup::default()
            })
        },
    )?;
    assert!(distinct_colours(&window.shot.rgba) > 50);
    let wrong = capture_dissection(
        &gpu,
        &request(Setup {
            select: Some("biceps".into()),
            ..Setup::default()
        }),
    );
    let message = wrong.err().map(|error| error.to_string());
    assert!(message.is_some_and(|m| m.contains("long head") && m.contains("short head")));
    for (joint, degrees, says) in [
        ("elbow", 90, "elbow_flexion"),
        ("elbow_flexion", 170, "145 degrees"),
    ] {
        let setup = Setup {
            pose: vec![(joint.into(), degrees)],
            ..Setup::default()
        };
        let wrong = capture_dissection(&gpu, &request(setup));
        let message = wrong.err().map(|error| error.to_string());
        assert!(
            message.as_ref().is_some_and(|m| m.contains(says)),
            "{message:?}"
        );
    }
    Ok(())
}

#[test]
fn the_switch_shows_the_arm_once_it_is_read_and_keeps_it_as_it_was_left() -> TestResult {
    let name = "the_switch_shows_the_arm_once_it_is_read_and_keeps_it_as_it_was_left";
    let Some(gpu) = gpu_or_skip(name) else {
        return Ok(());
    };
    let mut workbench = Workbench::new(graphics_on(&gpu));
    let context = egui::Context::default();
    let show = |workbench: &mut Workbench| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 800.0),
            )),
            ..egui::RawInput::default()
        };
        let _ = context.run_ui(input, |ui| workbench.ui(ui));
    };
    workbench.turn_to_dissection();
    let start = Instant::now();
    while workbench.dissection().is_none() {
        show(&mut workbench);
        assert!(start.elapsed().as_secs() < 300, "the arm was never ready");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    show(&mut workbench);
    assert_eq!(workbench.take_problems(), Vec::<String>::new());
    let setup = Setup {
        peel: Some(12),
        ..Setup::default()
    };
    if let Some(dissection) = workbench.dissection_mut() {
        dissection.configure(&setup)?;
    }
    workbench.leave_dissection();
    show(&mut workbench);
    assert!(workbench.dissection().is_none());
    workbench.turn_to_dissection();
    show(&mut workbench);
    let peeled = workbench.dissection().map(|d| d.arrangement().peeled);
    assert_eq!(peeled, Some(12));
    Ok(())
}

fn graphics_on(gpu: &Gpu) -> Graphics {
    Graphics {
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        egui_renderer: Arc::new(egui::mutex::RwLock::new(egui_wgpu::Renderer::new(
            &gpu.device,
            kenoma_desktop::scene3d::COLOR_FORMAT,
            egui_wgpu::RendererOptions::PREDICTABLE,
        ))),
    }
}

/// Hands egui one frame's worth of input over the 3D view alone.
fn frame(
    context: &egui::Context,
    graphics: &Graphics,
    dissection: &mut Dissection,
    modifiers: egui::Modifiers,
    events: Vec<egui::Event>,
) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(640.0, 480.0),
        )),
        modifiers,
        events,
        ..egui::RawInput::default()
    };
    let _ = context.run_ui(input, |ui| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                dissection.show_view(ui, graphics, Palette::of(Theme::Light));
            });
    });
}

#[test]
fn a_structure_is_clicked_removed_dragged_and_put_back() -> TestResult {
    let Some(gpu) = gpu_or_skip("a_structure_is_clicked_removed_dragged_and_put_back") else {
        return Ok(());
    };
    let context = egui::Context::default();
    let graphics = graphics_on(&gpu);
    let mut arm = Dissection::new(&graphics)?;
    let camera = arm.viewport_mut().camera_mut();
    camera.look_at(glam::Vec3::new(0.08, 1.2, 0.19));
    let none = egui::Modifiers::NONE;
    let at = egui::pos2(320.0, 240.0);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: none,
    };
    let key = |key, modifiers| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    let give = |arm: &mut Dissection, modifiers, events| {
        frame(&context, &graphics, arm, modifiers, events);
    };

    // Point, click, Delete, undo.
    give(&mut arm, none, vec![egui::Event::PointerMoved(at)]);
    give(&mut arm, none, vec![egui::Event::PointerMoved(at)]);
    let first = arm
        .pointed()
        .ok_or("nothing is under the pointer")?
        .id
        .clone();
    give(&mut arm, none, vec![button(at, true)]);
    give(&mut arm, none, vec![button(at, false)]);
    let index = arm.selected().ok_or("the click chose nothing")?;
    assert_eq!(arm.catalogue().structures[index].id, first);
    give(&mut arm, none, vec![key(egui::Key::Delete, none)]);
    assert_eq!(arm.arrangement().presence[index], Presence::Removed);
    give(&mut arm, none, vec![]);
    assert_ne!(arm.pointed().map(|s| &s.id), Some(&first));
    let command = egui::Modifiers::COMMAND;
    give(&mut arm, command, vec![key(egui::Key::Z, command)]);
    assert_eq!(arm.arrangement().presence[index], Presence::Whole);
    give(&mut arm, none, vec![]);

    // Drag it to the right: it follows the pointer and the view stays.
    arm.tool = Tool::Move;
    let azimuth = arm.viewport().camera().azimuth();
    give(&mut arm, none, vec![button(at, true)]);
    for step in 1..=6 {
        let to = at + egui::vec2(20.0 * step as f32, 0.0);
        give(&mut arm, none, vec![egui::Event::PointerMoved(to)]);
    }
    let end = at + egui::vec2(120.0, 0.0);
    give(&mut arm, none, vec![button(end, false)]);
    let pulled = arm.arrangement().pulled[index];
    assert!(pulled.length() > 0.02, "it moved {pulled}");
    assert_eq!(arm.viewport().camera().azimuth(), azimuth);
    let view = arm.viewport().camera().view_matrix();
    assert!(view.transform_vector3(pulled).x > 0.99 * pulled.length());
    // The whole drag is one step back.
    give(&mut arm, command, vec![key(egui::Key::Z, command)]);
    assert_eq!(arm.arrangement().pulled[index], glam::Vec3::ZERO);

    // With the other tool the same drag turns the view and moves nothing.
    arm.tool = Tool::Turn;
    give(&mut arm, none, vec![egui::Event::PointerMoved(at)]);
    give(&mut arm, none, vec![button(at, true)]);
    give(&mut arm, none, vec![egui::Event::PointerMoved(end)]);
    give(&mut arm, none, vec![button(end, false)]);
    assert_ne!(arm.viewport().camera().azimuth(), azimuth);
    assert_eq!(arm.arrangement().pulled[index], glam::Vec3::ZERO);
    Ok(())
}

/// The joints at rest but for the ones named, degrees.
fn angles(motion: &Motion, moved: &[(&str, f32)]) -> Result<Vec<f32>, String> {
    let mut angles = motion.resting();
    for (name, degrees) in moved {
        let joint = motion.joints().iter().position(|joint| joint.id == *name);
        angles[joint.ok_or_else(|| format!("no joint `{name}`"))?] = *degrees;
    }
    Ok(angles)
}

#[test]
fn moved_muscles_keep_their_volume_and_their_hold_on_the_bones() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let all: Vec<usize> = (0..structures.len()).collect();
    let drawn = motion.surfaces(&all, None);
    assert!(structures
        .iter()
        .zip(&drawn)
        .all(|(s, drawn)| s.positions == *drawn));

    let of = |system: System| all.iter().filter(move |k| structures[**k].system == system);
    let near = |surface: &[[f32; 3]]| Near::new(surface.iter().map(|p| (*p).into()));
    let muscles: Vec<usize> = of(System::Muscle)
        .filter(|k| !structures[**k].units.is_empty())
        .copied()
        .collect();
    // Each muscle's points on a bone that one of its units starts or ends on.
    let mut touching: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for bone in of(System::Bone) {
        let surface = near(&drawn[*bone]);
        let name = structures[*bone].name.to_lowercase();
        for muscle in &muscles {
            let units = &structures[*muscle].units;
            if units.iter().any(|u| u.ends.contains(&name)) {
                let points = drawn[*muscle].iter().enumerate();
                let on = points.filter(|(_, p)| {
                    let nearest = surface.nearest((**p).into());
                    nearest.is_some_and(|(_, square)| square < 1e-6)
                });
                touching.push((*muscle, *bone, on.map(|(k, _)| k).collect()));
            }
        }
    }
    touching.retain(|t| t.2.len() > 2);
    println!("{} attachments", touching.len());

    for moved in [
        &[("elbow_flexion", 0.0)][..],
        &[("elbow_flexion", 90.0)],
        &[("elbow_flexion", 130.0)],
        &[("forearm_pronation", 60.0)],
        &[("shoulder_abduction", 90.0)],
        &[("shoulder_flexion", 90.0), ("elbow_flexion", 45.0)],
        &[("wrist_flexion", 60.0)],
    ] {
        let pose = motion.pose(&angles(&motion, moved)?)?;
        let surfaces = motion.surfaces(&all, Some(&pose));
        assert!(surfaces.iter().flatten().flatten().all(|x| x.is_finite()));

        let (mut before, mut after) = (0.0, 0.0);
        let mut volumes: Vec<(f64, &str)> = Vec::new();
        for k in &muscles {
            let mut now = structures[*k].clone();
            now.positions.clone_from(&surfaces[*k]);
            if let (Some(was), Some(is)) = (structures[*k].volume(), now.volume()) {
                before += was;
                after += is;
                volumes.push(((is / was - 1.0).abs(), &structures[*k].name));
            }
        }
        volumes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let kept = volumes.iter().filter(|v| v.0 < 0.10).count();

        let mut slips: Vec<(f32, &str, &str)> = Vec::new();
        for (muscle, bone, points) in &touching {
            let surface = near(&surfaces[*bone]);
            let mut off: Vec<f32> = points
                .iter()
                .filter_map(|k| surface.nearest(surfaces[*muscle][*k].into()))
                .map(|(_, square)| square.sqrt() * 1e3)
                .collect();
            off.sort_by(f32::total_cmp);
            slips.push((
                off[off.len() / 4],
                &structures[*muscle].name,
                &structures[*bone].name,
            ));
        }
        slips.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!(
            "{moved:?}: all muscles {:+.1} %, {kept} of {} within 10 %, middle {:.1} %, \
             furthest {:.2?}; slips {:.1?}",
            (after / before - 1.0) * 100.0,
            volumes.len(),
            volumes[volumes.len() / 2].0 * 100.0,
            &volumes[volumes.len() - 4..],
            &slips[..4],
        );
        // Nothing presses on a muscle here, so its volume is as good as the
        // drawing is. The worst are thin (palmaris longus) or wind round a
        // bone (supinator, pronator quadratus) or a chest (pectoralis major).
        assert!((after / before - 1.0).abs() < 0.05);
        assert!(kept * 10 >= volumes.len() * 8, "{volumes:?}");
        assert!(volumes[volumes.len() / 2].0 < 0.02);
        // No single one may be far off either: a muscle that changes by half
        // has been carried by the wrong thing, as the long head of biceps
        // once was, with three times its volume.
        assert!(volumes[volumes.len() - 1].0 < 0.5, "{volumes:?}");
        assert!(slips[0].0 < 2.0, "{slips:?}");
    }
    Ok(())
}

#[test]
fn a_bent_elbow_moves_the_bones_and_the_numbers_as_the_model_says() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let find = |name: &str| structures.iter().position(|s| s.name == name);
    let ulna = find("Ulna").ok_or("no ulna")?;
    let humerus = find("Humerus").ok_or("no humerus")?;
    let straight = motion.pose(&angles(&motion, &[("elbow_flexion", 0.0)])?)?;
    let bent = motion.pose(&angles(&motion, &[("elbow_flexion", 90.0)])?)?;
    let bones = [ulna, humerus];
    let (a, b) = (
        motion.surfaces(&bones, Some(&straight)),
        motion.surfaces(&bones, Some(&bent)),
    );
    // The humerus stays; the ulna turns by a right angle and keeps its shape.
    assert_eq!(a[1], b[1]);
    let at = |surface: &[[f32; 3]], k: usize| glam::Vec3::from_array(surface[k]);
    let ends = |f: fn(f32, f32) -> bool| {
        let order = (0..a[0].len()).reduce(|p, q| if f(a[0][p][1], a[0][q][1]) { p } else { q });
        order.ok_or("an empty ulna")
    };
    let (top, foot) = (ends(|p, q| p > q)?, ends(|p, q| p < q)?);
    let (was, is) = (
        at(&a[0], foot) - at(&a[0], top),
        at(&b[0], foot) - at(&b[0], top),
    );
    assert!((was.length() - is.length()).abs() < 1e-5);
    let turned = was.angle_between(is).to_degrees();
    assert!((80.0..=90.5).contains(&turned), "{turned}");

    let unit = |pose: &Pose, name: &str| pose.unit(name).cloned().ok_or(name.to_owned());
    let lever = |pose: &UnitPose| pose.levers.iter().map(|l| l.length).fold(0.0, f64::max);
    let (long, short) = (unit(&straight, "biceps_long")?, unit(&bent, "biceps_long")?);
    println!("{long:?}\n{short:?}");
    // The work of a unit pull is the same both ways: the muscle shortens by
    // its lever times the turn.
    let shortened = long.length - short.length;
    let quarter = std::f64::consts::FRAC_PI_2;
    assert!(
        shortened > 0.02 && shortened < quarter * lever(&short),
        "{shortened}"
    );
    assert!(short.fibres < long.fibres);
    let triceps = |pose| unit(pose, "triceps_medial").map(|u| u.length);
    assert!(triceps(&bent)? > triceps(&straight)?);
    Ok(())
}

/// The layers of the labelled volume.
fn layers() -> Result<Layers, Box<dyn Error>> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/arm-voxels.json"
    ))?;
    Ok(Layers::of(&VoxelFile::from_json(&text)?)?)
}

/// The way out at every point of a structure standing at `positions`.
fn ways_out(positions: &[[f32; 3]], triangles: &[[u32; 3]]) -> Vec<glam::Vec3> {
    let mut out = vec![glam::Vec3::ZERO; positions.len()];
    for triangle in triangles {
        let corners = triangle.map(|k| k as usize);
        let [a, b, c] = corners.map(|k| glam::Vec3::from_array(positions[k]));
        for k in corners {
            out[k] += (b - a).cross(c - a);
        }
    }
    out.iter().map(|out| out.normalize_or_zero()).collect()
}

/// How much of the muscles' surface stands out through the deep fascia and
/// through the skin, in the poses the outlines are held to. Before the
/// coverings were laid over the muscles, 2.8 % of the points stood out
/// through the fascia as drawn, 3.5 % at rest and up to 11 % in these poses
/// (counted among those within the volume's fascia).
#[test]
fn the_coverings_lie_over_the_muscles() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let all: Vec<usize> = (0..structures.len()).collect();
    // The coverings end at the chest and in the hand; the points past their
    // edges are not theirs to cover.
    let layers = layers()?;
    let covered = |p: &[f32; 3]| layers.under(world_to_atlas(p.map(f64::from)));
    let bits = |p: &[f32; 3]| p.map(f32::to_bits);
    let fat = named(catalogue, "Fat under the skin")?;
    let fat: std::collections::HashSet<[u32; 3]> = fat.positions.iter().map(bits).collect();
    // Per cent through the fascia and through the skin, at most.
    let bent = [
        (&[("elbow_flexion", 60.0)], [0.5, 0.5]),
        (&[("elbow_flexion", 130.0)], [2.0, 1.5]),
        (&[("forearm_pronation", 60.0)], [1.5, 1.5]),
        (&[("shoulder_abduction", 90.0)], [1.0, 0.5]),
        (&[("wrist_flexion", 60.0)], [0.5, 0.5]),
    ];
    let mut poses = vec![("as drawn".to_owned(), None, [0.5, 0.5])];
    poses.push(("at rest".into(), Some(motion.resting()), [0.5, 0.5]));
    for (moved, most) in bent {
        poses.push((format!("{moved:?}"), Some(angles(&motion, moved)?), most));
    }
    for (name, angles, most) in poses {
        let pose = angles.map(|angles| motion.pose(&angles)).transpose()?;
        let surfaces = motion.surfaces(&all, pose.as_ref());
        for (id, outside_is_the_fats, most) in
            [("deep_fascia", true, most[0]), ("skin", false, most[1])]
        {
            let index = structures.iter().position(|s| s.id == id);
            let index = index.ok_or("a covering is missing")?;
            let cover = &structures[index];
            let ways = ways_out(&surfaces[index], &cover.triangles);
            let outside: Vec<usize> = (0..ways.len())
                .filter(|k| fat.contains(&bits(&cover.positions[*k])) == outside_is_the_fats)
                .collect();
            let near = Near::new(outside.iter().map(|k| surfaces[index][*k].into()));
            let (mut through, mut points) = (0, 0);
            for k in &all {
                let muscle = &structures[*k];
                if muscle.system != System::Muscle
                    || matches!(muscle.region, Region::Trunk | Region::Hand)
                {
                    continue;
                }
                let out = ways_out(&surfaces[*k], &muscle.triangles);
                let now = surfaces[*k].iter().zip(out).zip(&muscle.positions);
                for ((at, out), _) in now.filter(|(_, drawn)| covered(drawn)) {
                    points += 1;
                    let at = glam::Vec3::from_array(*at);
                    // The nearest place that faces as the muscle does.
                    let mut best = (f32::INFINITY, None);
                    near.within(at, 0.012_f32.powi(2), |place, square| {
                        let place = outside[place as usize];
                        if square < best.0 && ways[place].dot(out) > 0.3 {
                            best = (square, Some(place));
                        }
                    });
                    if let Some(place) = best.1 {
                        let off = at - glam::Vec3::from_array(surfaces[index][place]);
                        let height = off.dot(ways[place]);
                        let beside = (off - ways[place] * height).length();
                        through += usize::from(height > 1e-4 && beside < 0.003);
                    }
                }
            }
            let share = through as f64 / f64::from(points) * 100.0;
            println!("{name}: {share:.2} % of the muscles stands through the {id}");
            assert!(share < most, "{name}, {id}: {share}");
        }
    }
    Ok(())
}

/// Mukai et al. 2020 (`mukai2020`; ultrasound, 20 healthy adults, 21.8 y,
/// left arm, at the line through the epicondyles) measured from the skin to
/// the near wall. The view rests the veins on the deep fascia by anatomy
/// (`tourani2014`), not by these depths.
#[test]
fn vessels_lie_under_the_skin_and_the_veins_of_the_elbow_as_deep_as_measured() -> TestResult {
    let (catalogue, _) = arm()?;
    // The skin's outside: its points that are not the fat's.
    let bits = |p: &[f32; 3]| p.map(f32::to_bits);
    let fat_under = named(catalogue, "Fat under the skin")?;
    let fat: std::collections::HashSet<[u32; 3]> = fat_under.positions.iter().map(bits).collect();
    let skin = named(catalogue, "Skin")?;
    let ways = ways_out(&skin.positions, &skin.triangles);
    let outside: Vec<(glam::Vec3, glam::Vec3)> = skin
        .positions
        .iter()
        .zip(ways)
        .filter(|(p, _)| !fat.contains(&bits(p)))
        .map(|(p, way)| (glam::Vec3::from_array(*p), way))
        .collect();
    let near = Near::new(outside.iter().map(|o| o.0));
    // Millimetres under it.
    let depth = |p: glam::Vec3| {
        let (place, _) = near.nearest(p)?;
        let (at, way) = outside[place as usize];
        Some(f64::from((at - p).dot(way)) * 1e3)
    };
    let elbow = f64::from(catalogue.axis[1].y) * 1e3;
    let wrist = f64::from(catalogue.axis[2].y) * 1e3;
    let measured = [
        ("Basilic vein", 3.1, 1.9),
        ("Cephalic vein", 2.1, 0.8),
        ("Median cubital vein", 3.0, 1.8),
    ];
    for structure in &catalogue.structures {
        if !matches!(structure.system, System::Artery | System::Vein) {
            continue;
        }
        // The skin of the volume ends in the hand.
        let points = structure.positions.iter();
        let depths: Vec<(f64, f64)> = points
            .map(|p| glam::Vec3::from_array(*p))
            .map(|p| (f64::from(p.y) * 1e3, p))
            .filter(|(height, _)| *height > wrist)
            .filter_map(|(height, p)| Some((height, depth(p)?)))
            .collect();
        // Whether it is out is counted by what the skin goes round: at the
        // top of the armpit's fold the nearest place says nothing of it.
        let above = |p: &&[f32; 3]| f64::from(p[1]) * 1e3 > wrist;
        let points: Vec<glam::Vec3> = structure
            .positions
            .iter()
            .filter(above)
            .map(|p| glam::Vec3::from_array(*p))
            .collect();
        let outside = outside_of(skin, &skin.positions, fat_under, &points);
        let out: Vec<f64> = (points.iter().zip(outside))
            .filter(|(_, outside)| *outside)
            .filter_map(|(p, _)| depth(*p))
            .collect();
        let least = out.iter().copied().fold(0.0, f64::min);
        let out = out.len() as f64 / points.len() as f64;
        let at_elbow = depths.iter().filter(|d| (d.0 - elbow).abs() < 3.0);
        let near_wall = at_elbow.map(|d| d.1).fold(f64::INFINITY, f64::min);
        println!(
            "{}: {:.1} % outside, least {least:.1} mm; at the elbow {near_wall:.1} mm",
            structure.name,
            out * 100.0
        );
        assert!(out < 0.01 && least > -1.0, "{}", structure.name);
        for (name, mean, sd) in measured {
            if structure.name == name {
                assert!((near_wall - mean).abs() < 1.1 * sd, "{name}: {near_wall}");
            }
        }
    }
    Ok(())
}

#[test]
fn every_muscle_says_what_drives_it_and_every_nerve_what_it_drives() -> TestResult {
    let (catalogue, _) = arm()?;
    for muscle in catalogue
        .structures
        .iter()
        .filter(|s| s.system == System::Muscle)
    {
        let supply = muscle
            .supply
            .as_ref()
            .ok_or_else(|| format!("nothing drives {}", muscle.name))?;
        assert!(!supply.nerves.is_empty(), "{}", muscle.name);
        assert!(!supply.text.is_empty(), "{}", muscle.name);
        assert!(catalogue.sources.contains_key(&supply.source));
        for root in supply.nerves.iter().flat_map(|nerve| &nerve.roots) {
            let level: Option<u32> = root
                .strip_prefix(['C', 'T'])
                .and_then(|number| number.parse().ok());
            assert!(level.is_some_and(|n| (1..=8).contains(&n)), "{root}");
        }
    }
    let partners = |name: &str| -> Result<Vec<&str>, String> {
        let index = catalogue
            .structures
            .iter()
            .position(|s| s.name == name)
            .ok_or_else(|| format!("no structure is named `{name}`"))?;
        Ok(catalogue
            .partners(index)
            .into_iter()
            .map(|other| catalogue.structures[other].name.as_str())
            .collect())
    };
    assert_eq!(
        partners("Musculocutaneous nerve")?,
        [
            "Coracobrachialis",
            "Biceps brachii: long head",
            "Biceps brachii: short head",
            "Brachialis"
        ]
    );
    assert_eq!(
        partners("Brachialis")?,
        [
            "Nerve to brachialis",
            "Radial nerve's twig to brachialis",
            "Radial nerve",
            "Musculocutaneous nerve"
        ]
    );
    // A branch's muscles are its trunk's too.
    let radial = partners("Radial nerve")?;
    for muscle in partners("Posterior interosseous nerve")? {
        assert!(radial.contains(&muscle), "{muscle}");
    }
    // The shoulder's nerves leave the plexus where the arm's nerves are
    // drawn through it, and those do not drive what they drive.
    for (nerve, muscles) in [
        (
            "Suprascapular nerve",
            &["Supraspinatus", "Infraspinatus"][..],
        ),
        ("Lower subscapular nerve", &["Subscapularis", "Teres major"]),
        ("Axillary nerve", &["Deltoid", "Teres minor"]),
        ("Thoracodorsal nerve", &["Latissimus dorsi"]),
    ] {
        let mut driven = partners(nerve)?;
        driven.retain(|name| !muscles.iter().any(|muscle| name.starts_with(muscle)));
        assert!(driven.is_empty(), "{nerve} drives {driven:?}");
        assert!(!partners(nerve)?.is_empty(), "{nerve}");
    }
    // They carry feeling from the skin and drive nothing.
    assert!(partners("Superficial radial nerve")?.is_empty());
    assert!(partners("Medial cutaneous nerve of the forearm")?.is_empty());
    assert!(partners("Humerus")?.is_empty());
    // Every nerve drawn drives something or feels something, or a branch of
    // it does; and what it drives says so too.
    for (index, nerve) in catalogue.structures.iter().enumerate() {
        if nerve.system != System::Nerve {
            continue;
        }
        let muscles = catalogue.partners(index);
        let branches = catalogue.branches_of(index);
        assert!(
            !muscles.is_empty() || !branches.is_empty() || nerve.feels.is_some(),
            "{} is for nothing",
            nerve.name
        );
        for muscle in muscles {
            assert!(catalogue.partners(muscle).contains(&index));
        }
        for branch in branches {
            assert_eq!(catalogue.trunk(branch), Some(index));
        }
    }
    Ok(())
}

/// The nerves' branches start on the nerve they come from, and keep out of
/// the bones.
#[test]
fn nerve_branches_leave_their_nerve_and_run_beside_the_bones() -> TestResult {
    let (catalogue, _) = arm()?;
    let gap = |a: &Structure, b: &Structure| {
        let near = Near::new(b.positions.iter().map(|&p| p.into()));
        let first = a.positions.iter().take(12);
        first
            .filter_map(|&p| near.nearest(p.into()))
            .map(|(_, square)| square.sqrt())
            .fold(f32::MAX, f32::min)
    };
    let mut furthest = (0.0_f32, "");
    for (index, branch) in catalogue.structures.iter().enumerate() {
        if let Some(trunk) = catalogue.trunk(index).or(catalogue.leaves(index)) {
            let away = gap(branch, &catalogue.structures[trunk]);
            if away > furthest.0 {
                furthest = (away, &branch.name);
            }
        }
    }
    report(&format!(
        "branches: at most {:.1} mm from their nerve ({})",
        1e3 * furthest.0,
        furthest.1
    ));
    let bones: Vec<_> = catalogue
        .structures
        .iter()
        .filter(|s| s.system == System::Bone && s.region != Region::Trunk)
        .collect();
    assert!(furthest.0 < 0.004, "{furthest:?}");
    let mut worst = (0.0_f32, "");
    for branch in &catalogue.structures {
        // The branches are the nerves that say where each course is from.
        if branch.system != System::Nerve || branch.provenance.is_empty() {
            continue;
        }
        let middles = branch.positions.chunks(12).map(|ring| {
            ring.iter()
                .map(|&p| glam::Vec3::from(p))
                .sum::<glam::Vec3>()
                / 12.0
        });
        let (mut inside, mut all) = (0.0, 0.0);
        for middle in middles {
            all += 1.0;
            if bones.iter().any(|bone| holds(bone, middle)) {
                inside += 1.0;
            }
        }
        if inside / all > worst.0 {
            worst = (inside / all, &branch.name);
        }
    }
    report(&format!(
        "branches: at most {:.1} % of one in bone ({})",
        100.0 * worst.0,
        worst.1
    ));
    assert!(worst.0 < 0.03, "{worst:?}");
    Ok(())
}

/// A nerve is drawn into every muscle, and those that go by their own branch
/// end inside it.
#[test]
fn a_nerve_reaches_every_muscle() -> TestResult {
    let (catalogue, _) = arm()?;
    let nerves: Vec<(&Structure, glam::Vec3)> = catalogue
        .structures
        .iter()
        .filter(|s| s.system == System::Nerve)
        .filter_map(|s| {
            let ring = s.positions.last_chunk::<12>()?;
            let sum: glam::Vec3 = ring.iter().map(|&p| glam::Vec3::from(p)).sum();
            Some((s, sum / 12.0))
        })
        .collect();
    // A nerve that runs on under a muscle, as the accessory does under
    // trapezius, gives twigs too short to draw.
    let (mut branches, mut inside, mut far) = (0, 0, Vec::new());
    for muscle in &catalogue.structures {
        if muscle.system != System::Muscle {
            continue;
        }
        let off = |at: glam::Vec3| {
            if holds(muscle, at) {
                0.0
            } else {
                1e3 * off_surface(&muscle.positions, &muscle.triangles, at)
            }
        };
        let own = nerves.iter().filter(|(n, _)| n.into.contains(&muscle.id));
        let own: Vec<f32> = own.map(|(_, end)| off(*end)).collect();
        branches += own.len();
        inside += own.iter().filter(|off| **off < 0.5).count();
        for off in &own {
            assert!(*off < 2.5, "{}: {off}", muscle.name);
        }
        let any = |(nerve, _): &&(&Structure, glam::Vec3)| {
            let mut points = nerve.positions.iter().step_by(12);
            points.any(|&p| off(p.into()) < 3.0)
        };
        if own.is_empty() && !nerves.iter().any(|n| any(&n)) {
            far.push(muscle.name.as_str());
        }
    }
    report(&format!(
        "{branches} branches into muscles, {inside} ending inside; no nerve at {far:?}"
    ));
    assert_eq!(branches, 57);
    assert!(far.is_empty(), "{far:?}");
    Ok(())
}

/// With the arm raised, the shoulder's nerves neither swell nor leave the
/// muscles and bones they lie on, whatever slides over them.
#[test]
fn the_shoulders_nerves_stay_on_their_muscles_when_the_arm_is_raised() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let raised = motion.pose(&angles(&motion, &[("shoulder_abduction", 80.0)])?)?;
    let mut seen = 0;
    for (index, nerve) in structures.iter().enumerate() {
        if nerve.leaves.is_none() {
            continue;
        }
        seen += 1;
        let mut under = catalogue.partners(index);
        assert!(!under.is_empty(), "{} drives nothing", nerve.name);
        let bones = structures.iter().enumerate();
        under.extend(
            bones
                .filter(|(_, s)| s.system == System::Bone)
                .map(|(bone, _)| bone),
        );
        // How thick the tube is at each ring, how long it is, and how far
        // its end lies from the nearest of what it lies on.
        let read = |pose| {
            let nerve = motion.surfaces(&[index], pose).remove(0);
            let near = motion.surfaces(&under, pose).into_iter().flatten();
            let near = Near::new(near.map(glam::Vec3::from));
            let (mut middles, mut thick) = (Vec::new(), Vec::new());
            for ring in nerve.chunks_exact(12) {
                let ring: Vec<_> = ring.iter().map(|&p| glam::Vec3::from(p)).collect();
                let middle = ring.iter().sum::<glam::Vec3>() / 12.0;
                thick.push(ring.iter().map(|p| p.distance(middle)).sum::<f32>() / 12.0);
                middles.push(middle);
            }
            let long: f32 = middles.windows(2).map(|w| w[0].distance(w[1])).sum();
            let end = middles.last().and_then(|&end| near.nearest(end));
            (thick, long, end.map_or(f32::MAX, |n| n.1.sqrt()))
        };
        let (before, after) = (read(None), read(Some(&raised)));
        let swell = before.0.iter().zip(&after.0).map(|(a, b)| b / a);
        let swell = swell.fold(0.0, f32::max);
        let (longer, off) = (after.1 / before.1, after.2 - before.2);
        report(&format!(
            "raised: {} at most {swell:.2} times as thick, {longer:.2} times as long, its end {:.1} mm further off",
            nerve.name,
            1e3 * off
        ));
        assert!(swell < 1.05, "{} swells {swell:.2} times", nerve.name);
        // As far as the muscles' own places are apart, at most.
        assert!(off < 0.004, "{} leaves its muscle", nerve.name);
    }
    // Ten nerves, and the second branch of the one to latissimus dorsi.
    assert_eq!(seen, 11);
    Ok(())
}

/// The shoulder's ligaments, capsule and labrum reach both their bones, stay
/// out of all bones, and stay on theirs when the arm is raised.
#[test]
fn the_shoulders_ligaments_join_their_bones_and_go_with_them() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let raised = motion.pose(&angles(&motion, &[("shoulder_abduction", 80.0)])?)?;
    let bone = |body: &str| {
        let name = match body {
            "scapula" => "Scapula",
            "clavicle" => "Clavicle",
            _ => "Humerus",
        };
        let place = structures.iter().position(|s| s.name == name);
        place.ok_or_else(|| format!("no bone {name}"))
    };
    let mut seen = 0;
    for (index, body) in structures.iter().enumerate() {
        let Some(joins) = body.joins.as_ref().filter(|_| {
            body.region == Region::Shoulder && !is_layer(body) && !is_of_breastbone(body)
        }) else {
            continue;
        };
        seen += 1;
        assert!(body.volume().is_some_and(|v| v > 1e-8), "{}", body.name);
        for name in ["scapula", "clavicle", "humerus"] {
            let bone = &structures[bone(name)?];
            let sunk = body.positions.iter().filter(|&&p| holds(bone, p.into()));
            let depth = sunk
                .map(|&p| off_surface(&bone.positions, &bone.triangles, p.into()))
                .fold(0.0, f32::max);
            assert!(depth < 0.001, "{} is {depth} m in the {name}", body.name);
        }
        // Its ends lie on their bones, as the atlas has them and raised. What
        // is between the ends may pass a bone, and slides over it.
        for (end, name) in joins.bones.iter().enumerate() {
            let bone = bone(name)?;
            let ends: Vec<usize> = (0..body.positions.len())
                .filter(|&k| joins.along.get(k).is_none_or(|&far| far == end as f32))
                .collect();
            let off = |pose| {
                let moved = motion.surfaces(&[index, bone], pose);
                let faces = &structures[bone].triangles;
                let away = ends.iter().map(|&k| moved[0][k].into());
                away.map(|at| off_surface(&moved[1], faces, at))
                    .collect::<Vec<_>>()
            };
            let (before, after) = (off(None), off(Some(&raised)));
            let least = before.iter().copied().fold(f32::MAX, f32::min);
            let slip = before.iter().zip(&after).map(|(b, a)| (a - b).abs());
            let slip = slip.fold(0.0, f32::max);
            report(&format!(
                "{}: {:.1} to {:.1} mm off the {name}, {:.2} mm more or less with the arm raised",
                body.name,
                1e3 * least,
                1e3 * before.iter().copied().fold(0.0, f32::max),
                1e3 * slip
            ));
            assert!(least < 0.001, "{} does not reach the {name}", body.name);
            assert!(slip < 0.001, "{} leaves the {name}", body.name);
        }
        let mut deepest = 0.0_f32;
        for name in ["scapula", "clavicle", "humerus"] {
            let bone = bone(name)?;
            let moved = motion.surfaces(&[index, bone], Some(&raised));
            let mut there = structures[bone].clone();
            there.positions.clone_from(&moved[1]);
            for &p in moved[0].iter().filter(|&&p| holds(&there, p.into())) {
                deepest = deepest.max(off_surface(&moved[1], &there.triangles, p.into()));
            }
        }
        report(&format!(
            "{}: {:.1} mm deep in bone at most with the arm raised",
            body.name,
            1e3 * deepest
        ));
        assert!(deepest < 0.004, "{} sinks into bone when raised", body.name);
        // The middle strand's length, to set beside lengths measured taut.
        let across = joins.along.iter().take_while(|&&far| far == 0.0).count();
        if across > 0 {
            let strand = |pose| {
                let moved = motion.surfaces(&[index], pose);
                let row = (across / 2..joins.along.len() / 2).step_by(across);
                let row: Vec<glam::Vec3> = row.map(|k| moved[0][k].into()).collect();
                1e3 * row.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>()
            };
            report(&format!(
                "{}: middle strand {:.1} mm, {:.1} mm with the arm raised",
                body.name,
                strand(None),
                strand(Some(&raised))
            ));
        }
    }
    assert_eq!(seen, 12);
    Ok(())
}

/// How far a point is from a surface's faces, not only from their corners:
/// a bone's faces may be a centimetre across.
fn off_surface(positions: &[[f32; 3]], triangles: &[[u32; 3]], at: glam::Vec3) -> f32 {
    let mut least = f32::MAX;
    for triangle in triangles {
        let [a, b, c] = triangle.map(|k| glam::Vec3::from(positions[k as usize]) - at);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let foot = normal * a.dot(normal);
        let over = [(a, b), (b, c), (c, a)]
            .iter()
            .all(|(p, q)| (*q - *p).cross(foot - *p).dot(normal) >= 0.0);
        let near = if over && normal != glam::Vec3::ZERO {
            foot.length()
        } else {
            let edge = |p: glam::Vec3, q: glam::Vec3| {
                let along = q - p;
                let share = (-p).dot(along) / along.length_squared().max(1e-20);
                (p + along * share.clamp(0.0, 1.0)).length()
            };
            edge(a, b).min(edge(b, c)).min(edge(c, a))
        };
        least = least.min(near);
    }
    least
}

/// Whether a closed surface goes round a point: the solid angle it fills
/// there, by van Oosterom and Strackee's formula for a triangle.
fn holds(structure: &Structure, at: glam::Vec3) -> bool {
    if at.cmplt(structure.low).any() || at.cmpgt(structure.high).any() {
        return false;
    }
    let turns: f32 = structure
        .triangles
        .iter()
        .map(|triangle| {
            let [a, b, c] =
                triangle.map(|k| glam::Vec3::from(structure.positions[k as usize]) - at);
            let (la, lb, lc) = (a.length(), b.length(), c.length());
            let over = a.dot(b.cross(c));
            let under = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
            2.0 * over.atan2(under)
        })
        .sum();
    turns.abs() > 2.0 * std::f32::consts::PI
}

#[test]
fn tendons_stay_in_their_sheaths_when_the_wrist_bends() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let mut seen = 0;
    for (index, sheath) in structures.iter().enumerate() {
        let Some(joins) = sheath.joins.as_ref().filter(|j| !j.wraps.is_empty()) else {
            continue;
        };
        seen += 1;
        let tendons: Vec<usize> = (0..structures.len())
            .filter(|&k| joins.wraps.contains(&structures[k].id))
            .collect();
        assert_eq!(tendons.len(), joins.wraps.len(), "{}", sheath.name);
        for bent in [0.0, 60.0, -60.0] {
            let pose = motion.pose(&angles(&motion, &[("wrist_flexion", bent)])?)?;
            let mut held = structures[index].clone();
            held.positions = motion.surfaces(&[index], Some(&pose)).remove(0);
            let (mut inside, mut all, mut most) = (0, 0, 0.0_f32);
            for &tendon in &tendons {
                let moved = motion.surfaces(&[tendon], Some(&pose)).remove(0);
                for (was, is) in structures[tendon].positions.iter().zip(&moved) {
                    // Those well inside it, from end to end, in the atlas's pose.
                    if off_surface(&sheath.positions, &sheath.triangles, (*was).into()) > 0.0015 {
                        continue;
                    }
                    all += 1;
                    let off = off_surface(&held.positions, &held.triangles, (*is).into());
                    most = most.max(off);
                    inside += usize::from(off < 0.003);
                }
            }
            report(&format!(
                "{}: wrist at {bent}: {inside} of {all} places on its tendons within 3 mm of it, \
                 {:.1} mm at most",
                sheath.name,
                1e3 * most
            ));
            assert!(inside * 100 >= all * 97, "{} at {bent}", sheath.name);
        }
    }
    assert_eq!(seen, 8);
    Ok(())
}

/// Whether a structure is one of those at the collar bone's inner end.
fn is_of_breastbone(structure: &Structure) -> bool {
    let joins = structure.joins.as_ref();
    structure.id == "sternoclavicular_disc" || joins.is_some_and(|j| j.bones[1] == "thorax")
}

/// The ligaments of the collar bone's inner end reach the collar bone and
/// the breastbone or the first rib's cartilage, and stay on both when the arm
/// is raised. The disc goes with the collar bone.
#[test]
fn the_collar_bones_inner_ligaments_join_it_to_the_chest() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let raised = motion.pose(&angles(&motion, &[("shoulder_abduction", 80.0)])?)?;
    let bone = |id: &str| {
        let place = structures.iter().position(|s| s.id == id);
        place.ok_or_else(|| format!("no bone {id}"))
    };
    let clavicle = bone("FJ3362")?;
    let mut seen = 0;
    for (index, body) in structures.iter().enumerate() {
        if !is_of_breastbone(body) {
            continue;
        }
        seen += 1;
        assert_eq!(body.region, Region::Shoulder, "{}", body.name);
        let along = &body.joins.as_ref().ok_or("no joins")?.along;
        let disc = body.id == "sternoclavicular_disc";
        assert_eq!(body.system == System::Cartilage, disc);
        let chest = if body.id == "costoclavicular" {
            bone("FJ3333")?
        } else {
            bone("FJ3290")?
        };
        for (end, bone) in [(0.0, clavicle), (1.0, chest)] {
            if disc && end > 0.0 {
                continue;
            }
            let ends: Vec<usize> = (0..body.positions.len())
                .filter(|&k| along.get(k).is_none_or(|&far| far == end))
                .collect();
            let off = |pose| {
                let moved = motion.surfaces(&[index, bone], pose);
                let faces = &structures[bone].triangles;
                let away = ends.iter().map(|&k| moved[0][k].into());
                away.map(|at| off_surface(&moved[1], faces, at))
                    .collect::<Vec<_>>()
            };
            let (before, after) = (off(None), off(Some(&raised)));
            let least = before.iter().copied().fold(f32::MAX, f32::min);
            let slip = before.iter().zip(&after).map(|(b, a)| (a - b).abs());
            let slip = slip.fold(0.0, f32::max);
            report(&format!(
                "{}: {:.1} mm off the {}, {:.2} mm more or less raised",
                body.name,
                1e3 * least,
                structures[bone].name,
                1e3 * slip
            ));
            assert!(least < 0.001, "{} is {least} m off", body.name);
            assert!(slip < 0.001, "{} slips {slip} m", body.name);
        }
        // The middle strand, to set beside when each was found taut.
        let across = along.iter().take_while(|&&far| far == 0.0).count();
        if across > 0 {
            let strand = |pose| {
                let moved = motion.surfaces(&[index], pose);
                let row = (across / 2..along.len() / 2).step_by(across);
                let row: Vec<glam::Vec3> = row.map(|k| moved[0][k].into()).collect();
                1e3 * row.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>()
            };
            report(&format!(
                "{}: middle strand {:.1} mm, {:.1} mm raised",
                body.name,
                strand(None),
                strand(Some(&raised))
            ));
        }
    }
    assert_eq!(seen, 5);
    Ok(())
}

/// The bursae lie on what they are fused to, at rest and, to a few
/// millimetres, in other poses.
#[test]
fn the_bursae_stay_on_their_floors() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let poses = [
        vec![("shoulder_abduction", 80.0)],
        vec![("shoulder_flexion", 80.0)],
        vec![("elbow_flexion", 90.0)],
        vec![("elbow_flexion", 90.0), ("forearm_pronation", 60.0)],
    ];
    let mut seen = 0;
    for (index, body) in structures.iter().enumerate() {
        if body.lies_on.is_empty() {
            continue;
        }
        seen += 1;
        let floor: Vec<usize> = (0..structures.len())
            .filter(|&k| body.lies_on.contains(&structures[k].id))
            .collect();
        assert_eq!(floor.len(), body.lies_on.len(), "{}", body.name);
        let away = |pose: Option<&Pose>| {
            let wanted: Vec<usize> = std::iter::once(index).chain(floor.clone()).collect();
            let moved = motion.surfaces(&wanted, pose);
            let each = moved[0].iter().step_by(9).map(|&at| {
                let on = floor.iter().zip(&moved[1..]);
                let far = on.map(|(&k, v)| off_surface(v, &structures[k].triangles, at.into()));
                1e3 * far.fold(f32::MAX, f32::min)
            });
            each.collect::<Vec<_>>()
        };
        let before = away(None);
        for pose in &poses {
            let posed = motion.pose(&angles(&motion, pose)?)?;
            let after = away(Some(&posed));
            let mut slip: Vec<f32> = before.iter().zip(&after).map(|(b, a)| a - b).collect();
            slip.sort_by(f32::total_cmp);
            let at = |share: usize| slip[(slip.len() - 1) * share / 100];
            report(&format!(
                "{} {pose:?}: farther off by {:.1} (5 %), {:.1} (middle), {:.1} mm (95 %)",
                body.name,
                at(5),
                at(50),
                at(95)
            ));
            assert!(at(95) < 5.0, "{} leaves its floor", body.name);
        }
    }
    assert_eq!(seen, 5);
    Ok(())
}

/// The nails are as long, broad and round as measured (`jung2015nail`), show
/// over the skin they lie in, and stay on it when the arm moves.
#[test]
fn the_nails_lie_in_the_skin_of_the_fingers() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let spec: toml::Value = toml::from_str(&std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/finger-spec.toml"
    ))?)?;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let skin = structures.iter().position(|s| s.id == "skin");
    let skin = skin.ok_or("no skin")?;
    let poses = [
        vec![],
        vec![("wrist_flexion", 60.0)],
        vec![("elbow_flexion", 90.0), ("forearm_pronation", 60.0)],
        vec![("shoulder_abduction", 90.0)],
    ];
    for finger in ["thumb", "index", "middle", "ring", "little"] {
        let id = format!("{finger}_nail");
        let index = structures.iter().position(|s| s.id == id);
        let index = index.ok_or("a finger has no nail")?;
        let nail = &structures[index];
        assert_eq!(nail.system, System::Skin);
        let at = |k: usize| glam::Vec3::from(nail.positions[k]);
        // Rows across it from the fold to the edge, first the outside of the
        // plate, then the inside.
        let across = 25;
        let sheet = nail.positions.len() / 2;
        let rows = sheet / across;
        let crown = across / 2;
        let long = 1e3 * at(crown).distance(at((rows - 1) * across + crown));
        let middle = rows / 2 * across;
        let (one, top, other) = (at(middle), at(middle + crown), at(middle + across - 1));
        let broad = 1e3 * one.distance(other);
        // Square to the finger: the rows are curved as the fold is.
        let way = (at((rows - 1) * across + crown) - at(crown)).normalize();
        let high = 1e3 * (top - 0.5 * (one + other)).reject_from(way).length();
        let radius = 0.5 * (0.25 * broad * broad + high * high) / high;
        let size = |key: &str| {
            let value = spec["nail"][finger][key].as_float();
            value.map(|v| v as f32).ok_or("no size")
        };
        report(&format!(
            "{}: {long:.1} mm long, {broad:.1} broad, {radius:.1} in radius",
            nail.name
        ));
        for (drawn, key) in [(long, "length"), (broad, "breadth"), (radius, "radius")] {
            let measured = size(key)?;
            assert!((drawn - measured).abs() < 0.1, "{key} {drawn}, {measured}");
        }
        for pose in &poses {
            let posed = motion.pose(&angles(&motion, pose)?)?;
            let moved = motion.surfaces(&[index, skin], Some(&posed));
            let points: Vec<glam::Vec3> = moved[0].iter().map(|p| (*p).into()).collect();
            // Its outside shows, but for the edges in the grooves: straight
            // out from it there is no skin for 3 mm. In the first millimetre
            // the skin of the fold may lie over it.
            let triangles: Vec<[glam::Vec3; 3]> = structures[skin]
                .triangles
                .iter()
                .map(|t| t.map(|k| glam::Vec3::from(moved[1][k as usize])))
                .filter(|t| t[0].distance(points[middle + crown]) < 0.02)
                .collect();
            let looked: Vec<usize> = (rows / 10 * across..sheet)
                .filter(|k| (across / 3..=across - 1 - across / 3).contains(&(k % across)))
                .collect();
            let shows = looked.iter().filter(|&&k| {
                let out = (points[k] - points[sheet + k]).normalize();
                !triangles.iter().any(|[a, b, c]| {
                    let (one, two) = (*b - *a, *c - *a);
                    let side = out.cross(two);
                    let size = one.dot(side);
                    if size.abs() < 1e-12 {
                        return false;
                    }
                    let off = points[k] - *a;
                    let u = off.dot(side) / size;
                    let turned = off.cross(one);
                    let v = out.dot(turned) / size;
                    let far = two.dot(turned) / size;
                    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 0.0 && far < 0.003
                })
            });
            let shows = 100.0 * shows.count() as f32 / looked.len() as f32;
            // The skin's 2 mm cells round off the finger's tip, so the last
            // of the nail stands a little free there.
            let ends = (rows - 1 - rows / 6) * across;
            let farthest = |under: &[glam::Vec3]| {
                let each = under.iter().step_by(3);
                each.map(|p| 1e3 * off_surface(&moved[1], &structures[skin].triangles, *p))
                    .fold(0.0, f32::max)
            };
            let (bed, edge) = points[sheet..].split_at(ends);
            let (gap, edge) = (farthest(bed), farthest(edge));
            report(&format!(
                "   {pose:?}: {shows:.0} % of the middle half of its breadth shows; its underside is at most \
                 {gap:.1} mm from the skin, {edge:.1} at the free edge"
            ));
            assert!(shows > 95.0, "{} is buried", nail.name);
            // One of the cells that the skin is drawn in; not a measurement.
            assert!(gap < 2.0, "{} stands off the skin", nail.name);
        }
    }
    Ok(())
}

/// Whether a structure is one of the drawn layers of joint cartilage.
fn is_layer(structure: &Structure) -> bool {
    structure.joins.is_some() && structure.id.starts_with("cartilage_")
}

#[test]
fn the_hands_ligaments_and_pulleys_lie_on_its_bones() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let bones: Vec<&Structure> = structures
        .iter()
        .filter(|s| s.system == System::Bone && s.region == Region::Hand)
        .collect();
    assert!(bones.len() >= 27, "{} bones of the hand", bones.len());
    let (mut seen, mut worst) = (0, (0.0_f32, ""));
    for body in structures.iter().filter(|s| {
        let joins = s.joins.as_ref();
        !is_layer(s) && joins.is_some_and(|j| j.bones.iter().all(|b| b == "hand"))
    }) {
        seen += 1;
        assert_eq!(body.region, Region::Hand, "{}", body.name);
        assert!(body.volume().is_some_and(|v| v > 1e-10), "{}", body.name);
        assert!(!body.provenance.is_empty(), "{}", body.name);
        let mut nearest = f32::INFINITY;
        for bone in &bones {
            let apart = (0..3)
                .any(|k| body.low[k] > bone.high[k] + 0.003 || body.high[k] < bone.low[k] - 0.003);
            if apart {
                continue;
            }
            for &p in &body.positions {
                let off = off_surface(&bone.positions, &bone.triangles, p.into());
                nearest = nearest.min(off);
                if off > worst.0 && holds(bone, p.into()) {
                    worst = (off, &body.name);
                }
            }
        }
        // Every one lies on a bone, or on a palmar plate that does.
        assert!(nearest < 0.003, "{} is {nearest} m off", body.name);
    }
    report(&format!(
        "{seen} bodies; {:.2} mm in bone at most, {}",
        1e3 * worst.0,
        worst.1
    ));
    // 109 ligaments, pulleys and sheaths, and of each finger three parts of
    // the extensor hood and three vincula.
    assert_eq!(seen, 145);
    assert!(worst.0 < 0.001, "{worst:?}");
    Ok(())
}

/// The extensor tendons on the fingers lie on the bones, end where they end in
/// a hand, and have the lateral bands as far apart as measured.
#[test]
fn the_extensor_hoods_lie_on_the_fingers_as_measured() -> TestResult {
    let (catalogue, _) = arm()?;
    let points = |s: &Structure| -> Vec<glam::Vec3> {
        s.positions.iter().map(|p| glam::Vec3::from(*p)).collect()
    };
    let nearest = |body: &Structure, bone: &Structure| {
        let each = body.positions.iter();
        each.map(|p| 1e3 * off_surface(&bone.positions, &bone.triangles, (*p).into()))
            .fold(f32::INFINITY, f32::min)
    };
    for finger in ["index", "middle", "ring", "little"] {
        let bone = |part: &str| named(catalogue, &format!("{part} phalanx of {finger} finger"));
        let (proximal, middle, distal) = (bone("Proximal")?, bone("Middle")?, bone("Distal")?);
        let along = (middle.centre - proximal.centre).normalize();

        // Over the shaft of the first bone the common extensor is no higher
        // than the thickest the hood was measured there (2.21 mm over the
        // knuckle), and what the drawing leaves between two surfaces.
        let slip = named(catalogue, "Extensor digitorum")?;
        let own = |p: &&glam::Vec3| {
            let off = **p - proximal.centre;
            off.dot(along).abs() < 0.010 && off.reject_from(along).length() < 0.015
        };
        let slips = points(slip);
        let over: Vec<&glam::Vec3> = slips.iter().filter(own).collect();
        assert!(over.len() > 10, "{finger}: {} points", over.len());
        let height =
            |p: &&glam::Vec3| 1e3 * off_surface(&proximal.positions, &proximal.triangles, **p);
        let top = over.iter().map(height).fold(0.0, f32::max);
        assert!(top < 2.21 + 0.5, "{finger}: {top} mm over the bone");

        // The bands end on the last bone, which the atlas's tendons did not
        // reach; the slip ends on the middle one.
        let bands = catalogue
            .structures
            .iter()
            .find(|s| s.id == format!("lateral_bands_{finger}"))
            .ok_or("no lateral bands")?;
        let (end, slip_end) = (nearest(bands, distal), nearest(slip, middle));
        assert!(end < 0.5, "{finger}: {end} mm from the last bone");
        assert!(
            slip_end < 0.5,
            "{finger}: {slip_end} mm from the middle bone"
        );
        let whole = nearest(slip, distal);
        assert!(
            whole > 5.0,
            "{finger}: the slip still reaches the last bone"
        );

        // Across the middle joint, between the two outer margins.
        let reach = |s: &Structure, way: glam::Vec3| {
            let far = s.positions.iter().map(|p| glam::Vec3::from(*p).dot(way));
            far.fold(f32::MIN, f32::max)
        };
        let joint = 0.5 * (reach(proximal, along) - reach(middle, -along));
        let ring: Vec<glam::Vec3> = points(bands)
            .into_iter()
            .filter(|p| (p.dot(along) - joint).abs() < 0.0008)
            .collect();
        let apart = ring
            .iter()
            .flat_map(|a| {
                ring.iter()
                    .map(move |b| 1e3 * (*a - *b).reject_from(along).length())
            })
            .fold(0.0, f32::max);
        report(&format!(
            "{finger}: extensor {top:.1} mm over the first bone at most; lateral bands {apart:.1} mm apart at \
             the middle joint, outside"
        ));
        // 12.2 ± 1.6 mm in middle and ring fingers (`houston2021`).
        if matches!(finger, "middle" | "ring") {
            assert!((apart - 12.2).abs() < 1.6, "{finger}: {apart} mm");
        }
    }
    Ok(())
}

/// The retinacular ligaments of a finger's middle joint: an oblique one on
/// each side from the first bone to the lateral band (`elgammal1993`), and a
/// transverse one from band to band, in front of the A3 pulley
/// (`balakrishnan2019`).
#[test]
fn the_retinacular_ligaments_tie_the_hood_to_the_front_of_the_finger() -> TestResult {
    let (catalogue, _) = arm()?;
    let least = |body: &Structure, other: &Structure| {
        let each = body.positions.iter();
        each.map(|p| 1e3 * off_surface(&other.positions, &other.triangles, (*p).into()))
            .fold(f32::INFINITY, f32::min)
    };
    for finger in ["Index", "Middle", "Ring", "Little"] {
        let of = |part: &str| named(catalogue, &format!("{finger} finger: {part}"));
        let bone = |part: &str| {
            let name = format!("{part} phalanx of {} finger", finger.to_lowercase());
            named(catalogue, &name)
        };
        let (bands, a3) = (of("lateral bands and end tendon")?, of("A3 pulley")?);
        let (first, second) = (bone("Proximal")?, bone("Middle")?);
        let along = (second.centre - first.centre).normalize();
        let palm = (a3.centre - first.centre).reject_from(along).normalize();
        for side in ["thumb's side", "little finger's side"] {
            let oblique = of(&format!("oblique retinacular ligament, {side}"))?;
            let (at_bone, at_band) = (least(oblique, first), least(oblique, bands));
            report(&format!(
                "{finger}, {side}: {at_bone:.2} mm off the first bone, {at_band:.2} off the lateral band"
            ));
            assert!(at_bone < 1.0 && at_band < 0.5, "{at_bone} {at_band}");
        }
        let across = of("transverse retinacular ligament")?;
        let (at_band, at_pulley) = (least(across, bands), least(across, a3));
        let front = |s: &Structure| {
            let each = s.positions.iter().map(|p| glam::Vec3::from(*p).dot(palm));
            1e3 * each.fold(f32::MIN, f32::max)
        };
        let before = front(across) - front(a3);
        report(&format!(
            "{finger}, transverse: {at_band:.2} mm off the lateral bands, {at_pulley:.2} off A3, \
             {before:.2} in front of it"
        ));
        assert!(at_band < 0.5 && at_pulley < 0.5, "{at_band} {at_pulley}");
        assert!(before > 0.0, "{before}");
    }
    Ok(())
}

/// The deep flexor passes through the superficial one: that lies in front of it
/// at the knuckle and behind it at the middle joint, and each ends on its own
/// bone (`gray1918`, p. 448).
#[test]
fn the_deep_flexor_passes_through_the_superficial_one() -> TestResult {
    let (catalogue, _) = arm()?;
    let shallow = named(
        catalogue,
        "Flexor digitorum superficialis: humero-ulnar head",
    )?;
    let deep = named(catalogue, "Flexor digitorum profundus")?;
    let nearest = |body: &Structure, bone: &Structure| {
        let each = body.positions.iter();
        each.map(|p| 1e3 * off_surface(&bone.positions, &bone.triangles, (*p).into()))
            .fold(f32::INFINITY, f32::min)
    };
    for finger in ["index", "middle", "ring", "little"] {
        let bone = |part: &str| named(catalogue, &format!("{part} phalanx of {finger} finger"));
        let (proximal, middle, distal) = (bone("Proximal")?, bone("Middle")?, bone("Distal")?);
        let along = (middle.centre - proximal.centre).normalize();
        let end = |s: &Structure, way: glam::Vec3| {
            let far = s.positions.iter().map(|p| glam::Vec3::from(*p).dot(way));
            far.fold(f32::MIN, f32::max)
        };
        let joint = 0.5 * (end(proximal, along) - end(middle, -along));
        let start = -end(proximal, -along);
        // The middle of a tendon where it crosses a level of this finger.
        let at = |tendon: &Structure, level: f32| -> Result<glam::Vec3, String> {
            let axis = proximal.centre + along * (level - proximal.centre.dot(along));
            let points: Vec<glam::Vec3> = tendon
                .positions
                .iter()
                .map(|p| glam::Vec3::from(*p))
                .filter(|p| (p.dot(along) - level).abs() < 0.0008 && (*p - axis).length() < 0.0145)
                .collect();
            if points.is_empty() {
                return Err(format!("{} is not at {finger} {level}", tendon.name));
            }
            Ok(points.iter().sum::<glam::Vec3>() / points.len() as f32)
        };
        let palm = (at(deep, start + 0.008)? - proximal.centre)
            .reject_from(along)
            .normalize();
        let in_front = |level: f32| -> Result<f32, String> {
            Ok(1e3 * (at(shallow, level)? - at(deep, level)?).dot(palm))
        };
        let (before, after) = (in_front(start + 0.004)?, in_front(joint - 0.004)?);
        report(&format!(
            "{finger}: the superficial flexor's middle lies {before:.1} mm in front of the deep one's near the \
             knuckle and {after:.1} at the middle joint"
        ));
        assert!(before > 0.5, "{finger}: {before} mm");
        assert!(after < -0.5, "{finger}: {after} mm");
        for (tendon, on, not_on) in [(shallow, middle, distal), (deep, distal, proximal)] {
            let (near, off) = (nearest(tendon, on), nearest(tendon, not_on));
            assert!(near < 0.5, "{}, {finger}: {near} mm", tendon.name);
            assert!(off > 0.5, "{}, {finger}: {off} mm", tendon.name);
        }
    }
    Ok(())
}

/// How long the strands of a ligament are in a pose, mm, on average: strings
/// from its one end to the other, pulled taut over the bones it passes. The
/// studies of living wrists laid their fibres over the bones too.
fn wrapped_length(
    structures: &[Structure],
    motion: &Motion,
    id: &str,
    pose: &Pose,
) -> Result<f32, String> {
    let over: &[&str] = match id {
        "radioscaphocapitate" => &["Radius", "Scaphoid", "Lunate", "Capitate"],
        "long_radiolunate" => &["Radius", "Scaphoid", "Lunate"],
        "ulnolunate" => &["Ulna", "Lunate"],
        "ulnocapitate" => &["Ulna", "Lunate", "Triquetral", "Capitate"],
        "dorsal_radiocarpal" => &["Radius", "Lunate", "Triquetral"],
        "dorsal_intercarpal_trapezoid" => {
            &["Triquetral", "Lunate", "Hamate", "Capitate", "Trapezoid"]
        }
        _ => return Err(format!("no bones for {id}")),
    };
    let find = |same: &dyn Fn(&Structure) -> bool, what: &str| {
        let place = structures.iter().position(same);
        place.ok_or_else(|| format!("no {what}"))
    };
    let mut wanted = vec![find(&|s| s.id == id, id)?];
    for name in over {
        wanted.push(find(&|s| s.name == *name, name)?);
    }
    let along = structures[wanted[0]].joins.as_ref().map(|j| &j.along);
    let along = along.ok_or("it joins nothing")?;
    let moved = motion.surfaces(&wanted, Some(pose));
    // The way out of the wrist: to the palm or the back at rest
    // (`Wrist.palm` of `tools/meshes/wrist_ligaments.py`), turned as the first and
    // the last bone turn, half and half.
    let palm = glam::Vec3::new(0.951, 0.277, -0.136);
    let side = if id.starts_with("dorsal") {
        -palm
    } else {
        palm
    };
    let rest = motion.surfaces(&wanted, None);
    let frame = |points: &[[f32; 3]]| {
        let [a, b, c] =
            [0, points.len() / 3, 2 * points.len() / 3].map(|k| glam::Vec3::from(points[k]));
        let (one, two) = (b - a, c - a);
        let (x, z) = (one.normalize(), one.cross(two).normalize());
        glam::Mat3::from_cols(x, z.cross(x), z)
    };
    let turned = |bone: usize| frame(&moved[bone]) * frame(&rest[bone]).transpose() * side;
    let out = (turned(1) + turned(moved.len() - 1)).normalize();
    // Its strands, by their places at the two ends.
    let half = along.len() / 2;
    let end = |far: f32| (0..half).filter(move |&k| along[k] == far);
    let place =
        |k: usize| 0.5 * (glam::Vec3::from(moved[0][k]) + glam::Vec3::from(moved[0][k + half]));
    let strands: Vec<_> = end(0.0)
        .zip(end(1.0))
        .map(|(a, b)| (place(a), place(b)))
        .collect();
    let count = strands.len() as f32;
    let mut whole = 0.0;
    for (start, stop) in strands {
        let line = (stop - start).normalize();
        // The bones' height over the line, and the least roof over them.
        let long = start.distance(stop);
        let steps = 60;
        let mut roof: Vec<(f32, f32)> = vec![(0.0, 0.0)];
        for step in 1..=steps {
            let across = long * step as f32 / steps as f32;
            let from = start + line * across;
            let mut high = if step == steps {
                0.0
            } else {
                f32::NEG_INFINITY
            };
            for (points, &bone) in moved[1..].iter().zip(&wanted[1..]) {
                for triangle in structures[bone].triangles.iter().filter(|_| step < steps) {
                    let [a, b, c] = triangle.map(|k| glam::Vec3::from(points[k as usize]) - from);
                    let normal = (b - a).cross(c - a);
                    let slope = normal.dot(out);
                    if slope.abs() < 1e-14 {
                        continue;
                    }
                    let up = a.dot(normal) / slope;
                    let hit = out * up;
                    let within = [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|(p, q)| (*q - *p).cross(hit - *p).dot(normal) >= 0.0);
                    if within {
                        high = high.max(up);
                    }
                }
            }
            if high == f32::NEG_INFINITY {
                continue;
            }
            while let [.., (x0, y0), (x1, y1)] = roof[..] {
                if (high - y0) * (x1 - x0) < (y1 - y0) * (across - x0) {
                    break;
                }
                roof.pop();
            }
            roof.push((across, high));
        }
        let at = |(across, high): (f32, f32)| line * across + out * high;
        let pieces = roof.windows(2);
        whole += pieces.map(|w| at(w[0]).distance(at(w[1]))).sum::<f32>();
    }
    Ok(1e3 * whole / count)
}

/// The ligaments between the forearm, the wrist and the hand lie on their
/// bones.
#[test]
fn the_wrists_ligaments_lie_on_its_bones() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let bones: Vec<&Structure> = structures
        .iter()
        .filter(|s| s.system == System::Bone)
        .collect();
    let of_wrist = |s: &&Structure| {
        let joins = s.joins.as_ref();
        s.region == Region::Hand
            && s.id != "extensor_retinaculum"
            && !is_layer(s)
            && joins.is_some_and(|j| j.wraps.is_empty() && j.bones.iter().any(|b| b != "hand"))
    };
    let mut seen = 0;
    for body in structures.iter().filter(of_wrist) {
        seen += 1;
        assert!(!body.provenance.is_empty(), "{}", body.name);
        let (mut nearest, mut deepest) = (f32::INFINITY, 0.0_f32);
        for bone in &bones {
            let apart = (0..3)
                .any(|k| body.low[k] > bone.high[k] + 0.003 || body.high[k] < bone.low[k] - 0.003);
            if apart {
                continue;
            }
            for &p in &body.positions {
                let off = off_surface(&bone.positions, &bone.triangles, p.into());
                nearest = nearest.min(off);
                if off > deepest && holds(bone, p.into()) {
                    deepest = off;
                }
            }
        }
        assert!(nearest < 0.001, "{} is {nearest} m off", body.name);
        assert!(deepest < 0.001, "{} is {deepest} m deep", body.name);
    }
    assert_eq!(seen, 25);
    Ok(())
}

/// The ligaments that lengthened in living wrists lengthen here. Issue I65:
/// three of the ten do not.
#[test]
fn the_wrists_ligaments_lengthen_where_living_ones_do() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let mut against = Vec::new();
    for (study, moved, longer, shorter) in [
        // Six living wrists each, by CT: the abstracts give directions only.
        (
            "tan2014, 75 degrees back",
            [("wrist_flexion", -75.0), ("wrist_deviation", 0.0)],
            vec!["radioscaphocapitate", "long_radiolunate", "ulnolunate"],
            vec!["dorsal_radiocarpal", "dorsal_intercarpal_trapezoid"],
        ),
        (
            "xu2009, 40 degrees to the little finger",
            [("wrist_flexion", 0.0), ("wrist_deviation", 40.0)],
            vec![
                "radioscaphocapitate",
                "long_radiolunate",
                "dorsal_intercarpal_trapezoid",
            ],
            vec![],
        ),
        (
            "xu2009, 20 degrees to the thumb",
            [("wrist_flexion", 0.0), ("wrist_deviation", -20.0)],
            vec!["ulnocapitate", "dorsal_radiocarpal"],
            vec![],
        ),
    ] {
        let still = [("wrist_flexion", 0.0), ("wrist_deviation", 0.0)];
        let neutral = motion.pose(&angles(&motion, &still)?)?;
        let pose = motion.pose(&angles(&motion, &moved)?)?;
        for (ids, sign) in [(longer, 1.0), (shorter, -1.0)] {
            for id in ids {
                let length = |pose| wrapped_length(structures, &motion, id, pose);
                let (before, after) = (length(&neutral)?, length(&pose)?);
                let change = after - before;
                report(&format!(
                    "{study}: {id} {before:.1} to {after:.1} mm, should be {}",
                    if sign > 0.0 { "longer" } else { "shorter" }
                ));
                if change * sign <= 0.0 {
                    against.push(format!("{study}: {id} by {change:.1} mm"));
                }
            }
        }
    }
    assert!(against.is_empty(), "{against:?}");
    Ok(())
}

/// How large the outer face of the drawn joint cartilage is beside what
/// others measured. One number, how far every layer reaches, was fitted to the
/// mean of the heads and joints; the thumb's base was not used.
#[test]
fn the_joints_cartilage_is_as_large_as_measured() -> TestResult {
    let (catalogue, _) = arm()?;
    // The first half of its corners are the outer face's.
    let area = |id: &str| -> Result<f32, String> {
        let layer = catalogue.structures.iter().find(|s| s.id == id);
        let layer = layer.ok_or_else(|| format!("no {id}"))?;
        let corner = |k: u32| glam::Vec3::from(layer.positions[k as usize]);
        let outer = layer.positions.len() as u32 / 2;
        let area: f32 = layer
            .triangles
            .iter()
            .filter(|t| t.iter().all(|&k| k < outer))
            .map(|t| {
                let [a, b, c] = t.map(corner);
                (b - a).cross(c - a).length() / 2.0
            })
            .sum();
        Ok(area * 1e6)
    };
    // Metacarpal heads, thumb to little finger, mm2: mean and SD (hollenbeck2026).
    let heads = [
        ("thumb", 274.2, 62.0),
        ("index", 340.7, 59.3),
        ("middle", 379.5, 50.3),
        ("ring", 287.9, 16.5),
        ("little", 238.4, 51.3),
    ];
    for (digit, mean, spread) in heads {
        let drawn = area(&format!("cartilage_{digit}_mcp_head"))?;
        report(&format!("{digit} metacarpal {drawn:.0} mm2, {mean}"));
        let off = (drawn - mean).abs();
        assert!(off < 2.0 * spread, "{digit}: {drawn} mm2, not {mean}");
    }
    // Means of the four fingers (faymonville2017). It gives no spread; two of
    // those of the metacarpal heads are about a third of their mean.
    let joints = [
        ("pip_head", 92.5),
        ("pip_base", 52.4),
        ("dip_head", 56.1),
        ("dip_base", 30.9),
    ];
    for (joint, mean) in joints {
        let mut drawn = 0.0;
        for digit in ["index", "middle", "ring", "little"] {
            drawn += area(&format!("cartilage_{digit}_{joint}"))? / 4.0;
        }
        report(&format!("{joint} {drawn:.0} mm2, {mean}"));
        assert!((drawn / mean - 1.0).abs() < 0.33, "{joint}: {drawn} mm2");
    }
    // Between the women's mean and the men's (kovler2004).
    let base = area("cartilage_first_metacarpal_base")?;
    report(&format!("thumb's base {base:.0} mm2, 184 to 239"));
    assert!(base > 184.0 && base < 239.0, "{base} mm2");
    Ok(())
}

/// Each drawn layer of cartilage lies on one bone and stays on it.
#[test]
fn the_joints_cartilage_lies_on_its_bones_and_goes_with_them() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let moved = motion.pose(&angles(
        &motion,
        &[
            ("shoulder_abduction", 60.0),
            ("elbow_flexion", 90.0),
            ("wrist_flexion", 40.0),
        ],
    )?)?;
    let bones: Vec<usize> = (0..structures.len())
        .filter(|&k| structures[k].system == System::Bone)
        .collect();
    let mut seen = 0;
    let mut worst = (0.0_f32, "");
    for (index, layer) in structures.iter().enumerate().filter(|(_, s)| is_layer(s)) {
        seen += 1;
        assert_eq!(layer.system, System::Cartilage);
        assert!(!layer.provenance.is_empty(), "{}", layer.name);
        assert!(layer.volume().is_some_and(|v| v > 5e-9), "{}", layer.name);
        let samples: Vec<usize> = (0..layer.positions.len()).step_by(37).collect();
        let off = |bone: usize, k: usize| {
            let on = &structures[bone];
            off_surface(&on.positions, &on.triangles, layer.positions[k].into())
        };
        let far = |bone: usize| samples.iter().map(|&k| off(bone, k)).fold(0.0, f32::max);
        let near = bones.iter().copied().filter(|&b| {
            let bone = &structures[b];
            (0..3)
                .all(|k| layer.low[k] > bone.low[k] - 0.003 && layer.high[k] < bone.high[k] + 0.003)
        });
        let own = near
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .ok_or("a layer without a bone")?;
        // No layer is measured thicker than this at any place drawn.
        assert!(far(own) < 0.0027, "{}: {}", layer.name, far(own));
        let there = motion.surfaces(&[index, own], Some(&moved));
        for &k in &samples {
            let after = off_surface(&there[1], &structures[own].triangles, there[0][k].into());
            let slip = (after - off(own, k)).abs();
            if slip > worst.0 {
                worst = (slip, &layer.name);
            }
        }
    }
    report(&format!(
        "{seen} layers; slip {:.3} mm, {}",
        1e3 * worst.0,
        worst.1
    ));
    assert_eq!(seen, 45);
    assert!(worst.0 < 5e-5, "{worst:?}");
    Ok(())
}

/// Which points lie outside a covering's outer surface when the covering's
/// points stand at `now`: a line from each along x is counted out of the
/// surface as often as it goes in, also where a bent joint folds it. The skin
/// is open at the belly and the middle of the back, so one of the two ways
/// from the point is enough.
/// `inner` is what the covering lies on, as drawn.
fn outside_of(
    cover: &Structure,
    now: &[[f32; 3]],
    inner: &Structure,
    points: &[glam::Vec3],
) -> Vec<bool> {
    const CELL: f32 = 0.002;
    let bits = |p: [f32; 3]| p.map(f32::to_bits);
    let within: std::collections::HashSet<[u32; 3]> =
        inner.positions.iter().map(|p| bits(*p)).collect();
    let cell = |v: f32| (v / CELL).floor() as i32;
    let mut cells: std::collections::HashMap<(i32, i32), Vec<[glam::Vec3; 3]>> =
        std::collections::HashMap::new();
    for triangle in &cover.triangles {
        let corners = triangle.map(|k| k as usize);
        // The covering's own inside is the outside of the next.
        if corners
            .iter()
            .all(|k| within.contains(&bits(cover.positions[*k])))
        {
            continue;
        }
        let corners = corners.map(|k| glam::Vec3::from(now[k]));
        let low = corners[0].min(corners[1]).min(corners[2]);
        let high = corners[0].max(corners[1]).max(corners[2]);
        for y in cell(low.y)..=cell(high.y) {
            for z in cell(low.z)..=cell(high.z) {
                cells.entry((y, z)).or_default().push(corners);
            }
        }
    }
    let within = |at: glam::Vec3| {
        let near = cells.get(&(cell(at.y), cell(at.z)));
        let turns = near.into_iter().flatten().map(|corners| {
            let [a, b, c] = corners.map(|p| p - at);
            let turn = |p: glam::Vec3, q: glam::Vec3| p.y * q.z - p.z * q.y;
            let (u, v, w) = (turn(b, c), turn(c, a), turn(a, b));
            let way = if u > 0.0 && v > 0.0 && w > 0.0 {
                1
            } else if u < 0.0 && v < 0.0 && w < 0.0 {
                -1
            } else {
                return (0, 0);
            };
            if (a.x * u + b.x * v + c.x * w) / (u + v + w) > 0.0 {
                (way, 0)
            } else {
                (0, -way)
            }
        });
        let (ahead, behind) = turns.fold((0, 0), |sum, turn| (sum.0 + turn.0, sum.1 + turn.1));
        ahead > 0 || behind > 0
    };
    points.iter().map(|at| !within(*at)).collect()
}

/// Everything in the hand lies under its skin, to the tips of the fingers.
#[test]
fn the_hand_is_covered_to_the_finger_tips() -> TestResult {
    let (catalogue, _) = arm()?;
    let skin = named(catalogue, "Skin")?;
    let fat = named(catalogue, "Fat under the skin")?;
    let fascia = named(catalogue, "Deep fascia")?;
    let wrist = named(catalogue, "Capitate")?.centre.y;
    let mut counts = [[0_usize; 2]; 2];
    for structure in &catalogue.structures {
        if matches!(
            structure.system,
            System::Skin | System::Fat | System::Fascia
        ) {
            continue;
        }
        let points: Vec<glam::Vec3> = structure
            .positions
            .iter()
            .step_by((structure.positions.len() / 400).max(1))
            .map(|p| glam::Vec3::from(*p))
            .filter(|p| p.y < wrist)
            .collect();
        if points.is_empty() {
            continue;
        }
        let solid = matches!(structure.system, System::Bone | System::Muscle);
        for (k, (cover, inner)) in [(skin, fat), (fat, fascia)].into_iter().enumerate() {
            // Vessels and nerves may lie in the fat.
            if k == 1 && !solid {
                continue;
            }
            let out = outside_of(cover, &cover.positions, inner, &points);
            let out = out.iter().filter(|out| **out).count();
            counts[k][0] += out;
            counts[k][1] += points.len();
            if out > 0 {
                report(&format!(
                    "{}: {out} of {} points outside the {}",
                    structure.name,
                    points.len(),
                    cover.name
                ));
            }
        }
    }
    let share = counts.map(|[out, all]| 100.0 * out as f64 / all as f64);
    report(&format!(
        "the hand's points outside the skin {:.2} %, outside the fat {:.2} %",
        share[0], share[1]
    ));
    // The limit the arm's muscles are held to as drawn.
    assert!(share[0] < 0.5, "{share:?}");
    Ok(())
}

/// Nothing of the arm below the top of the armpit comes out through its skin, muscle or
/// bone, vessel or nerve, whichever way it is held. The palm's sheet once
/// swung through the bent hand (issue I69), and the skin of the turned
/// forearm tore between muscles that slide past each other (I70), as that of
/// the chest and the armpit did under a raised arm (I72).
#[test]
fn the_arm_stays_in_its_skin_in_every_pose() -> TestResult {
    let (catalogue, _) = arm()?;
    let structures = &catalogue.structures;
    let motion = Motion::of(structures, &catalogue.axis)?;
    let all: Vec<usize> = (0..structures.len()).collect();
    let skin = structures.iter().position(|s| s.id == "skin");
    let skin = skin.ok_or("no skin")?;
    let fat = named(catalogue, "Fat under the skin")?;
    // Up to the top of the armpit; higher the skin is open at the neck.
    let armpit = 1.30;
    let mut inside: Vec<(usize, usize)> = Vec::new();
    for (index, structure) in structures.iter().enumerate() {
        // Of the trunk, what the skin goes on over: its bones have none in
        // front.
        let trunk = ["Latissimus dorsi", "Trapezius"];
        if matches!(
            structure.system,
            System::Skin | System::Fat | System::Fascia
        ) || (structure.region == Region::Trunk
            && !trunk.iter().any(|name| structure.name.starts_with(name)))
        {
            continue;
        }
        let points = structure.positions.iter().enumerate();
        let low = points.filter(|(_, p)| p[1] < armpit).step_by(3);
        inside.extend(low.map(|(point, _)| (index, point)));
    }
    let mut worst = 0.0_f64;
    for moved in [
        ("elbow_flexion", 0.0),
        ("elbow_flexion", 60.0),
        ("elbow_flexion", 130.0),
        ("forearm_pronation", 60.0),
        ("forearm_pronation", 75.0),
        ("forearm_pronation", -60.0),
        ("wrist_flexion", 60.0),
        ("wrist_flexion", -60.0),
        ("wrist_deviation", 20.0),
        ("wrist_deviation", -20.0),
        ("shoulder_abduction", 90.0),
        ("shoulder_flexion", 90.0),
    ] {
        let start = Instant::now();
        let pose = motion.pose(&angles(&motion, &[moved])?)?;
        let posed = start.elapsed();
        let surfaces = motion.surfaces(&all, Some(&pose));
        let drawn = start.elapsed() - posed;
        let points: Vec<glam::Vec3> = inside
            .iter()
            .map(|(index, point)| surfaces[*index][*point].into())
            .collect();
        let out = outside_of(&structures[skin], &surfaces[skin], fat, &points);
        let mut of: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for ((index, _), _) in inside.iter().zip(&out).filter(|(_, out)| **out) {
            *of.entry(&structures[*index].name).or_default() += 1;
        }
        let outside: usize = of.values().sum();
        let share = 100.0 * outside as f64 / points.len() as f64;
        report(&format!(
            "{moved:?}: {share:.3} % outside the skin, posed in {posed:.0?}, drawn in {drawn:.0?}: {of:?}"
        ));
        worst = worst.max(share);
    }
    // A check of the drawing, not a measurement: two points in a thousand.
    assert!(worst < 0.2, "{worst}");
    Ok(())
}

/// Lifting off the fat of a finger bares its fascia, not patches of what
/// lies under that: tendons, their sheaths and pulleys, ligaments and bones.
#[test]
fn the_fascia_covers_the_fingers() -> TestResult {
    let (catalogue, _) = arm()?;
    let fat = named(catalogue, "Fat under the skin")?;
    let whole = named(catalogue, "Deep fascia")?;
    // The fascia's outside is where the fat ends.
    let bits = |p: &[f32; 3]| p.map(f32::to_bits);
    let shared: std::collections::HashSet<[u32; 3]> = fat.positions.iter().map(bits).collect();
    let mut fascia = whole.clone();
    fascia.triangles.retain(|t| {
        let mut corners = t.iter().map(|k| bits(&whole.positions[*k as usize]));
        corners.all(|corner| shared.contains(&corner))
    });
    let none = Structure {
        positions: Vec::new(),
        ..whole.clone()
    };
    let bones = catalogue.structures.iter();
    let bones = bones.filter(|s| s.system == System::Bone);
    let bones = bones.flat_map(|s| {
        let finger = s.name.contains("phalanx") && !s.name.contains("Proximal");
        s.positions
            .iter()
            .map(move |p| (glam::Vec3::from(*p), finger))
    });
    let (at, finger): (Vec<_>, Vec<_>) = bones.unzip();
    let near = Near::new(at);
    let (mut through, mut all) = (0, 0);
    for structure in &catalogue.structures {
        if !matches!(
            structure.system,
            System::Bone | System::Muscle | System::Ligament
        ) {
            continue;
        }
        let points = structure.positions.iter().map(|p| glam::Vec3::from(*p));
        let points: Vec<glam::Vec3> = points
            .filter(|p| near.nearest(*p).is_some_and(|(k, _)| finger[k as usize]))
            .collect();
        if points.is_empty() {
            continue;
        }
        let out = outside_of(&fascia, &fascia.positions, &none, &points);
        let out = out.iter().filter(|out| **out).count();
        if out * 20 > points.len() {
            report(&format!(
                "{}: {out} of {} points outside the fascia",
                structure.name,
                points.len()
            ));
        }
        through += out;
        all += points.len();
    }
    let share = 100.0 * through as f64 / all as f64;
    report(&format!(
        "{share:.2} % of the {all} points of the fingers stand through the fascia"
    ));
    assert!(share < 1.0, "{share}");
    Ok(())
}

/// The fingers are as thick round as measured (`greiner1991`): at each joint
/// the mean width over all directions, which times pi is the length of a
/// tape drawn round it.
#[test]
fn the_fingers_are_as_thick_round_as_measured() -> TestResult {
    let (catalogue, _) = arm()?;
    let skin = named(catalogue, "Skin")?;
    let bone = |name: &str| named(catalogue, name);
    let spec: toml::Value = toml::from_str(&std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/finger-spec.toml"
    ))?)?;
    let size = &spec["size"];
    let number = |value: &toml::Value| value.as_float().ok_or("not a number");
    // The atlas's hand is about 183 mm long (`finger_skin.py` prints it);
    // the circumferences are the men's means, brought to that length by the
    // report's own regressions.
    let longer = 183.0 - number(&size["hand_length"]["men"])?;
    let fingers = [
        "thumb",
        "index finger",
        "middle finger",
        "ring finger",
        "little finger",
    ];
    let mut measured = Vec::new();
    for finger in fingers {
        let digit = &size[finger.trim_end_matches(" finger")];
        let mut joint = |key: &str, upper, lower| -> TestResult {
            let of = &digit[key];
            let round = number(&of["round"])? + number(&of["slopes"][1])? * longer;
            measured.push((finger, upper, lower, round));
            Ok(())
        };
        if finger == "thumb" {
            joint("middle", "Proximal", "Distal")?;
        } else {
            joint("middle", "Proximal", "Middle")?;
            joint("end", "Middle", "Distal")?;
        }
    }
    let mut off = Vec::new();
    for (finger, upper, lower, round) in measured {
        let upper = bone(&format!("{upper} phalanx of {finger}"))?;
        let below = bone(&format!("{lower} phalanx of {finger}"))?;
        let along = (below.centre - upper.centre).normalize();
        let end = |s: &Structure, way: glam::Vec3| {
            let far = |p: &[f32; 3]| glam::Vec3::from(*p).dot(way);
            let most = s.positions.iter().map(far).fold(f32::MIN, f32::max);
            let at_end = s.positions.iter().filter(|p| far(p) > most - 0.003);
            let (sum, count) = at_end.fold((glam::Vec3::ZERO, 0.0), |(sum, n), p| {
                (sum + glam::Vec3::from(*p), n + 1.0)
            });
            sum / count
        };
        let joint = (end(upper, along) + end(below, -along)) * 0.5;
        // The skin round the joint that is nearer this finger's bones than
        // another's.
        let mut bones = Vec::new();
        for other in fingers {
            for part in ["Proximal", "Middle", "Distal"] {
                if let Ok(found) = bone(&format!("{part} phalanx of {other}")) {
                    let points = found.positions.iter().map(|p| glam::Vec3::from(*p));
                    bones.push((other == finger, Near::new(points)));
                }
            }
        }
        let own = |at: glam::Vec3| {
            let nearest = bones
                .iter()
                .filter_map(|(own, near)| Some((near.nearest(at)?.1, own)));
            nearest
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .is_some_and(|(_, own)| *own)
        };
        let ring: Vec<glam::Vec3> = skin
            .positions
            .iter()
            .map(|p| glam::Vec3::from(*p) - joint)
            .filter(|p| p.length() < 0.020 && p.dot(along).abs() < 0.001)
            .filter(|p| own(*p + joint))
            .collect();
        let (u, v) = along.any_orthonormal_pair();
        let width = |angle: f32| {
            let way = u * angle.cos() + v * angle.sin();
            let (low, high) = ring.iter().fold((f32::MAX, f32::MIN), |(low, high), p| {
                (low.min(p.dot(way)), high.max(p.dot(way)))
            });
            high - low
        };
        let widths: Vec<f32> = (0..90)
            .map(|n| width((n as f32 * 2.0).to_radians()))
            .collect();
        let mean = f64::from(widths.iter().sum::<f32>()) / 90.0;
        let drawn = mean * std::f64::consts::PI * 1e3;
        let expected = round;
        report(&format!(
            "{finger}, {} joint: {drawn:.1} mm round, measured {expected:.1}",
            if lower == "Distal" { "end" } else { "middle" }
        ));
        off.push(drawn / expected - 1.0);
    }
    let worst = off.iter().fold(0.0_f64, |most, off| most.max(off.abs()));
    assert!(worst < 0.06, "{off:?}");
    Ok(())
}

/// The atlas has no latissimus dorsi, so its surface is built from what was
/// measured. It must have that size, end where the muscle does and lie on
/// the ribs, not in them.
#[test]
fn latissimus_dorsi_is_as_large_as_measured_and_lies_on_the_trunk() -> TestResult {
    let (catalogue, _) = arm()?;
    let muscle = named(catalogue, "Latissimus dorsi")?;
    let at = |k: u32| glam::Vec3::from(muscle.positions[k as usize]);
    let six: f32 = muscle
        .triangles
        .iter()
        .map(|t| at(t[0]).dot(at(t[1]).cross(at(t[2]))))
        .sum();
    let volume = 1e6 * six / 6.0;

    // Its strip on the humerus, along the bone.
    let humerus = named(catalogue, "Humerus")?;
    let near = Near::new(humerus.positions.iter().map(|&p| p.into()));
    let on: Vec<f32> = muscle
        .positions
        .iter()
        .map(|&p| glam::Vec3::from(p))
        .filter(|&p| near.nearest(p).is_some_and(|(_, off)| off < 0.003 * 0.003))
        .map(|p| p.y)
        .collect();
    let low = on.iter().copied().fold(f32::MAX, f32::min);
    let high = on.iter().copied().fold(f32::MIN, f32::max);
    let width = 1e3 * (high - low);

    let bones: Vec<&Structure> = catalogue
        .structures
        .iter()
        .filter(|s| s.system == System::Bone)
        .collect();
    let tried: Vec<glam::Vec3> = muscle
        .positions
        .iter()
        .step_by(23)
        .map(|&p| p.into())
        .collect();
    let inside = tried
        .iter()
        .filter(|&&p| bones.iter().any(|bone| holds(bone, p)))
        .count();
    let share = 100.0 * inside as f32 / tried.len() as f32;
    report(&format!(
        "latissimus dorsi: {volume:.0} cm³ (262 ± 147 in ten living adults); {width:.0} mm along \
         the humerus (48 ± 12 in 32 shoulders); {share:.1} % of its surface inside a bone"
    ));
    assert!((volume - 262.0).abs() < 15.0, "{volume} cm³");
    assert!((width - 48.4).abs() < 11.7, "{width} mm");
    assert!(share < 1.0, "{share} % inside a bone");
    Ok(())
}
