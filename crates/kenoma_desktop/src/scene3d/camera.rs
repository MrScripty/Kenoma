//! Orbit camera: fitting a region into view, projecting points to the screen,
//! and the motions driven by pointer and keyboard.
//!
//! Angles are radians and lengths are metres. The world is right-handed with
//! +y up. Normalised device coordinates follow wgpu: x and y run from -1 to 1
//! (y up) and depth runs from 0 at the near plane to 1 at the far plane.

use glam::{Mat4, Vec2, Vec3};

/// Vertical field of view, the one the labs' views are fitted for. The
/// browser viewer uses the same value.
pub const FOV_Y_DEGREES: f32 = biomech_labs::view::FIELD_OF_VIEW_DEGREES as f32;
/// Near and far clip distances in metres.
pub const NEAR: f32 = 0.01;
pub const FAR: f32 = 200.0;
/// The camera never looks straight down or up, so "up" stays well defined.
pub const MAX_ELEVATION: f32 = 1.45;
/// Closest and farthest zoom, as multiples of the fitted distance.
pub const MIN_ZOOM: f32 = 0.15;
pub const MAX_ZOOM: f32 = 6.0;

/// The view a scene asks for: a rectangle that must stay visible and the
/// direction to look from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Framing {
    /// The point the camera looks at.
    pub target: Vec3,
    /// Width and height, in metres, of the region around `target` that must fit.
    pub extent: Vec2,
    /// Rotation of the viewing position about +y; zero looks along -z.
    pub azimuth: f32,
    /// Angle of the viewing position above the horizontal plane.
    pub elevation: f32,
}

impl Default for Framing {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            extent: Vec2::ONE,
            azimuth: 0.0,
            elevation: 0.0,
        }
    }
}

/// What the renderer and the label layout need from a camera for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub view_projection: Mat4,
    /// Camera position in the world.
    pub eye: Vec3,
}

impl View {
    /// Normalised device coordinates of a world point, or `None` when the
    /// point is level with or behind the camera.
    pub fn project(&self, world: Vec3) -> Option<Vec3> {
        let clip = self.view_projection * world.extend(1.0);
        (clip.w > f32::EPSILON).then(|| clip.truncate() / clip.w)
    }

    /// How many pixels one metre spans on screen at the depth of `world`, in
    /// a viewport `viewport_height` pixels tall. `None` when the point is
    /// level with or behind the camera.
    pub fn pixels_per_metre(&self, world: Vec3, viewport_height: f32) -> Option<f32> {
        let clip = self.view_projection * world.extend(1.0);
        // In a perspective view, a metre at view depth w covers
        // 1 / (w tan(fov / 2)) of the view's half-height.
        let half = (FOV_Y_DEGREES.to_radians() / 2.0).tan();
        (clip.w > f32::EPSILON).then(|| viewport_height / (2.0 * clip.w * half))
    }
}

/// A camera that circles a target point.
#[derive(Clone, Debug)]
pub struct OrbitCamera {
    home: Framing,
    target: Vec3,
    azimuth: f32,
    elevation: f32,
    /// Distance from the target as a multiple of the fitted distance, so the
    /// same amount of zoom survives a change of viewport shape.
    zoom: f32,
    /// Viewport width divided by height.
    aspect: f32,
    /// Whether the user has slid the target away from the requested one.
    panned: bool,
}

/// How far two framings may differ, in metres, and still count as the same.
const SETTLED: f32 = 1e-4;

impl OrbitCamera {
    pub fn new(home: Framing) -> Self {
        Self {
            home,
            target: home.target,
            azimuth: home.azimuth,
            elevation: home.elevation.clamp(-MAX_ELEVATION, MAX_ELEVATION),
            zoom: 1.0,
            aspect: 1.0,
            panned: false,
        }
    }

    /// Replaces the requested framing and returns to it.
    pub fn set_home(&mut self, home: Framing) {
        self.home = home;
        self.reset();
    }

    /// Returns to the requested framing: target, direction and fitted distance.
    pub fn reset(&mut self) {
        self.target = self.home.target;
        self.azimuth = self.home.azimuth;
        self.elevation = self.home.elevation.clamp(-MAX_ELEVATION, MAX_ELEVATION);
        self.zoom = 1.0;
        self.panned = false;
    }

