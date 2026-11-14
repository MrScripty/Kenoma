//! The 3D renderer on a real GPU: shading, depth, blending order, line
//! thickness, and the in-place update path for large deforming meshes.

mod common;

use std::time::Instant;

use glam::{Mat4, Vec2, Vec3};
use kenoma_desktop::gpu::Gpu;
use kenoma_desktop::scene3d::{
    Environment, Framing, MeshData, MeshError, OrbitCamera, RenderError, Renderer, RendererOptions,
    Rgba, Scene,
};

const SIZE: u32 = 256;
const RED: Rgba = Rgba::linear(1.0, 0.0, 0.0);
const BLUE: Rgba = Rgba::linear(0.0, 0.0, 1.0);

/// A camera on the +z axis looking at the origin, with a 4 m square in view.
fn front_camera() -> OrbitCamera {
    let mut camera = OrbitCamera::new(Framing {
        target: Vec3::ZERO,
        extent: Vec2::new(4.0, 4.0),
        azimuth: 0.0,
        elevation: 0.0,
    });
    camera.set_aspect(SIZE as f32, SIZE as f32);
    camera
}

fn renderer(gpu: &Gpu) -> Renderer {
    Renderer::new(&gpu.device, &gpu.queue, RendererOptions::default())
}

/// Renders `scene` from the front on white and returns the pixels.
fn draw(renderer: &mut Renderer, scene: &Scene, pixels_per_point: f32) -> Vec<u8> {
    let view = front_camera().view();
    if let Err(error) = renderer.render(
        [SIZE, SIZE],
        pixels_per_point,
        &view,
        scene,
        &Environment::default(),
    ) {
        panic!("the scene could not be rendered: {error}");
    }
    match renderer.read_pixels() {
        Ok(pixels) => pixels,
        Err(error) => panic!("the frame could not be read back: {error}"),
    }
}

fn centre(pixels: &[u8]) -> [u8; 4] {
    common::pixel(pixels, SIZE, SIZE / 2, SIZE / 2)
}

fn brightness([r, g, b, _]: [u8; 4]) -> u32 {
    u32::from(r) + u32::from(g) + u32::from(b)
}

#[test]
fn an_empty_scene_is_the_background_colour_everywhere() {
    let Some(gpu) = common::gpu_or_skip("an_empty_scene_is_the_background") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let view = front_camera().view();
    let environment = Environment::studio(Rgba::from_srgb_hex(0x161923));
    let drawn = renderer.render([SIZE, 64], 1.0, &view, &Scene::new(), &environment);
    assert!(drawn.is_ok());
    assert_eq!(renderer.target_size(), Some([SIZE, 64]));
    let pixels = match renderer.read_pixels() {
        Ok(pixels) => pixels,
        Err(error) => panic!("the frame could not be read back: {error}"),
    };
    assert_eq!(pixels.len(), SIZE as usize * 64 * 4);
    assert!(pixels
        .chunks_exact(4)
        .all(|pixel| pixel == [0x16, 0x19, 0x23, 0xff]));
}

#[test]
fn a_sphere_is_lit_from_above() {
    let Some(gpu) = common::gpu_or_skip("a_sphere_is_lit_from_above") else {
        return;
    };
    let mut scene = Scene::new();
    scene.sphere(Vec3::ZERO, 1.0, Rgba::from_srgb_hex(0xd9d2c0));
    let pixels = draw(&mut renderer(&gpu), &scene, 1.0);

    // The 4 m view is 256 px tall, so the 2 m sphere covers rows 64 to 192.
    let top = common::pixel(&pixels, SIZE, SIZE / 2, 80);
    let middle = centre(&pixels);
    let bottom = common::pixel(&pixels, SIZE, SIZE / 2, 176);
    let outside = common::pixel(&pixels, SIZE, 8, 8);
    assert_eq!(outside, [255, 255, 255, 255]);
    // Sky and sun light the top; only the dimmer ground light reaches the underside.
    assert!(brightness(top) > brightness(middle));
    assert!(brightness(middle) > brightness(bottom));
    assert!(brightness(bottom) > 0, "the underside is dim, not black");
    // The bone colour is warm: more red than blue everywhere on the sphere.
    assert!(top[0] > top[2] && bottom[0] > bottom[2]);
}

