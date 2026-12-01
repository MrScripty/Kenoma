//! The seated elbow (issue I16): `models/arm/elbow-seated.json`.
//!
//! The owner's ruling: "The joint surfaces should match real anatomy, not
//! try to fit fictional spacing made by illustrators." In the atlas pose the
//! notch of the ulna is tilted on the trochlea and the radial head stands
//! off the capitellum. Here the forearm bones are moved instead:
//!
//! 1. The ulna (with the radius and hand on it) is moved rigidly so that the
//!    surface points of its notch lie, in the least-squares sense, at the
//!    published cartilage plus the joint's clearance from the trochlea's
//!    bone. The notch keeps its own extent; its surface is the trochlea's
//!    mate (congruent), because the measured incongruity is known from
//!    abstracts only.
//! 2. The forearm's rotation axis is put through the fitted centre of the
//!    radial head and a stated distance dorsal of the fitted centre of the
//!    ulnar head.
//! 3. The dish of the radial head is rebuilt as a sphere whose radius is
//!    derived from the dish's measured depth and diameter (joint round
//!    J23), and the radius is slid
//!    along that axis until the dish meets the capitellum's cartilage at
//!    the joint's clearance.
//!
//! The rest of the definition is built by the same rules as the atlas
//! elbow, in the seated pose. Optional groups of bundles (a posterior-bundle
//! fan, the common extensor origin, capsule lines) are added for the
//! experiments of issues I18 and I19.

use biomech::joint::contact::sphere_cap_patch;
use biomech_arm::elbow_incongruity::NotchIncongruity;
use biomech_arm::elbow_layers::NotchOutline;
use biomech_arm::elbow_seating::{RigidMove, SeatingDefinition};
use biomech_arm::radial_play::{slide_directions, HeadCentre, OvalHead, RadialPlay};
use biomech_arm::real_elbow::{DishDefinition, HumeroulnarDefinition, WidenedNotch};
use nalgebra::{Matrix3, Matrix4, Vector4};

use super::*;

/// The cells of the notch's `along × around` grid, in the order of its
/// patch points, that have one of the ulna's notch surface points
/// (`samples`, in the definition's pose) within `reach` of their middle,
/// measured along the trochlea's axis and round the arc at the sample's
/// distance from the axis. Each row's span is widened further by `caps`
/// (radians) at the notch's first and last angle: the cartilage that runs
/// on past the bone at the tips (joint round 7).
fn articular_cells(
    notch: &HumeroulnarDefinition,
    samples: &[Vector3<f64>],
    reach: f64,
    caps: [f64; 2],
) -> Vec<usize> {
    let axis = Vector3::from(notch.axis).normalize();
    let zero = Vector3::from(notch.zero_direction).normalize();
    let side = axis.cross(&zero);
    let point = Vector3::from(notch.axis_point);
    let on_notch: Vec<(f64, f64, f64)> = samples
        .iter()
        .map(|p| {
            let offset = p - point;
            let along = offset.dot(&axis);
            let radial = offset - axis * along;
            (along, radial.dot(&side).atan2(radial.dot(&zero)), radial.norm())
        })
        .collect();
    let [s_first, s_last] = notch.notch_along;
    let [a_first, a_last] = notch.notch_angles;
    let [along, around] = notch.notch_grid;
    let (ds, da) = (
        (s_last - s_first) / along as f64,
        (a_last - a_first) / around as f64,
    );
    let mut cells = Vec::new();
    for i in 0..along {
        let s = s_first + (i as f64 + 0.5) * ds;
        // The arc the surface points within `reach` of this row span, widened
        // by `reach` at each end (measured round the arc at each point's
        // distance from the axis).
        let (low, high) = on_notch
            .iter()
            .filter(|(sp, ..)| (sp - s).abs() <= reach)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), (_, ap, r)| {
                let widen = reach / r.max(reach);
                (low.min(ap - widen), high.max(ap + widen))
            });
        let (low, high) = (low - caps[0], high + caps[1]);
        for j in 0..around {
            let a = a_first + (j as f64 + 0.5) * da;
            if (low..=high).contains(&a) {
                cells.push(i * around + j);
            }
        }
    }
    cells
}

mod lateral;
mod pb_wrap;

// ---------------------------------------------------------------------------
// The specification (`[seated]` in elbow-spec.toml).

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SeatedSpec {
    note: String,
    notch_note: String,
    /// The large-strain pressure law for both joints' cartilage (joint
    /// round 5).
    large_strain: bool,
    large_strain_note: String,
    dish: DishSpec,
    incongruity: IncongruitySpec,
    outline: OutlineSpec,
    radial_play: RadialPlaySpec,
    forearm_axis: ForearmAxisSpec,
    capitellum_offset: CapitellumOffsetSpec,
    capitellum_flexion: CapitellumFlexionSpec,
    fan: FanSpec,
    pb_wrap: pb_wrap::PbWrapSpec,
    extensor: ExtensorSpec,
    capsule: CapsuleSpec,
    /// The trochlea's lateral flank and the notch's measured width (joint
    /// round 8).
    lateral: lateral::LateralSpec,
    /// Cartilage of varying thickness (joint round 8).
    layers: lateral::LayersSpec,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DishSpec {
    source: String,
    radius_mm: f64,
    note: String,
    /// Depth of the dish at its cartilage, from the line of its rims.
    depth_mm: f64,
    depth_note: String,
    /// The forearm rotation (the `forearm_pronation` coordinate, degrees;
    /// zero is thumb-up) in which the dish is fitted to face the
    /// capitellum's centre.
    fit_rotation_deg: f64,
    fit_rotation_note: String,
    /// Published orientations printed beside the derived tilt: the neck's
    /// axis on the forearm's (mean, SD) and the head's on its neck (range),
    /// in degrees; and the slabs (mm below the radius's proximal tip) in
    /// which the neck's axis is fitted.
    published_neck_deg: [f64; 2],
    published_head_on_neck_deg: [f64; 2],
    neck_window_mm: [f64; 2],
    orientation_note: String,
}

/// The notch's measured incongruity (R15 section 4.2).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IncongruitySpec {
    source: String,
    sector_middles_deg: [f64; 2],
    sector_half_widths_deg: [f64; 2],
    sector_edge_gap_mm: f64,
    depth_gap_mm: f64,
    edge_factor: f64,
    note: String,
    /// The largest gap beyond the sectors' middles (joint round 5).
    tip_cap_mm: f64,
    tip_cap_note: String,
}

/// The notch's articular outline on its grid (joint round 4, R17 section 4).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OutlineSpec {
    /// A cell lies on the articular surface when one of the ulna's notch
    /// surface points lies within this distance of its middle, measured on
    /// the notch (along the axis and round the arc).
    reach_mm: f64,
    note: String,
    /// The cartilage's outline past the bone at the olecranon and the
    /// coronoid tip, in degrees about the trochlear axis (joint round 7):
    /// the notch's patch is lengthened by these at its ends.
    tip_cartilage_deg: [f64; 2],
    tip_source: String,
    tip_note: String,
}

/// The radial head's play in its ring, on for the seated elbow (joint
/// round 4; R16 section 2, R17 sections 1-2).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RadialPlaySpec {
    source: String,
    /// The load and the head's movements under it, front to back (the mean
    /// of anterior and posterior) and sideways.
    force_n: f64,
    displacement_mm: [f64; 2],
    range_mm: f64,
    semi_axes_mm: [f64; 2],
    long_axis_at_notch_deg: f64,
    centre_offset_mm: f64,
    centre_lateral_at_deg: f64,
    /// The ring's dashpot (joint round 5).
    damping_n_s_per_mm: f64,
    note: String,
    head_note: String,
    centre_note: String,
    damping_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForearmAxisSpec {
    source: String,
    dorsal_of_ulnar_head_mm: f64,
    /// How far the axis passes towards the radius (square to the axis and
    /// to the dorsal direction) of the ulnar head's fitted centre (joint
    /// round 17; absent, 0).
    #[serde(default)]
    radial_of_ulnar_head_mm: f64,
    /// The ulnar head's sphere is fitted to the points of the ulna within
    /// this distance of its distal end, further than `styloid_clear_mm`
    /// from the styloid's tip.
    head_window_mm: [f64; 2],
    styloid_clear_mm: f64,
    note: String,
}

/// The capitellum's centre against the forearm's rotation axis (joint
/// round J25; R52a): the measured place, front to back and side to side,
/// and whether the ulna's seat is made to put it there.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CapitellumOffsetSpec {
    source: String,
    /// Positive anterior and lateral, the sexes weighted equally (mm), and
    /// the SDs of the equal mixture of the sexes.
    anterior_mm: f64,
    lateral_mm: f64,
    sd_mm: [f64; 2],
    reseat: bool,
    note: String,
}

