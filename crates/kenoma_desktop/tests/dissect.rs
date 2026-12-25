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
use kenoma_desktop::dissect::catalogue::{Structure, System};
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

/// Mukai et al. 2020 (`mukai2020`; ultrasound, 20 healthy adults, 21.8 y,
/// left arm, at the line through the epicondyles) measured from the skin to
/// the near wall. The view seats the veins in the fat by anatomy, not by
/// these depths.
#[test]
fn vessels_lie_under_the_skin_and_the_veins_of_the_elbow_as_deep_as_measured() -> TestResult {
    let (catalogue, _) = arm()?;
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/arm/volume/arm-voxels.json"
    ))?;
    let layers = Layers::of(&VoxelFile::from_json(&text)?)?;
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
        let points = points.map(|p| world_to_atlas(p.map(f64::from)));
        let depths: Vec<(f64, f64)> = points
            .filter(|p| p[2] > wrist)
            .filter_map(|p| Some((p[2], layers.depth(p)?)))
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
                assert!((near_wall - mean).abs() < 1.5 * sd, "{name}: {near_wall}");
            }
        }
    }
    Ok(())
}
