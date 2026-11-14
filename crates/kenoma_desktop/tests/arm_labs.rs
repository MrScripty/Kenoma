//! The whole-arm labs on a real GPU: every bone is uploaded once and drawn
//! in every frame, bones and muscles can be seen in both themes, and the arm
//! is still drawn when the joints are at the ends of their ranges.

mod common;

use std::path::Path;

use biomech_labs::view::{ControlKind, Item};
use kenoma_desktop::gpu::Gpu;
use kenoma_desktop::headless::{self, ScreenshotRequest, Subject};
use kenoma_desktop::lab_scene;
use kenoma_desktop::session::Session;
use kenoma_desktop::theme::{rgb_bytes, Palette, Theme};
use kenoma_desktop::viewport::Viewport;

const ARM_LABS: [&str; 3] = ["whole-arm", "elbow-strength", "weight-curl"];
const SIZE: [u32; 2] = [640, 400];

fn open(name: &str) -> Session {
    match Session::open(name) {
        Ok(session) => session,
        Err(error) => panic!("{name} could not be opened: {error}"),
    }
}

/// A viewport framed for the lab, holding its surfaces.
fn viewport_for(gpu: &Gpu, session: &Session) -> Viewport {
    let mut viewport = Viewport::new(&gpu.device, &gpu.queue);
    viewport
        .camera_mut()
        .set_home(lab_scene::framing(&session.description().camera));
    if let Err(error) = viewport.set_assets(session.assets()) {
        panic!("the lab's surfaces could not be prepared: {error}");
    }
    viewport
}

/// Draws the session's current frame and returns its pixels.
fn draw(viewport: &mut Viewport, session: &Session, theme: Theme) -> Vec<u8> {
    let palette = Palette::of(theme);
    let lab_azimuth = lab_scene::framing(session.view()).azimuth;
    if let Err(error) = viewport.draw_lab(&session.frame().scene, palette, SIZE, 1.0, lab_azimuth) {
        panic!("{} could not be drawn: {error}", session.description().name);
    }
    match viewport.read_pixels() {
        Ok(pixels) => pixels,
        Err(error) => panic!("the frame could not be read back: {error}"),
    }
}

/// How many surfaces the frame places by name.
fn placed(session: &Session) -> usize {
    session
        .frame()
        .scene
        .iter()
        .filter(|item| matches!(item, Item::Asset { .. }))
        .count()
}

/// Number of pixels whose colour is within `reach` of `colour` in every channel.
fn pixels_near(pixels: &[u8], colour: [u8; 3], reach: u8) -> usize {
    pixels
        .chunks_exact(4)
        .filter(|pixel| {
            pixel
                .iter()
                .zip(colour)
                .all(|(found, wanted)| found.abs_diff(wanted) <= reach)
        })
        .count()
}

#[test]
fn every_bone_is_uploaded_once_and_drawn_in_every_frame() {
    let Some(gpu) = common::gpu_or_skip("every_bone_is_uploaded_once") else {
        return;
    };
    for name in ARM_LABS {
        let mut session = open(name);
        let bones = session.assets().len();
        // The model draws the shoulder blade, collar bone, humerus, ulna,
        // radius and the bones of the hand: a few dozen surfaces.
        assert!(bones >= 30, "{name} lists only {bones} surfaces");
        let mut viewport = viewport_for(&gpu, &session);
        assert_eq!(viewport.renderer().mesh_count(), bones, "{name}");

        let first = draw(&mut viewport, &session, Theme::Light);
        assert_eq!(placed(&session), bones, "{name}");
        assert_eq!(viewport.renderer().stats().meshes as usize, bones, "{name}");
        let handles = viewport.asset_meshes();

        // Thirty presses of Step: the arm moves, the surfaces stay where
        // they are on the GPU and none is uploaded again.
        let mut last = first.clone();
        for _ in 0..30 {
            session.step();
            assert_eq!(session.error(), None, "{name}");
            last = draw(&mut viewport, &session, Theme::Light);
            assert_eq!(viewport.renderer().stats().meshes as usize, bones, "{name}");
        }
        assert!(last != first, "{name}: stepping did not change the picture");
        assert_eq!(viewport.asset_meshes(), handles, "{name}");
        assert_eq!(viewport.renderer().mesh_count(), bones, "{name}");
        for id in handles {
            let allocations = viewport
                .renderer()
                .mesh_info(id)
                .map(|info| info.buffer_allocations);
            assert_eq!(allocations, Some(1), "{name}");
        }
    }
}