/// The capitellum's centre against the flexion axis (joint round J26): the
/// donors' mean place of the free sphere's centre against the axis the
/// builder fits (the trochlea's profile and a ball centred on the axis,
/// fitted together), and whether the seated elbow's ball is put there
/// (staged, off by default).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CapitellumFlexionSpec {
    source: String,
    /// In the plane square to the flexion axis: positive anterior (the
    /// humerus's anterior made square to the axis) and distal (the axis
    /// crossed with that, away from the shoulder), the sexes weighted
    /// equally (mm), and the SDs of the equal mixture of the sexes.
    anterior_mm: f64,
    distal_mm: f64,
    sd_mm: [f64; 2],
    on: bool,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FanSpec {
    group: String,
    count: usize,
    base_mm: f64,
    taut_from_deg: [f64; 2],
    /// No sub-band is taut below this flexion angle.
    slack_to_deg: f64,
    stiffness_n_per_mm: f64,
    failure_strain: f64,
    note: String,
    failure_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExtensorSpec {
    group: String,
    source: String,
    modulus_mpa: f64,
    thickness_mm: f64,
    width_mm: f64,
    origin_anterior_mm: f64,
    distal_of_crest_mm: Vec<f64>,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CapsuleSpec {
    group: String,
    lead_group: String,
    source: String,
    modulus_mpa: f64,
    lead_source: String,
    lead_modulus_mpa: f64,
    anterior_thickness_mm: f64,
    posterior_thickness_mm: f64,
    anterior_width_mm: f64,
    posterior_width_mm: f64,
    /// Positions of the lines' humeral ends along the transepicondylar line,
    /// from the medial epicondyle (0) to the lateral (1), and how far above it.
    anterior_across: Vec<f64>,
    posterior_across: Vec<f64>,
    above_line_mm: [f64; 2],
    olecranon_from_tip_mm: f64,
    /// Joint round 18: the anterior lines of `group` are in the default elbow
    /// (left out only when `lead_group` replaces them); the posterior lines
    /// stay in `group`.
    anterior_default: bool,
    anterior_default_note: String,
    note: String,
    lead_note: String,
}

// ---------------------------------------------------------------------------
// Geometry.

/// The rotation that turns the unit vector `from` onto `to` by the least angle.
fn turning(from: &Vector3<f64>, to: &Vector3<f64>) -> Matrix3<f64> {
    let about = from.cross(to);
    let sine = about.norm();
    if sine < 1e-15 {
        return Matrix3::identity();
    }
    rotation_about(&(about / sine), sine.atan2(from.dot(to)))
}

struct Move {
    rotation: Matrix3<f64>,
    translation: Vector3<f64>,
}

impl Move {
    fn point(&self, p: &Vector3<f64>) -> Vector3<f64> {
        self.rotation * p + self.translation
    }

    fn direction(&self, d: &Vector3<f64>) -> Vector3<f64> {
        self.rotation * d
    }
}

fn moved_mesh(
    mesh: &TriangleMesh,
    to: &dyn Fn(&Vector3<f64>) -> Vector3<f64>,
) -> Result<TriangleMesh, BuildError> {
    TriangleMesh::new(
        mesh.vertices().iter().map(to).collect(),
        mesh.triangles().to_vec(),
    )
    .map_err(|error| BuildError::Atlas(format!("a moved bone: {error}")))
}

/// The seat of the ulna: the rigid move after which the notch points lie
/// most nearly at one distance from the trochlea's bone surface (the
/// notch's own axis on the trochlea's); `target` is the distance they
/// would lie at with published cartilage, for the report. With a goal, the
/// move also puts the capitellum's centre at the stated place against the
/// forearm's axis (joint round J25).
struct UlnaSeat {
    motion: Move,
    /// Root-mean-square, mean, least and greatest space from the bone after the move.
    spaces: [f64; 4],
    /// Root-mean-square of the spaces about their mean: the fit's own misfit.
    spread: f64,
    shift: f64,
    turn: f64,
}

/// The capitellum's centre against the forearm's axis, as the seat sees it
/// (joint round J25): the axis fitted on the forearm bones in another seat,
/// taken back to the ulna's atlas pose and carried with the ulna, and the
/// place wanted.
struct OffsetGoal<'a> {
    /// The axis's proximal point and direction in the atlas pose of the ulna.
    point: Vector3<f64>,
    direction: Vector3<f64>,
    capitellum: Vector3<f64>,
    flexion: Vector3<f64>,
    triad: &'a Triad,
    /// Front to back and side to side (m).
    wanted: [f64; 2],
}

/// The capitellum's centre `capitellum` against the forearm's axis (the line
/// through `point` along `axis`): front to back and side to side, in metres,
/// positive anterior and lateral. Side to side is along the flexion axis
/// made square to the forearm's, front to back along their cross product
/// (R52a's construction, `tools/research/r52a/capitellum_axis.py`,
/// `model_offset`).
fn capitellum_offset(
    capitellum: &Vector3<f64>,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    flexion: &Vector3<f64>,
    triad: &Triad,
) -> [f64; 2] {
    let square = (flexion - axis * flexion.dot(axis)).normalize();
    let lateral = if square.dot(&triad.lateral) < 0.0 {
        -square
    } else {
        square
    };
    let across = axis.cross(&lateral);
    let anterior = if across.dot(&triad.anterior) < 0.0 {
        -across
    } else {
        across
    };
    let offset = capitellum - point;
    let off = offset - axis * offset.dot(axis);
    [off.dot(&anterior), off.dot(&lateral)]
}

/// The rigid move that brings the line `line` (in the ulna) onto the
/// trochlea's axis, sliding points along it by `shift`.
fn seat_move(axis: &Axis, line: &Axis, shift: f64) -> Move {
    let rotation = turning(&line.direction, &axis.direction);
    let translation = axis.point + axis.direction * shift - rotation * line.point;
    Move {
        rotation,
        translation,
    }
}

/// The penalty's weights (per square metre of miss) and the simplex's first
/// steps, raised in turn from the unconstrained seat.
const OFFSET_PENALTY: [(f64, f64); 6] = [
    (1e2, 0.05),
    (1e3, 0.02),
    (1e4, 0.01),
    (1e5, 0.005),
    (1e6, 0.002),
    (1e7, 0.001),
];

/// The forearm rotations (degrees of `forearm_pronation`) at which the
/// report prints the rigid radius's least gap over its dish: the atlas's
/// supination to the measured pronation (matsuki2010's arc, about ±77°).
const FIT_SENSITIVITY_ARC_DEG: [f64; 6] = [-77.0, -45.0, 0.0, 45.0, 60.0, 77.0];

fn seat_ulna(
    samples: &[Vector3<f64>],
    humeral: &Humeral,
    target: f64,
    goal: Option<&OffsetGoal>,
) -> UlnaSeat {
    let axis = &humeral.axis;
    let spaces = |line: &Axis, shift: f64| -> Vec<f64> {
        samples
            .iter()
            .map(|p| {
                let (along, radius) = line.along_and_radius(p);
                radius - humeral.profile.at(along + shift).0
            })
            .collect()
    };
    let spread = |x: &[f64]| {
        // Most nearly one distance from the trochlea: the notch's axis
        // brought onto the trochlea's (as `measure_notch`, R14m section 1.3).
        let found = spaces(&axis.adjusted(&x[..4]), x[4] * 20.0 * MM);
        let mean = found.iter().sum::<f64>() / found.len().max(1) as f64;
        rms(&found.iter().map(|space| space - mean).collect::<Vec<_>>())
    };
    let mut found = minimise(&mut |x: &[f64]| spread(x), &[0.0; 5], &[0.05; 5]);
    if let Some(goal) = goal {
        // The capitellum's place against the forearm's axis is held by a
        // penalty, raised in steps from the unconstrained seat until it is
        // met to well under a micrometre; the notch's spread is least
        // within it.
        let miss = |x: &[f64]| {
            let motion = seat_move(axis, &axis.adjusted(&x[..4]), x[4] * 20.0 * MM);
            let reading = capitellum_offset(
                &goal.capitellum,
                &motion.point(&goal.point),
                &motion.direction(&goal.direction),
                &goal.flexion,
                goal.triad,
            );
            (reading[0] - goal.wanted[0]).powi(2) + (reading[1] - goal.wanted[1]).powi(2)
        };
        for (weight, step) in OFFSET_PENALTY {
            found = minimise(
                &mut |x: &[f64]| spread(x) + weight * miss(x),
                &found,
                &[step; 5],
            );
        }
    }
    let line = axis.adjusted(&found[..4]);
    let shift = found[4] * 20.0 * MM;
    // The line in the ulna becomes the trochlea's axis, and points along it
    // slide by `shift`.
    let motion = seat_move(axis, &line, shift);
    let after: Vec<f64> = samples
        .iter()
        .map(|p| {
            let q = motion.point(p);
            let (along, radius) = axis.along_and_radius(&q);
            radius - humeral.profile.at(along).0
        })
        .collect();
    let mean = after.iter().sum::<f64>() / after.len().max(1) as f64;
    let (least, greatest) = after
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(*v), b.max(*v))
        });
    let residual: Vec<f64> = after.iter().map(|v| v - target).collect();
    // The size of the move at the middle of the notch.
    let middle = axis.point + axis.direction * humeral.profile.centre;
    UlnaSeat {
        shift: (motion.point(&middle) - middle).norm(),
        turn: line.direction.angle(&axis.direction),
        spaces: [rms(&residual), mean, least, greatest],
        spread: spread(&found),
        motion,
    }
}

/// Centre and radius of the circle through points given in a plane (Kåsa's
/// algebraic fit), and the root-mean-square misfit.
fn circle(points: &[(f64, f64)]) -> Option<((f64, f64), f64, f64)> {
    let mut normal = Matrix3::zeros();
    let mut right = Vector3::zeros();
    for (u, v) in points {
        let row = Vector3::new(*u, *v, 1.0);
        normal += row * row.transpose();
        right += row * (u * u + v * v);
    }
    let x = normal.lu().solve(&right)?;
    let centre = (0.5 * x[0], 0.5 * x[1]);
    let radius = (x[2] + centre.0 * centre.0 + centre.1 * centre.1).sqrt();
    let errors: Vec<f64> = points
        .iter()
        .map(|(u, v)| (u - centre.0).hypot(v - centre.1) - radius)
        .collect();
    Some((centre, radius, rms(&errors)))
}

/// Centre and radius of the sphere through `points` (algebraic fit), and the
/// root-mean-square misfit.
fn sphere(points: &[Vector3<f64>]) -> Option<(Vector3<f64>, f64, f64)> {
    let mut normal = Matrix4::zeros();
    let mut right = Vector4::zeros();
    for p in points {
        let row = Vector4::new(p.x, p.y, p.z, 1.0);
        normal += row * row.transpose();
        right += row * p.norm_squared();
    }
    let x = normal.lu().solve(&right)?;
    let centre = Vector3::new(0.5 * x[0], 0.5 * x[1], 0.5 * x[2]);
    let radius = (x[3] + centre.norm_squared()).sqrt();
    let errors: Vec<f64> = points
        .iter()
        .map(|p| (p - centre).norm() - radius)
        .collect();
    Some((centre, radius, rms(&errors)))
}

/// Two unit vectors square to `axis` and to each other.
fn plane(axis: &Vector3<f64>) -> (Vector3<f64>, Vector3<f64>) {
    let helper = if axis.x.abs() < 0.9 {
        Vector3::x()
    } else {
        Vector3::y()
    };
    let u = axis.cross(&helper).normalize();
    (u, axis.cross(&u))
}

/// The radial head as fitted: the centre of the circle of its side wall
/// (on the forearm's axis line through it), its radius and the depth of the
/// dish on its proximal face.
struct FittedHead {
    centre: Vector3<f64>,
    radius: f64,
    rms: f64,
    /// Position along `axis` of the highest point of the head.
    top: f64,
    depth: f64,
}

fn fit_head(
    bone: &TriangleMesh,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    fit: &Fit,
) -> Result<FittedHead, BuildError> {
    let (u, v) = plane(axis);
    let normals = bone.vertex_normals();
    let mut origin = *point;
    // The wall is chosen about the line through `origin`; the circle fitted
    // to it moves the line, and the choice is made again, three times.
    let mut fitted = None;
    for _ in 0..3 {
        let line = Axis {
            point: origin,
            direction: *axis,
        };
        let top = bone
            .vertices()
            .iter()
            .map(|p| line.along_and_radius(p).0)
            .fold(f64::NEG_INFINITY, f64::max);
        let band: Vec<&Vector3<f64>> = bone
            .vertices()
            .iter()
            .filter(|p| top - line.along_and_radius(p).0 < fit.head_band_mm * MM)
            .collect();
        let widest = band
            .iter()
            .map(|p| line.along_and_radius(p).1)
            .fold(0.0, f64::max);
        let wall: Vec<&Vector3<f64>> = band
            .into_iter()
            .filter(|p| line.along_and_radius(p).1 > 0.8 * widest)
            .collect();
        if wall.len() < 6 {
            return Err(BuildError::Atlas(
                "too few surface points on the side of the radial head".into(),
            ));
        }
        let flat: Vec<(f64, f64)> = wall
            .iter()
            .map(|p| {
                let offset = *p - origin;
                (offset.dot(&u), offset.dot(&v))
            })
            .collect();
        let ((cu, cv), radius, misfit) = circle(&flat).ok_or_else(|| {
            BuildError::Atlas("the side of the radial head does not fit a circle".into())
        })?;
        let height =
            wall.iter().map(|p| line.along_and_radius(p).0).sum::<f64>() / wall.len() as f64;
        origin += u * cu + v * cv + axis * height;
        fitted = Some((radius, misfit, top - height));
    }
    let Some((radius, misfit, top)) = fitted else {
        return Err(BuildError::Atlas("the radial head was not fitted".into()));
    };
    let line = Axis {
        point: origin,
        direction: *axis,
    };
    // The dish: points of the proximal face that face up the forearm.
    let face: Vec<(f64, f64)> = bone
        .vertices()
        .iter()
        .zip(&normals)
        .map(|(p, normal)| (line.along_and_radius(p), normal))
        .filter(|((along, _), normal)| {
            top - along < fit.head_band_mm * MM && normal.dot(axis) > 0.5
        })
        .map(|(found, _)| found)
        .collect();
    if face.is_empty() {
        return Err(BuildError::Atlas(
            "no surface points on the proximal face of the radial head".into(),
        ));
    }
    Ok(FittedHead {
        centre: origin,
        radius,
        rms: misfit,
        top,
        depth: top
            - face
                .iter()
                .map(|(along, _)| *along)
                .fold(f64::INFINITY, f64::min),
    })
}

/// The ulnar head's sphere: centre, radius and misfit.
fn fit_ulnar_head(
    ulna: &TriangleMesh,
    olecranon: &Vector3<f64>,
    styloid: &Vector3<f64>,
    spec: &ForearmAxisSpec,
) -> Result<(Vector3<f64>, f64, f64, usize), BuildError> {
    let down = (styloid - olecranon).normalize();
    let end = ulna
        .vertices()
        .iter()
        .map(|p| p.dot(&down))
        .fold(f64::NEG_INFINITY, f64::max);
    let [near, far] = spec.head_window_mm.map(|v| v * MM);
    let points: Vec<Vector3<f64>> = ulna
        .vertices()
        .iter()
        .filter(|p| {
            let short = end - p.dot(&down);
            (near..=far).contains(&short) && (*p - styloid).norm() > spec.styloid_clear_mm * MM
        })
        .copied()
        .collect();
    if points.len() < 12 {
        return Err(BuildError::Atlas(format!(
            "only {} surface points of the ulnar head",
            points.len()
        )));
    }
    let (centre, radius, misfit) = sphere(&points)
        .ok_or_else(|| BuildError::Atlas("the ulnar head does not fit a sphere".into()))?;
    Ok((centre, radius, misfit, points.len()))
}

