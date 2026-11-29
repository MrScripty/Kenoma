//! Turns a lab's scene description into drawables for the 3D viewport.
//!
//! This is the only place that knows both vocabularies: `biomech_labs::view`
//! items on one side, [`crate::scene3d`] primitives on the other. The sizes
//! and rules here follow the browser viewer (`SceneView.draw` in
//! `book/src/labs/lab.js`) so a lab reads the same in both.

use biomech_labs::view::{self, Item, Role};
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};

use crate::scene3d::{linear_from_srgb, Framing, Rgba, Scene};
use crate::theme::Palette;

/// Thickness of thin lines (polylines, rulers, arcs), in logical pixels.
pub const LINE_WIDTH: f32 = 1.5;
/// The least distance, in logical pixels, between an arrow's tip and the
/// centre of its label. In a large view the head is drawn wider than this,
/// and the label is moved further to clear it (see [`SceneLabel::head`]).
pub const ARROW_LABEL_LIFT: f32 = 14.0;
/// Arrows are sized from the camera distance so they look equally bold at any
/// zoom: this fraction of the distance is one "thin" unit.
pub const THIN_PER_DISTANCE: f32 = 0.004;

/// Arrow proportions, in thin units unless noted.
const ARROW_SHAFT_RADIUS: f32 = 1.3;
const ARROW_HEAD_RADIUS: f32 = 3.2;
const ARROW_HEAD_LENGTH: f32 = 9.0;
/// The head never takes more than this share of the arrow's length.
const ARROW_HEAD_MAX_SHARE: f32 = 0.35;

/// Ruler proportions, as fractions of the ruler's length.
const RULER_MAJOR_TICK: f32 = 0.022;
const RULER_MINOR_TICK: f32 = 0.011;
const RULER_LABEL_DROP: f32 = 0.05;
/// A ruler counts as pointing along the lab's line of sight when the sine of
/// the angle between them is below this.
const RULER_ALONG_SIGHT: f32 = 1e-6;
/// A ruler counts as upright when its ticks rise or fall by less than this
/// share of their length.
const RULER_UPRIGHT: f32 = 1e-6;

/// Arcs are drawn as straight pieces no longer than this many radians.
const ARC_STEP: f32 = 0.08;
/// The most pieces one arc is drawn with: enough for about 50 full turns at
/// [`ARC_STEP`]. Beyond that the pieces get longer instead of more numerous.
const ARC_MAX_PIECES: u32 = 4096;
/// An arc's label sits this many radii from the centre.
const ARC_LABEL_RADIUS: f32 = 1.45;

/// Text to draw over the viewport at a point in the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneLabel {
    pub at: Vec3,
    pub text: String,
    /// The role whose colour the text takes, if any.
    pub role: Option<Role>,
    /// Least number of logical pixels between the anchor and the text's
    /// centre; zero centres the text on the anchor.
    pub lift: f32,
    /// The arrow head whose tip is the anchor, which the text must not cover.
    pub head: Option<ArrowHead>,
    /// For a number beside a ruler: how it is moved further from the ruler.
    pub beside: Option<Beside>,
}

/// How a ruler's number is moved clear of its ruler on screen. The text's
/// centre moves sideways by `share` of half the text's width, in the
/// direction of the sideways part of the on-screen line from `ruler` to the
/// anchor. A number beside an upright ruler seen from the front (`share` 1)
/// thus ends at its anchor instead of being centred on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beside {
    /// The point on the ruler that the number marks.
    pub ruler: Vec3,
    /// The horizontal part of the ruler's tick direction, 0 to 1: 0 for a
    /// level ruler, whose numbers stay centred below their ticks.
    pub share: f32,
}

/// The cone at the end of an arrow, as a label needs to know it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowHead {
    /// Unit vector along the arrow, towards its tip.
    pub direction: Vec3,
    /// Distance in metres from the cone's base to its tip.
    pub length: f32,
    /// Radius in metres of the cone's base.
    pub radius: f32,
}

impl SceneLabel {
    /// A label centred on its anchor, in the plain text colour.
    fn plain(at: Vec3, text: String) -> Self {
        Self {
            at,
            text,
            role: None,
            lift: 0.0,
            head: None,
            beside: None,
        }
    }
}

/// The labels of one [`Item::Callouts`], which the viewport lays out on
/// screen each time it paints them, beside the box round `clear_of`, by
/// [`view::lay_out_callouts`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneCallouts {
    /// Each label's text and the point it names.
    pub labels: Vec<(Vec3, String)>,
    /// Points marking out what the labels must not cover.
    pub clear_of: Vec<Vec3>,
}