#[test]
fn the_nearer_opaque_solid_hides_the_farther_one_in_either_order() {
    let Some(gpu) = common::gpu_or_skip("the_nearer_opaque_solid_hides_the_farther") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let near = (Vec3::new(0.0, 0.0, 1.0), 0.5, RED);
    let far = (Vec3::new(0.0, 0.0, -1.0), 1.0, BLUE);
    for order in [[near, far], [far, near]] {
        let mut scene = Scene::new();
        for (center, radius, color) in order {
            scene.sphere(center, radius, color);
        }
        let pixels = draw(&mut renderer, &scene, 1.0);
        // A faint white highlight adds a little to every channel, hence "< 40".
        let [r, _, b, _] = centre(&pixels);
        assert!(
            r > 100 && b < 40,
            "the near red sphere should cover the centre"
        );
        // Off-centre, beyond the small near sphere, the far blue one shows.
        let [r, _, b, _] = common::pixel(&pixels, SIZE, SIZE / 2 + 50, SIZE / 2);
        assert!(
            b > 100 && r < 40,
            "the far blue sphere should show around it"
        );
    }
}

#[test]
fn translucent_solids_are_blended_far_to_near_in_any_insertion_order() {
    let Some(gpu) = common::gpu_or_skip("translucent_solids_are_blended_far_to_near") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let near = (Vec3::new(0.0, 0.0, 1.0), 0.8, RED.with_opacity(0.5));
    let far = (Vec3::new(0.0, 0.0, -1.0), 0.8, BLUE.with_opacity(0.5));
    let render = |renderer: &mut Renderer, solids: &[(Vec3, f32, Rgba)]| {
        let mut scene = Scene::new();
        for (center, radius, color) in solids {
            scene.sphere(*center, *radius, *color);
        }
        draw(renderer, &scene, 1.0)
    };

    let near_first = render(&mut renderer, &[near, far]);
    let far_first = render(&mut renderer, &[far, near]);
    assert!(
        near_first == far_first,
        "draw order must not depend on insertion order"
    );

    // Both show at the centre: half-clear red over half-clear blue over white.
    let both = centre(&near_first);
    let only_near = centre(&render(&mut renderer, &[near]));
    let only_far = centre(&render(&mut renderer, &[far]));
    // Behind the red sphere, blue replaces white: less green comes through.
    assert!(both[1] < only_near[1], "the far blue sphere shows through");
    // In front of the blue sphere, red is added.
    assert!(
        both[0] > only_far[0],
        "the near red sphere tints the result"
    );
    // The near sphere is drawn last, so it dominates: more red than blue.
    assert!(both[0] > both[2]);
}

#[test]
fn a_translucent_solid_lets_an_opaque_one_behind_it_show_through() {
    let Some(gpu) = common::gpu_or_skip("a_translucent_solid_lets_an_opaque_one_show") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let mut scene = Scene::new();
    // Listed translucent-first on purpose: opaque geometry is still drawn first.
    scene.sphere(Vec3::new(0.0, 0.0, 1.0), 0.8, RED.with_opacity(0.5));
    scene.sphere(Vec3::new(0.0, 0.0, -1.0), 0.8, BLUE);
    let [r, _, b, _] = centre(&draw(&mut renderer, &scene, 1.0));
    assert!(
        r > 40 && b > 40,
        "expected a red-over-blue mix, got r={r} b={b}"
    );
}

/// How many rows of the middle column a horizontal line covers.
fn rows_covered(pixels: &[u8]) -> usize {
    (0..SIZE)
        .filter(|y| brightness(common::pixel(pixels, SIZE, SIZE / 2, *y)) < 3 * 200)
        .count()
}

#[test]
fn lines_keep_their_pixel_width_at_any_distance() {
    let Some(gpu) = common::gpu_or_skip("lines_keep_their_pixel_width") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let black = Rgba::linear(0.0, 0.0, 0.0);
    let line_at = |renderer: &mut Renderer, z: f32, pixels_per_point: f32| {
        let mut scene = Scene::new();
        scene.segment(
            Vec3::new(-50.0, 0.0, z),
            Vec3::new(50.0, 0.0, z),
            6.0,
            black,
        );
        rows_covered(&draw(renderer, &scene, pixels_per_point))
    };

    // The same 6 px line near the camera and 40 m behind the target.
    let near = line_at(&mut renderer, 2.0, 1.0);
    let far = line_at(&mut renderer, -40.0, 1.0);
    assert!((5..=7).contains(&near), "near line covers {near} rows");
    assert!((5..=7).contains(&far), "far line covers {far} rows");
    // Twice the pixel density doubles the physical thickness.
    let dense = line_at(&mut renderer, 0.0, 2.0);
    assert!((11..=13).contains(&dense), "dense line covers {dense} rows");
}