    /// Moves the requested framing towards `wanted`, for a scene that asks
    /// to be kept in view as it moves: the target and the extent go the
    /// fraction `blend` of the way (1 goes there at once). The direction the
    /// user has turned to and their zoom are kept, and so is a target they
    /// have slid to; [`Self::reset`] returns to the moved framing. Returns
    /// whether the framing has not yet arrived, so the caller knows to keep
    /// drawing frames.
    pub fn follow(&mut self, wanted: Framing, blend: f32) -> bool {
        let blend = if blend.is_finite() {
            blend.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.home.azimuth = wanted.azimuth;
        self.home.elevation = wanted.elevation;
        self.home.target = self.home.target.lerp(wanted.target, blend);
        self.home.extent = self.home.extent.lerp(wanted.extent, blend);
        let apart = (wanted.target - self.home.target)
            .length()
            .max((wanted.extent - self.home.extent).length());
        if apart <= SETTLED {
            self.home.target = wanted.target;
            self.home.extent = wanted.extent;
        }
        if !self.panned {
            self.target = self.home.target;
        }
        apart > SETTLED
    }

    /// Tells the camera the viewport shape. The fitted distance follows it;
    /// the zoom the user chose relative to that distance is kept.
    pub fn set_aspect(&mut self, width: f32, height: f32) {
        if width > 0.0 && height > 0.0 {
            self.aspect = width / height;
        }
    }

    pub fn aspect(&self) -> f32 {
        self.aspect
    }

    pub fn target(&self) -> Vec3 {
        self.target
    }

    /// Looks at `target` from the same direction and distance.
    pub fn look_at(&mut self, target: Vec3) {
        self.target = target;
        self.panned = true;
    }

    pub fn azimuth(&self) -> f32 {
        self.azimuth
    }

    pub fn elevation(&self) -> f32 {
        self.elevation
    }

    /// The distance at which the home extent exactly fits the viewport: the
    /// larger of the distance that fits its height and the one that fits its width.
    pub fn fit_distance(&self) -> f32 {
        let half = (FOV_Y_DEGREES.to_radians() / 2.0).tan();
        let for_height = self.home.extent.y / (2.0 * half);
        let for_width = self.home.extent.x / (2.0 * half * self.aspect);
        for_height.max(for_width).max(NEAR * 2.0)
    }

    /// Current distance from the target to the camera.
    pub fn distance(&self) -> f32 {
        self.fit_distance() * self.zoom
    }

    /// Camera position in the world.
    pub fn eye(&self) -> Vec3 {
        let horizontal = self.elevation.cos();
        self.target
            + self.distance()
                * Vec3::new(
                    horizontal * self.azimuth.sin(),
                    self.elevation.sin(),
                    horizontal * self.azimuth.cos(),
                )
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.eye(), self.target, Vec3::Y)
    }

    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(FOV_Y_DEGREES.to_radians(), self.aspect, NEAR, FAR)
    }

    /// The matrices and eye position for the current pose.
    pub fn view(&self) -> View {
        View {
            view_projection: self.projection_matrix() * self.view_matrix(),
            eye: self.eye(),
        }
    }

    /// Rotates about the target. Positive `d_azimuth` moves the camera towards
    /// +x from the home direction; positive `d_elevation` raises it.
    pub fn orbit(&mut self, d_azimuth: f32, d_elevation: f32) {
        self.azimuth += d_azimuth;
        self.elevation = (self.elevation + d_elevation).clamp(-MAX_ELEVATION, MAX_ELEVATION);
    }

    /// Multiplies the distance by `factor` (below one moves closer), within
    /// the zoom limits.
    pub fn zoom_by(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        }
    }

    /// Slides the target in the view plane so the scene follows a pointer
    /// that moved by `delta` pixels (x right, y down) in a viewport
    /// `viewport_height` pixels tall.
    pub fn pan(&mut self, delta: Vec2, viewport_height: f32) {
        if viewport_height <= 0.0 {
            return;
        }
        let half = (FOV_Y_DEGREES.to_radians() / 2.0).tan();
        let metres_per_pixel = 2.0 * self.distance() * half / viewport_height;
        let view = self.view_matrix();
        let right = view.row(0).truncate();
        let up = view.row(1).truncate();
        self.target += (up * delta.y - right * delta.x) * metres_per_pixel;
        self.panned = true;
    }
}