/// A triangle surface described by a lab, ready to hand to the renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct LabMesh {
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub color: Rgba,
    /// One linear-light colour per vertex for a surface coloured by a field
    /// ([`Item::Field`]), multiplied with `color`; `None` for one colour.
    pub vertex_colors: Option<Vec<[f32; 4]>>,
}

/// The key to a field's colours ([`Item::Legend`]), which the viewport
/// paints at the right-hand edge of the view.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneLegend {
    pub title: String,
    pub unit: String,
    pub min: f64,
    pub max: f64,
    /// sRGB colours from the foot of the bar to its head, evenly spaced.
    pub colours: Vec<[u8; 3]>,
}

/// One placement of a surface from the lab's asset list: which surface,
/// where, and in what colour. The surface itself is already on the GPU.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedAsset {
    /// Name of the asset, as the lab listed it.
    pub name: String,
    /// Carries the asset's own frame into the world.
    pub transform: Mat4,
    pub color: Rgba,
}

/// Everything one lab frame draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LabScene {
    /// Solids and lines. Meshes are added by the viewport once they are on the GPU.
    pub scene: Scene,
    pub meshes: Vec<LabMesh>,
    /// Named surfaces to draw where the frame puts them.
    pub placed: Vec<PlacedAsset>,
    pub labels: Vec<SceneLabel>,
    pub callouts: Vec<SceneCallouts>,
    pub legends: Vec<SceneLegend>,
}

/// The transform of a placed asset: its local axis `i` points along
/// `axes[i]`, it is enlarged by `scale` about its origin, and its origin is
/// at `origin`.
fn placement(origin: [f64; 3], axes: [[f64; 3]; 3], scale: f64) -> Mat4 {
    let [x, y, z] = axes.map(point);
    Mat4::from_translation(point(origin)) * Mat4::from_mat3(Mat3::from_cols(x, y, z) * scale as f32)
}

fn point(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32)
}

/// The view a lab asks for, in the viewport's terms: metres stay metres and
/// the lab's degrees become radians.
pub fn framing(camera: &view::Camera) -> Framing {
    Framing {
        target: point(camera.target),
        extent: Vec2::new(camera.extent[0] as f32, camera.extent[1] as f32),
        azimuth: (camera.azimuth as f32).to_radians(),
        elevation: (camera.elevation as f32).to_radians(),
    }
}

/// The horizontal direction in which a camera at `azimuth` radians looks.
pub fn line_of_sight(azimuth: f32) -> Vec3 {
    Vec3::new(-azimuth.sin(), 0.0, -azimuth.cos())
}