/// The axis of the radial neck: circles fitted to the points where the
/// radius's mesh edges cross planes square to `axis`, every 2 mm from `window[0]` to
/// `window[1]` below the radius's proximal tip, and a line through their
/// centres (least squares). Returns the unit direction pointing towards the
/// elbow, the centres' mean point and the circles' mean radius.
fn neck_axis(
    radius: &TriangleMesh,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    window: [f64; 2],
) -> Result<(Vector3<f64>, Vector3<f64>, f64), BuildError> {
    let (u, v) = plane(axis);
    let along = |p: &Vector3<f64>| (p - point).dot(axis);
    let tip = radius
        .vertices()
        .iter()
        .map(along)
        .fold(f64::NEG_INFINITY, f64::max);
    let mut centres = Vec::new();
    let mut radii = Vec::new();
    let mut depth = window[0];
    while depth <= window[1] + 1e-9 {
        let level = tip - depth * MM;
        // Where the mesh's edges cross the slice's plane.
        let vertices = radius.vertices();
        let mut flat: Vec<(f64, f64)> = Vec::new();
        for triangle in radius.triangles() {
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let (p, q) = (
                    &vertices[triangle[a] as usize],
                    &vertices[triangle[b] as usize],
                );
                let (hp, hq) = (along(p) - level, along(q) - level);
                if hp * hq < 0.0 {
                    let crossing = p + (q - p) * (hp / (hp - hq));
                    let offset = crossing - point;
                    flat.push((offset.dot(&u), offset.dot(&v)));
                }
            }
        }
        if flat.len() >= 6 {
            if let Some(((cu, cv), r, _)) = circle(&flat) {
                centres.push((level, cu, cv));
                radii.push(r);
            }
        }
        depth += 2.0;
    }
    if centres.len() < 3 {
        return Err(BuildError::Atlas(
            "too few slices of the radial neck to fit its axis".into(),
        ));
    }
    // Least-squares slopes of the centres' two coordinates against height.
    let n = centres.len() as f64;
    let mean_h = centres.iter().map(|c| c.0).sum::<f64>() / n;
    let slope = |pick: &dyn Fn(&(f64, f64, f64)) -> f64| {
        let mean = centres.iter().map(pick).sum::<f64>() / n;
        let top: f64 = centres
            .iter()
            .map(|c| (c.0 - mean_h) * (pick(c) - mean))
            .sum();
        let bottom: f64 = centres.iter().map(|c| (c.0 - mean_h).powi(2)).sum();
        top / bottom
    };
    let (du, dv) = (slope(&|c| c.1), slope(&|c| c.2));
    let direction = (axis + u * du + v * dv).normalize();
    let mean_u = centres.iter().map(|c| c.1).sum::<f64>() / n;
    let mean_v = centres.iter().map(|c| c.2).sum::<f64>() / n;
    let through = point + axis * mean_h + u * mean_u + v * mean_v;
    Ok((
        direction,
        through,
        radii.iter().sum::<f64>() / radii.len() as f64,
    ))
}

/// Frontal-plane angle between the upper arm and the forearm with the elbow
/// straight (degrees, positive when the hand lies lateral of the line of the
/// upper arm): the line from the shoulder centre to the elbow centre against
/// the line from the elbow centre to the wrist centre, both seen from the
/// front, the forearm turned to full extension about the hinge axis.
fn carrying_angle(frames: &Frames, wrist: &Vector3<f64>, reference: f64) -> f64 {
    let triad = Triad::new(frames);
    let straight = rotation_about(&frames.elbow_axis, -reference) * (wrist - frames.elbow);
    let seen = |v: &Vector3<f64>| (v.dot(&triad.lateral), -v.dot(&triad.proximal));
    let upper = seen(&(frames.elbow - frames.shoulder));
    let lower = seen(&straight);
    let angle = |(x, y): (f64, f64)| x.atan2(y);
    (angle(lower) - angle(upper)).to_degrees()
}

/// Ulnar variance (mm, positive when the ulna reaches further towards the
/// hand than the radius): along the forearm's axis, the most distal point of
/// the fitted ulnar head's sphere against the most distal point of the
/// radius within `reach` of the ulnar head's centre (the rim of the radius's
/// notch for the ulna, the ulnar corner of its joint surface). Rough: it
/// stands for the radiographic measurement, which is not defined on a mesh.
fn ulnar_variance(
    radius: &TriangleMesh,
    ulnar_centre: &Vector3<f64>,
    ulnar_radius: f64,
    axis: &Vector3<f64>,
    reach: f64,
) -> f64 {
    let ulna_end = ulnar_centre.dot(axis) - ulnar_radius;
    let radius_end = radius
        .vertices()
        .iter()
        .filter(|p| (*p - ulnar_centre).norm() < reach)
        .map(|p| p.dot(axis))
        .fold(f64::INFINITY, f64::min);
    mm(radius_end - ulna_end)
}

/// `humeral` with its capitellum ball's centre moved `anterior` and `distal`
/// (m) off the flexion axis, in the plane square to it (joint round J26):
/// anterior is the humerus's anterior made square to the axis, distal the
/// axis crossed with that, pointing away from the shoulder. The ball's
/// position along the axis is kept, and its radius is refitted to the same
/// surface points (the least-squares radius about the fixed centre); the
/// refit's misfit is returned beside it. The joint's clearance stays the
/// atlas fit's (it is a multiple of the ball's misfit on the axis), so the
/// two elbows differ only in the ball's place and radius.
fn capitellum_off_axis(
    humeral: &Humeral,
    triad: &Triad,
    anterior: f64,
    distal: f64,
) -> (Humeral, f64) {
    let axis = humeral.axis.direction;
    let front = (triad.anterior - axis * triad.anterior.dot(&axis)).normalize();
    let down = axis.cross(&front);
    let down = if down.dot(&triad.proximal) > 0.0 {
        -down
    } else {
        down
    };
    let centre = humeral.capitellum_centre + front * anterior + down * distal;
    let distances: Vec<f64> = humeral
        .capitellum_samples
        .iter()
        .map(|p| (p - centre).norm())
        .collect();
    let radius = distances.iter().sum::<f64>() / distances.len().max(1) as f64;
    let errors: Vec<f64> = distances.iter().map(|d| d - radius).collect();
    (
        Humeral {
            capitellum_centre: centre,
            capitellum_radius: radius,
            ..humeral.clone()
        },
        rms(&errors),
    )
}

// ---------------------------------------------------------------------------
// Building.

pub(super) struct Context<'a> {
    pub atlas: &'a Atlas,
    pub spec: &'a ElbowSpec,
    pub directory: &'a Path,
    pub check: bool,
    pub arm_definition: &'a ArmDefinition,
    pub hinge: &'a JointDefinition,
    pub humerus: &'a TriangleMesh,
    pub humeral: &'a Humeral,
    pub ulna: &'a TriangleMesh,
    pub radius: &'a TriangleMesh,
    pub frames: &'a Frames,
    pub atlas_built: &'a Built,
}

/// The forearm bones moved by the ulna's seat, and the forearm's rotation
/// axis fitted on them.
struct PlacedForearm {
    ulna: TriangleMesh,
    radius_on_ulna: TriangleMesh,
    olecranon: Vector3<f64>,
    atlas_axis: Vector3<f64>,
    head: FittedHead,
    ulnar_centre: Vector3<f64>,
    ulnar_radius: f64,
    ulnar_rms: f64,
    ulnar_points: usize,
    /// The axis's proximal point and its direction (towards the elbow).
    proximal: Vector3<f64>,
    axis: Vector3<f64>,
}

fn place_forearm(
    c: &Context,
    motion: &Move,
    triad: &Triad,
    pronation_reference: f64,
) -> Result<PlacedForearm, BuildError> {
    let spec = c.spec;
    let seated_spec = &spec.seated;
    let landmark = |name: &str| c.atlas.landmark(name);
    let ulna = moved_mesh(c.ulna, &|p| motion.point(p))?;
    let radius_on_ulna = moved_mesh(c.radius, &|p| motion.point(p))?;
    let olecranon = motion.point(&landmark("olecranon_tip")?);
    let styloid = motion.point(&landmark("ulnar_styloid_tip")?);

    let atlas_axis = motion.direction(&c.frames.forearm_axis);
    let head = fit_head(
        &radius_on_ulna,
        &motion.point(&c.frames.radial_head),
        &atlas_axis,
        &spec.fit,
    )?;
    let axis_spec = &seated_spec.forearm_axis;
    let (ulnar_centre, ulnar_radius, ulnar_rms, ulnar_points) =
        fit_ulnar_head(&ulna, &olecranon, &styloid, axis_spec)?;
    let dorsal = {
        let back = -motion.direction(&triad.anterior);
        (back - atlas_axis * back.dot(&atlas_axis)).normalize()
    };
    // Towards the radius: square to the axis and to the dorsal direction,
    // on the radial styloid's side of the ulnar head.
    let radial = {
        let across = atlas_axis.cross(&dorsal);
        let towards = motion.point(&landmark("radial_styloid_tip")?) - ulnar_centre;
        if across.dot(&towards) < 0.0 {
            -across
        } else {
            across
        }
    };
    let distal = ulnar_centre
        + dorsal * (axis_spec.dorsal_of_ulnar_head_mm * MM)
        + radial * (axis_spec.radial_of_ulnar_head_mm * MM);
    let axis = (head.centre - distal).normalize();
    // Refit the head about the new axis.
    let head = fit_head(&radius_on_ulna, &head.centre, &axis, &spec.fit)?;
    // The axis's proximal point (joint round J24): the measured axis passes
    // the radial head's centre at the play's head-centre offset
    // (`[seated.radial_play] centre_offset_mm`, `oki2019`), so the radius
    // turns about a line that far from its fitted centre and the bone's own
    // head orbits as the play's spring and its reading of the head's travel
    // assume. Until J24 the axis ran through the fitted centre and the
    // orbit existed only in the play's reading. The offset is written in
    // the play's frame ([`slide_directions`]) at the reference pose's
    // rotation; the axis's direction depends on the point by a fraction of
    // a degree, so the two are found together (three passes).
    let play_spec = &seated_spec.radial_play;
    let head_centre = HeadCentre {
        offset: play_spec.centre_offset_mm * MM,
        lateral_at: play_spec.centre_lateral_at_deg.to_radians(),
    };
    let centre_off_axis = |axis: &Vector3<f64>| {
        let (_, lateral) = slide_directions(axis, &triad.anterior, &triad.lateral);
        head_centre.from_axis(pronation_reference, axis, &lateral)
    };
    let mut axis = axis;
    for _ in 0..3 {
        axis = (head.centre - centre_off_axis(&axis) - distal).normalize();
    }
    let proximal = head.centre - centre_off_axis(&axis);
    Ok(PlacedForearm {
        ulna,
        radius_on_ulna,
        olecranon,
        atlas_axis,
        head,
        ulnar_centre,
        ulnar_radius,
        ulnar_rms,
        ulnar_points,
        proximal,
        axis,
    })
}

