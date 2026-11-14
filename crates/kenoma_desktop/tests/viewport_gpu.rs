//! The viewport drawing lab scenes on a real GPU: lab meshes are kept on the
//! GPU between frames and only re-uploaded when their triangles change.

mod common;

use biomech_labs::view::{Camera, Item, Role};
use kenoma_desktop::lab_scene;
use kenoma_desktop::theme::{Palette, Theme};
use kenoma_desktop::viewport::Viewport;

const SIZE: [u32; 2] = [200, 200];

/// A square sheet in the xy plane, raised by `lift` metres at its middle.
fn sheet(role: Role, lift: f64) -> Item {
    Item::Mesh {
        vertices: vec![
            [-1.0, -1.0, 0.0],
            [1.0, -1.0, 0.0],
            [1.0, 1.0, 0.0],
            [-1.0, 1.0, 0.0],
            [0.0, 0.0, lift],
        ],
        triangles: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        role,
    }
}

fn viewport(gpu: &kenoma_desktop::gpu::Gpu) -> Viewport {
    let mut viewport = Viewport::new(&gpu.device, &gpu.queue);
    viewport.camera_mut().set_home(lab_scene::framing(&Camera {
        target: [0.0, 0.0, 0.0],
        extent: [3.0, 3.0],
        azimuth: 20.0,
        elevation: 25.0,
    }));
    viewport
}

/// Draws `items` and returns the pixels.
fn draw(viewport: &mut Viewport, items: &[Item]) -> Vec<u8> {
    let palette = Palette::of(Theme::Light);
    if let Err(error) = viewport.draw_lab(items, palette, SIZE, 1.0) {
        panic!("the scene could not be drawn: {error}");
    }
    match viewport.read_pixels() {
        Ok(pixels) => pixels,
        Err(error) => panic!("the frame could not be read back: {error}"),
    }
}

/// How many times each lab mesh has had GPU buffers allocated.
fn allocations(viewport: &Viewport) -> Vec<u32> {
    viewport
        .lab_meshes()
        .into_iter()
        .filter_map(|id| viewport.renderer().mesh_info(id))
        .map(|info| info.buffer_allocations)
        .collect()
}

#[test]
fn a_lab_mesh_that_only_moves_is_updated_in_place() {
    let Some(gpu) = common::gpu_or_skip("a_lab_mesh_that_only_moves") else {
        return;
    };
    let mut viewport = viewport(&gpu);

    let flat = draw(&mut viewport, &[sheet(Role::Muscle, 0.0)]);
    assert_eq!(allocations(&viewport), [1]);
    assert_eq!(viewport.renderer().stats().meshes, 1);
    // The sheet covers the middle of the view in the muscle colour: red-dominant.
    let [r, g, b, _] = common::pixel(&flat, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
    assert!(r > g && r > b, "middle pixel is ({r}, {g}, {b})");

    // Same triangles, different positions: the picture changes, the buffers do not.
    let raised = draw(&mut viewport, &[sheet(Role::Muscle, 0.8)]);
    assert!(
        raised != flat,
        "raising the middle should change the picture"
    );
    assert_eq!(allocations(&viewport), [1]);
    assert_eq!(viewport.renderer().mesh_count(), 1);
}

#[test]
fn a_lab_mesh_whose_triangles_change_is_uploaded_again() {
    let Some(gpu) = common::gpu_or_skip("a_lab_mesh_whose_triangles_change") else {
        return;
    };
    let mut viewport = viewport(&gpu);
    draw(&mut viewport, &[sheet(Role::Muscle, 0.0)]);

    // One triangle fewer: same handle, new buffers.
    let before = viewport.lab_meshes();
    let fewer = match sheet(Role::Muscle, 0.0) {
        Item::Mesh {
            vertices,
            mut triangles,
            role,
        } => {
            triangles.pop();
            Item::Mesh {
                vertices,
                triangles,
                role,
            }
        }
        other => other,
    };
    draw(&mut viewport, &[fewer]);
    assert_eq!(viewport.lab_meshes(), before);
    assert_eq!(allocations(&viewport), [2]);
    let triangles = viewport
        .lab_meshes()
        .first()
        .and_then(|id| viewport.renderer().mesh_info(*id))
        .map(|info| info.triangle_count);
    assert_eq!(triangles, Some(3));
}

#[test]
fn lab_meshes_come_and_go_with_the_scene() {
    let Some(gpu) = common::gpu_or_skip("lab_meshes_come_and_go") else {
        return;
    };
    let mut viewport = viewport(&gpu);

    draw(
        &mut viewport,
        &[sheet(Role::Muscle, 0.0), sheet(Role::Reference, 0.5)],
    );
    assert_eq!(viewport.renderer().mesh_count(), 2);
    // The reference sheet is see-through, so it is drawn blended.
    assert_eq!(viewport.renderer().stats().meshes, 2);

    // A scene with one mesh fewer frees the one that is gone.
    draw(&mut viewport, &[sheet(Role::Muscle, 0.0)]);
    assert_eq!(viewport.renderer().mesh_count(), 1);

    // A mesh with nothing to draw is skipped rather than reported as an error.
    let empty = Item::Mesh {
        vertices: Vec::new(),
        triangles: Vec::new(),
        role: Role::Bone,
    };
    let background = draw(&mut viewport, &[empty]);
    assert_eq!(viewport.renderer().mesh_count(), 0);
    assert!(background
        .chunks_exact(4)
        .all(|pixel| pixel == [255, 255, 255, 255]));
    assert_eq!(viewport.frames_rendered(), 3);
}

#[test]
fn a_lab_mesh_with_a_bad_index_is_an_error_not_a_crash() {
    let Some(gpu) = common::gpu_or_skip("a_lab_mesh_with_a_bad_index") else {
        return;
    };
    let mut viewport = viewport(&gpu);
    let broken = Item::Mesh {
        vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 7]],
        role: Role::Bone,
    };
    let result = viewport.draw_lab(&[broken], Palette::of(Theme::Light), SIZE, 1.0);
    let message = result.err().map(|error| error.to_string());
    assert!(
        message
            .as_deref()
            .is_some_and(|message| message.contains("vertex 7")),
        "got {message:?}"
    );
}