/// Converts a lab's items. `thin` is the arrow sizing unit in metres:
/// [`THIN_PER_DISTANCE`] times the camera's distance from its target.
/// `sight` is the horizontal direction in which the lab's own camera looks
/// ([`line_of_sight`] of its azimuth), by which rulers set their ticks.
pub fn build(items: &[Item], palette: &Palette, thin: f32, sight: Vec3) -> LabScene {
    let mut out = LabScene::default();
    for item in items {
        match item {
            Item::Sphere {
                center,
                radius,
                role,
            } => out
                .scene
                .sphere(point(*center), *radius as f32, palette.surface(*role)),
            Item::Capsule {
                from,
                to,
                radius,
                role,
            } => out.scene.capsule(
                point(*from),
                point(*to),
                *radius as f32,
                palette.surface(*role),
            ),
            Item::Line { points, role } => {
                let points: Vec<Vec3> = points.iter().copied().map(point).collect();
                out.scene.polyline(&points, LINE_WIDTH, palette.line(*role));
            }
            Item::Arrow {
                from,
                to,
                role,
                label,
            } => arrow(
                &mut out,
                point(*from),
                point(*to),
                *role,
                label,
                palette,
                thin,
            ),
            Item::Box {
                center,
                half_extents,
                axes,
                role,
            } => out.scene.cuboid(
                point(*center),
                point(*half_extents),
                axes.map(point),
                palette.surface(*role),
            ),
            Item::Mesh {
                vertices,
                triangles,
                role,
            } => {
                // A surface with no vertices or no triangles has nothing to draw.
                if !vertices.is_empty() && !triangles.is_empty() {
                    out.meshes.push(LabMesh {
                        positions: vertices.iter().map(|v| point(*v).to_array()).collect(),
                        triangles: triangles.clone(),
                        color: palette.surface(*role),
                        vertex_colors: None,
                    });
                }
            }
            Item::Field {
                vertices,
                triangles,
                colours,
            } => {
                // A field must give one colour per vertex; anything else has
                // nothing well defined to draw.
                if !vertices.is_empty() && !triangles.is_empty() && colours.len() == vertices.len()
                {
                    let linear = |c: f64| linear_from_srgb(c.clamp(0.0, 1.0) as f32);
                    out.meshes.push(LabMesh {
                        positions: vertices.iter().map(|v| point(*v).to_array()).collect(),
                        triangles: triangles.clone(),
                        color: Rgba::WHITE,
                        vertex_colors: Some(
                            colours
                                .iter()
                                .map(|c| [linear(c[0]), linear(c[1]), linear(c[2]), 1.0])
                                .collect(),
                        ),
                    });
                }
            }
            Item::Legend {
                title,
                unit,
                min,
                max,
                colours,
            } => out.legends.push(SceneLegend {
                title: title.clone(),
                unit: unit.clone(),
                min: *min,
                max: *max,
                colours: colours
                    .iter()
                    .map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
                    .collect(),
            }),
            Item::Asset {
                name,
                origin,
                axes,
                scale,
                role,
            } => out.placed.push(PlacedAsset {
                name: name.clone(),
                transform: placement(*origin, *axes, *scale),
                color: palette.surface(*role),
            }),
            Item::Label { at, text } => {
                out.labels.push(SceneLabel::plain(point(*at), text.clone()))
            }
            Item::Callouts { labels, clear_of } => out.callouts.push(SceneCallouts {
                labels: labels
                    .iter()
                    .map(|label| (point(label.at), label.text.clone()))
                    .collect(),
                clear_of: clear_of.iter().copied().map(point).collect(),
            }),
            Item::Ruler {
                from,
                to,
                ticks,
                major,
                value_from,
                value_to,
                unit,
            } => ruler(
                &mut out,
                (point(*from), point(*to)),
                (*ticks, *major),
                (*value_from, *value_to),
                unit,
                palette,
                sight,
            ),
            Item::Arc {
                center,
                start,
                axis,
                angle,
                radius,
                label,
            } => arc(
                &mut out,
                point(*center),
                (point(*start), point(*axis)),
                (*angle as f32, *radius as f32),
                label,
                palette,
            ),
        }
    }
    out
}

/// A shaft and a cone head, with the label (if any) beside the tip. An arrow
/// of no length draws nothing, label included.
fn arrow(
    out: &mut LabScene,
    from: Vec3,
    to: Vec3,
    role: Role,
    label: &str,
    palette: &Palette,
    thin: f32,
) {
    let length = from.distance(to);
    if length < 1e-9 {
        return;
    }
    let direction = (to - from) / length;
    let head = (length * ARROW_HEAD_MAX_SHARE).min(thin * ARROW_HEAD_LENGTH);
    let neck = to - direction * head;
    let color = palette.surface(role);
    out.scene
        .cylinder(from, neck, thin * ARROW_SHAFT_RADIUS, color);
    out.scene.cone(neck, to, thin * ARROW_HEAD_RADIUS, color);
    if !label.is_empty() {
        out.labels.push(SceneLabel {
            at: to,
            text: label.to_owned(),
            role: Some(role),
            lift: ARROW_LABEL_LIFT,
            head: Some(ArrowHead {
                direction,
                length: head,
                radius: thin * ARROW_HEAD_RADIUS,
            }),
            beside: None,
        });
    }
}

/// The unit direction in which a ruler along `along` draws its ticks, by
/// the rule of [`Item::Ruler`]: square to the ruler and to `sight`, the
/// horizontal direction in which the lab's own camera looks, and pointing
/// up, or for an upright ruler to the right as that camera sees it. A ruler
/// along the line of sight has no such direction and takes world up.
pub fn ruler_across(along: Vec3, sight: Vec3) -> Vec3 {
    let across = along.cross(sight);
    if across.length() <= RULER_ALONG_SIGHT * along.length() * sight.length() {
        return Vec3::Y;
    }
    let across = across.normalize();
    if across.y.abs() > RULER_UPRIGHT {
        across * across.y.signum()
    } else if across.dot(sight.cross(Vec3::Y)) < 0.0 {
        -across
    } else {
        across
    }
}