/// Writes `elbow-seated.json` and `elbow-seated-report.md`.
pub(super) fn build(c: &Context) -> Result<(), BuildError> {
    // Joint round J26 (staged): with `[seated.capitellum_flexion] on`, the
    // seated elbow's capitellum ball is centred the donors' mean off the
    // flexion axis instead of on it, its radius refitted to the same
    // surface points; everything after is built on it.
    let flexion_spec = &c.spec.seated.capitellum_flexion;
    let off_axis;
    let off_context;
    let on_axis = c.humeral;
    let (c, off_axis_rms) = if flexion_spec.on {
        let off_axis_rms;
        (off_axis, off_axis_rms) = capitellum_off_axis(
            c.humeral,
            &Triad::new(c.frames),
            flexion_spec.anterior_mm * MM,
            flexion_spec.distal_mm * MM,
        );
        off_context = Context {
            humeral: &off_axis,
            ..*c
        };
        (&off_context, Some(off_axis_rms))
    } else {
        (c, None)
    };
    let spec = c.spec;
    let seated_spec = &spec.seated;
    let thickness = &spec.contact.thickness;
    let notch_layer = mean(&thickness.notch_mm)?;
    let atlas_definition = &c.atlas_built.definition;
    let ulnar_clearance = atlas_definition.humeroulnar.clearance;
    let radial_clearance = atlas_definition.humeroradial.clearance;
    let triad = Triad::new(c.frames);
    let landmark = |name: &str| c.atlas.landmark(name);
    let pronation_reference = c
        .arm_definition
        .bodies
        .iter()
        .flat_map(|body| &body.joints)
        .find(|joint| joint.coordinate == "forearm_pronation")
        .map(|joint| joint.reference_angle)
        .ok_or_else(|| BuildError::Spec("the arm has no forearm_pronation coordinate".into()))?;

    // 1. The ulna, with the radius and hand on it, and 2. the forearm's
    // axis fitted on them.
    let target = (thickness.trochlea_mm + notch_layer) * MM + ulnar_clearance;
    let samples = &c.atlas_built.notch.samples;
    let notch_seat = seat_ulna(samples, c.humeral, target, None);
    let notch_placed = place_forearm(c, &notch_seat.motion, &triad, pronation_reference)?;
    let capitellum = c.humeral.capitellum_centre;
    let flexion = c.humeral.axis.direction;
    let offset_of = |placed: &PlacedForearm| {
        capitellum_offset(
            &capitellum,
            &placed.proximal,
            &placed.axis,
            &flexion,
            &triad,
        )
    };
    let notch_reading = offset_of(&notch_placed);
    let notch_spread = notch_seat.spread;
    let notch_points = [
        notch_placed.head.centre,
        notch_placed.ulnar_centre,
        notch_placed.olecranon,
    ];
    let notch_rotation = notch_seat.motion.rotation;
    // Joint round J25: the capitellum's centre against the forearm's axis
    // is measured (R52a, the nine MULTIS donors), so the seat is the notch's
    // fit that also puts it there. The axis is fitted on the bones, so the
    // seat carries the last fit's axis with the ulna and the fit is made
    // again on the new seat; the play's offset, fixed to the humerus's
    // frame, makes the carried axis differ from the refitted one by a few
    // micrometres, so the wanted place is corrected by the miss, three times.
    let offset_spec = &seated_spec.capitellum_offset;
    let measured_offset = [offset_spec.anterior_mm * MM, offset_spec.lateral_mm * MM];
    let (seat, placed) = if offset_spec.reseat {
        let mut wanted = measured_offset;
        let mut seat = notch_seat;
        let mut placed = notch_placed;
        for _ in 0..3 {
            let back = seat.motion.rotation.transpose();
            let goal = OffsetGoal {
                point: back * (placed.proximal - seat.motion.translation),
                direction: back * placed.axis,
                capitellum,
                flexion,
                triad: &triad,
                wanted,
            };
            seat = seat_ulna(samples, c.humeral, target, Some(&goal));
            placed = place_forearm(c, &seat.motion, &triad, pronation_reference)?;
            let reading = offset_of(&placed);
            for i in 0..2 {
                wanted[i] += measured_offset[i] - reading[i];
            }
        }
        (seat, placed)
    } else {
        (notch_seat, notch_placed)
    };
    let reading = offset_of(&placed);
    let motion = &seat.motion;
    let PlacedForearm {
        ulna,
        radius_on_ulna,
        olecranon,
        atlas_axis,
        head,
        ulnar_centre,
        ulnar_radius,
        ulnar_rms,
        ulnar_points,
        proximal,
        axis,
    } = placed;
    let axis_spec = &seated_spec.forearm_axis;

    // 3. The dish and the radius's slide. The dish keeps the atlas head's
    // rim height and the depth of the atlas dish; its own axis is put
    // through the capitellum's centre, so that the head bears on the middle
    // of its dish, and the radius slides along the forearm's axis until the
    // dish's middle stands the clearance from the capitellum's cartilage.
    let dish_spec = &seated_spec.dish;
    let dish_radius = dish_spec.radius_mm * MM;
    let atlas_depth = head.depth;
    // The measured depth (joint round 3), set below the atlas head's top.
    let depth = (dish_spec.depth_mm * MM).min(dish_radius);
    let rim = (dish_radius * dish_radius - (dish_radius - depth).powi(2)).sqrt();
    let half_angle = (rim / dish_radius).asin();
    let dish_layer = mean(&thickness.dish_mm)?;
    // The middle of the dish's cartilage surface, on the forearm's axis.
    let middle = head.centre + axis * (head.top - depth + dish_layer * MM);
    // The dish is fitted with the forearm turned to `fit_rotation_deg`: as
    // the radius sees it, the capitellum's centre is turned back about the
    // forearm's axis by the turn from the reference pose to that rotation
    // (about the axis's own line, through its proximal point, J24).
    let capitellum = c.humeral.capitellum_centre;
    let ball = c.humeral.capitellum_radius + thickness.capitellum_mm * MM;
    let reach = ball + radial_clearance;
    // The capitellum's centre as the radius sees it with the forearm at
    // `rotation` (radians of `forearm_pronation`).
    let seen_from_radius = |rotation: f64| {
        let turn_back = rotation_about(&axis, pronation_reference - rotation);
        proximal + turn_back * (capitellum - proximal)
    };
    // The radius's slide along the axis, the dish's pole and its sphere's
    // centre, for the dish fitted with the forearm at `rotation`.
    let fit_dish = |rotation: f64| -> Result<(f64, Vector3<f64>, Vector3<f64>), BuildError> {
        let ball_centre = seen_from_radius(rotation);
        // |middle + s axis - ball_centre| = reach, the root below (approaching).
        let offset = middle - ball_centre;
        let (b_half, c_term) = (offset.dot(&axis), offset.norm_squared() - reach * reach);
        let discriminant = b_half * b_half - c_term;
        if discriminant < 0.0 {
            return Err(BuildError::Atlas(
                "the radius cannot be slid onto the capitellum along the forearm's axis".into(),
            ));
        }
        let slide_length = -b_half - discriminant.sqrt();
        let pole = (middle + axis * slide_length - ball_centre).normalize();
        let dish_centre = middle + axis * slide_length - pole * dish_radius;
        Ok((slide_length, pole, dish_centre))
    };
    let fit_rotation = dish_spec.fit_rotation_deg.to_radians();
    let ball_centre = seen_from_radius(fit_rotation);
    let (slide_length, pole, dish_centre) = fit_dish(fit_rotation)?;
    let slide = axis * slide_length;
    let radius = moved_mesh(&radius_on_ulna, &|p| p + slide)?;
    let middle = middle + slide;
    // Joint round J25, for the owner's rule (the dish fitted at neutral,
    // 2026-11-17): the rigid radius's least gap over its dish through the
    // measured arc, with the dish fitted by the rule and, beside it, at 45
    // degrees either way. Printed, not used.
    let arc_deg = FIT_SENSITIVITY_ARC_DEG;
    let mut fit_sensitivity = Vec::new();
    for fit_deg in [-45.0, dish_spec.fit_rotation_deg, 45.0] {
        let (_, fit_pole, fit_centre) = fit_dish(f64::to_radians(fit_deg))?;
        let patch = sphere_cap_patch(
            &fit_centre,
            dish_radius,
            &fit_pole,
            half_angle,
            (spec.contact.dish_grid[0], spec.contact.dish_grid[1]),
        );
        let gaps: Vec<f64> = arc_deg
            .iter()
            .map(|rotation| {
                let seen = seen_from_radius(rotation.to_radians());
                patch
                    .iter()
                    .map(|point| (point.position - seen).norm() - ball)
                    .fold(f64::INFINITY, f64::min)
            })
            .collect();
        fit_sensitivity.push((fit_deg, gaps));
    }
    let contact_off_axis = pole.angle(&(-axis)).to_degrees();
    let off_line = {
        let offset = ball_centre - middle;
        mm((offset - axis * offset.dot(&axis)).norm())
    };
    // In the reference pose (the atlas's supination) the capitellum's
    // centre is where it is: the bearing point's angle from the dish's
    // middle, seen from the dish's centre, and the least gap over the dish.
    let reference_bearing = {
        let towards = (capitellum - dish_centre).normalize();
        towards.angle(&pole).to_degrees()
    };
    let reference_gap = {
        let reach = c.humeral.capitellum_radius + thickness.capitellum_mm * MM;
        sphere_cap_patch(
            &dish_centre,
            dish_radius,
            &pole,
            half_angle,
            (spec.contact.dish_grid[0], spec.contact.dish_grid[1]),
        )
        .iter()
        .map(|point| (point.position - capitellum).norm() - reach)
        .fold(f64::INFINITY, f64::min)
    };
    let (neck, neck_point, neck_radius) = neck_axis(
        &radius,
        &(head.centre + slide),
        &axis,
        dish_spec.neck_window_mm,
    )?;
    let neck_to_forearm = neck.angle(&axis).to_degrees();
    let dish_on_neck = (-pole).angle(&neck).to_degrees();

    // The seated frames.
    let mut frames = c.frames.clone();
    frames.radial_head = head.centre + slide;
    frames.ulnar_head = motion.point(&c.frames.ulnar_head);
    frames.forearm_axis = axis;
    frames.wrist = motion.point(&c.frames.wrist) + slide;
    frames.knuckle = motion.point(&c.frames.knuckle) + slide;
    frames.wrist_flexion_axis = motion.direction(&c.frames.wrist_flexion_axis);
    frames.wrist_deviation_axis = motion.direction(&c.frames.wrist_deviation_axis);

    // 4. The definition in the seated pose.
    let built = definition(
        c.atlas,
        spec,
        c.arm_definition,
        c.hinge,
        c.humerus,
        c.humeral,
        Pose {
            name: "seated pose",
            ulna: &ulna,
            radius: &radius,
            frames: &frames,
        },
    )?;
    let mut definition = built.definition.clone();
    definition.name = format!("{} (forearm bones seated)", definition.name);
    let pair = &mut definition.humeroradial;
    pair.dish_pole = list(&pole);
    pair.dish = Some(DishDefinition {
        centre: list(&dish_centre),
        radius: round(dish_radius),
        axis: list(&pole),
    });
    pair.dish_half_angle = round(half_angle);
    // Cartilage cannot be pressed thinner than nothing (joint round 5).
    pair.cartilage.large_strain = seated_spec.large_strain;
    definition.humeroulnar.cartilage.large_strain = seated_spec.large_strain;
    // The notch's incongruity: the coronoid tip is the end of the notch
    // that faces forward in the seated pose.
    let gap_spec = &seated_spec.incongruity;
    let coronoid_angle = {
        let notch = &definition.humeroulnar;
        let (axis, zero) = (
            Vector3::from(notch.axis).normalize(),
            Vector3::from(notch.zero_direction).normalize(),
        );
        let side = axis.cross(&zero);
        let forward = |angle: f64| (zero * angle.cos() + side * angle.sin()).dot(&triad.anterior);
        let [first, last] = notch.notch_angles;
        if forward(first) > forward(last) {
            first
        } else {
            last
        }
    };
    // The notch's patch stands for the cartilage's outline, not the bone's
    // (joint round 7): it runs on past the bone at each tip by the stated
    // angles. The incongruity is mapped over the cartilage's arc, tip to tip.
    let [olecranon_cap, coronoid_cap] = seated_spec.outline.tip_cartilage_deg.map(f64::to_radians);
    let coronoid_is_last = coronoid_angle == definition.humeroulnar.notch_angles[1];
    let caps = if coronoid_is_last {
        [olecranon_cap, coronoid_cap]
    } else {
        [coronoid_cap, olecranon_cap]
    };
    let bony_angles = definition.humeroulnar.notch_angles;
    definition.humeroulnar.notch_angles = [
        round(bony_angles[0] - caps[0]),
        round(bony_angles[1] + caps[1]),
    ];
    let coronoid_angle = if coronoid_is_last {
        definition.humeroulnar.notch_angles[1]
    } else {
        definition.humeroulnar.notch_angles[0]
    };
    definition.humeroulnar.incongruity = Some(NotchIncongruity {
        coronoid_angle,
        sector_middles: gap_spec.sector_middles_deg,
        sector_half_widths: gap_spec.sector_half_widths_deg,
        sector_edge_gap: round(gap_spec.sector_edge_gap_mm * MM),
        depth_gap: round(gap_spec.depth_gap_mm * MM),
        edge_factor: gap_spec.edge_factor,
        tip_cap: Some(round(gap_spec.tip_cap_mm * MM)),
    });
    // The trochlea beyond its lateral crest, fitted to the atlas by position
    // and angle, and the notch widened laterally to its measured extent
    // (joint round 8). The notch's grid keeps its cells' size.
    let lateral_spec = &seated_spec.lateral;
    let (groove_s, groove_r) = lateral::groove(c.humeral);
    let notch_r0 = groove_r + thickness.trochlea_mm * MM + ulnar_clearance + notch_layer * MM;
    let lateral_ratio = mean(&lateral_spec.notch_lateral_in_r0)?;
    let fitted_along = definition.humeroulnar.notch_along;
    let lateral_end = (groove_s + lateral_ratio * notch_r0).max(fitted_along[1]);
    let flank_fit = lateral::fit_flank(
        c.humerus,
        c.humeral,
        &triad,
        &spec.fit,
        lateral_spec,
        lateral_end,
    )?;
    {
        let notch = &mut definition.humeroulnar;
        // The notch, built as the trochlea's mate, must clear the flank
        // through the whole range of flexion, not only in the seated pose:
        // bone does not pass through bone.
        let mut flank = flank_fit.flank.clone();
        flank.mate_turns = Some(
            c.hinge
                .range
                .map(|end| round(end - c.hinge.reference_angle)),
        );
        notch.flank = Some(flank);
        notch.notch_along = [fitted_along[0], round(lateral_end)];
        let widened = (lateral_end - fitted_along[0]) / (fitted_along[1] - fitted_along[0]);
        notch.notch_grid[0] = (notch.notch_grid[0] as f64 * widened).round() as usize;
        // The measured notch narrows laterally: past the fitted range the
        // cells beyond its retreating tips carry no area.
        notch.outline = Some(NotchOutline {
            coronoid_angle,
            from: fitted_along[1],
            along: lateral_spec
                .outline_x_in_r0
                .iter()
                .map(|x| round(groove_s + x * notch_r0))
                .collect(),
            coronoid_retreat: lateral_spec
                .coronoid_retreat_deg
                .iter()
                .map(|d| round(d.to_radians()))
                .collect(),
            olecranon_retreat: lateral_spec
                .olecranon_retreat_deg
                .iter()
                .map(|d| round(d.to_radians()))
                .collect(),
        });
    }
    let mut notch_samples = built.notch.samples.clone();
    let extension = lateral::extension_samples(
        &ulna,
        &definition.humeroulnar,
        fitted_along[1],
        spec.fit.notch_reach_mm * MM,
        spec.fit.notch_facing,
        thickness.trochlea_mm * MM,
    );
    notch_samples.extend(extension.iter().copied());
    // The notch's articular outline (joint round 4): the grid cells with one
    // of the seated ulna's notch surface points near their middle.
    let mut outline = articular_cells(
        &definition.humeroulnar,
        &notch_samples,
        seated_spec.outline.reach_mm * MM,
        caps,
    );
    // Where the notch was widened past the atlas ulna, the measured outline
    // (MULTIS) is the articular surface.
    {
        let notch = &definition.humeroulnar;
        let (grid, along, angles) = (notch.notch_grid, notch.notch_along, notch.notch_angles);
        let ds = (along[1] - along[0]) / grid[0] as f64;
        let da = (angles[1] - angles[0]) / grid[1] as f64;
        if let Some(widened) = &notch.outline {
            for i in 0..grid[0] {
                let s = along[0] + (i as f64 + 0.5) * ds;
                if s <= fitted_along[1] {
                    continue;
                }
                for j in 0..grid[1] {
                    let angle = angles[0] + (j as f64 + 0.5) * da;
                    let cell = i * grid[1] + j;
                    if widened.keeps(s, angle, angles) && !outline.contains(&cell) {
                        outline.push(cell);
                    }
                }
            }
            outline.sort_unstable();
        }
    }
    let mut outline_share = (
        outline.len(),
        definition.humeroulnar.notch_grid[0] * definition.humeroulnar.notch_grid[1],
    );
    definition.humeroulnar.articular_cells = Some(outline);
    // Cartilage of varying thickness (joint round 8).
    let layers_spec = &seated_spec.layers;
    let incongruity = definition
        .humeroulnar
        .incongruity
        .clone()
        .ok_or_else(|| BuildError::Spec("the seated notch has no incongruity".into()))?;
    let (notch_layers, dish_layers) =
        lateral::layers(layers_spec, &definition, c.humeral, &triad, &incongruity);
    definition.humeroulnar.layers = Some(notch_layers);
    definition.humeroradial.layers = Some(dish_layers);
    // The widening is a toggle, off by default (the owner's ruling of
    // 2026-11-19): the notch keeps its fitted width, the map and the flank
    // stay, and the widened form is kept for `ELBOW_VARIANT=widened`. The
    // narrow form is joint round 8's `narrow` (the grid keeps its cells'
    // size; the outline trims nothing within the fitted width); its
    // articular outline is measured on the seated ulna's own points.
    let widened_grid = definition.humeroulnar.notch_grid;
    if !lateral_spec.widen_notch {
        let notch = &mut definition.humeroulnar;
        let widened = WidenedNotch {
            notch_along: notch.notch_along,
            notch_grid: notch.notch_grid,
            articular_cells: notch.articular_cells.take(),
        };
        let share = (fitted_along[1] - fitted_along[0]) / (notch.notch_along[1] - notch.notch_along[0]);
        notch.notch_grid[0] = (notch.notch_grid[0] as f64 * share).round() as usize;
        notch.notch_along = fitted_along;
        let narrow = articular_cells(
            notch,
            &built.notch.samples,
            seated_spec.outline.reach_mm * MM,
            caps,
        );
        outline_share = (narrow.len(), notch.notch_grid[0] * notch.notch_grid[1]);
        notch.articular_cells = Some(narrow);
        notch.widened = Some(widened);
    }
    // The radial head's play in its ring, on for the seated elbow.
    let play_spec = &seated_spec.radial_play;
    definition.radial_play = Some(RadialPlay {
        stiffness: play_spec
            .displacement_mm
            .map(|d| round(play_spec.force_n / (d * MM))),
        range: round(play_spec.range_mm * MM),
        head: Some(OvalHead {
            semi_axes: play_spec.semi_axes_mm.map(|a| round(a * MM)),
            long_axis_at_notch: round(play_spec.long_axis_at_notch_deg.to_radians()),
        }),
        centre: Some(HeadCentre {
            offset: round(play_spec.centre_offset_mm * MM),
            lateral_at: round(play_spec.centre_lateral_at_deg.to_radians()),
        }),
        // N·s/mm to N·s/m.
        damping: Some(round(play_spec.damping_n_s_per_mm * 1e3)),
    });
    // Joint round J27: the humerus's and the seated ulna's diaphyses as
    // `bottlang2000` read them, for the tests and the report.
    let distal = (c.frames.elbow - c.frames.shoulder).normalize();
    let humeral_diaphysis = diaphysis::line(c.humerus, diaphysis::HUMERUS_WINDOW, &distal)
        .ok_or_else(|| BuildError::Atlas("the humerus's diaphysis has too few sections".into()))?;
    let ulnar_diaphysis = diaphysis::line(&ulna, diaphysis::ULNA_WINDOW, &distal)
        .ok_or_else(|| BuildError::Atlas("the ulna's diaphysis has too few sections".into()))?;
    let r = motion.rotation;
    definition.seating = Some(SeatingDefinition {
        ulna: RigidMove {
            rotation: [0, 1, 2].map(|i| [0, 1, 2].map(|j| round(r[(i, j)]))),
            translation: list(&motion.translation),
        },
        radius_slide: list(&slide),
        forearm_point: list(&(proximal + slide)),
        forearm_axis: list(&axis),
        radial_neck: Some([list(&neck_point), list(&neck)]),
        humeral_diaphysis: Some([list(&humeral_diaphysis.0), list(&humeral_diaphysis.1)]),
        ulnar_diaphysis: Some([list(&ulnar_diaphysis.0), list(&ulnar_diaphysis.1)]),
    });
    definition.provenance.push(provenance(
        "seating of the forearm bones",
        "derived",
        "bodyparts3d-2009",
        &format!("{} {}", seated_spec.note, seated_spec.notch_note),
    ));
    if offset_spec.reseat {
        definition.provenance.push(provenance(
            "capitellum against the forearm axis (the ulna's seat)",
            "derived",
            &offset_spec.source,
            &offset_spec.note,
        ));
    }
    if flexion_spec.on {
        definition.provenance.push(provenance(
            "capitellum against the flexion axis (staged)",
            "measured",
            &flexion_spec.source,
            &flexion_spec.note,
        ));
    }
    definition.provenance.push(provenance(
        "dish of the radial head",
        // Joint round J23: a sphere through the dish's measured depth and
        // diameter (luenam2021, farr2023).
        "derived",
        &seated_spec.dish.source,
        &format!("{} {}", seated_spec.dish.note, seated_spec.dish.depth_note),
    ));
    definition.provenance.push(provenance(
        "tilt of the radial head's dish",
        "derived",
        "bodyparts3d-2009",
        &format!(
            "{} {}",
            seated_spec.dish.fit_rotation_note, seated_spec.dish.orientation_note
        ),
    ));
    // Joint round J22: with the strain-stiffening law on, the seated elbow
    // takes it from the atlas elbow's cartilage, cloned above.
    let stiffening = &spec.contact.stiffening;
    definition.provenance.push(if stiffening.on {
        provenance(
            "cartilage pressure law of the seated elbow",
            "derived",
            &stiffening.source,
            &format!(
                "The atlas elbow's strain-stiffening law ([contact.stiffening]) in place of \
                 the large-strain law, for both joints. {}",
                stiffening.note
            ),
        )
    } else {
        provenance(
            "cartilage pressure law of the seated elbow",
            "measured",
            "bei2004",
            &seated_spec.large_strain_note,
        )
    });
    definition.provenance.push(provenance(
        "incongruity of the trochlear notch",
        "measured",
        &gap_spec.source,
        &format!("{} {}", gap_spec.note, gap_spec.tip_cap_note),
    ));
    definition.provenance.push(provenance(
        "articular outline of the trochlear notch",
        "derived",
        "bodyparts3d-2009",
        &seated_spec.outline.note,
    ));
    definition.provenance.push(provenance(
        "cartilage of the trochlear notch past its bony tips",
        "measured",
        &seated_spec.outline.tip_source,
        &seated_spec.outline.tip_note,
    ));
    definition.provenance.push(provenance(
        "lateral flank of the trochlea",
        "measured",
        "bodyparts3d-2009",
        &lateral_spec.flank_note,
    ));
    definition.provenance.push(provenance(
        "lateral extent of the trochlear notch",
        "measured",
        &lateral_spec.notch_source,
        &format!("{} {}", lateral_spec.notch_note, lateral_spec.outline_note),
    ));
    definition.provenance.push(provenance(
        "cartilage thickness map",
        "measured",
        &layers_spec.source,
        &layers_spec.note,
    ));
    definition.provenance.push(provenance(
        "combined cartilage at the olecranon part of the notch",
        "measured",
        &layers_spec.olecranon_source,
        &layers_spec.note,
    ));
    definition.provenance.push(provenance(
        "play of the radial head in its ring",
        "derived",
        &play_spec.source,
        &format!(
            "{} {} {} {}",
            play_spec.note, play_spec.head_note, play_spec.centre_note, play_spec.damping_note
        ),
    ));
    definition.provenance.push(provenance(
        "forearm rotation axis",
        "derived",
        &axis_spec.source,
        &axis_spec.note,
    ));

    // 5. The optional groups.
    let groups = Groups {
        spec,
        frames: &frames,
        humerus: c.humerus,
        ulna: &ulna,
        flexing: &built.flexing,
        attached: &built.attached,
        head_ball: (frames.radial_head, built.head.radius),
        olecranon,
        hinge: c.hinge,
        atlas: c.atlas,
    };
    let (extra, notes) = groups.bundles()?;
    for ligament in &mut definition.ligaments {
        if ligament.name == "mcl_posterior_bundle" {
            ligament.replaced_by = vec![
                seated_spec.fan.group.clone(),
                seated_spec.pb_wrap.group.clone(),
                seated_spec.pb_wrap.late_group.clone(),
            ];
        }
    }
    // Joint round 18 (the lead's decision 2): the anterior capsule resists
    // hyperextension in the default elbow.
    let capsule = &seated_spec.capsule;
    let extra = extra.into_iter().map(|mut ligament| {
        let anterior = ligament.name.starts_with("capsule_anterior_")
            && ligament.group.as_deref() == Some(capsule.group.as_str());
        if capsule.anterior_default && anterior {
            ligament.group = None;
            ligament.replaced_by = vec![capsule.lead_group.clone()];
            ligament.provenance.push(super::provenance(
                "default",
                "constructed",
                &capsule.source,
                &capsule.anterior_default_note,
            ));
        }
        ligament
    });
    definition.ligaments.extend(extra);
    let every = vec![
        seated_spec.fan.group.clone(),
        seated_spec.extensor.group.clone(),
        seated_spec.capsule.group.clone(),
    ];
    for groups in [
        Vec::new(),
        every.clone(),
        vec![seated_spec.capsule.lead_group.clone()],
        vec![seated_spec.pb_wrap.group.clone()],
        vec![seated_spec.pb_wrap.late_group.clone()],
    ] {
        RealElbow::assemble(
            c.arm_definition.clone(),
            definition.clone(),
            Tendon::Rigid,
            &ElbowOptions {
                ligament_groups: groups,
                ..ElbowOptions::default()
            },
        )
        .map_err(|error| {
            BuildError::Spec(format!("the seated elbow does not assemble: {error}"))
        })?;
    }

    // 6. The report.
    let atlas_wrist = c.frames.wrist;
    let ulnar_reach = 15.0 * MM;
    let (atlas_ulnar, atlas_ulnar_radius, _, _) = fit_ulnar_head(
        c.ulna,
        &landmark("olecranon_tip")?,
        &landmark("ulnar_styloid_tip")?,
        axis_spec,
    )?;
    let variance_atlas = ulnar_variance(
        c.radius,
        &atlas_ulnar,
        atlas_ulnar_radius,
        &c.frames.forearm_axis,
        ulnar_reach,
    );
    let variance_seated = ulnar_variance(&radius, &ulnar_centre, ulnar_radius, &axis, ulnar_reach);
    let flexion_axis = c.humeral.axis.direction;
    let humeral_long = (c.frames.shoulder - c.frames.elbow).normalize();
    let frontal = |v: &Vector3<f64>| v - triad.anterior * v.dot(&triad.anterior);
    let least_distance = |point: &Vector3<f64>, direction: &Vector3<f64>| {
        let across = flexion_axis.cross(direction);
        ((point - c.humeral.axis.point).dot(&across) / across.norm()).abs()
    };
    let old_axis_point = c.frames.radial_head;
    let lines = vec![
        format!(
            "Ulna: moved rigidly by {:.2} mm (at the middle of the notch) and turned {:.2}°, so that its {} notch points lie most nearly at one distance from the trochlea's bone, its axis on the trochlea's: after the move they lie {:.2} mm (mean; {:.2} to {:.2} mm) from it, against {:.2} mm for published cartilage ({:.2} mm) and the clearance ({:.2} mm); root mean square {:.2} mm about the target. The rest, a notch deeper than the trochlea by the difference all round, cannot be closed by a rigid move: the joint's notch surface is laid at the cartilage and clearance from the trochlea, so it stands that much off the atlas notch's bone. {}",
            mm(seat.shift),
            seat.turn.to_degrees(),
            c.atlas_built.notch.points,
            mm(seat.spaces[1]),
            mm(seat.spaces[2]),
            mm(seat.spaces[3]),
            mm(target),
            thickness.trochlea_mm + notch_layer,
            mm(ulnar_clearance),
            mm(seat.spaces[0]),
            seated_spec.notch_note
        ),
        {
            let measured = format!(
                "measured {:+.2} ± {:.2} mm anterior and {:+.2} ± {:.2} mm lateral (`{}`, R52a: the nine MULTIS donors, 4 F / 5 M, sexes weighted equally, the forearm axis from the radial head's centre to the ulnar head's)",
                offset_spec.anterior_mm,
                offset_spec.sd_mm[0],
                offset_spec.lateral_mm,
                offset_spec.sd_mm[1],
                offset_spec.source,
            );
            let alone = format!(
                "the notch's fit alone puts the capitellum's centre {:+.2} mm anterior and {:+.2} mm lateral of the forearm's axis ({:+.1} and {:+.1} SD), root mean square of the notch points about their mean {:.2} mm",
                mm(notch_reading[0]),
                mm(notch_reading[1]),
                mm(notch_reading[0]) / offset_spec.sd_mm[0] - offset_spec.anterior_mm / offset_spec.sd_mm[0],
                mm(notch_reading[1]) / offset_spec.sd_mm[1] - offset_spec.lateral_mm / offset_spec.sd_mm[1],
                mm(notch_spread),
            );
            if offset_spec.reseat {
                let turned = {
                    let relative = motion.rotation * notch_rotation.transpose();
                    ((relative.trace() - 1.0) / 2.0).clamp(-1.0, 1.0).acos()
                };
                format!(
                    "Capitellum against the forearm axis (joint round J25; derived seat): {alone}; {measured}. The seat is the notch's fit that puts it there instead: {:+.2} mm anterior and {:+.2} mm lateral, the notch points' root mean square about their mean {:.2} mm. Against the notch's fit alone the forearm is turned {:.2}° and the radial head's centre moved {:.2} mm, the ulnar head's {:.2} mm and the olecranon's tip {:.2} mm.",
                    mm(reading[0]),
                    mm(reading[1]),
                    mm(seat.spread),
                    turned.to_degrees(),
                    mm((head.centre - notch_points[0]).norm()),
                    mm((ulnar_centre - notch_points[1]).norm()),
                    mm((olecranon - notch_points[2]).norm()),
                )
            } else {
                format!(
                    "Capitellum against the forearm axis (joint round J25): {alone}; {measured}. Not re-seated (`[seated.capitellum_offset] reseat = false`)."
                )
            }
        },
        {
            let measured = format!(
                "the donors' sphere centre lies {:+.2} ± {:.2} mm anterior and {:+.2} ± {:.2} mm distal of the axis fitted by this builder's construction (`{}`, joint round J26: the nine MULTIS donors, 4 F / 5 M, sexes weighted equally; `tools/research/j26/capitellum_flexion.py`)",
                flexion_spec.anterior_mm,
                flexion_spec.sd_mm[0],
                flexion_spec.distal_mm,
                flexion_spec.sd_mm[1],
                flexion_spec.source,
            );
            match off_axis_rms {
                Some(refit) => format!(
                    "Capitellum against the flexion axis (joint round J26; staged, `[seated.capitellum_flexion] on`): {measured}. The seated elbow's ball is centred there, {:.2} mm off the axis: radius {:.2} mm (on the axis {:.2} mm), misfit to the same {} surface points {:.2} mm (on the axis {:.2} mm); the joint's clearance is the atlas fit's.",
                    mm((c.humeral.capitellum_centre - on_axis.capitellum_centre).norm()),
                    mm(c.humeral.capitellum_radius),
                    mm(on_axis.capitellum_radius),
                    on_axis.capitellum_samples.len(),
                    mm(refit),
                    mm(on_axis.capitellum_rms),
                ),
                None => format!(
                    "Capitellum against the flexion axis (joint round J26): {measured}. The ball stays centred on the axis (`[seated.capitellum_flexion] on = false`)."
                ),
            }
        },
        format!(
            "Forearm axis: {:.2} mm from the fitted centre of the radial head (side wall {:.2} mm in radius, circle misfit {:.2} mm), the head's centre lying that far off it as the play's centre offset says (joint round J24; `oki2019`), and {:.2} mm dorsal and {:.2} mm radial of the fitted centre of the ulnar head (sphere of {:.2} mm through {} points, misfit {:.2} mm); {:.2}° from the atlas axis (radial head landmark to ulnar head centre). Angle to the fitted flexion axis {:.1}° (atlas axis {:.1}°); least distance between the two axes {:.1} mm (atlas axis {:.1} mm).",
            mm((head.centre - proximal).norm()),
            mm(head.radius),
            mm(head.rms),
            axis_spec.dorsal_of_ulnar_head_mm,
            axis_spec.radial_of_ulnar_head_mm,
            mm(ulnar_radius),
            ulnar_points,
            mm(ulnar_rms),
            axis.angle(&atlas_axis).to_degrees(),
            axis.angle(&flexion_axis).to_degrees(),
            c.frames.forearm_axis.angle(&flexion_axis).to_degrees(),
            mm(least_distance(&(proximal + slide), &axis)),
            mm(least_distance(&old_axis_point, &c.frames.forearm_axis)),
        ),
        format!(
            "Radial head dish: rebuilt as a sphere of {:.1} mm radius (derived; source `{}`), {:.2} mm deep at its cartilage from the line of its rim (measured; the atlas dish is {:.2} mm deep from the head's highest point), so {:.2} mm across to its rim and a half-angle of {:.1}° (the atlas head is {:.2} mm in radius); the radius slid {:.2} mm towards the elbow along the forearm axis, until the middle of the dish stands {:.2} mm from the capitellum's cartilage surface ({:.2} mm radius) with the forearm turned to {:+.1}° (forearm_pronation; 0 is thumb-up, the reference pose is {:+.1}°).",
            dish_spec.radius_mm,
            dish_spec.source,
            mm(depth),
            mm(atlas_depth),
            mm(2.0 * rim),
            half_angle.to_degrees(),
            mm(head.radius),
            mm(slide_length),
            mm(radial_clearance),
            mm(ball),
            dish_spec.fit_rotation_deg,
            pronation_reference.to_degrees(),
        ),
        format!(
            "Dish tilt (derived seating rule, not a measured constant): the dish's own axis faces the capitellum's centre with the forearm at {:+.1}°; it lies {:.1}° from the forearm's axis, because the capitellum's centre lies {:.2} mm off that axis. Published, beside it: radial neck axis on the forearm's axis {:.1} ± {:.1}° (`velasquezgarcia2026`, abstract), here {:.1}° (fitted to slices {:.0}-{:.0} mm below the radial tip, mean radius {:.2} mm); head on its neck {:.1}-{:.1}° (`swieszkowski2001` abstract, `luenam2021` and `kadel2020` full, R15 section 1.3), here {:.1}°. In the reference pose ({:+.1}°, the atlas's supination) the capitellum's centre is {:.1}° from the dish's middle seen from the dish's centre (the rim at {:.1}°), and the least gap over the dish is {:+.2} mm: {}.",
            dish_spec.fit_rotation_deg,
            contact_off_axis,
            off_line,
            dish_spec.published_neck_deg[0],
            dish_spec.published_neck_deg[1],
            neck_to_forearm,
            dish_spec.neck_window_mm[0],
            dish_spec.neck_window_mm[1],
            mm(neck_radius),
            dish_spec.published_head_on_neck_deg[0],
            dish_spec.published_head_on_neck_deg[1],
            dish_on_neck,
            pronation_reference.to_degrees(),
            reference_bearing,
            half_angle.to_degrees(),
            mm(reference_gap),
            if reference_gap < 0.0 {
                "a rigid radius rim-loads there (R15 section 2)"
            } else {
                "a rigid radius stands clear there"
            },
        ),
        {
            let row = |gaps: &[f64]| {
                arc_deg
                    .iter()
                    .zip(gaps)
                    .map(|(rotation, gap)| format!("{rotation:+.0}° {:+.2}", mm(*gap)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let spread = |gaps: &[f64]| {
                let (least, most) = gaps
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), g| {
                        (a.min(*g), b.max(*g))
                    });
                mm(most - least)
            };
            let fits = fit_sensitivity
                .iter()
                .map(|(fit, gaps)| {
                    format!(
                        "fitted at {fit:+.0}°: {} (spread {:.2} mm)",
                        row(gaps),
                        spread(gaps)
                    )
                })
                .collect::<Vec<_>>()
                .join("; ");
            format!(
                "Fit rotation (joint round J25, for the owner's rule of 2026-11-17; printed, not used): the rigid radius's least gap over its dish (mm, cartilage to cartilage, the clearance {:.2} mm at the dish's middle in the fit rotation) through the measured arc, {fits}. The capitellum's centre lies {:.2} mm off the forearm's axis, so the point the dish aims at moves {:.2} mm between the fit rotation and either end of the arc (2 d sin 38.5°).",
                mm(radial_clearance),
                mm((capitellum - proximal - axis * (capitellum - proximal).dot(&axis)).norm()),
                2.0 * mm((capitellum - proximal - axis * (capitellum - proximal).dot(&axis)).norm())
                    * 38.5_f64.to_radians().sin(),
            )
        },
        format!(
            "Notch incongruity (`eckstein1993` and `eckstein1994`, read in full, proposed for the registry by R15; R15 section 4.2): the notch's surface stands off the trochlea by the clearance plus a gap that is zero at the middles of the two contact sectors ({:.0}° and {:.0}° of the arc from the coronoid tip, 0°, to the olecranon tip, 180°), {:.2} mm at their edges (±{:.0}° and ±{:.0}°), at most {:.2} mm in the notch's depth, and {:.2} times that at its medial and lateral edges; beyond the sectors' middles, towards the tips, at most {:.2} mm, edges included (joint round 5, R18h section 3.3); the coronoid tip is the notch's end at {:.3} rad. On unless `ElbowOptions::congruent_notch`.",
            gap_spec.sector_middles_deg[0],
            gap_spec.sector_middles_deg[1],
            gap_spec.sector_edge_gap_mm,
            gap_spec.sector_half_widths_deg[0],
            gap_spec.sector_half_widths_deg[1],
            gap_spec.depth_gap_mm,
            1.0 + gap_spec.edge_factor,
            gap_spec.tip_cap_mm,
            coronoid_angle,
        ),
        format!(
            "Notch articular outline (joint round 4; R17 section 4, the denominator of `eckstein1994`'s contact fraction): {} of the {} cells of the notch's grid lie inside the arc spanned by the {} seated notch surface points within {:.1} mm of their row (along the axis), widened by that distance at each end and by the cartilage past the bony tips; {:.0} % of the patch's area. Used by tests only. The patch is the cartilage's outline (joint round 7): it runs {:.1}° past the bone at the olecranon tip and {:.1}° at the coronoid tip.",
            outline_share.0,
            outline_share.1,
            notch_samples.len(),
            seated_spec.outline.reach_mm,
            100.0 * outline_share.0 as f64 / outline_share.1.max(1) as f64,
            seated_spec.outline.tip_cartilage_deg[0],
            seated_spec.outline.tip_cartilage_deg[1],
        ),
        format!(
            "Trochlea's lateral flank (joint round 8; `tools/research/jr8/`): past the crest of the lateral ridge ({:+.2} mm along the axis, {:.2} mm lateral of the groove) the atlas surface is fitted, over {:.2} mm, as the profile's continuation plus x³-x^{} terms in position times Fourier terms to order {} in angle about the axis (from anterior), to {} surface points sampled {:.2} mm apart (all angles but the humeral shaft above the fossae): root mean square {:.2} mm, against {:.2} mm for the continuation alone. The notch widened laterally from {:+.2} to {:+.2} mm along the axis ({:.2} mm lateral of the groove, {:.2} times the groove's bony radius of the notch, {:.2} mm; MULTIS donors {}), its grid {} × {} cells, is {}; {} surface points of the seated ulna face the flank within reach.",
            mm(flank_fit.flank.start),
            mm(flank_fit.flank.start - groove_s),
            mm(flank_fit.flank.length),
            lateral_spec.flank_powers + 2,
            lateral_spec.flank_order,
            flank_fit.points,
            lateral_spec.sample_mm,
            mm(flank_fit.rms),
            mm(flank_fit.rms_continuation),
            mm(fitted_along[1]),
            mm(lateral_end),
            mm(lateral_end - groove_s),
            lateral_ratio,
            mm(notch_r0),
            lateral_spec
                .notch_lateral_in_r0
                .iter()
                .map(|v| format!("{v:.2}"))
                .collect::<Vec<_>>()
                .join(", "),
            widened_grid[0],
            widened_grid[1],
            if lateral_spec.widen_notch {
                "the built notch"
            } else {
                "kept beside the fitted notch as a toggle, off by default (the owner's ruling of 2026-11-19; `widened`)"
            },
            extension.len(),
        ),
        format!(
            "Cartilage thickness map (joint round 8; `{}`, `{}`): the trochlea's layer {:.2} / {:.2} / {:.2} mm in its anterior, inferior and posterior zones, the intermediate region's (lateral ridge and capitulotrochlear groove) {:.2} / {:.2} / {:.2} mm, the capitellum's {:.2} / {:.2} / {:.2} mm; the notch's coronoid part rising from {:.2} mm to {:.2} mm at its anterolateral edge (mean {:.2} mm), a bare area of {:.2} mm, an olecranon part of {:.2} mm (so that it and the posterior trochlea make the MRI's {:.2} mm); the dish {} mm from its middle to its rim. The surfaces' shapes are unchanged: the map sets the foundation's thickness point by point.",
            layers_spec.source,
            layers_spec.olecranon_source,
            layers_spec.trochlea_mm[0],
            layers_spec.trochlea_mm[1],
            layers_spec.trochlea_mm[2],
            layers_spec.intermediate_mm[0],
            layers_spec.intermediate_mm[1],
            layers_spec.intermediate_mm[2],
            layers_spec.capitellum_mm[0],
            layers_spec.capitellum_mm[1],
            layers_spec.capitellum_mm[2],
            (layers_spec.coronoid_mm - 0.25 * layers_spec.coronoid_peak_mm) / 0.75,
            layers_spec.coronoid_peak_mm,
            layers_spec.coronoid_mm,
            layers_spec.bare_mm,
            layers_spec.olecranon_combined_mm - layers_spec.trochlea_mm[2],
            layers_spec.olecranon_combined_mm,
            layers_spec
                .dish_mm
                .iter()
                .map(|v| format!("{v:.2}"))
                .collect::<Vec<_>>()
                .join(" / "),
        ),
        format!(
            "Radial head play (joint round 4, on for the seated elbow unless `ElbowOptions::rigid_radius`): the ring's spring {:.1} N/mm front to back and {:.1} N/mm sideways (`biewener2019`, {:.0} N moving the head {:.2} and {:.2} mm; derived, R16); the oval head {:.2} × {:.2} mm (`deschrijver2019`), its long axis at the notch at {:+.2}° of pronation (`deschrijver2019`, R17); the head's centre {:.2} mm off the forearm's axis, lateral of it at {:+.0}°, so anterior of it in neutral rotation (joint round J24: the forearm's axis measured 0.0 mm radial and 0.4 mm posterior of the head's centre, `oki2019`, abstract, 4-D CT of 10 living forearms; the axis's proximal point is put there, so the bone's head orbits; joint rounds 4-17 had 1.0-1.12 mm, derived from the head's travel as if all orbit and fitted to the rigs, in the play's reading only).",
            play_spec.force_n / play_spec.displacement_mm[0],
            play_spec.force_n / play_spec.displacement_mm[1],
            play_spec.force_n,
            play_spec.displacement_mm[0],
            play_spec.displacement_mm[1],
            2.0 * play_spec.semi_axes_mm[0],
            2.0 * play_spec.semi_axes_mm[1],
            play_spec.long_axis_at_notch_deg,
            play_spec.centre_offset_mm,
            play_spec.centre_lateral_at_deg,
        ),
        format!(
            "Ulnar variance at the wrist (rough, along the forearm axis: the distal point of the ulnar head's sphere against the most distal point of the radius within {:.0} mm of the ulnar head's centre): atlas {:+.1} mm, seated {:+.1} mm (published {:+.1} mm relaxed, `li2026druj`, abstract).",
            mm(ulnar_reach),
            variance_atlas,
            variance_seated,
            -1.0
        ),
        format!(
            "Carrying angle with the elbow straight (shoulder centre to elbow centre against elbow centre to wrist centre, seen from the front): atlas {:.1}°, seated {:.1}° (published 11.6 ± 3.2° in men, 16.7 ± 2.6° in women, `vanroy2005`, abstract). Not corrected here: it is set by the shapes of the atlas humerus and ulna. Fitted flexion axis against the humeral long axis in the frontal plane: {:.1}° (published 86.1 ± 2.5°, `bottlang2000`).",
            carrying_angle(c.frames, &atlas_wrist, c.hinge.reference_angle),
            carrying_angle(&frames, &frames.wrist, c.hinge.reference_angle),
            frontal(&flexion_axis).angle(&frontal(&-humeral_long)).to_degrees()
        ),
        {
            // In the plane of the axis and each line, so the 3-D angle.
            let b1 = (-flexion_axis).angle(&humeral_diaphysis.1).to_degrees();
            let b2 = (-flexion_axis).angle(&ulnar_diaphysis.1).to_degrees();
            format!(
                "Diaphyses as `bottlang2000` read them (joint round J27; lines through the centres of 2 mm sections, the humerus {:.0}-{:.0} % and the ulna {:.0}-{:.0} % of its length above its distal end; `tools/research/j27/axis_shaft.py`): the flexion axis's medial end lies {b1:.1}° from the humeral diaphysis (published 86.1 ± 2.5°; the nine MULTIS donors by this rule 85.2 ± 2.9°) and {b2:.1}° from the ulnar diaphysis (published 180 − 85.4 = 94.6 ± 3.8°; donors 95.5 ± 4.4°), a carrying angle between the diaphyses of {:+.1}° (published 8.5°, derived; donors 10.3 ± 5.4°, sexes equal).",
                100.0 * diaphysis::HUMERUS_WINDOW[0],
                100.0 * diaphysis::HUMERUS_WINDOW[1],
                100.0 * diaphysis::ULNA_WINDOW[0],
                100.0 * diaphysis::ULNA_WINDOW[1],
                b2 - b1
            )
        },
    ];
    let mut report = String::from(
        "# Seated elbow build report\n\nWritten by `cargo run -p arm_builder`. Do not edit.\n\n",
    );
    report.push_str(
        "The forearm bones moved onto the humerus (issue I16). `elbow-seated.json` is read with `biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON`; `elbow.json` (the atlas pose) is unchanged. Every position below is in the seated pose.\n\n## Seating\n\n",
    );
    for line in &lines {
        report.push_str("- ");
        report.push_str(line);
        report.push('\n');
    }
    report.push_str("\n## Joint surfaces and attachments (seated pose)\n\n");
    for line in &built.lines {
        report.push_str("- ");
        report.push_str(line);
        report.push('\n');
    }
    report.push_str("\n## Ligament bundles\n\n");
    for line in built.ligament_notes.iter().chain(&notes) {
        report.push_str("- ");
        report.push_str(line);
        report.push('\n');
    }
    let mut json = serde_json::to_string_pretty(&definition).map_err(BuildError::Serialize)?;
    json.push('\n');
    emit(&c.directory.join("elbow-seated.json"), &json, c.check)?;
    emit(
        &c.directory.join("elbow-seated-report.md"),
        &report,
        c.check,
    )?;
    if !c.check {
        print!("{report}");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The optional groups of bundles.

struct Groups<'a> {
    spec: &'a ElbowSpec,
    frames: &'a Frames,
    humerus: &'a TriangleMesh,
    ulna: &'a TriangleMesh,
    flexing: &'a Flexing,
    attached: &'a Attached,
    head_ball: (Vector3<f64>, f64),
    olecranon: Vector3<f64>,
    hinge: &'a JointDefinition,
    atlas: &'a Atlas,
}

/// One bundle to be built.
struct Line {
    name: String,
    group: String,
    origin: Vector3<f64>,
    insertion: Vector3<f64>,
    wraps_head: bool,
    /// A sphere fixed to the humerus (centre, radius) that the line passes
    /// round (`pb_wrap`).
    humeral_ball: Option<(Vector3<f64>, f64)>,
    /// Just taut at this flexion angle (degrees), or in the seated pose.
    taut_at: Option<f64>,
    /// …but no shorter than its longest length from full extension to this
    /// angle (degrees), so that it is slack there.
    slack_to: Option<f64>,
    /// Instead of both: strained this much, unloaded, at its longest over
    /// the flexion range.
    strained_at_longest: Option<f64>,
    stiffness: Stiffness,
    failure_strain: Option<(f64, String)>,
    provenance: Vec<Provenance>,
}

enum Stiffness {
    /// Newtons per metre.
    Spring(f64),
    /// A sheet of this modulus (Pa), thickness and width (m): E t w / L.
    Sheet(f64, f64, f64),
}

impl Groups<'_> {
    fn length(&self, line: &Line, angle: f64) -> Result<f64, BuildError> {
        if let Some((centre, radius)) = &line.humeral_ball {
            let end = self.flexing.at(angle, &line.insertion);
            return pb_wrap::round_humeral_ball(&line.origin, &end, centre, *radius);
        }
        let ball = line.wraps_head.then_some(&self.head_ball);
        bundle_length(self.flexing, angle, &line.origin, &line.insertion, ball)
    }

    fn bundles(&self) -> Result<(Vec<LigamentDefinition>, Vec<String>), BuildError> {
        let mut lines = self.fan()?;
        let (wrapped, wrap_notes) = self.wrapped_fan()?;
        lines.extend(wrapped);
        lines.extend(self.extensor()?);
        lines.extend(self.capsule()?);
        let law = &self.spec.ligament_law;
        let (humerus_body, ulna_body) = (&self.spec.bones.humerus.body, &self.spec.bones.ulna.body);
        let mut definitions = Vec::new();
        let mut notes = wrap_notes;
        for line in lines {
            let reference = self.hinge.reference_angle;
            let mut zero = self.length(&line, line.taut_at.map_or(reference, f64::to_radians))?;
            if let Some(last) = line.slack_to {
                let mut angle = 0.0;
                while angle <= last {
                    zero = zero.max(self.length(&line, f64::to_radians(angle))?);
                    angle += 1.0;
                }
            }
            if let Some(strain) = line.strained_at_longest {
                zero = self.longest(&line)? / (1.0 + strain);
            }
            let stiffness = match line.stiffness {
                Stiffness::Spring(k) => k,
                Stiffness::Sheet(modulus, thick, wide) => modulus * thick * wide / zero,
            };
            let mut table = String::new();
            for angle in (0..=140).step_by(20) {
                let strain = self.length(&line, f64::from(angle).to_radians())? / zero - 1.0;
                table.push_str(&format!(" {angle}° {:+.1}%;", 100.0 * strain));
            }
            notes.push(format!(
                "**{}** (group `{}`) — {:.1} mm in the seated pose, zero-load length {:.1} mm, {:.1} N/mm; strain with the forearm turning about the fitted axis:{}",
                line.name,
                line.group,
                mm(self.length(&line, reference)?),
                mm(zero),
                stiffness * 1e-3,
                table.trim_end_matches(';')
            ));
            let mut provenance = line.provenance;
            provenance.push(super::provenance(
                "toe_strain and damping",
                "assumed",
                &law.source,
                &law.note,
            ));
            if let Some((_, note)) = &line.failure_strain {
                provenance.push(super::provenance("failure_strain", "derived", "", note));
            }
            definitions.push(LigamentDefinition {
                name: line.name,
                points: vec![
                    PointDefinition {
                        body: humerus_body.clone(),
                        at: list(&line.origin),
                    },
                    PointDefinition {
                        body: ulna_body.clone(),
                        at: list(&line.insertion),
                    },
                ],
                wraps: match (line.wraps_head, &line.humeral_ball) {
                    (true, _) => vec![WrapDefinition {
                        after_point: 0,
                        body: ulna_body.clone(),
                        surface: Surface::Sphere {
                            centre: list(&self.head_ball.0),
                            radius: round(self.head_ball.1),
                        },
                    }],
                    (false, Some((centre, radius))) => vec![WrapDefinition {
                        after_point: 0,
                        body: humerus_body.clone(),
                        surface: Surface::Sphere {
                            centre: list(centre),
                            radius: round(*radius),
                        },
                    }],
                    (false, None) => Vec::new(),
                },
                stiffness: round(stiffness),
                zero_load_length: round(zero),
                toe_strain: law.toe_strain,
                damping: law.damping_n_s_per_mm * 1e3,
                failure_strain: line.failure_strain.map(|(value, _)| value),
                provenance,
                group: Some(line.group),
                replaced_by: Vec::new(),
            });
        }
        Ok((definitions, notes))
    }

    /// The posterior bundle's apex and the points of its base along the
    /// olecranon's medial margin, one per sub-band.
    fn fan_attachments(&self) -> Result<(Vector3<f64>, Vec<Vector3<f64>>), BuildError> {
        let fan = &self.spec.seated.fan;
        let on_ulna =
            Bvh::build(self.ulna).map_err(|error| BuildError::Atlas(format!("ulna: {error}")))?;
        let axis = &self.flexing.axis;
        let insertion = self.attached.posterior_insertion;
        let along = axis.direction.cross(&axis.radial(&insertion)).normalize();
        let count = fan.count.max(1);
        let base = (0..count)
            .map(|index| {
                let t = if count == 1 {
                    0.0
                } else {
                    index as f64 / (count - 1) as f64 - 0.5
                };
                on_ulna
                    .closest_point(&(insertion + along * (t * fan.base_mm * MM)))
                    .point
            })
            .collect();
        Ok((self.attached.posterior_origin, base))
    }

    /// The posterior bundle as a fan from one apex to a base along the
    /// olecranon's medial margin, its sub-bands taut from successive angles.
    fn fan(&self) -> Result<Vec<Line>, BuildError> {
        let fan = &self.spec.seated.fan;
        let (origin, base) = self.fan_attachments()?;
        self.ranked_fan(
            origin,
            &base,
            None,
            &fan.group,
            "mcl_posterior_bundle_fan",
            vec![super::provenance("fan", "constructed", "", &fan.note)],
        )
    }

    /// Sub-bands from `origin` to each point of `base` (round `humeral_ball`
    /// when given), each just taut at an angle from the fan's first taut
    /// angle, for the sub-band that lengthens least from 60° to 140°, to its
    /// last, for the one that lengthens most, and slack to the fan's slack
    /// angle; listed in the order they come taut.
    fn ranked_fan(
        &self,
        origin: Vector3<f64>,
        base: &[Vector3<f64>],
        humeral_ball: Option<(Vector3<f64>, f64)>,
        group: &str,
        stem: &str,
        provenance: Vec<Provenance>,
    ) -> Result<Vec<Line>, BuildError> {
        let fan = &self.spec.seated.fan;
        let count = base.len().max(1);
        let mut bands = Vec::new();
        for (index, at) in base.iter().enumerate() {
            let line = Line {
                name: format!("{stem}_{}", index + 1),
                group: group.into(),
                origin,
                insertion: *at,
                wraps_head: false,
                humeral_ball,
                taut_at: None,
                slack_to: Some(fan.slack_to_deg),
                strained_at_longest: None,
                stiffness: Stiffness::Spring(fan.stiffness_n_per_mm * 1e3 / count as f64),
                failure_strain: Some((fan.failure_strain, fan.failure_note.clone())),
                provenance: provenance.clone(),
            };
            let gain = self.length(&line, 140f64.to_radians())?
                - self.length(&line, 60f64.to_radians())?;
            bands.push((gain, line));
        }
        // The least lengthening sub-band comes taut first.
        bands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let [first, last] = fan.taut_from_deg;
        Ok(bands
            .into_iter()
            .enumerate()
            .map(|(rank, (_, mut line))| {
                line.taut_at = Some(if count == 1 {
                    first
                } else {
                    first + (last - first) * rank as f64 / (count - 1) as f64
                });
                line
            })
            .collect())
    }

    /// The common extensor origin's aponeurosis, from the front of the
    /// lateral epicondyle over the radial head to the ulna below the crest.
    fn extensor(&self) -> Result<Vec<Line>, BuildError> {
        let spec = &self.spec.seated.extensor;
        let tree = |name: &str, mesh: &TriangleMesh| {
            Bvh::build(mesh).map_err(|error| BuildError::Atlas(format!("{name}: {error}")))
        };
        let (on_humerus, on_ulna) = (tree("humerus", self.humerus)?, tree("ulna", self.ulna)?);
        let triad = Triad::new(self.frames);
        let origin = on_humerus
            .closest_point(
                &(self.atlas.landmark("lateral_epicondyle")?
                    + triad.anterior * (spec.origin_anterior_mm * MM)),
            )
            .point;
        let down = (self.frames.ulnar_head - self.frames.elbow).normalize();
        let count = spec.distal_of_crest_mm.len().max(1) as f64;
        let mut lines = Vec::new();
        for (index, distal) in spec.distal_of_crest_mm.iter().enumerate() {
            let insertion = on_ulna
                .closest_point(&(self.attached.crest + down * (distal * MM)))
                .point;
            lines.push(Line {
                name: format!("common_extensor_origin_{}", index + 1),
                group: spec.group.clone(),
                origin,
                insertion,
                wraps_head: true,
                humeral_ball: None,
                taut_at: None,
                slack_to: None,
                strained_at_longest: None,
                stiffness: Stiffness::Sheet(
                    spec.modulus_mpa * 1e6,
                    spec.thickness_mm * MM,
                    spec.width_mm * MM / count,
                ),
                failure_strain: None,
                provenance: vec![super::provenance(
                    "common extensor origin",
                    "constructed",
                    &spec.source,
                    &spec.note,
                )],
            });
        }
        Ok(lines)
    }

    /// Lines standing for the capsule's anterior and posterior parts.
    fn capsule(&self) -> Result<Vec<Line>, BuildError> {
        let spec = &self.spec.seated.capsule;
        let tree = |name: &str, mesh: &TriangleMesh| {
            Bvh::build(mesh).map_err(|error| BuildError::Atlas(format!("{name}: {error}")))
        };
        let (on_humerus, on_ulna) = (tree("humerus", self.humerus)?, tree("ulna", self.ulna)?);
        let triad = Triad::new(self.frames);
        let (medial, lateral) = (
            self.atlas.landmark("medial_epicondyle")?,
            self.atlas.landmark("lateral_epicondyle")?,
        );
        let across = |t: f64| medial + (lateral - medial) * t;
        let reach = 25.0 * MM;
        let flexed_end = self.hinge.range[1].to_degrees();
        // Distal ends: in front, from the sublime tubercle across the
        // coronoid to the annular ligament; behind, across the olecranon.
        let front_ends =
            |t: f64| self.attached.tubercle + (self.attached.annular - self.attached.tubercle) * t;
        let down = (self.frames.ulnar_head - self.frames.elbow).normalize();
        let back_middle = self.olecranon + down * (spec.olecranon_from_tip_mm * MM);
        let mut lines = Vec::new();
        for (group, modulus, source, note) in [
            (&spec.group, spec.modulus_mpa, &spec.source, &spec.note),
            (
                &spec.lead_group,
                spec.lead_modulus_mpa,
                &spec.lead_source,
                &spec.lead_note,
            ),
        ] {
            let suffix = if group == &spec.group { "" } else { "_lead" };
            for (side, positions, thick, wide, above, taut) in [
                (
                    "anterior",
                    &spec.anterior_across,
                    spec.anterior_thickness_mm,
                    spec.anterior_width_mm,
                    spec.above_line_mm[0],
                    0.0,
                ),
                (
                    "posterior",
                    &spec.posterior_across,
                    spec.posterior_thickness_mm,
                    spec.posterior_width_mm,
                    spec.above_line_mm[1],
                    flexed_end,
                ),
            ] {
                let count = positions.len().max(1);
                for (index, t) in positions.iter().enumerate() {
                    let face = if side == "anterior" { 1.0 } else { -1.0 };
                    let origin = on_humerus
                        .closest_point(
                            &(across(*t)
                                + triad.proximal * (above * MM)
                                + triad.anterior * (face * reach)),
                        )
                        .point;
                    let share = if count == 1 {
                        0.5
                    } else {
                        index as f64 / (count - 1) as f64
                    };
                    let guess = if side == "anterior" {
                        front_ends(share) + triad.anterior * (5.0 * MM)
                    } else {
                        back_middle + triad.lateral * ((share - 0.5) * spec.posterior_width_mm * MM)
                            - triad.anterior * (5.0 * MM)
                    };
                    let insertion = on_ulna.closest_point(&guess).point;
                    lines.push(Line {
                        name: format!("capsule_{side}_{}{suffix}", index + 1),
                        group: group.clone(),
                        origin,
                        insertion,
                        wraps_head: false,
                        humeral_ball: None,
                        taut_at: Some(taut),
                        slack_to: None,
                        strained_at_longest: None,
                        stiffness: Stiffness::Sheet(
                            modulus * 1e6,
                            thick * MM,
                            wide * MM / count as f64,
                        ),
                        failure_strain: None,
                        provenance: vec![super::provenance(
                            "capsule line",
                            "constructed",
                            source,
                            note,
                        )],
                    });
                }
            }
        }
        Ok(lines)
    }
}