#[test]
fn a_line_that_passes_behind_the_camera_is_clipped_not_smeared() {
    let Some(gpu) = common::gpu_or_skip("a_line_that_passes_behind_the_camera") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let mut scene = Scene::new();
    // From in front of the camera, through it, to far behind it.
    let behind = front_camera().eye() + Vec3::new(0.0, 0.5, 30.0);
    scene.segment(
        Vec3::new(0.0, 0.5, 0.0),
        behind,
        4.0,
        Rgba::linear(0.0, 0.0, 0.0),
    );
    let pixels = draw(&mut renderer, &scene, 1.0);
    let dark = pixels
        .chunks_exact(4)
        .filter(|pixel| pixel.iter().take(3).all(|channel| *channel < 128))
        .count();
    // The visible part is a short streak upwards from just above the centre,
    // not a band across the view: well under a twentieth of the pixels.
    assert!(dark > 0, "the part in front of the camera should be drawn");
    assert!(dark < (SIZE * SIZE / 20) as usize, "{dark} dark pixels");
}

/// A flat square grid in the xy plane, `cells` squares on a side, 3 m wide.
fn grid(cells: u32) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let side = cells + 1;
    let mut positions = Vec::with_capacity((side * side) as usize);
    for row in 0..side {
        for column in 0..side {
            positions.push([
                3.0 * column as f32 / cells as f32 - 1.5,
                3.0 * row as f32 / cells as f32 - 1.5,
                0.0,
            ]);
        }
    }
    let mut triangles = Vec::with_capacity((2 * cells * cells) as usize);
    for row in 0..cells {
        for column in 0..cells {
            let a = row * side + column;
            let b = a + side;
            triangles.push([a, a + 1, b + 1]);
            triangles.push([a, b + 1, b]);
        }
    }
    (positions, triangles)
}

/// Bends the grid into a travelling ripple.
fn ripple(rest: &[[f32; 3]], phase: f32, out: &mut Vec<[f32; 3]>) {
    out.clear();
    out.extend(
        rest.iter()
            .map(|[x, y, _]| [*x, *y, 0.3 * (4.0 * x + phase).sin() * (4.0 * y).cos()]),
    );
}

#[test]
fn a_half_million_triangle_mesh_deforms_without_reallocating() {
    let Some(gpu) = common::gpu_or_skip("a_half_million_triangle_mesh_deforms") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    // 500 × 500 squares: 251,001 vertices and 500,000 triangles.
    let (rest, triangles) = grid(500);
    assert_eq!(triangles.len(), 500_000);

    let started = Instant::now();
    let mesh = match renderer.create_mesh(&MeshData {
        positions: &rest,
        normals: None,
        triangles: &triangles,
    }) {
        Ok(mesh) => mesh,
        Err(error) => panic!("the mesh could not be created: {error}"),
    };
    let created_in = started.elapsed();
    let color = Rgba::from_srgb_hex(0xb5483c);
    let mut scene = Scene::new();
    scene.mesh(mesh, Mat4::IDENTITY, color);

    let flat = draw(&mut renderer, &scene, 1.0);
    assert!(renderer.stats().triangles >= 500_000);
    let [r, g, b, _] = centre(&flat);
    assert!(r > g && r > b, "the flat sheet shows the mesh colour");

    // Deform it for several frames. Only vertex data is sent each frame.
    const FRAMES: u32 = 8;
    let mut moved = Vec::new();
    let mut previous = flat;
    let mut update_time = std::time::Duration::ZERO;
    let mut frame_time = std::time::Duration::ZERO;
    for frame in 0..FRAMES {
        ripple(&rest, 0.7 * (frame + 1) as f32, &mut moved);
        let frame_started = Instant::now();
        if let Err(error) = renderer.update_mesh_vertices(mesh, &moved, None) {
            panic!("frame {frame}: the vertices could not be updated: {error}");
        }
        update_time += frame_started.elapsed();
        let view = front_camera().view();
        let drawn = renderer.render([SIZE, SIZE], 1.0, &view, &scene, &Environment::default());
        assert!(drawn.is_ok(), "frame {frame} should render");
        frame_time += frame_started.elapsed();

        let pixels = match renderer.read_pixels() {
            Ok(pixels) => pixels,
            Err(error) => panic!("frame {frame} could not be read back: {error}"),
        };
        assert!(pixels != previous, "frame {frame} should look different");
        previous = pixels;
    }
    let info = renderer.mesh_info(mesh);
    assert_eq!(info.map(|info| info.buffer_allocations), Some(1));
    assert_eq!(info.map(|info| info.vertex_count), Some(rest.len()));
    assert_eq!(info.map(|info| info.triangle_count), Some(500_000));
    common::report(&format!(
        "500,000-triangle mesh on {}: created in {:.1} ms; per frame {:.1} ms to recompute \
         normals and queue the upload, {:.1} ms including the draw submission ({} build)",
        gpu.describe(),
        created_in.as_secs_f64() * 1e3,
        update_time.as_secs_f64() * 1e3 / f64::from(FRAMES),
        frame_time.as_secs_f64() * 1e3 / f64::from(FRAMES),
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    ));

    // Supplying normals skips the recomputation; flat normals give flat shading again.
    let facing = vec![[0.0, 0.0, 1.0]; rest.len()];
    assert_eq!(
        renderer.update_mesh_vertices(mesh, &rest, Some(&facing)),
        Ok(())
    );

    // The in-place path refuses a different vertex count; replacing allocates.
    assert_eq!(
        renderer.update_mesh_vertices(mesh, rest.get(..100).unwrap_or_default(), None),
        Err(MeshError::VertexCountChanged {
            expected: rest.len(),
            received: 100,
        })
    );
    let (small, small_triangles) = grid(4);
    let replaced = renderer.replace_mesh(
        mesh,
        &MeshData {
            positions: &small,
            normals: None,
            triangles: &small_triangles,
        },
    );
    assert_eq!(replaced, Ok(()));
    let info = renderer.mesh_info(mesh);
    assert_eq!(info.map(|info| info.buffer_allocations), Some(2));
    assert_eq!(info.map(|info| info.triangle_count), Some(32));

    // A removed mesh cannot be drawn or updated, and its handle stays dead
    // even after its slot is reused.
    assert!(renderer.remove_mesh(mesh));
    assert!(!renderer.remove_mesh(mesh));
    assert_eq!(renderer.mesh_count(), 0);
    let view = front_camera().view();
    assert_eq!(
        renderer.render([SIZE, SIZE], 1.0, &view, &scene, &Environment::default()),
        Err(RenderError::UnknownMesh)
    );
    let reused = renderer.create_mesh(&MeshData {
        positions: &small,
        normals: None,
        triangles: &small_triangles,
    });
    assert!(reused.is_ok_and(|id| id != mesh));
    assert_eq!(
        renderer.update_mesh_vertices(mesh, &small, None),
        Err(MeshError::UnknownMesh)
    );
}