/// A base line with `ticks` equal divisions. Ticks are centred on the line
/// along [`ruler_across`]; every `major`-th one is longer and has its value
/// on the side opposite the one that direction points to.
fn ruler(
    out: &mut LabScene,
    (from, to): (Vec3, Vec3),
    (ticks, major): (u32, u32),
    (value_from, value_to): (f64, f64),
    unit: &str,
    palette: &Palette,
    sight: Vec3,
) {
    let color = palette.line(Role::Guide);
    out.scene.segment(from, to, LINE_WIDTH, color);
    if ticks == 0 {
        return;
    }
    let length = from.distance(to);
    let across = ruler_across(to - from, sight);
    // The horizontal part of the tick direction: none for a level ruler.
    let share = (1.0 - across.y * across.y).max(0.0).sqrt();
    for i in 0..=ticks {
        let fraction = f64::from(i) / f64::from(ticks);
        let at = from.lerp(to, fraction as f32);
        let is_major = major > 0 && i % major == 0;
        let half = length
            * if is_major {
                RULER_MAJOR_TICK
            } else {
                RULER_MINOR_TICK
            };
        out.scene
            .segment(at - across * half, at + across * half, LINE_WIDTH, color);
        if is_major {
            let value = value_from + (value_to - value_from) * fraction;
            out.labels.push(SceneLabel {
                beside: (share > 0.0).then_some(Beside { ruler: at, share }),
                ..SceneLabel::plain(
                    at - across * (length * RULER_LABEL_DROP),
                    format!("{} {unit}", ruler_value(value)).trim().to_owned(),
                )
            });
        }
    }
}

/// A ruler value to at most three decimals with trailing zeros removed, so
/// 5 reads "5" and 0.25 reads "0.25".
pub fn ruler_value(value: f64) -> String {
    let fixed = format!("{value:.3}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// An arc about `axis` from the `start` direction, drawn in the accent colour
/// with its label beyond the middle of the arc.
fn arc(
    out: &mut LabScene,
    center: Vec3,
    (start, axis): (Vec3, Vec3),
    (angle, radius): (f32, f32),
    label: &str,
    palette: &Palette,
) {
    let axis = axis.normalize_or_zero();
    let start = start.normalize_or_zero() * radius;
    // Without an axis or a start direction, or with an angle that is not a
    // number, there is no arc to draw.
    if axis == Vec3::ZERO || start == Vec3::ZERO || !angle.is_finite() {
        return;
    }
    let at = |angle: f32| center + Quat::from_axis_angle(axis, angle) * start;
    // The angle comes from the model's state and may have wound round many
    // times; the piece count is capped so a runaway angle cannot ask for an
    // unbounded number of segments.
    let steps = ((angle.abs() / ARC_STEP).ceil() as u32).clamp(2, ARC_MAX_PIECES);
    let points: Vec<Vec3> = (0..=steps)
        .map(|i| at(angle * i as f32 / steps as f32))
        .collect();
    out.scene
        .polyline(&points, LINE_WIDTH, palette.line(Role::Accent));
    if !label.is_empty() {
        let middle = Quat::from_axis_angle(axis, angle / 2.0) * start;
        out.labels.push(SceneLabel {
            role: Some(Role::Accent),
            ..SceneLabel::plain(center + middle * ARC_LABEL_RADIUS, label.to_owned())
        });
    }
}

#[cfg(test)]
#[allow(
    clippy::indexing_slicing,
    reason = "each test indexes drawables whose count it has just asserted or constructed"
)]
mod tests {
    use super::*;
    use crate::scene3d::Shape;
    use crate::theme::{Theme, REFERENCE_OPACITY};

    const THIN: f32 = 0.04;
    /// The line of sight of a lab seen from the front (azimuth 0).
    const FRONT: Vec3 = Vec3::new(0.0, 0.0, -1.0);

