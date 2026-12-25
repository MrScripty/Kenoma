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
    for file in ["branches", "shoulder-nerves"] {
        expected += read(&format!("arm/nerves/{file}.json"))?["branches"]
            .as_array()
            .ok_or("no nerve branches")?
            .len();
    }
    for file in ["shoulder", "hand"] {
        expected += read(&format!("arm/ligaments/{file}-ligaments.json"))?["bodies"]
            .as_array()
            .ok_or("no ligaments of the shoulder or hand")?
            .len();
    }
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
    assert_eq!(units + catalogue.unseen_muscles.len(), 58);
    assert!(
        catalogue
            .unseen_muscles
            .iter()
            .all(|name| name.starts_with("Latissimus dorsi")),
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
        ("Fat under the skin", "Deep fascia of the arm"),
        ("Deep fascia of the arm", "Biceps brachii: short head"),
        ("Deep fascia of the arm", "Brachioradialis"),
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
        (&[("elbow_flexion", 60.0)], [2.5, 1.0]),
        (&[("elbow_flexion", 130.0)], [4.5, 3.5]),
        (&[("forearm_pronation", 60.0)], [6.0, 3.5]),
        (&[("shoulder_abduction", 90.0)], [4.0, 2.0]),
        (&[("wrist_flexion", 60.0)], [3.0, 1.5]),
    ];
    let mut poses = vec![("as drawn".to_owned(), None, [2.0, 0.5])];
    poses.push(("at rest".into(), Some(motion.resting()), [2.0, 1.0]));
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
    let fat = named(catalogue, "Fat under the skin")?;
    let fat: std::collections::HashSet<[u32; 3]> = fat.positions.iter().map(bits).collect();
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
        let out = depths.iter().filter(|d| d.1 < 0.0).count() as f64 / depths.len() as f64;
        let least = depths.iter().map(|d| d.1).fold(f64::INFINITY, f64::min);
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
        ["Radial nerve", "Musculocutaneous nerve"]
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
    assert_eq!(seen, 9);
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
        let Some(joins) = body.joins.as_ref().filter(|j| j.bones[1] != "hand") else {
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
            // The model leads the long abductor and the short extensor of the
            // thumb apart when the wrist bends (issue I63).
            if bent == 0.0 || sheath.id != "extensor_sheath_1" {
                assert!(inside * 100 >= all * 97, "{} at {bent}", sheath.name);
            }
        }
    }
    assert_eq!(seen, 8);
    Ok(())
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
        joins.is_some_and(|j| j.bones.iter().all(|b| b == "hand"))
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
    assert_eq!(seen, 77);
    assert!(worst.0 < 0.001, "{worst:?}");
    Ok(())
}