#[test]
fn a_mesh_is_double_sided_and_takes_its_colour_and_opacity_per_draw() {
    let Some(gpu) = common::gpu_or_skip("a_mesh_is_double_sided") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let (positions, triangles) = grid(2);
    let mesh = match renderer.create_mesh(&MeshData {
        positions: &positions,
        normals: None,
        triangles: &triangles,
    }) {
        Ok(mesh) => mesh,
        Err(error) => panic!("the mesh could not be created: {error}"),
    };

    // Seen from the front and, turned half way round, from the back: the
    // same shading either way, because the lit side is whichever faces the camera.
    let mut front = Scene::new();
    front.mesh(mesh, Mat4::IDENTITY, RED);
    let mut back = Scene::new();
    back.mesh(mesh, Mat4::from_rotation_x(std::f32::consts::PI), RED);
    let from_front = centre(&draw(&mut renderer, &front, 1.0));
    let from_back = centre(&draw(&mut renderer, &back, 1.0));
    assert!(from_front[0] > 100, "the front is lit");
    // Equal up to rounding: the half turn is exact only to float precision.
    assert!(
        from_front
            .iter()
            .zip(from_back)
            .all(|(front, back)| front.abs_diff(back) <= 2),
        "front {from_front:?} and back {from_back:?} should be shaded alike"
    );

    // The same mesh drawn translucent over an opaque copy further back.
    let mut layered = Scene::new();
    layered.mesh(mesh, Mat4::IDENTITY, RED.with_opacity(0.5));
    layered.mesh(
        mesh,
        Mat4::from_translation(Vec3::new(0.0, 0.0, -1.0)),
        BLUE,
    );
    let [r, _, b, _] = centre(&draw(&mut renderer, &layered, 1.0));
    assert!(r > 40 && b > 40, "expected red over blue, got r={r} b={b}");
}

#[test]
fn a_target_larger_than_the_gpu_allows_is_refused() {
    let Some(gpu) = common::gpu_or_skip("a_target_larger_than_the_gpu_allows") else {
        return;
    };
    let mut renderer = renderer(&gpu);
    let view = front_camera().view();
    let limit = gpu.device.limits().max_texture_dimension_2d;
    let result = renderer.render(
        [limit + 1, 16],
        1.0,
        &view,
        &Scene::new(),
        &Environment::default(),
    );
    assert_eq!(
        result,
        Err(RenderError::TargetTooLarge {
            width: limit + 1,
            height: 16,
            limit,
        })
    );
    assert_eq!(
        renderer.render([0, 16], 1.0, &view, &Scene::new(), &Environment::default()),
        Err(RenderError::EmptyTarget)
    );
}