    fn palette() -> &'static Palette {
        Palette::of(Theme::Light)
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-5
    }

    #[test]
    fn framing_keeps_metres_and_converts_degrees_to_radians() {
        let framed = framing(&view::Camera {
            target: [0.0, 0.5, 0.0],
            extent: [11.5, 3.2],
            azimuth: 90.0,
            elevation: 8.0,
        });
        assert_eq!(framed.target, Vec3::new(0.0, 0.5, 0.0));
        assert_eq!(framed.extent, Vec2::new(11.5, 3.2));
        assert!((framed.azimuth - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((framed.elevation - 0.139_626_34).abs() < 1e-6);
    }

    #[test]
    fn capsule_becomes_a_cylinder_between_two_end_spheres() {
        let built = build(
            &[Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: [0.0, -0.35, 0.0],
                radius: 0.006,
                role: Role::Bone,
            }],
            palette(),
            THIN,
            FRONT,
        );
        let solids = built.scene.solids();
        let shapes: Vec<Shape> = solids.iter().map(|s| s.shape).collect();
        assert_eq!(shapes, [Shape::Cylinder, Shape::Sphere, Shape::Sphere]);

        // The unit cylinder runs from y = -0.5 to y = 0.5 with radius 1.
        let cylinder = solids[0].transform;
        assert!(close(
            cylinder.transform_point3(Vec3::new(0.0, -0.5, 0.0)),
            Vec3::ZERO
        ));
        assert!(close(
            cylinder.transform_point3(Vec3::new(0.0, 0.5, 0.0)),
            Vec3::new(0.0, -0.35, 0.0)
        ));
        let rim = cylinder.transform_point3(Vec3::new(1.0, 0.0, 0.0));
        let axis_point = Vec3::new(0.0, -0.175, 0.0);
        assert!((rim.distance(axis_point) - 0.006).abs() < 1e-6);

        // Each end sphere: unit sphere scaled to the radius, centred on the end.
        for (solid, end) in solids[1..]
            .iter()
            .zip([Vec3::ZERO, Vec3::new(0.0, -0.35, 0.0)])
        {
            assert!(close(solid.transform.transform_point3(Vec3::ZERO), end));
            let surface = solid.transform.transform_point3(Vec3::X);
            assert!((surface.distance(end) - 0.006).abs() < 1e-6);
            assert_eq!(solid.color, palette().surface(Role::Bone));
        }
    }

    #[test]
    fn ruler_draws_every_tick_and_labels_the_major_ones() {
        let built = build(
            &[Item::Ruler {
                from: [-5.0, 0.0, 0.0],
                to: [5.0, 0.0, 0.0],
                ticks: 10,
                major: 5,
                value_from: -5.0,
                value_to: 5.0,
                unit: "m".into(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        // One base line plus eleven ticks (ten divisions have eleven ends).
        let segments = built.scene.segments();
        assert_eq!(segments.len(), 12);
        assert!(segments
            .iter()
            .all(|s| s.color == palette().line(Role::Guide)));
        // Ticks 0, 5 and 10 are major: half-height 10 m × 0.022; the rest 10 m × 0.011.
        let heights: Vec<f32> = segments[1..].iter().map(|s| s.to.y - s.from.y).collect();
        for (i, height) in heights.iter().enumerate() {
            let expected = if i % 5 == 0 { 0.44 } else { 0.22 };
            assert!((height - expected).abs() < 1e-5, "tick {i}");
        }
        assert!(close(segments[4].from, Vec3::new(-2.0, -0.11, 0.0)));

        let labels: Vec<(&str, Vec3)> = built
            .labels
            .iter()
            .map(|l| (l.text.as_str(), l.at))
            .collect();
        // Labels hang 10 m × 0.05 below the ruler.
        assert_eq!(
            labels,
            [
                ("-5 m", Vec3::new(-5.0, -0.5, 0.0)),
                ("0 m", Vec3::new(0.0, -0.5, 0.0)),
                ("5 m", Vec3::new(5.0, -0.5, 0.0)),
            ]
        );
        assert!(built
            .labels
            .iter()
            .all(|l| l.role.is_none() && l.lift == 0.0 && l.beside.is_none()));
    }

    /// The ticks of a built ruler as (from, to) pairs, after its base line.
    fn ticks(built: &LabScene) -> Vec<(Vec3, Vec3)> {
        built.scene.segments()[1..]
            .iter()
            .map(|s| (s.from, s.to))
            .collect()
    }

    #[test]
    fn upright_ruler_ticks_across_and_numbers_to_its_left() {
        // 540 mm from the hinge down to 300 mm below it, seen from the front.
        let built = build(
            &[Item::Ruler {
                from: [-0.11, -0.30, 0.0],
                to: [-0.11, 0.24, 0.0],
                ticks: 6,
                major: 2,
                value_from: -300.0,
                value_to: 240.0,
                unit: "mm".into(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        // Ticks lie along x, centred on the ruler: major ones 0.54 m × 0.022
        // to each side, the rest 0.54 m × 0.011.
        let ticks = ticks(&built);
        assert_eq!(ticks.len(), 7);
        for (i, (from, to)) in ticks.iter().enumerate() {
            let height = -0.30 + 0.09 * i as f32;
            let half = if i % 2 == 0 { 0.01188 } else { 0.00594 };
            assert!(
                close(*from, Vec3::new(-0.11 - half, height, 0.0)),
                "tick {i}"
            );
            assert!(close(*to, Vec3::new(-0.11 + half, height, 0.0)), "tick {i}");
        }
        // Each number is level with its tick, 0.54 m × 0.05 = 27 mm to the
        // left of the ruler, and moved on by its whole half width.
        let expected = [
            ("-300 mm", -0.30),
            ("-120 mm", -0.12),
            ("60 mm", 0.06),
            ("240 mm", 0.24),
        ];
        assert_eq!(built.labels.len(), expected.len());
        for (label, (text, height)) in built.labels.iter().zip(expected) {
            assert_eq!(label.text, text);
            assert!(close(label.at, Vec3::new(-0.137, height, 0.0)), "{text}");
            let beside = label.beside.unwrap_or(Beside {
                ruler: Vec3::ZERO,
                share: 0.0,
            });
            assert!(close(beside.ruler, Vec3::new(-0.11, height, 0.0)), "{text}");
            assert!((beside.share - 1.0).abs() < 1e-6, "{text}");
        }
    }

    #[test]
    fn ruler_ticks_follow_the_labs_own_line_of_sight() {
        let up = Vec3::Y;
        // A level ruler ticks upright from any side, whichever way it runs.
        for azimuth in [0.0_f32, 60.0, 140.0, -90.0] {
            let sight = line_of_sight(azimuth.to_radians());
            assert!(close(ruler_across(Vec3::X, sight), up), "{azimuth}°");
            assert!(close(ruler_across(-Vec3::X, sight), up), "{azimuth}°");
            assert!(close(ruler_across(Vec3::new(1.0, 0.0, 1.0), sight), up));
        }
        // Pointing straight at the lab's camera, a ruler ticks upright too.
        assert_eq!(ruler_across(Vec3::Z, FRONT), up);
        assert_eq!(ruler_across(-Vec3::Z, FRONT), up);
        // Upright, its ticks point to the camera's right whichever way it
        // runs: +x from the front, -z from the +x side.
        assert!(close(ruler_across(Vec3::Y, FRONT), Vec3::X));
        assert!(close(ruler_across(-Vec3::Y, FRONT), Vec3::X));
        let from_the_side = line_of_sight(90_f32.to_radians());
        assert!(close(ruler_across(Vec3::Y, from_the_side), -Vec3::Z));
        // Slanted in the plane facing the camera, its ticks are square to it
        // and point up; rising towards the camera, they lie across the view.
        let slant = std::f32::consts::FRAC_1_SQRT_2;
        assert!(close(
            ruler_across(Vec3::new(1.0, 1.0, 0.0), FRONT),
            Vec3::new(-slant, slant, 0.0)
        ));
        assert!(close(
            ruler_across(Vec3::new(0.0, 1.0, 1.0), FRONT),
            Vec3::X
        ));
    }

    #[test]
    fn ruler_without_divisions_is_just_its_base_line() {
        let built = build(
            &[Item::Ruler {
                from: [0.0; 3],
                to: [1.0, 0.0, 0.0],
                ticks: 0,
                major: 0,
                value_from: 0.0,
                value_to: 1.0,
                unit: String::new(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        assert_eq!(built.scene.segments().len(), 1);
        assert!(built.labels.is_empty());
    }

    #[test]
    fn ruler_values_drop_trailing_zeros() {
        assert_eq!(ruler_value(5.0), "5");
        assert_eq!(ruler_value(-5.0), "-5");
        assert_eq!(ruler_value(0.25), "0.25");
        assert_eq!(ruler_value(0.1234567), "0.123");
        assert_eq!(ruler_value(-0.0001), "0");
        assert_eq!(ruler_value(100.0), "100");
    }

    #[test]
    fn arrow_is_a_shaft_and_a_head_with_a_lifted_label_at_the_tip() {
        let built = build(
            &[Item::Arrow {
                from: [1.0, 0.5, 0.0],
                to: [3.0, 0.5, 0.0],
                role: Role::Force,
                label: "force 4.0 N".into(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        let solids = built.scene.solids();
        let shapes: Vec<Shape> = solids.iter().map(|s| s.shape).collect();
        assert_eq!(shapes, [Shape::Cylinder, Shape::Cone]);
        // Head length: the smaller of 35 % of 2 m (0.7) and 9 thin units (0.36).
        let neck = Vec3::new(3.0 - 0.36, 0.5, 0.0);
        let shaft = solids[0].transform;
        assert!(close(
            shaft.transform_point3(Vec3::new(0.0, -0.5, 0.0)),
            Vec3::new(1.0, 0.5, 0.0)
        ));
        assert!(close(
            shaft.transform_point3(Vec3::new(0.0, 0.5, 0.0)),
            neck
        ));
        let head = solids[1].transform;
        // The unit cone's base centre is at y = -0.5 and its tip at y = 0.5.
        assert!(close(
            head.transform_point3(Vec3::new(0.0, -0.5, 0.0)),
            neck
        ));
        assert!(close(
            head.transform_point3(Vec3::new(0.0, 0.5, 0.0)),
            Vec3::new(3.0, 0.5, 0.0)
        ));
        let base_rim = head.transform_point3(Vec3::new(1.0, -0.5, 0.0));
        assert!((base_rim.distance(neck) - 3.2 * THIN).abs() < 1e-5);

        assert_eq!(
            built.labels,
            [SceneLabel {
                at: Vec3::new(3.0, 0.5, 0.0),
                text: "force 4.0 N".into(),
                role: Some(Role::Force),
                lift: ARROW_LABEL_LIFT,
                // The head points along +x, is 9 thin units long (see above)
                // and 3.2 thin units in radius at its base.
                head: Some(ArrowHead {
                    direction: Vec3::X,
                    length: 9.0 * THIN,
                    radius: 3.2 * THIN,
                }),
                beside: None,
            }]
        );
    }

    #[test]
    fn short_arrow_keeps_its_head_to_a_third_of_its_length() {
        let built = build(
            &[Item::Arrow {
                from: [0.0; 3],
                to: [0.0, 0.1, 0.0],
                role: Role::Velocity,
                label: String::new(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        let head = built.scene.solids()[1].transform;
        let base = head.transform_point3(Vec3::new(0.0, -0.5, 0.0));
        assert!(close(base, Vec3::new(0.0, 0.065, 0.0)));
        assert!(built.labels.is_empty());
    }

    #[test]
    fn zero_length_arrow_draws_nothing() {
        let built = build(
            &[Item::Arrow {
                from: [1.0, 2.0, 3.0],
                to: [1.0, 2.0, 3.0],
                role: Role::Force,
                label: "force 0.0 N".into(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        assert!(built.scene.is_empty());
        assert!(built.labels.is_empty());
    }

    #[test]
    fn arc_sweeps_from_its_start_direction_and_labels_its_middle() {
        // A quarter turn about +z starting straight down, radius 0.1.
        let angle = std::f64::consts::FRAC_PI_2;
        let built = build(
            &[Item::Arc {
                center: [0.0; 3],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.1,
                label: "90°".into(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        // ceil(1.5708 / 0.08) = 20 straight pieces.
        let segments = built.scene.segments();
        assert_eq!(segments.len(), 20);
        assert!(close(segments[0].from, Vec3::new(0.0, -0.1, 0.0)));
        // Rotating (0, -1, 0) by +90° about z gives (1, 0, 0).
        assert!(close(segments[19].to, Vec3::new(0.1, 0.0, 0.0)));
        assert!(segments
            .iter()
            .all(|s| s.color == palette().line(Role::Accent)));

        let label = &built.labels[0];
        let diagonal = 0.1 * 1.45 * std::f32::consts::FRAC_1_SQRT_2;
        assert!(close(label.at, Vec3::new(diagonal, -diagonal, 0.0)));
        assert_eq!(label.role, Some(Role::Accent));
        assert_eq!(label.text, "90°");
    }

    fn arc_item(axis: [f64; 3], angle: f64) -> Item {
        Item::Arc {
            center: [0.0; 3],
            start: [1.0, 0.0, 0.0],
            axis,
            angle,
            radius: 1.0,
            label: "angle".into(),
        }
    }

    #[test]
    fn a_runaway_arc_angle_is_drawn_with_a_bounded_number_of_pieces() {
        // A million radians would be 12.5 million pieces at 0.08 rad each.
        let built = build(&[arc_item([0.0, 1.0, 0.0], 1.0e6)], palette(), THIN, FRONT);
        assert_eq!(built.scene.segments().len(), 4096);
        assert_eq!(built.labels.len(), 1);
    }

    #[test]
    fn an_arc_with_no_axis_or_no_angle_draws_nothing() {
        for item in [
            arc_item([0.0; 3], 1.0),
            arc_item([0.0, 1.0, 0.0], f64::NAN),
            arc_item([0.0, 1.0, 0.0], f64::INFINITY),
        ] {
            let built = build(&[item], palette(), THIN, FRONT);
            assert!(built.scene.is_empty());
            assert!(built.labels.is_empty());
        }
    }

    #[test]
    fn tiny_arc_still_has_two_pieces() {
        let built = build(
            &[Item::Arc {
                center: [0.0; 3],
                start: [1.0, 0.0, 0.0],
                axis: [0.0, 1.0, 0.0],
                angle: 0.01,
                radius: 1.0,
                label: String::new(),
            }],
            palette(),
            THIN,
            FRONT,
        );
        assert_eq!(built.scene.segments().len(), 2);
        assert!(built.labels.is_empty());
    }

    #[test]
    fn sphere_line_box_label_and_mesh_convert_directly() {
        let built = build(
            &[
                Item::Sphere {
                    center: [1.0, 2.0, 3.0],
                    radius: 0.5,
                    role: Role::Reference,
                },
                Item::Line {
                    points: vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
                    role: Role::Reference,
                },
                Item::Box {
                    center: [0.0; 3],
                    half_extents: [1.0, 2.0, 3.0],
                    axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                    role: Role::Load,
                },
                Item::Label {
                    at: [0.0, 0.04, 0.0],
                    text: "pivot".into(),
                },
                Item::Mesh {
                    vertices: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                    triangles: vec![[0, 1, 2]],
                    role: Role::Muscle,
                },
            ],
            palette(),
            THIN,
            FRONT,
        );
        let solids = built.scene.solids();
        assert_eq!(solids[0].shape, Shape::Sphere);
        assert_eq!(solids[0].color.a, REFERENCE_OPACITY);
        assert!(close(
            solids[0].transform.transform_point3(Vec3::Y),
            Vec3::new(1.0, 2.5, 3.0)
        ));
        assert_eq!(solids[1].shape, Shape::Cuboid);
        assert!(close(
            solids[1].transform.transform_point3(Vec3::ONE),
            Vec3::new(1.0, 2.0, 3.0)
        ));
        // Two gaps between three points; lines stay solid even for the reference role.
        assert_eq!(built.scene.segments().len(), 2);
        assert!(built.scene.segments().iter().all(|s| s.color.is_opaque()));
        assert_eq!(
            built.labels,
            [SceneLabel {
                at: Vec3::new(0.0, 0.04, 0.0),
                text: "pivot".into(),
                role: None,
                lift: 0.0,
                head: None,
                beside: None,
            }]
        );
        assert_eq!(
            built.meshes,
            [LabMesh {
                positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                triangles: vec![[0, 1, 2]],
                color: palette().surface(Role::Muscle),
                vertex_colors: None,
            }]
        );
        assert!(built.scene.meshes().is_empty());
    }

    #[test]
    fn callouts_keep_their_points_for_the_viewport_to_lay_out() {
        let built = build(
            &[Item::Callouts {
                labels: vec![view::Callout {
                    at: [0.1, 0.2, 0.3],
                    text: "elbow 90°".into(),
                }],
                clear_of: vec![[0.0; 3], [1.0, 2.0, 3.0]],
            }],
            palette(),
            THIN,
            FRONT,
        );
        // Nothing is drawn in the scene and no label is fixed in it: the
        // viewport places the label on screen as it paints.
        assert!(built.scene.is_empty() && built.labels.is_empty());
        assert_eq!(
            built.callouts,
            [SceneCallouts {
                labels: vec![(Vec3::new(0.1, 0.2, 0.3), "elbow 90°".into())],
                clear_of: vec![Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)],
            }]
        );
    }

    #[test]
    fn a_placed_asset_keeps_its_name_and_becomes_a_rigid_transform() {
        // The asset's x axis points along world y, its y axis along world z
        // and its z axis along world x; it is drawn at twice its size with
        // its origin at (1, 2, 3).
        let built = build(
            &[Item::Asset {
                name: "ulna".into(),
                origin: [1.0, 2.0, 3.0],
                axes: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
                scale: 2.0,
                role: Role::Bone,
            }],
            palette(),
            THIN,
            FRONT,
        );
        // Nothing is drawn until the viewport supplies the surface itself.
        assert!(built.scene.is_empty() && built.meshes.is_empty());
        assert_eq!(built.placed.len(), 1);
        let placed = &built.placed[0];
        assert_eq!(placed.name, "ulna");
        assert_eq!(placed.color, palette().surface(Role::Bone));
        assert!(close(
            placed.transform.transform_point3(Vec3::ZERO),
            Vec3::new(1.0, 2.0, 3.0)
        ));
        // Local (1, 0, 0) lies 2 along world y from the origin; local
        // (0, 0, 0.5) lies 1 along world x.
        assert!(close(
            placed.transform.transform_point3(Vec3::X),
            Vec3::new(1.0, 4.0, 3.0)
        ));
        assert!(close(
            placed.transform.transform_point3(Vec3::new(0.0, 0.0, 0.5)),
            Vec3::new(2.0, 2.0, 3.0)
        ));
    }
}
