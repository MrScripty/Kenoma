//! The viewport drawing lab scenes on a real GPU: lab meshes are kept on the
//! GPU between frames and only re-uploaded when their triangles change, and a
//! lab's named surfaces are uploaded once and only moved afterwards.

mod common;

use biomech_labs::view::{Camera, Item, MeshAsset, Role};
use kenoma_desktop::lab_scene;
use kenoma_desktop::theme::{Palette, Theme};
use kenoma_desktop::viewport::{Viewport, ViewportError};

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
    if let Err(error) = viewport.draw_lab(items, palette, SIZE, 1.0, 0.0) {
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
    let result = viewport.draw_lab(&[broken], Palette::of(Theme::Light), SIZE, 1.0, 0.0);
    let message = result.err().map(|error| error.to_string());
    assert!(
        message
            .as_deref()
            .is_some_and(|message| message.contains("vertex 7")),
        "got {message:?}"
    );
}

/// A small square in the asset's own xy plane, 0.5 m on a side, centred on
/// the asset's origin.
fn tile(name: &str) -> MeshAsset {
    MeshAsset {
        name: name.into(),
        vertices: vec![
            [-0.25, -0.25, 0.0],
            [0.25, -0.25, 0.0],
            [0.25, 0.25, 0.0],
            [-0.25, 0.25, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// The named asset with its axes along the world's and its origin at `origin`.
fn place(name: &str, origin: [f64; 3], role: Role) -> Item {
    Item::Asset {
        name: name.into(),
        origin,
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        scale: 1.0,
        role,
    }
}

/// Number of pixels that are not the white background.
fn drawn_pixels(pixels: &[u8]) -> usize {
    pixels
        .chunks_exact(4)
        .filter(|pixel| *pixel != [255, 255, 255, 255])
        .count()
}

/// How many times each named asset has had GPU buffers allocated.
fn asset_allocations(viewport: &Viewport) -> Vec<u32> {
    viewport
        .asset_meshes()
        .into_iter()
        .filter_map(|id| viewport.renderer().mesh_info(id))
        .map(|info| info.buffer_allocations)
        .collect()
}

#[test]
fn a_named_asset_is_uploaded_once_and_only_moved_afterwards() {
    let Some(gpu) = common::gpu_or_skip("a_named_asset_is_uploaded_once") else {
        return;
    };
    let mut viewport = viewport(&gpu);
    if let Err(error) = viewport.set_assets(&[tile("tile")]) {
        panic!("the asset could not be prepared: {error}");
    }
    // The surface is on the GPU before any frame places it.
    assert_eq!(viewport.renderer().mesh_count(), 1);
    assert_eq!(asset_allocations(&viewport), [1]);

    // Placed at the centre, the muscle-coloured tile covers the middle pixel.
    let centred = draw(&mut viewport, &[place("tile", [0.0; 3], Role::Muscle)]);
    let [r, g, b, _] = common::pixel(&centred, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
    assert!(r > g && r > b, "middle pixel is ({r}, {g}, {b})");
    assert_eq!(viewport.renderer().stats().meshes, 1);

    // Sixty frames with the tile somewhere else in each: nothing new is
    // allocated and no further mesh appears.
    let handles = viewport.asset_meshes();
    for step in 1..=60 {
        let x = f64::from(step) * 0.01;
        draw(&mut viewport, &[place("tile", [x, 0.0, 0.0], Role::Muscle)]);
    }
    let moved = draw(
        &mut viewport,
        &[place("tile", [1.0, 0.8, 0.0], Role::Muscle)],
    );
    assert!(
        moved != centred,
        "moving the tile should change the picture"
    );
    let [r, g, b, _] = common::pixel(&moved, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
    assert_eq!([r, g, b], [255, 255, 255], "the tile has left the middle");
    assert_eq!(viewport.asset_meshes(), handles);
    assert_eq!(asset_allocations(&viewport), [1]);
    assert_eq!(viewport.renderer().mesh_count(), 1);

    // One asset may be placed several times in a frame: one upload, two draws.
    let twice = draw(
        &mut viewport,
        &[
            place("tile", [-0.6, 0.0, 0.0], Role::Bone),
            place("tile", [0.6, 0.0, 0.0], Role::Bone),
        ],
    );
    assert_eq!(viewport.renderer().stats().meshes, 2);
    assert_eq!(viewport.renderer().mesh_count(), 1);
    let once = draw(
        &mut viewport,
        &[place("tile", [-0.6, 0.0, 0.0], Role::Bone)],
    );
    assert!(drawn_pixels(&twice) > drawn_pixels(&once) * 3 / 2);

    // Doubling the scale quadruples the area the tile covers.
    let large = Item::Asset {
        name: "tile".into(),
        origin: [-0.6, 0.0, 0.0],
        axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        scale: 2.0,
        role: Role::Bone,
    };
    let enlarged = drawn_pixels(&draw(&mut viewport, &[large])) as f64;
    let ratio = enlarged / drawn_pixels(&once) as f64;
    assert!((3.0..5.0).contains(&ratio), "area ratio {ratio}");
}

#[test]
fn assets_are_replaced_when_another_lab_is_opened() {
    let Some(gpu) = common::gpu_or_skip("assets_are_replaced") else {
        return;
    };
    let mut viewport = viewport(&gpu);
    if let Err(error) = viewport.set_assets(&[tile("first"), tile("second")]) {
        panic!("the assets could not be prepared: {error}");
    }
    assert_eq!(viewport.renderer().mesh_count(), 2);
    draw(&mut viewport, &[place("second", [0.0; 3], Role::Bone)]);

    // The next lab's surfaces take their place; the old ones are freed.
    if let Err(error) = viewport.set_assets(&[tile("third")]) {
        panic!("the assets could not be replaced: {error}");
    }
    assert_eq!(viewport.renderer().mesh_count(), 1);
    let palette = Palette::of(Theme::Light);
    let stale = viewport.draw_lab(
        &[place("second", [0.0; 3], Role::Bone)],
        palette,
        SIZE,
        1.0,
        0.0,
    );
    assert_eq!(
        stale.err(),
        Some(ViewportError::UnknownAsset("second".into()))
    );
    // A lab without assets leaves none behind.
    assert_eq!(viewport.set_assets(&[]), Ok(()));
    assert_eq!(viewport.renderer().mesh_count(), 0);
}

#[test]
fn a_bad_asset_list_is_an_error_and_leaves_no_surface_behind() {
    let Some(gpu) = common::gpu_or_skip("a_bad_asset_list_is_an_error") else {
        return;
    };
    let mut viewport = viewport(&gpu);
    assert_eq!(
        viewport.set_assets(&[tile("tile"), tile("tile")]),
        Err(ViewportError::DuplicateAsset("tile".into()))
    );
    assert_eq!(viewport.renderer().mesh_count(), 0);

    let mut broken = tile("broken");
    broken.triangles.push([0, 1, 9]);
    let message = viewport
        .set_assets(&[tile("good"), broken])
        .err()
        .map(|error| error.to_string());
    assert!(
        message
            .as_deref()
            .is_some_and(|message| message.contains("vertex 9")),
        "got {message:?}"
    );
    assert_eq!(viewport.renderer().mesh_count(), 0);
    assert!(viewport.asset_meshes().is_empty());
}