/// Converts normalised device coordinates to pixels in a viewport of `size`,
/// with the origin at the top-left corner and y down.
pub fn pixels_from_ndc(ndc: Vec3, size: Vec2) -> Vec2 {
    Vec2::new((ndc.x + 1.0) / 2.0 * size.x, (1.0 - ndc.y) / 2.0 * size.y)
}

/// Where to centre a text label of `label_size` pixels whose anchor projects
/// to `ndc`, in a viewport of `viewport` pixels.
///
/// The label is raised by `lift` pixels (used to clear an arrow tip) and then
/// moved the least distance that keeps it wholly inside the viewport with a
/// two-pixel margin. Returns `None` when the anchor is beyond the far plane or
/// more than a tenth of the view outside its edge.
pub fn place_label(ndc: Vec3, viewport: Vec2, label_size: Vec2, lift: f32) -> Option<Vec2> {
    if ndc.z > 1.0 || ndc.x.abs() > 1.1 || ndc.y.abs() > 1.1 {
        return None;
    }
    let half = label_size / 2.0 + Vec2::splat(2.0);
    let anchor = pixels_from_ndc(ndc, viewport);
    let x = anchor.x.clamp(half.x, (viewport.x - half.x).max(half.x));
    let y = (anchor.y - lift).clamp(half.y, (viewport.y - half.y).max(half.y));
    Some(Vec2::new(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f32 = 1e-4;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() <= TOLERANCE * (1.0 + b.abs())
    }

    fn force_lab_framing() -> Framing {
        Framing {
            target: Vec3::new(0.0, 0.5, 0.0),
            extent: Vec2::new(11.5, 3.2),
            azimuth: 0.0,
            elevation: 0.0,
        }
    }

    #[test]
    fn fit_distance_is_set_by_width_in_a_narrow_viewport() {
        // tan(16°) = 0.2867454. Width: 11.5 / (2 × 0.2867454 × 2) = 10.02632.
        // Height: 3.2 / (2 × 0.2867454) = 5.57986. The larger one wins.
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(1600.0, 800.0);
        assert!(close(camera.fit_distance(), 10.026_32));
    }

    #[test]
    fn fit_distance_is_set_by_height_in_a_wide_viewport() {
        // Aspect 4: width needs 5.01316, height needs 5.57986.
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(1600.0, 400.0);
        assert!(close(camera.fit_distance(), 5.579_86));
    }

    #[test]
    fn eye_sits_on_plus_z_at_zero_azimuth_and_plus_x_at_ninety_degrees() {
        let mut camera = OrbitCamera::new(Framing {
            target: Vec3::new(1.0, 2.0, 3.0),
            extent: Vec2::new(2.0, 2.0),
            azimuth: 0.0,
            elevation: 0.0,
        });
        camera.set_aspect(1.0, 1.0);
        let d = camera.distance();
        // Square view, 2 m tall: 2 / (2 × 0.2867454) = 3.48741.
        assert!(close(d, 3.487_41));
        assert!((camera.eye() - Vec3::new(1.0, 2.0, 3.0 + d)).length() < 1e-4);
        camera.orbit(std::f32::consts::FRAC_PI_2, 0.0);
        assert!((camera.eye() - Vec3::new(1.0 + d, 2.0, 3.0)).length() < 1e-4);
    }

    #[test]
    fn elevation_raises_the_eye_by_distance_times_sine() {
        let mut camera = OrbitCamera::new(Framing {
            target: Vec3::ZERO,
            extent: Vec2::new(2.0, 2.0),
            azimuth: 0.0,
            elevation: 30f32.to_radians(),
        });
        camera.set_aspect(1.0, 1.0);
        let d = camera.distance();
        let eye = camera.eye();
        assert!(close(eye.y, 0.5 * d));
        assert!(close(eye.z, 0.866_025_4 * d));
        assert!(eye.x.abs() < 1e-5);
    }

    #[test]
    fn target_projects_to_the_centre_and_extent_edges_to_the_view_edges() {
        let framing = force_lab_framing();
        let mut camera = OrbitCamera::new(framing);
        camera.set_aspect(1600.0, 800.0);
        let view = camera.view();
        let size = Vec2::new(1600.0, 800.0);

        let centre = view
            .project(framing.target)
            .map(|ndc| pixels_from_ndc(ndc, size));
        assert!(centre.is_some_and(|p| (p - Vec2::new(800.0, 400.0)).length() < 0.01));

        // Width limits the fit here, so the right edge of the extent lands on
        // the right edge of the view: x = +1, pixel 1600.
        let right = view.project(framing.target + Vec3::new(5.75, 0.0, 0.0));
        assert!(right.is_some_and(|ndc| close(ndc.x, 1.0) && ndc.y.abs() < 1e-5));

        // The top of the extent is 1.6 m up; half the view height at the
        // target is 10.02632 × 0.2867454 = 2.875 m, so y = 1.6 / 2.875 = 0.55652.
        let top = view.project(framing.target + Vec3::new(0.0, 1.6, 0.0));
        assert!(top.is_some_and(|ndc| close(ndc.y, 0.556_52)));
    }

    #[test]
    fn depth_is_zero_at_the_near_plane_and_one_at_the_far_plane() {
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(2.0, 1.0);
        let view = camera.view();
        let eye = camera.eye();
        let forward = (camera.target() - eye).normalize();
        let near = view.project(eye + forward * NEAR);
        let far = view.project(eye + forward * FAR);
        assert!(near.is_some_and(|ndc| ndc.z.abs() < 1e-3));
        assert!(far.is_some_and(|ndc| (ndc.z - 1.0).abs() < 1e-3));
    }

    #[test]
    fn a_metre_at_the_target_spans_the_view_height_over_the_visible_height() {
        // Height-limited fit: the 3.2 m extent fills the 400 px view exactly,
        // so one metre at the target's depth is 400 / 3.2 = 125 px.
        let framing = force_lab_framing();
        let mut camera = OrbitCamera::new(framing);
        camera.set_aspect(1600.0, 400.0);
        let view = camera.view();
        let at_target = view.pixels_per_metre(framing.target, 400.0);
        assert!(at_target.is_some_and(|scale| close(scale, 125.0)));
        // Twice as far from the camera, half the size.
        let forward = (framing.target - camera.eye()).normalize();
        let beyond = framing.target + forward * camera.distance();
        assert!(view
            .pixels_per_metre(beyond, 400.0)
            .is_some_and(|scale| close(scale, 62.5)));
        let behind = camera.eye() - forward;
        assert_eq!(view.pixels_per_metre(behind, 400.0), None);
    }

    #[test]
    fn points_behind_the_camera_do_not_project() {
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(2.0, 1.0);
        let behind = camera.eye() + (camera.eye() - camera.target());
        assert_eq!(camera.view().project(behind), None);
    }

    #[test]
    fn zoom_is_kept_across_a_resize_and_stays_within_its_limits() {
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(1600.0, 800.0);
        camera.zoom_by(0.5);
        assert!(close(camera.distance(), 0.5 * 10.026_32));
        camera.set_aspect(1600.0, 400.0);
        assert!(close(camera.distance(), 0.5 * 5.579_86));
        camera.zoom_by(1e-6);
        assert!(close(camera.distance(), MIN_ZOOM * camera.fit_distance()));
        camera.zoom_by(1e9);
        assert!(close(camera.distance(), MAX_ZOOM * camera.fit_distance()));
    }

    #[test]
    fn orbit_clamps_elevation_and_reset_returns_home() {
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.orbit(0.3, 5.0);
        assert!(close(camera.elevation(), MAX_ELEVATION));
        camera.orbit(0.0, -10.0);
        assert!(close(camera.elevation(), -MAX_ELEVATION));
        camera.zoom_by(0.5);
        camera.pan(Vec2::new(40.0, -12.0), 600.0);
        camera.reset();
        assert_eq!(camera.azimuth(), 0.0);
        assert_eq!(camera.elevation(), 0.0);
        assert_eq!(camera.target(), Vec3::new(0.0, 0.5, 0.0));
        assert!(close(camera.distance(), camera.fit_distance()));
    }

    #[test]
    fn follow_glides_to_the_wanted_framing_and_keeps_what_the_user_changed() {
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(1600.0, 400.0);
        camera.orbit(0.4, 0.1);
        camera.zoom_by(0.5);
        let wanted = Framing {
            target: Vec3::new(2.0, 1.5, 0.0),
            extent: Vec2::new(11.5, 6.4),
            azimuth: 0.0,
            elevation: 0.0,
        };
        // Half way: the target is midway, and the fitted distance is that of
        // an extent 4.8 m tall, 4.8 / (2 × 0.2867454) = 8.36979.
        assert!(camera.follow(wanted, 0.5));
        assert!((camera.target() - Vec3::new(1.0, 1.0, 0.0)).length() < 1e-5);
        assert!(close(camera.fit_distance(), 8.369_79));
        // The user's turn and zoom are untouched.
        assert!(close(camera.azimuth(), 0.4));
        assert!(close(camera.elevation(), 0.1));
        assert!(close(camera.distance(), 0.5 * camera.fit_distance()));
        // All the way: it has arrived, and says so.
        assert!(!camera.follow(wanted, 1.0));
        assert_eq!(camera.target(), wanted.target);
        assert!(close(camera.fit_distance(), 6.4 / (2.0 * 0.286_745_4)));
        // Reset returns to the framing that was followed, not the first one.
        camera.reset();
        assert_eq!(camera.target(), wanted.target);
        assert_eq!(camera.azimuth(), 0.0);
        assert!(close(camera.distance(), camera.fit_distance()));
    }

    #[test]
    fn follow_leaves_a_target_the_user_slid_to_until_reset() {
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(1600.0, 800.0);
        camera.pan(Vec2::new(100.0, 0.0), 800.0);
        let slid_to = camera.target();
        let wanted = Framing {
            target: Vec3::new(3.0, 0.5, 0.0),
            ..force_lab_framing()
        };
        assert!(!camera.follow(wanted, 1.0));
        assert_eq!(camera.target(), slid_to);
        camera.reset();
        assert_eq!(camera.target(), wanted.target);
        // After the reset the camera follows again.
        let further = Framing {
            target: Vec3::new(4.0, 0.5, 0.0),
            ..wanted
        };
        camera.follow(further, 1.0);
        assert_eq!(camera.target(), further.target);
    }

    #[test]
    fn pan_moves_the_scene_with_the_pointer() {
        // Looking along -z, dragging 100 px right in an 800 px tall view of
        // height 2 × d × tan(16°) moves the target left by 100 px worth of metres.
        let mut camera = OrbitCamera::new(force_lab_framing());
        camera.set_aspect(1600.0, 800.0);
        let metres_per_pixel = 2.0 * camera.distance() * 0.286_745_4 / 800.0;
        camera.pan(Vec2::new(100.0, 0.0), 800.0);
        assert!(close(camera.target().x, -100.0 * metres_per_pixel));
        assert!(close(camera.target().y, 0.5));
        // Dragging down raises the target, so the scene moves down the screen.
        camera.pan(Vec2::new(0.0, 50.0), 800.0);
        assert!(close(camera.target().y, 0.5 + 50.0 * metres_per_pixel));
    }

    #[test]
    fn label_is_centred_on_its_anchor_when_there_is_room() {
        let at = place_label(
            Vec3::new(0.0, 0.0, 0.5),
            Vec2::new(800.0, 600.0),
            Vec2::new(60.0, 16.0),
            0.0,
        );
        assert_eq!(at, Some(Vec2::new(400.0, 300.0)));
    }

    #[test]
    fn label_is_lifted_and_clamped_inside_the_view() {
        let viewport = Vec2::new(800.0, 600.0);
        let size = Vec2::new(60.0, 16.0);
        // Anchor at the right edge, 14 px lift: x is pulled in to 800 - 32,
        // y is 300 - 14.
        let lifted = place_label(Vec3::new(1.0, 0.0, 0.5), viewport, size, 14.0);
        assert_eq!(lifted, Some(Vec2::new(768.0, 286.0)));
        // Anchor at the top-left corner: both axes clamp to half size + 2.
        let corner = place_label(Vec3::new(-1.0, 1.0, 0.5), viewport, size, 14.0);
        assert_eq!(corner, Some(Vec2::new(32.0, 10.0)));
    }

    #[test]
    fn label_is_hidden_far_outside_the_view_or_beyond_the_far_plane() {
        let viewport = Vec2::new(800.0, 600.0);
        let size = Vec2::new(60.0, 16.0);
        assert_eq!(
            place_label(Vec3::new(1.2, 0.0, 0.5), viewport, size, 0.0),
            None
        );
        assert_eq!(
            place_label(Vec3::new(0.0, -1.2, 0.5), viewport, size, 0.0),
            None
        );
        assert_eq!(
            place_label(Vec3::new(0.0, 0.0, 1.01), viewport, size, 0.0),
            None
        );
        assert!(place_label(Vec3::new(1.05, 0.0, 0.5), viewport, size, 0.0).is_some());
    }
}
