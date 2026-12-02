//! The headless screenshot path, run for every lab the application lists,
//! and the interface laid out without a window.

mod common;

use std::path::Path;
use std::sync::Arc;

use kenoma_desktop::headless::{self, HeadlessError, ScreenshotRequest, Subject};
use kenoma_desktop::scene3d::COLOR_FORMAT;
use kenoma_desktop::theme::{rgb_bytes, Palette, Theme};
use kenoma_desktop::workbench::{Graphics, Workbench};

const SIZE: [u32; 2] = [640, 400];
const WINDOW_SIZE: [u32; 2] = [1280, 800];

/// The lab's 3D viewport after twenty presses of Step.
fn request(lab: &str, theme: Theme) -> ScreenshotRequest {
    ScreenshotRequest {
        lab: lab.to_owned(),
        size: SIZE,
        steps: 20,
        theme,
        subject: Subject::Viewport,
        settings: Vec::new(),
        direction: None,
        zoom_percent: None,
        centre_mm: None,
        see_through: false,
        fit_accent: false,
    }
}

#[test]
fn every_lab_renders_to_a_png_of_the_requested_size_that_is_not_flat() {
    let Some(gpu) = common::gpu_or_skip("every_lab_renders_to_a_png") else {
        return;
    };
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("lab-screenshots");
    let labs = biomech_labs::names();
    assert!(!labs.is_empty(), "there should be labs to render");

    for name in labs {
        for (theme, theme_name) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
            let shot = match headless::capture_with(&gpu, &request(name, theme)) {
                Ok(shot) => shot,
                Err(error) => panic!("{name} ({theme_name}) could not be captured: {error}"),
            };
            let path = directory.join(format!("{name}-{theme_name}.png"));
            if let Err(error) = headless::write_png(&path, shot.width, shot.height, &shot.rgba) {
                panic!("{name} ({theme_name}) could not be written: {error}");
            }

            // What is on disk is the image that was rendered, at the size asked for.
            let (width, height, pixels) = common::read_png(&path);
            assert_eq!([width, height], SIZE, "{name} ({theme_name})");
            assert!(
                pixels == shot.rgba,
                "{name} ({theme_name}) changed when written"
            );

            // A drawn scene has shaded solids, anti-aliased lines and text: far
            // more than a handful of colours.
            let colours = common::distinct_colours(&pixels);
            assert!(
                colours > 100,
                "{name} ({theme_name}) has only {colours} distinct colours"
            );

            // The corner is empty background in the theme's colour.
            let [r, g, b] = rgb_bytes(Palette::of(theme).background);
            assert_eq!(
                common::pixel(&pixels, width, 2, 2),
                [r, g, b, 255],
                "{name} ({theme_name}) background"
            );

            // Every lab labels what it draws, and the default view shows the labels.
            assert!(shot.labels_total > 0, "{name} has no labels");
            assert_eq!(
                shot.labels_visible, shot.labels_total,
                "{name} ({theme_name}) hides some labels in its default view"
            );
            // Twenty presses of Step, each six frames of the lab's frame interval.
            assert!(shot.time > 0.0, "{name} did not advance");
        }
    }
}

#[test]
fn every_lab_renders_as_a_whole_window() {
    let Some(gpu) = common::gpu_or_skip("every_lab_renders_as_a_whole_window") else {
        return;
    };
    for name in biomech_labs::names() {
        for (theme, theme_name) in [(Theme::Light, "light"), (Theme::Dark, "dark")] {
            let shot = match headless::capture_with(
                &gpu,
                &ScreenshotRequest {
                    size: WINDOW_SIZE,
                    subject: Subject::Window,
                    ..request(name, theme)
                },
            ) {
                Ok(shot) => shot,
                Err(error) => panic!("{name} ({theme_name}) window could not be captured: {error}"),
            };
            assert_eq!([shot.width, shot.height], WINDOW_SIZE);
            assert_eq!(
                shot.rgba.len(),
                WINDOW_SIZE[0] as usize * WINDOW_SIZE[1] as usize * 4
            );
            // Text, widgets, the 3D view and plots together.
            let colours = common::distinct_colours(&shot.rgba);
            assert!(
                colours > 500,
                "{name} ({theme_name}) window has only {colours} distinct colours"
            );
            // The viewport inside the window drew the lab's labels.
            assert!(shot.labels_total > 0);
            assert_eq!(
                shot.labels_visible, shot.labels_total,
                "{name} ({theme_name})"
            );
            assert!(
                shot.time > 0.0,
                "{name} ({theme_name}) window did not advance"
            );
            // Light and dark windows are, overall, light and dark.
            let brightness: u64 = shot
                .rgba
                .chunks_exact(4)
                .map(|pixel| pixel.iter().take(3).map(|c| u64::from(*c)).sum::<u64>())
                .sum();
            let mean = brightness / (3 * u64::from(WINDOW_SIZE[0]) * u64::from(WINDOW_SIZE[1]));
            match theme {
                Theme::Light => assert!(mean > 180, "{name} light window mean {mean}"),
                Theme::Dark => assert!(mean < 80, "{name} dark window mean {mean}"),
            }
        }
    }
}