#[test]
fn bones_and_muscles_can_be_seen_in_both_themes() {
    let Some(gpu) = common::gpu_or_skip("bones_and_muscles_can_be_seen") else {
        return;
    };
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("arm-lab-screenshots");
    for name in ARM_LABS {
        for (theme, theme_name) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
            // Ten presses of Step: one second into the run or the sweep.
            let request = ScreenshotRequest {
                lab: name.to_owned(),
                size: SIZE,
                steps: 10,
                theme,
                subject: Subject::Viewport,
                settings: Vec::new(),
                direction: None,
                zoom_percent: None,
                centre_mm: None,
                see_through: false,
                fit_accent: false,
            };
            let shot = match headless::capture_with(&gpu, &request) {
                Ok(shot) => shot,
                Err(error) => panic!("{name} ({theme_name}) could not be captured: {error}"),
            };
            let path = directory.join(format!("{name}-{theme_name}.png"));
            if let Err(error) = headless::write_png(&path, shot.width, shot.height, &shot.rgba) {
                panic!("{name} ({theme_name}) could not be written: {error}");
            }
            assert_eq!(
                shot.labels_visible, shot.labels_total,
                "{name} ({theme_name})"
            );
            assert!(shot.time > 0.9, "{name} ({theme_name}) did not advance");

            // Lit bone is close to the palette's bone colour; a few thousand
            // pixels of it is an arm, not a speck.
            let palette = Palette::of(theme);
            let bone = pixels_near(&shot.rgba, rgb_bytes(palette.bone), 45);
            assert!(
                bone > 1500,
                "{name} ({theme_name}): only {bone} bone-coloured pixels"
            );
            // Muscles are drawn in the muscle colour, which is redder than
            // anything else in these scenes; the whole-arm lab draws the
            // muscle it reads in the accent colour, lit lighter and darker
            // than the palette has it, and the others pale.
            let accent = pixels_near(&shot.rgba, rgb_bytes(palette.accent), 70);
            let muscle = accent
                + shot
                    .rgba
                    .chunks_exact(4)
                    .filter(|pixel| match pixel {
                        [r, g, b, _] => {
                            u16::from(*r) > u16::from(*g) + 50 && u16::from(*r) > u16::from(*b) + 50
                        }
                        _ => false,
                    })
                    .count();
            assert!(
                muscle > 150,
                "{name} ({theme_name}): only {muscle} muscle-coloured pixels"
            );
        }
    }
}

#[test]
fn the_arm_is_drawn_with_every_joint_at_either_end_of_its_range() {
    let Some(gpu) = common::gpu_or_skip("the_arm_is_drawn_with_every_joint") else {
        return;
    };
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("arm-lab-screenshots");
    let mut session = open("whole-arm");
    let mut viewport = viewport_for(&gpu, &session);
    let bones = session.assets().len();
    let limits: Vec<(f64, f64)> = session
        .description()
        .controls
        .iter()
        .map(|control| match &control.kind {
            ControlKind::Range { min, max, .. } => (*min, *max),
            ControlKind::Choice { options } => (0.0, (options.len().max(1) - 1) as f64),
        })
        .collect();
    for (end, pick) in [("low", 0), ("high", 1)] {
        for (index, (low, high)) in limits.iter().enumerate() {
            session.set_control(index, if pick == 0 { *low } else { *high });
            assert_eq!(session.error(), None, "control {index} at its {end} end");
        }
        let pixels = draw(&mut viewport, &session, Theme::Light);
        assert_eq!(viewport.renderer().stats().meshes as usize, bones);
        // The arm has moved a long way from where the camera is framed, but
        // it is one arm: every bone is still placed and something is drawn.
        assert_eq!(placed(&session), bones);
        assert!(common::distinct_colours(&pixels) > 50, "{end} end");
        let path = directory.join(format!("whole-arm-every-joint-{end}.png"));
        if let Err(error) = headless::write_png(&path, SIZE[0], SIZE[1], &pixels) {
            panic!("the picture could not be written: {error}");
        }
    }
}