#[test]
fn panels_keep_their_size_from_frame_to_frame() {
    let Some(gpu) = common::gpu_or_skip("panels_keep_their_size") else {
        return;
    };
    // The interface, laid out for 40 consecutive frames with no input. A
    // resizable egui panel takes the size of its contents, so contents that
    // do not claim exactly the panel's size make it creep; this checks that
    // every panel is still at the size it started with.
    let egui_renderer = egui_wgpu::Renderer::new(
        &gpu.device,
        COLOR_FORMAT,
        egui_wgpu::RendererOptions::default(),
    );
    let mut workbench = Workbench::new(Graphics {
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        egui_renderer: Arc::new(egui::mutex::RwLock::new(egui_renderer)),
    });
    // A lab with plots, so that all three panels are shown.
    assert!(workbench.select_named("force"));
    let context = egui::Context::default();
    let screen = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(WINDOW_SIZE[0] as f32, WINDOW_SIZE[1] as f32),
    );
    for frame in 0..40 {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(f64::from(frame) / 60.0),
            ..egui::RawInput::default()
        };
        // Only the layout matters here; nothing is painted.
        let _ = context.run_ui(input, |ui| workbench.ui(ui));
    }

    let size_of = |panel: &str| {
        egui::containers::panel::PanelState::load(&context, egui::Id::new(panel))
            .map(|state| state.size())
    };
    let labs = size_of("labs");
    let inspector = size_of("inspector");
    let plots = size_of("plots");
    assert!(
        labs.is_some_and(|size| (size.x - 240.0).abs() <= 1.0),
        "lab list is {labs:?}"
    );
    assert!(
        inspector.is_some_and(|size| (size.x - 340.0).abs() <= 1.0),
        "inspector is {inspector:?}"
    );
    assert!(
        plots.is_some_and(|size| (size.y - 300.0).abs() <= 1.0),
        "plots panel is {plots:?}"
    );
    assert_eq!(workbench.take_problems(), Vec::<String>::new());
    // The 3D viewport rendered on every layout. egui may lay a frame out
    // more than once (it does for the first), so there are at least 40.
    assert!(workbench.viewport().frames_rendered() >= 40);
}

#[test]
fn labels_are_part_of_the_image() {
    let Some(gpu) = common::gpu_or_skip("labels_are_part_of_the_image") else {
        return;
    };
    // The force lab at rest draws only its ruler, the mass, and one force
    // arrow, all on or above the ruler. Its ruler labels hang below the
    // ruler where nothing else is drawn, so dark text pixels there can only
    // come from the labels.
    let shot = match headless::capture_with(
        &gpu,
        &ScreenshotRequest {
            steps: 0,
            ..request("force", Theme::Light)
        },
    ) {
        Ok(shot) => shot,
        Err(error) => panic!("the force lab could not be captured: {error}"),
    };
    let [text_r, text_g, text_b] = rgb_bytes(Palette::LIGHT.text);
    // The view is 640 px wide for 11.5 m, about 56 px per metre. The ruler is
    // 0.5 m below the view's centre (28 px) and the "0 m" label 1 m below it
    // (56 px), under the middle of the ruler. Search a strip that starts
    // clear of the ruler and spans the label.
    let (centre_x, centre_y) = (SIZE[0] / 2, SIZE[1] / 2);
    let mut text_pixels = 0;
    for y in centre_y + 40..centre_y + 80 {
        for x in centre_x - 30..centre_x + 30 {
            let [r, g, b, _] = common::pixel(&shot.rgba, shot.width, x, y);
            let near = |a: u8, b: u8| a.abs_diff(b) < 40;
            if near(r, text_r) && near(g, text_g) && near(b, text_b) {
                text_pixels += 1;
            }
        }
    }
    assert!(
        text_pixels >= 10,
        "expected the `0 m` ruler label below the ruler, found {text_pixels} text-coloured pixels"
    );
}

#[test]
fn an_unknown_lab_is_reported_not_rendered() {
    let Some(gpu) = common::gpu_or_skip("an_unknown_lab_is_reported") else {
        return;
    };
    let result = headless::capture_with(&gpu, &request("no-such-lab", Theme::Light));
    assert!(matches!(result, Err(HeadlessError::Lab(_))));
}

#[test]
fn an_impossible_image_size_is_reported() {
    let Some(gpu) = common::gpu_or_skip("an_impossible_image_size_is_reported") else {
        return;
    };
    let result = headless::capture_with(
        &gpu,
        &ScreenshotRequest {
            size: [0, 400],
            ..request("force", Theme::Light)
        },
    );
    assert!(matches!(result, Err(HeadlessError::Viewport(_))));
}
