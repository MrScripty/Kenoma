//! The real elbow: joint surfaces fitted to the atlas bones, cartilage and
//! ligaments from the hand-written specification
//! (`models/arm/elbow-spec.toml`), written to `models/arm/elbow.json`.
//!
//! The lower end of the humerus is described by one axis and two smooth
//! surfaces about it: the trochlea, a solid of revolution whose radius is a
//! polynomial of position along the axis, and the capitellum, a ball centred
//! on the axis. Axis, polynomial and ball are fitted together to the surface
//! points of the atlas humerus. The joint surfaces of the ulna (the
//! trochlear notch) and of the radius (the dish of its head) are built as
//! mates of those two surfaces in the atlas pose; how far they lie from the
//! atlas ulna and radius is measured and reported.

use std::path::Path;

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::winding::WindingTree;
use biomech::joint::contact::Profile;
use biomech::model::Tendon;
use biomech::spatial::rotation_about;
use biomech::wrap::{wrap, Obstacle};
use biomech_arm::definition::{
    ArmDefinition, JointDefinition, JointKind, PointDefinition, Provenance, Surface, WrapDefinition,
};
use biomech_arm::real_elbow::{
    CartilageDefinition, ElbowDefinition, ElbowOptions, HumeroradialDefinition,
    HumeroulnarDefinition, LigamentDefinition, RealElbow, SurfaceFits, ELBOW_SCHEMA,
};
use nalgebra::{DMatrix, DVector, Vector3};
use serde::Deserialize;

mod diaphysis;
mod seating;

use crate::atlas::Atlas;
use crate::skeleton::{round, Frames};
use crate::{emit, read, BuildError};

// ---------------------------------------------------------------------------
// The specification file.

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ElbowSpec {
    name: String,
    bones: Bones,
    fit: Fit,
    contact: Contact,
    joints: Joints,
    attachments: Attachments,
    ligament_law: LigamentLawSpec,
    failure_strain: FailureStrain,
    ligaments: Vec<LigamentSpec>,
    seated: seating::SeatedSpec,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoneSpec {
    file: String,
    body: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bones {
    humerus: BoneSpec,
    ulna: BoneSpec,
    radius: BoneSpec,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fit {
    note: String,
    trochlea_along_mm: [f64; 2],
    trochlea_within_mm: f64,
    fossa_sector_deg: [f64; 2],
    capitellum_along_mm: [f64; 2],
    capitellum_shell_mm: [f64; 2],
    capitellum_sector_deg: [f64; 2],
    trim_mm: f64,
    profile_degree: usize,
    /// Length of the curvature ramp that continues the trochlea's profile
    /// beyond its crests (joint round 5, R18h section 2.4).
    profile_ramp_mm: f64,
    profile_ramp_note: String,
    crest_margin_mm: f64,
    /// Own-mesh stage 3: where the profile has the medial crest only (the
    /// mean humerus, whose lateral ridge the averaging of nine donors has
    /// smoothed away), the lateral crest is taken this far lateral of the
    /// groove's deepest point (the variant `mean-bones` sets it from the
    /// atlas fit's distance, scaled).
    #[serde(default)]
    lateral_crest_from_groove_mm: Option<f64>,
    notch_reach_mm: f64,
    notch_facing: f64,
    head_band_mm: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Contact {
    /// Gap between the cartilage surfaces of each pair in the atlas pose, as
    /// a multiple of the root-mean-square misfit of the pair's humeral surface.
    clearance_in_fit_errors: f64,
    clearance_note: String,
    notch_grid: [usize; 2],
    dish_grid: [usize; 2],
    large_strain: bool,
    /// Why the foundation's law is the one chosen (joint round 6).
    large_strain_note: String,
    /// The strain-stiffening law (joint round J22, R51a).
    stiffening: Stiffening,
    material: Material,
    damping: Damping,
    thickness: Thickness,
}

/// The strain-stiffening pressure law, `p = (S/B)(e^{B d/h} − 1)`, staged
/// behind `on` (joint round J22, R51a): when on it replaces the law
/// `large_strain` picks, in every cartilage contact of the elbow.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stiffening {
    on: bool,
    /// The exponent `B`, dimensionless.
    exponent: f64,
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Material {
    source: String,
    youngs_modulus_mpa: f64,
    poisson_ratio: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Damping {
    source: String,
    n_s_per_mm: f64,
    element_mm2: f64,
    full_depth_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Thickness {
    source: String,
    trochlea_mm: f64,
    notch_mm: Vec<f64>,
    capitellum_mm: f64,
    dish_mm: Vec<f64>,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Joints {
    slide_mm: f64,
    turn_deg: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Noted {
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OriginPlace {
    source: String,
    from_epicondyle_mm: f64,
    within_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OriginOffsets {
    source: String,
    distal_mm: f64,
    lateral_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OriginArea {
    source: String,
    area_mm2: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Lengths {
    source: String,
    flexion_deg: Vec<f64>,
    length_mm: Vec<f64>,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BundleOrigin {
    source: String,
    from_anterior_bundle_mm: f64,
    within_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CrestInsertion {
    source: String,
    distal_of_crest_mm: f64,
    crest_window_mm: [f64; 2],
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attachments {
    anterior_bundle_origin: OriginPlace,
    anterior_bundle_origin_check: OriginOffsets,
    anterior_bundle_origin_area: OriginArea,
    anterior_bundle_lengths: Lengths,
    posterior_bundle_origin: BundleOrigin,
    posterior_bundle_lengths: Lengths,
    lateral_origin: Noted,
    lateral_ulnar_insertion: CrestInsertion,
    radial_insertion: Noted,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LigamentLawSpec {
    source: String,
    toe_strain: f64,
    damping_n_s_per_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FailureStrain {
    source: String,
    medial: f64,
    note: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Place {
    AnteriorBand,
    PosteriorBand,
    PosteriorBundle,
    Radial,
    LateralUlnar,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LigamentSpec {
    name: String,
    place: Place,
    stiffness_n_per_mm: f64,
    /// The arc of flexion (degrees) in which the bundle is reported taut: its
    /// zero-load length is its shortest length within the arc.
    #[serde(default)]
    taut_arc_deg: Option<[f64; 2]>,
    /// The arc of flexion (degrees) in which the bundle is reported slack:
    /// its zero-load length is its longest length within the arc. With
    /// neither arc the bundle is just taut in the atlas pose.
    #[serde(default)]
    slack_arc_deg: Option<[f64; 2]>,
    medial: bool,
    stiffness: Noted,
    slack: Noted,
}

// ---------------------------------------------------------------------------
// Small tools: a line in space, least squares, and a search without derivatives.

const MM: f64 = 1e-3;

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

fn mm(value: f64) -> f64 {
    value / MM
}

/// A line through `point` along the unit vector `direction`.
#[derive(Clone, Copy, Debug)]
struct Axis {
    point: Vector3<f64>,
    direction: Vector3<f64>,
}

impl Axis {
    /// Position of `p` along the line from `point`, and its distance from the line.
    fn along_and_radius(&self, p: &Vector3<f64>) -> (f64, f64) {
        let offset = p - self.point;
        let along = offset.dot(&self.direction);
        (along, (offset - self.direction * along).norm())
    }

    /// The part of `p − point` square to the line.
    fn radial(&self, p: &Vector3<f64>) -> Vector3<f64> {
        let offset = p - self.point;
        offset - self.direction * offset.dot(&self.direction)
    }

    /// The point of the line nearest `p`.
    fn nearest(&self, p: &Vector3<f64>) -> Vector3<f64> {
        self.point + self.direction * (p - self.point).dot(&self.direction)
    }

    /// The line tilted and shifted a little: `x[0]`, `x[1]` tilt the
    /// direction (radians, for small values) and `x[2]`, `x[3]` shift the
    /// point, in units of 20 mm, both across the line.
    fn adjusted(&self, x: &[f64]) -> Axis {
        let helper = if self.direction.x.abs() < 0.9 {
            Vector3::x()
        } else {
            Vector3::y()
        };
        let u = self.direction.cross(&helper).normalize();
        let v = self.direction.cross(&u);
        Axis {
            point: self.point + (u * x[2] + v * x[3]) * (20.0 * MM),
            direction: (self.direction + u * x[0] + v * x[1]).normalize(),
        }
    }
}

/// Coefficients of the polynomial of the given degree that best fits the
/// values `r` at the positions `u` (least squares).
fn fit_polynomial(u: &[f64], r: &[f64], degree: usize) -> Result<Vec<f64>, BuildError> {
    if u.len() <= degree {
        return Err(BuildError::Atlas(format!(
            "{} surface points cannot fix a polynomial of degree {degree}",
            u.len()
        )));
    }
    let matrix = DMatrix::from_fn(u.len(), degree + 1, |row, column| {
        u[row].powi(column as i32)
    });
    let values = DVector::from_column_slice(r);
    matrix
        .svd(true, true)
        .solve(&values, 1e-12)
        .map(|found| found.iter().copied().collect())
        .map_err(|error| BuildError::Atlas(format!("polynomial fit failed: {error}")))
}

fn polynomial(coefficients: &[f64], u: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, c| sum * u + c)
}

fn rms(values: &[f64]) -> f64 {
    (values.iter().map(|v| v * v).sum::<f64>() / values.len().max(1) as f64).sqrt()
}

/// Minimises `f` from `start` by the downhill simplex method of Nelder and
/// Mead, with first steps `step`.
fn minimise(f: &mut dyn FnMut(&[f64]) -> f64, start: &[f64], step: &[f64]) -> Vec<f64> {
    let n = start.len();
    let mut simplex: Vec<(f64, Vec<f64>)> = Vec::with_capacity(n + 1);
    simplex.push((f(start), start.to_vec()));
    for i in 0..n {
        let mut x = start.to_vec();
        x[i] += step[i];
        simplex.push((f(&x), x));
    }
    let towards = |from: &[f64], to: &[f64], t: f64| -> Vec<f64> {
        from.iter().zip(to).map(|(a, b)| a + (b - a) * t).collect()
    };
    for _ in 0..(400 * n) {
        simplex.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let (best, worst) = (simplex[0].0, simplex[n].0);
        if (worst - best).abs() <= 1e-14 * (best.abs() + worst.abs()) {
            break;
        }
        let mut centre = vec![0.0; n];
        for (_, x) in &simplex[..n] {
            for (c, value) in centre.iter_mut().zip(x) {
                *c += value / n as f64;
            }
        }
        let reflected = towards(&simplex[n].1, &centre, 2.0);
        let value = f(&reflected);
        if value < best {
            let expanded = towards(&simplex[n].1, &centre, 3.0);
            let further = f(&expanded);
            simplex[n] = if further < value {
                (further, expanded)
            } else {
                (value, reflected)
            };
        } else if value < simplex[n - 1].0 {
            simplex[n] = (value, reflected);
        } else {
            let contracted = towards(&simplex[n].1, &centre, 0.5);
            let nearer = f(&contracted);
            if nearer < worst {
                simplex[n] = (nearer, contracted);
            } else {
                let anchor = simplex[0].1.clone();
                for entry in simplex.iter_mut().skip(1) {
                    entry.1 = towards(&anchor, &entry.1, 0.5);
                    entry.0 = f(&entry.1);
                }
            }
        }
    }
    simplex.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    simplex.swap_remove(0).1
}

// ---------------------------------------------------------------------------
// The joint surfaces of the humerus.

/// The frame the specification's windows are stated in: at the elbow centre
/// of the hinged arm, with the hinge axis as the lateral direction.
struct Triad {
    centre: Vector3<f64>,
    anterior: Vector3<f64>,
    proximal: Vector3<f64>,
    lateral: Vector3<f64>,
}

impl Triad {
    fn new(frames: &Frames) -> Self {
        let lateral = frames.elbow_axis;
        let up = frames.shoulder - frames.elbow;
        let proximal = (up - lateral * up.dot(&lateral)).normalize();
        Self {
            centre: frames.elbow,
            anterior: proximal.cross(&lateral),
            proximal,
            lateral,
        }
    }

    /// Angle of `p` about the hinge axis from anterior towards proximal, in degrees.
    fn angle(&self, p: &Vector3<f64>) -> f64 {
        let offset = p - self.centre;
        offset
            .dot(&self.proximal)
            .atan2(offset.dot(&self.anterior))
            .to_degrees()
    }
}

fn in_sector(angle: f64, [first, last]: [f64; 2]) -> bool {
    first <= angle && angle <= last
}

/// One evaluation of the joint fit about a trial axis.
struct Trial {
    trochlea_errors: Vec<f64>,
    capitellum_errors: Vec<f64>,
    coefficients: Vec<f64>,
    /// Position of the capitellum's centre along the axis, and its radius.
    capitellum: (f64, f64),
}

/// The trochlea's polynomial is fitted over this stretch of the axis
/// (position of its middle and half its length, from the axis's point).
type Stretch = (f64, f64);

/// Fits the trochlea's profile and the capitellum's ball about `axis`.
fn trial(
    axis: &Axis,
    trochlea: &[Vector3<f64>],
    capitellum: &[Vector3<f64>],
    (middle, half): Stretch,
    degree: usize,
) -> Result<Trial, BuildError> {
    let (mut u, mut r) = (Vec::new(), Vec::new());
    for p in trochlea {
        let (along, radius) = axis.along_and_radius(p);
        u.push((along - middle) / half);
        r.push(radius);
    }
    let coefficients = fit_polynomial(&u, &r, degree)?;
    let trochlea_errors = u
        .iter()
        .zip(&r)
        .map(|(u, r)| r - polynomial(&coefficients, *u))
        .collect();
    // A ball centred on the axis at position c with radius R: every point
    // has s² + ρ² = 2 c s + (R² − c²), a straight line in s.
    let points: Vec<(f64, f64)> = capitellum
        .iter()
        .map(|p| axis.along_and_radius(p))
        .collect();
    let count = points.len() as f64;
    let (mut sum_s, mut sum_ss, mut sum_y, mut sum_sy) = (0.0, 0.0, 0.0, 0.0);
    for (s, rho) in &points {
        let y = s * s + rho * rho;
        sum_s += s;
        sum_ss += s * s;
        sum_y += y;
        sum_sy += s * y;
    }
    let slope = (count * sum_sy - sum_s * sum_y) / (count * sum_ss - sum_s * sum_s);
    let centre = 0.5 * slope;
    let radius_squared = (sum_y - slope * sum_s) / count + centre * centre;
    if !(radius_squared.is_finite() && radius_squared > 0.0) {
        return Err(BuildError::Atlas(
            "the capitellum's surface points do not lie on a ball".into(),
        ));
    }
    let radius = radius_squared.sqrt();
    let capitellum_errors = points
        .iter()
        .map(|(s, rho)| (s - centre).hypot(*rho) - radius)
        .collect();
    Ok(Trial {
        trochlea_errors,
        capitellum_errors,
        coefficients,
        capitellum: (centre, radius),
    })
}

/// The axis about which `trochlea` and `capitellum` are best described, as
/// an adjustment of `start`.
fn best_axis(
    start: &Axis,
    trochlea: &[Vector3<f64>],
    capitellum: &[Vector3<f64>],
    stretch: Stretch,
    degree: usize,
) -> Axis {
    let mut cost = |x: &[f64]| {
        trial(&start.adjusted(x), trochlea, capitellum, stretch, degree).map_or(
            f64::INFINITY,
            |found| {
                found
                    .trochlea_errors
                    .iter()
                    .chain(&found.capitellum_errors)
                    .map(|error| error * error)
                    .sum()
            },
        )
    };
    let found = minimise(&mut cost, &[0.0; 4], &[0.05; 4]);
    start.adjusted(&found)
}

/// The fitted joint surfaces of the humerus (bone, without cartilage).
#[derive(Clone)]
struct Humeral {
    /// The axis, with its point nearest the elbow centre of the hinged arm.
    axis: Axis,
    /// Radius of the trochlea along the axis, between the two crests.
    profile: Profile,
    trochlea_rms: f64,
    trochlea_points: usize,
    capitellum_centre: Vector3<f64>,
    capitellum_radius: f64,
    capitellum_rms: f64,
    capitellum_points: usize,
    /// The capitellum's surface points the ball is fitted to (after the trim).
    capitellum_samples: Vec<Vector3<f64>>,
    /// Radius at the medial crest, the bottom of the groove and the lateral crest.
    radii: [f64; 3],
    /// Positions along the axis of the medial crest, the groove's deepest
    /// point and the lateral crest.
    crests: [f64; 3],
}

/// The atlas trochlea's lateral crest's distance lateral of its groove's
/// deepest point (own-mesh stage 3: carried, scaled, to the mean humerus),
/// m, by the committed specification in `directory`.
pub fn lateral_crest_from_groove(
    atlas: &Atlas,
    directory: &Path,
    frames: &Frames,
) -> Result<f64, BuildError> {
    let spec: ElbowSpec = toml::from_str(&read(&directory.join("elbow-spec.toml"))?)?;
    let humerus = atlas.mesh(&spec.bones.humerus.file)?;
    let humeral = fit_humerus(
        &humerus,
        frames,
        &atlas.landmark("capitellum_centre")?,
        &spec.fit,
    )?;
    Ok(humeral.crests[2] - humeral.crests[1])
}

fn fit_humerus(
    mesh: &TriangleMesh,
    frames: &Frames,
    landmark_capitellum: &Vector3<f64>,
    fit: &Fit,
) -> Result<Humeral, BuildError> {
    let triad = Triad::new(frames);
    let hinge = Axis {
        point: triad.centre,
        direction: triad.lateral,
    };
    let (mut trochlea, mut capitellum) = (Vec::new(), Vec::new());
    for p in mesh.vertices() {
        let (along, radius) = hinge.along_and_radius(p);
        let angle = triad.angle(p);
        let [first, last] = fit.trochlea_along_mm.map(|value| value * MM);
        if (first..=last).contains(&along)
            && radius < fit.trochlea_within_mm * MM
            && !in_sector(angle, fit.fossa_sector_deg)
        {
            trochlea.push(*p);
        }
        let [first, last] = fit.capitellum_along_mm.map(|value| value * MM);
        let [inner, outer] = fit.capitellum_shell_mm.map(|value| value * MM);
        let distance = (p - landmark_capitellum).norm();
        if (first..=last).contains(&along)
            && inner < distance
            && distance < outer
            && in_sector(angle, fit.capitellum_sector_deg)
        {
            capitellum.push(*p);
        }
    }
    let [first, last] = fit.trochlea_along_mm.map(|value| value * MM);
    let stretch = (0.5 * (first + last), 0.5 * (last - first));
    let degree = fit.profile_degree;
    // A first fit to all points, then again to those within the trim
    // distance of it, twice, so that stray points do not steer the axis.
    let mut axis = best_axis(&hinge, &trochlea, &capitellum, stretch, degree);
    for _ in 0..2 {
        let found = trial(&axis, &trochlea, &capitellum, stretch, degree)?;
        let keep = |points: &[Vector3<f64>], errors: &[f64]| -> Vec<Vector3<f64>> {
            points
                .iter()
                .zip(errors)
                .filter(|(_, error)| error.abs() < fit.trim_mm * MM)
                .map(|(p, _)| *p)
                .collect()
        };
        trochlea = keep(&trochlea, &found.trochlea_errors);
        capitellum = keep(&capitellum, &found.capitellum_errors);
        axis = best_axis(&hinge, &trochlea, &capitellum, stretch, degree);
    }
    // Measure positions along the axis from the point nearest the elbow centre.
    axis.point = axis.nearest(&triad.centre);
    let found = trial(&axis, &trochlea, &capitellum, stretch, degree)?;

    // The crests of the medial flange and the lateral ridge are the two
    // places where the radius is largest; the groove lies between them.
    let samples = 4000;
    let radius_at = |index: usize| {
        let u = -1.0 + 2.0 * index as f64 / samples as f64;
        polynomial(&found.coefficients, u)
    };
    let crests: Vec<usize> = (1..samples)
        .filter(|&i| radius_at(i) > radius_at(i - 1) && radius_at(i) >= radius_at(i + 1))
        .collect();
    let position =
        |index: usize| stretch.0 + stretch.1 * (-1.0 + 2.0 * index as f64 / samples as f64);
    let (medial, lateral) = match (crests.as_slice(), fit.lateral_crest_from_groove_mm) {
        (&[medial, lateral], _) => (medial, lateral),
        (&[medial], Some(beyond)) => {
            let deepest = (medial..=samples)
                .min_by(|a, b| radius_at(*a).total_cmp(&radius_at(*b)))
                .unwrap_or(medial);
            let wanted = position(deepest) + beyond * MM;
            let lateral = (deepest..=samples)
                .find(|&i| position(i) >= wanted)
                .unwrap_or(samples);
            (medial, lateral)
        }
        _ => {
            return Err(BuildError::Atlas(format!(
                "the trochlea's profile should have two crests, but has {}",
                crests.len()
            )))
        }
    };
    let (medial_crest, lateral_crest) = (position(medial), position(lateral));
    let groove = (medial..=lateral)
        .map(radius_at)
        .fold(f64::INFINITY, f64::min);

    // The final profile: between the crests, fitted to the points there and
    // a margin beyond.
    let (middle, half) = (
        0.5 * (medial_crest + lateral_crest),
        0.5 * (lateral_crest - medial_crest),
    );
    let margin = fit.crest_margin_mm * MM;
    let (mut u, mut r) = (Vec::new(), Vec::new());
    for p in &trochlea {
        let (along, radius) = axis.along_and_radius(p);
        if (medial_crest - margin..=lateral_crest + margin).contains(&along) {
            u.push((along - middle) / half);
            r.push(radius);
        }
    }
    let coefficients = fit_polynomial(&u, &r, degree)?;
    let errors: Vec<f64> = u
        .iter()
        .zip(&r)
        .map(|(u, r)| r - polynomial(&coefficients, *u))
        .collect();
    let (capitellum_along, capitellum_radius) = found.capitellum;
    Ok(Humeral {
        axis,
        profile: Profile {
            centre: middle,
            half_width: half,
            coefficients,
            ramp: 0.0,
        },
        trochlea_rms: rms(&errors),
        trochlea_points: errors.len(),
        capitellum_centre: axis.point + axis.direction * capitellum_along,
        capitellum_radius,
        capitellum_rms: rms(&found.capitellum_errors),
        capitellum_points: found.capitellum_errors.len(),
        capitellum_samples: capitellum,
        radii: [radius_at(medial), groove, radius_at(lateral)],
        crests: [
            medial_crest,
            position(
                (medial..=lateral)
                    .min_by(|a, b| radius_at(*a).total_cmp(&radius_at(*b)))
                    .unwrap_or(medial),
            ),
            lateral_crest,
        ],
    })
}

// ---------------------------------------------------------------------------
// The notch of the ulna and the head of the radius, as the atlas has them.

/// Where the atlas ulna's notch lies about the fitted trochlea.
struct Notch {
    /// Unit vector square to the axis towards the middle of the notch.
    zero_direction: Vector3<f64>,
    /// First and last angle of the notch about the axis from that direction.
    angles: [f64; 2],
    points: usize,
    /// The surface points themselves.
    samples: Vec<Vector3<f64>>,
    /// Mean, least and greatest radial space to the trochlea's bone surface.
    space: [f64; 3],
    /// After the best rigid move of the ulna: misfit, uniform space, shift, turn.
    seated: [f64; 4],
}

fn measure_notch(ulna: &TriangleMesh, humeral: &Humeral, fit: &Fit) -> Result<Notch, BuildError> {
    let axis = &humeral.axis;
    let (first, last) = humeral.profile.range();
    let normals = ulna.vertex_normals();
    let mut points = Vec::new();
    for (p, normal) in ulna.vertices().iter().zip(&normals) {
        let (along, radius) = axis.along_and_radius(p);
        if !(first..=last).contains(&along) {
            continue;
        }
        let space = radius - humeral.profile.at(along).0;
        let inward = -axis.radial(p).normalize().dot(normal);
        if space < fit.notch_reach_mm * MM && inward > fit.notch_facing {
            points.push(*p);
        }
    }
    if points.len() < 12 {
        return Err(BuildError::Atlas(format!(
            "only {} surface points of the ulna face the trochlea",
            points.len()
        )));
    }
    let mean: Vector3<f64> = points
        .iter()
        .map(|p| axis.radial(p).normalize())
        .sum::<Vector3<f64>>();
    let zero_direction = axis.radial(&(axis.point + mean)).normalize();
    let side = axis.direction.cross(&zero_direction);
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for p in &points {
        let radial = axis.radial(p);
        let angle = radial.dot(&side).atan2(radial.dot(&zero_direction));
        low = low.min(angle);
        high = high.max(angle);
    }
    let spaces = |axis: &Axis, shift: f64| -> Vec<f64> {
        points
            .iter()
            .map(|p| {
                let (along, radius) = axis.along_and_radius(p);
                radius - humeral.profile.at(along + shift).0
            })
            .collect()
    };
    let here = spaces(axis, 0.0);
    let mean_space = here.iter().sum::<f64>() / here.len() as f64;
    let (least, greatest) = here
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });

    // The rigid move of the ulna after which its notch points lie most
    // nearly at one distance from the trochlea: equivalently, the line in
    // the ulna about which they best fit a surface parallel to the trochlea.
    let spread = |values: &[f64]| {
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let centred: Vec<f64> = values.iter().map(|value| value - mean).collect();
        (rms(&centred), mean)
    };
    let mut cost = |x: &[f64]| spread(&spaces(&axis.adjusted(&x[..4]), x[4] * 20.0 * MM)).0;
    let found = minimise(&mut cost, &[0.0; 5], &[0.05; 5]);
    let seated_axis = axis.adjusted(&found[..4]);
    let (misfit, uniform) = spread(&spaces(&seated_axis, found[4] * 20.0 * MM));
    // The shift is measured at the middle of the notch along the axis.
    let middle = axis.point + axis.direction * humeral.profile.centre;
    let across = seated_axis.radial(&middle).norm();
    let shift = across.hypot(found[4] * 20.0 * MM);
    let turn = seated_axis.direction.angle(&axis.direction);
    Ok(Notch {
        zero_direction,
        angles: [low, high],
        points: points.len(),
        space: [mean_space, least, greatest],
        samples: points,
        seated: [misfit, uniform, shift, turn],
    })
}

/// The radial head as the atlas has it.
struct Head {
    /// Radius of the head about the forearm's axis.
    radius: f64,
    points: usize,
    /// Mean, least and greatest space between its proximal face and the
    /// capitellum's bone surface.
    space: [f64; 3],
}

fn measure_head(
    radius_bone: &TriangleMesh,
    frames: &Frames,
    humeral: &Humeral,
    fit: &Fit,
) -> Result<Head, BuildError> {
    let axis = Axis {
        point: frames.radial_head,
        direction: frames.forearm_axis,
    };
    let top = radius_bone
        .vertices()
        .iter()
        .map(|p| axis.along_and_radius(p).0)
        .fold(f64::NEG_INFINITY, f64::max);
    let band: Vec<(f64, &Vector3<f64>)> = radius_bone
        .vertices()
        .iter()
        .filter(|p| top - axis.along_and_radius(p).0 < fit.head_band_mm * MM)
        .map(|p| (axis.along_and_radius(p).1, p))
        .collect();
    let widest = band.iter().map(|(r, _)| *r).fold(0.0, f64::max);
    // The side wall of the head: the points of the band near its full width.
    let wall: Vec<f64> = band
        .iter()
        .map(|(r, _)| *r)
        .filter(|r| *r > 0.8 * widest)
        .collect();
    if wall.len() < 6 {
        return Err(BuildError::Atlas(
            "too few surface points on the side of the radial head".into(),
        ));
    }
    let radius = wall.iter().sum::<f64>() / wall.len() as f64;
    // The proximal face: points of the band whose normal points up the forearm.
    let normals = radius_bone.vertex_normals();
    let spaces: Vec<f64> = radius_bone
        .vertices()
        .iter()
        .zip(&normals)
        .filter(|(p, normal)| {
            top - axis.along_and_radius(p).0 < fit.head_band_mm * MM
                && normal.dot(&axis.direction) > 0.5
        })
        .map(|(p, _)| (p - humeral.capitellum_centre).norm() - humeral.capitellum_radius)
        .collect();
    if spaces.is_empty() {
        return Err(BuildError::Atlas(
            "no surface points on the proximal face of the radial head".into(),
        ));
    }
    let mean = spaces.iter().sum::<f64>() / spaces.len() as f64;
    let (least, greatest) = spaces
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });
    Ok(Head {
        radius,
        points: spaces.len(),
        space: [mean, least, greatest],
    })
}

// ---------------------------------------------------------------------------
// Ligament attachments.

/// Points of a bone's surface that satisfy `keep`, each with the outward
/// unit normal there: the corners of every triangle and a lattice with
/// `divisions` steps along each of its edges.
fn surface_points(
    mesh: &TriangleMesh,
    keep: &dyn Fn(&Vector3<f64>) -> bool,
    divisions: usize,
) -> Vec<(Vector3<f64>, Vector3<f64>)> {
    let mut found = Vec::new();
    for index in 0..mesh.triangles().len() {
        let [a, b, c] = mesh.triangle(index);
        let Some(normal) = (b - a).cross(&(c - a)).try_normalize(0.0) else {
            continue;
        };
        for i in 0..=divisions {
            for j in 0..=divisions - i {
                let k = divisions - i - j;
                let p = (a * i as f64 + b * j as f64 + c * k as f64) / divisions as f64;
                if keep(&p) {
                    found.push((p, normal));
                }
            }
        }
    }
    found
}

/// The forearm turning on the fitted axis of the joint surfaces.
struct Flexing {
    axis: Axis,
    /// The hinge coordinate's value in the atlas pose, in radians.
    reference: f64,
}

impl Flexing {
    /// Where `p`, a point of the forearm given in the atlas pose, is with
    /// the elbow flexed to `angle` (the hinge coordinate, in radians).
    fn at(&self, angle: f64, p: &Vector3<f64>) -> Vector3<f64> {
        self.axis.point
            + rotation_about(&self.axis.direction, angle - self.reference) * (p - self.axis.point)
    }
}

fn check_lengths(name: &str, measured: &Lengths) -> Result<(), BuildError> {
    if measured.flexion_deg.len() != measured.length_mm.len() || measured.length_mm.is_empty() {
        return Err(BuildError::Spec(format!(
            "{name} needs one length for every angle"
        )));
    }
    Ok(())
}

/// Root-mean-square difference between measured origin-to-insertion
/// distances and those of the model, given where the insertion is at each
/// measured angle.
fn history_misfit(measured: &Lengths, origin: &Vector3<f64>, insertion: &[Vector3<f64>]) -> f64 {
    let errors: Vec<f64> = measured
        .length_mm
        .iter()
        .zip(insertion)
        .map(|(length, at)| (at - origin).norm() - length * MM)
        .collect();
    rms(&errors)
}

fn least<T: Copy>(candidates: impl Iterator<Item = (f64, T)>) -> Option<(f64, T)> {
    candidates.min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
}

/// The attachment points of the ligaments, in the atlas pose.
struct Attached {
    anterior_origin: Vector3<f64>,
    /// Misfit of the anterior bundle's distances to the measured ones.
    anterior_misfit: f64,
    anterior_front: Vector3<f64>,
    anterior_rear: Vector3<f64>,
    tubercle: Vector3<f64>,
    posterior_origin: Vector3<f64>,
    posterior_insertion: Vector3<f64>,
    posterior_misfit: f64,
    lateral_origin: Vector3<f64>,
    annular: Vector3<f64>,
    crest: Vector3<f64>,
    crest_insertion: Vector3<f64>,
}

#[allow(clippy::too_many_arguments)] // the bones, frames and fitted surfaces a placement needs
fn attach(
    atlas: &Atlas,
    spec: &ElbowSpec,
    frames: &Frames,
    flexing: &Flexing,
    humerus: &TriangleMesh,
    ulna: &TriangleMesh,
    humeral: &Humeral,
    head: &Head,
) -> Result<Attached, BuildError> {
    let tree = |name: &str, mesh: &TriangleMesh| {
        Bvh::build(mesh).map_err(|error| BuildError::Atlas(format!("{name}: {error}")))
    };
    let (on_humerus, on_ulna) = (tree("humerus", humerus)?, tree("ulna", ulna)?);
    let triad = Triad::new(frames);
    let proximal = (frames.shoulder - frames.elbow).normalize();
    let wanted = &spec.attachments;
    let moved = |measured: &Lengths, p: &Vector3<f64>| -> Vec<Vector3<f64>> {
        measured
            .flexion_deg
            .iter()
            .map(|angle| flexing.at(angle.to_radians(), p))
            .collect()
    };

    // The sublime tubercle: the most medial point of the upper end of the ulna.
    let close = |p: &Vector3<f64>| (p - frames.elbow).norm() < 35.0 * MM;
    let tubercle = least(
        ulna.vertices()
            .iter()
            .filter(|p| close(p))
            .map(|p| (p.dot(&triad.lateral), *p)),
    )
    .map(|(_, p)| p)
    .ok_or_else(|| BuildError::Atlas("the ulna has no surface points at the elbow".into()))?;

    // The anterior bundle's origin: on the underside of the medial
    // epicondyle at the measured distance from its apex, where the
    // distances to the tubercle through flexion best match the measured ones.
    let epicondyle = atlas.landmark("medial_epicondyle")?;
    let measured = &wanted.anterior_bundle_lengths;
    check_lengths("anterior_bundle_lengths", measured)?;
    let ring = |p: &Vector3<f64>| {
        let offset = p - epicondyle;
        (offset.norm() - wanted.anterior_bundle_origin.from_epicondyle_mm * MM).abs()
            <= wanted.anterior_bundle_origin.within_mm * MM
            && offset.dot(&proximal) < 0.0
    };
    let tubercle_moved = moved(measured, &tubercle);
    let (anterior_misfit, anterior_origin) = least(
        surface_points(humerus, &ring, 6)
            .into_iter()
            .map(|(p, _)| (history_misfit(measured, &p, &tubercle_moved), p)),
    )
    .ok_or_else(|| {
        BuildError::Atlas(
            "no surface of the humerus at the stated distance from the medial epicondyle".into(),
        )
    })?;
    let disc_radius =
        (wanted.anterior_bundle_origin_area.area_mm2 * MM * MM / std::f64::consts::PI).sqrt();
    // Centre of each half of a disc: 4/(3π) of its radius from the middle.
    let half = 4.0 / (3.0 * std::f64::consts::PI) * disc_radius;
    let anterior_front = on_humerus
        .closest_point(&(anterior_origin + triad.anterior * half))
        .point;
    let anterior_rear = on_humerus
        .closest_point(&(anterior_origin - triad.anterior * half))
        .point;

    // The posterior bundle: an origin behind the anterior bundle's at the
    // measured distance from it, and an insertion on the medial surface of
    // the upper ulna, chosen together so that the distance between them
    // through flexion best matches the measured one.
    let measured = &wanted.posterior_bundle_lengths;
    check_lengths("posterior_bundle_lengths", measured)?;
    let shell = |p: &Vector3<f64>| {
        let offset = p - anterior_origin;
        (offset.norm() - wanted.posterior_bundle_origin.from_anterior_bundle_mm * MM).abs()
            <= wanted.posterior_bundle_origin.within_mm * MM
            && offset.dot(&triad.anterior) < 0.0
    };
    let origins = surface_points(humerus, &shell, 4);
    let insertions: Vec<(Vector3<f64>, Vec<Vector3<f64>>)> = surface_points(ulna, &close, 3)
        .into_iter()
        .filter(|(_, normal)| normal.dot(&triad.lateral) < -0.2)
        .map(|(p, _)| (p, moved(measured, &p)))
        .collect();
    let (posterior_misfit, (posterior_origin, posterior_insertion)) =
        least(origins.iter().flat_map(|(origin, _)| {
            insertions.iter().map(|(insertion, path)| {
                (
                    history_misfit(measured, origin, path),
                    (*origin, *insertion),
                )
            })
        }))
        .ok_or_else(|| {
            BuildError::Atlas("no place for the posterior bundle on the humerus and ulna".into())
        })?;

    // Lateral side: where the fitted axis leaves the humerus.
    let inside = WindingTree::new(humerus)
        .map_err(|error| BuildError::Atlas(format!("humerus: {error}")))?;
    let along_axis = |reach: f64| humeral.capitellum_centre + humeral.axis.direction * reach;
    let (mut within, mut beyond) = (0.0, 40.0 * MM);
    if !inside.inside(&along_axis(within)) || inside.inside(&along_axis(beyond)) {
        return Err(BuildError::Atlas(
            "the fitted axis does not leave the humerus on its lateral side as expected".into(),
        ));
    }
    for _ in 0..60 {
        let middle = 0.5 * (within + beyond);
        if inside.inside(&along_axis(middle)) {
            within = middle;
        } else {
            beyond = middle;
        }
    }
    let lateral_origin = along_axis(0.5 * (within + beyond));

    // The annular ligament on the lateral side of the radial head.
    let forearm = frames.forearm_axis;
    let outward = (triad.lateral - forearm * triad.lateral.dot(&forearm)).normalize();
    let annular = frames.radial_head + outward * head.radius;

    // The supinator crest: the most lateral point of the ulna in a window
    // below the radial notch.
    let down = (frames.ulnar_head - frames.elbow).normalize();
    let [first, last] = wanted
        .lateral_ulnar_insertion
        .crest_window_mm
        .map(|v| v * MM);
    // Lateral square to the ulna (own-mesh stage 3): with the humerus's
    // lateral, a forearm in valgus (the mean bones' measured carrying
    // angle) slopes laterally down the window and puts the "crest" at the
    // window's distal end.
    let sideways = (triad.lateral - down * triad.lateral.dot(&down)).normalize();
    let crest = least(
        ulna.vertices()
            .iter()
            .filter(|p| (first..=last).contains(&(*p - frames.elbow).dot(&down)))
            .map(|p| (-p.dot(&sideways), *p)),
    )
    .map(|(_, p)| p)
    .ok_or_else(|| BuildError::Atlas("the ulna has no surface points at its crest".into()))?;
    let crest_insertion = on_ulna
        .closest_point(&(crest + down * (wanted.lateral_ulnar_insertion.distal_of_crest_mm * MM)))
        .point;

    Ok(Attached {
        anterior_origin,
        anterior_misfit,
        anterior_front,
        anterior_rear,
        tubercle,
        posterior_origin,
        posterior_insertion,
        posterior_misfit,
        lateral_origin,
        annular,
        crest,
        crest_insertion,
    })
}

/// Length of a bundle from `origin` on the humerus to `insertion` on the
/// forearm (given in the atlas pose) with the elbow flexed to `angle`,
/// passing round a ball fixed to the forearm when one is given.
fn bundle_length(
    flexing: &Flexing,
    angle: f64,
    origin: &Vector3<f64>,
    insertion: &Vector3<f64>,
    ball: Option<&(Vector3<f64>, f64)>,
) -> Result<f64, BuildError> {
    let end = flexing.at(angle, insertion);
    let Some((centre, radius)) = ball else {
        return Ok((end - origin).norm());
    };
    let obstacle = Obstacle::Sphere {
        center: flexing.at(angle, centre),
        radius: *radius,
    };
    match wrap(origin, &end, &obstacle) {
        Ok(Some(found)) => {
            Ok((found.first - origin).norm() + found.arc_length + (end - found.second).norm())
        }
        Ok(None) => Ok((end - origin).norm()),
        Err(error) => Err(BuildError::Atlas(format!(
            "a ligament cannot pass round the radial head: {error}"
        ))),
    }
}

// ---------------------------------------------------------------------------
// Putting the definition together.

fn provenance(of: &str, kind: &str, source: &str, note: &str) -> Provenance {
    Provenance {
        of: of.into(),
        kind: kind.into(),
        source: source.into(),
        note: note.into(),
    }
}

fn mean(values: &[f64]) -> Result<f64, BuildError> {
    if values.is_empty() {
        return Err(BuildError::Spec("a list of thicknesses is empty".into()));
    }
    Ok(values.iter().sum::<f64>() / values.len() as f64)
}

/// Builds `elbow.json` and `elbow-report.md` in `directory` from the atlas,
/// the hinged arm's definition and `elbow-spec.toml`.
pub fn build(
    atlas: &Atlas,
    directory: &Path,
    arm_definition: &ArmDefinition,
    frames: &Frames,
    check: bool,
) -> Result<(), BuildError> {
    let spec: ElbowSpec = toml::from_str(&read(&directory.join("elbow-spec.toml"))?)?;
    let humerus = atlas.mesh(&spec.bones.humerus.file)?;
    let ulna = atlas.mesh(&spec.bones.ulna.file)?;
    let radius = atlas.mesh(&spec.bones.radius.file)?;
    let hinge = arm_definition
        .bodies
        .iter()
        .find(|body| body.name == spec.bones.ulna.body)
        .and_then(|body| body.joints.first())
        .cloned()
        .ok_or_else(|| BuildError::Spec("the arm's ulna has no hinge to replace".into()))?;

    let landmark_capitellum = atlas.landmark("capitellum_centre")?;
    let humeral = fit_humerus(&humerus, frames, &landmark_capitellum, &spec.fit)?;
    let built = definition(
        atlas,
        &spec,
        arm_definition,
        &hinge,
        &humerus,
        &humeral,
        Pose {
            name: "atlas pose",
            ulna: &ulna,
            radius: &radius,
            frames,
        },
    )?;
    let Built {
        definition,
        lines,
        ligament_notes,
        head,
        attached,
        cartilage,
        ..
    } = &built;
    let triad = Triad::new(frames);
    let mut report = String::from(
        "# Real elbow build report\n\nWritten by `cargo run -p arm_builder`. Do not edit.\n\n## Joint surfaces and attachments\n\n",
    );
    for line in lines {
        report.push_str("- ");
        report.push_str(line);
        report.push('\n');
    }
    report.push_str("\n## Ligament bundles\n\n");
    for line in ligament_notes {
        report.push_str("- ");
        report.push_str(line);
        report.push('\n');
    }

    let mut json = serde_json::to_string_pretty(definition).map_err(BuildError::Serialize)?;
    json.push('\n');
    emit(&directory.join("elbow.json"), &json, check)?;
    emit(&directory.join("elbow-report.md"), &report, check)?;
    if !check {
        print!("{report}");
    }
    let (humerus_body, ulna_body) = (&spec.bones.humerus.body, &spec.bones.ulna.body);
    crate::ligaments::build(&crate::ligaments::Context {
        atlas,
        directory,
        check,
        humerus: &humerus,
        ulna: &ulna,
        radius: &radius,
        bodies: [humerus_body, ulna_body, &spec.bones.radius.body],
        anterior: triad.anterior,
        proximal: triad.proximal,
        lateral: triad.lateral,
        axis_point: humeral.axis.point,
        axis: humeral.axis.direction,
        reference_angle: hinge.reference_angle,
        radial_head: frames.radial_head,
        forearm_axis: frames.forearm_axis,
        head_radius: head.radius,
        anterior_origin: attached.anterior_origin,
        tubercle: attached.tubercle,
        posterior_origin: attached.posterior_origin,
        posterior_insertion: attached.posterior_insertion,
        crest: attached.crest,
        lateral_origin: attached.lateral_origin,
        cartilage: cartilage.clone(),
    })?;
    let flexion = definition
        .joints
        .get(3)
        .ok_or_else(|| BuildError::Spec("the elbow has no flexion joint".into()))?;
    crate::cartilage::build(&crate::cartilage::Context {
        directory,
        check,
        definition,
        anterior: triad.anterior,
        proximal: triad.proximal,
        flexion_axis: Vector3::from(flexion.axis),
        reference_angle: flexion.reference_angle,
        trochlea_mm: spec.contact.thickness.trochlea_mm,
        capitellum_mm: spec.contact.thickness.capitellum_mm,
    })?;
    seating::build(&seating::Context {
        atlas,
        spec: &spec,
        directory,
        check,
        arm_definition,
        hinge: &hinge,
        humerus: &humerus,
        humeral: &humeral,
        ulna: &ulna,
        radius: &radius,
        frames,
        atlas_built: &built,
    })
}

/// The forearm bones and the frames of the arm in one pose.
struct Pose<'a> {
    /// How the pose is named in the report.
    name: &'a str,
    ulna: &'a TriangleMesh,
    radius: &'a TriangleMesh,
    frames: &'a Frames,
}

/// An elbow definition and what it was built from.
struct Built {
    definition: ElbowDefinition,
    /// Lines of the report: joint surfaces and attachments, then bundles.
    lines: Vec<String>,
    ligament_notes: Vec<String>,
    notch: Notch,
    head: Head,
    attached: Attached,
    flexing: Flexing,
    /// The cartilage material with no thickness, for the ligament bodies.
    cartilage: CartilageDefinition,
}

/// The elbow definition for the forearm bones in `pose`, with the fitted
/// joint surfaces of the humerus.
#[allow(clippy::too_many_arguments)] // the spec, the humerus and the pose it is built from
fn definition(
    atlas: &Atlas,
    spec: &ElbowSpec,
    arm_definition: &ArmDefinition,
    hinge: &JointDefinition,
    humerus: &TriangleMesh,
    humeral: &Humeral,
    pose: Pose,
) -> Result<Built, BuildError> {
    let Pose {
        name: pose_name,
        ulna,
        radius: radius_bone,
        frames,
    } = pose;
    let landmark_capitellum = atlas.landmark("capitellum_centre")?;
    let notch = measure_notch(ulna, humeral, &spec.fit)?;
    let head = measure_head(radius_bone, frames, humeral, &spec.fit)?;
    let flexing = Flexing {
        axis: humeral.axis,
        reference: hinge.reference_angle,
    };
    let attached = attach(atlas, spec, frames, &flexing, humerus, ulna, humeral, &head)?;

    // Cartilage: the humeral layers are added to the bone radii to give the
    // cartilage surfaces; each pair's layers together are the foundation.
    let thickness = &spec.contact.thickness;
    let (notch_layer, dish_layer) = (mean(&thickness.notch_mm)?, mean(&thickness.dish_mm)?);
    let cartilage = |combined_mm: f64| CartilageDefinition {
        youngs_modulus: spec.contact.material.youngs_modulus_mpa * 1e6,
        poisson_ratio: spec.contact.material.poisson_ratio,
        thickness: round(combined_mm * MM),
        large_strain: spec.contact.large_strain,
        stiffening_exponent: spec
            .contact
            .stiffening
            .on
            .then_some(spec.contact.stiffening.exponent),
        stiffening_scale: None,
        // N·s/mm per element of the stated area, as a pressure per speed.
        damping: round(
            spec.contact.damping.n_s_per_mm * 1e3 / (spec.contact.damping.element_mm2 * MM * MM),
        ),
        damping_depth: spec.contact.damping.full_depth_mm * MM,
    };
    let mut coefficients = humeral.profile.coefficients.clone();
    coefficients[0] += thickness.trochlea_mm * MM;
    // The mates are set off from the humeral surfaces by the stated
    // multiple of how well those surfaces are known.
    let ulnar_clearance = round(spec.contact.clearance_in_fit_errors * humeral.trochlea_rms);
    let radial_clearance = round(spec.contact.clearance_in_fit_errors * humeral.capitellum_rms);
    let humeroulnar = HumeroulnarDefinition {
        axis_point: list(&humeral.axis.point),
        axis: list(&humeral.axis.direction),
        profile_centre: round(humeral.profile.centre),
        profile_half_width: round(humeral.profile.half_width),
        profile_coefficients: coefficients.iter().map(|c| round(*c)).collect(),
        profile_ramp: Some(round(spec.fit.profile_ramp_mm * MM)),
        notch_along: {
            let (first, last) = humeral.profile.range();
            [round(first), round(last)]
        },
        notch_angles: notch.angles.map(round),
        zero_direction: list(&notch.zero_direction),
        notch_grid: spec.contact.notch_grid,
        clearance: ulnar_clearance,
        cartilage: cartilage(thickness.trochlea_mm + notch_layer),
        incongruity: None,
        articular_cells: None,
        flank: None,
        widened: None,
        outline: None,
        layers: None,
    };
    let ball = humeral.capitellum_radius + thickness.capitellum_mm * MM;
    let humeroradial = HumeroradialDefinition {
        centre: list(&humeral.capitellum_centre),
        radius: round(ball),
        dish_pole: list(&(frames.radial_head - humeral.capitellum_centre).normalize()),
        // The part of the mating ball inside the head's own circle.
        dish_half_angle: round((head.radius / (ball + radial_clearance)).min(0.999).asin()),
        dish_grid: spec.contact.dish_grid,
        clearance: radial_clearance,
        cartilage: cartilage(thickness.capitellum_mm + dish_layer),
        dish: None,
        layers: None,
    };

    // The six freedoms: slides along the humerus's own directions at the
    // elbow, then the hinge's flexion, then valgus and axial turns.
    let triad = Triad::new(frames);
    let slide = |name: &str, axis: &Vector3<f64>| JointDefinition {
        coordinate: name.into(),
        kind: JointKind::Slide,
        axis: list(axis),
        reference_angle: 0.0,
        range: [-spec.joints.slide_mm * MM, spec.joints.slide_mm * MM],
        source: String::new(),
    };
    let turn = |name: &str, axis: &Vector3<f64>| JointDefinition {
        coordinate: name.into(),
        kind: JointKind::Turn,
        axis: list(axis),
        reference_angle: 0.0,
        range: [
            round(-spec.joints.turn_deg.to_radians()),
            round(spec.joints.turn_deg.to_radians()),
        ],
        source: String::new(),
    };
    // Valgus carries the hand away from the body: a turn about the line
    // square to the hinge axis and to the forearm's axis (which points
    // towards the elbow).
    let valgus = frames.elbow_axis.cross(&frames.forearm_axis).normalize();
    let joints = vec![
        slide("elbow_shift_anterior", &triad.anterior),
        slide("elbow_shift_proximal", &triad.proximal),
        slide("elbow_shift_lateral", &triad.lateral),
        hinge.clone(),
        turn("elbow_valgus", &valgus),
        turn("elbow_axial", &frames.forearm_axis),
    ];

    // Ligaments.
    let point = |body: &str, at: &Vector3<f64>| PointDefinition {
        body: body.into(),
        at: list(at),
    };
    let (humerus_body, ulna_body) = (&spec.bones.humerus.body, &spec.bones.ulna.body);
    let law = &spec.ligament_law;
    let wanted = &spec.attachments;
    let mut ligaments = Vec::new();
    let mut ligament_notes = Vec::new();
    for ligament in &spec.ligaments {
        let head_ball = (frames.radial_head, head.radius);
        let (origin, insertion, ball, placed) = match ligament.place {
            Place::AnteriorBand => (
                attached.anterior_front,
                attached.tubercle,
                None,
                (
                    &wanted.anterior_bundle_origin.source,
                    &wanted.anterior_bundle_origin.note,
                ),
            ),
            Place::PosteriorBand => (
                attached.anterior_rear,
                attached.tubercle,
                None,
                (
                    &wanted.anterior_bundle_origin.source,
                    &wanted.anterior_bundle_origin.note,
                ),
            ),
            Place::PosteriorBundle => (
                attached.posterior_origin,
                attached.posterior_insertion,
                None,
                (
                    &wanted.posterior_bundle_origin.source,
                    &wanted.posterior_bundle_origin.note,
                ),
            ),
            Place::Radial => (
                attached.lateral_origin,
                attached.annular,
                None,
                (&wanted.lateral_origin.source, &wanted.lateral_origin.note),
            ),
            // The lateral ulnar bundle passes round the back of the radial head.
            Place::LateralUlnar => (
                attached.lateral_origin,
                attached.crest_insertion,
                Some(&head_ball),
                (&wanted.lateral_origin.source, &wanted.lateral_origin.note),
            ),
        };
        let length = |angle: f64| bundle_length(&flexing, angle, &origin, &insertion, ball);
        // Shortest and longest length within an arc, sampled every degree.
        let extremes = |[first, last]: [f64; 2]| -> Result<(f64, f64), BuildError> {
            let (mut shortest, mut longest) = (f64::INFINITY, f64::NEG_INFINITY);
            let mut angle = first;
            while angle <= last {
                let found = length(angle.to_radians())?;
                shortest = shortest.min(found);
                longest = longest.max(found);
                angle += 1.0;
            }
            Ok((shortest, longest))
        };
        let (zero_load_length, slack_kind) = match (ligament.taut_arc_deg, ligament.slack_arc_deg) {
            // Just taut where it is shortest within the arc in which it is
            // reported taut.
            (Some(arc), None) => (extremes(arc)?.0, "derived"),
            // Just slack where it is longest within the arc in which it is
            // reported slack.
            (None, Some(arc)) => (extremes(arc)?.1, "derived"),
            (None, None) => (length(hinge.reference_angle)?, "chosen"),
            (Some(_), Some(_)) => {
                return Err(BuildError::Spec(format!(
                    "ligament `{}`: give a taut arc or a slack arc, not both",
                    ligament.name
                )))
            }
        };
        let mut table = String::new();
        for angle in (0..=140).step_by(20) {
            let strain = length(f64::from(angle).to_radians())? / zero_load_length - 1.0;
            table.push_str(&format!(" {angle}° {:+.1}%;", 100.0 * strain));
        }
        ligament_notes.push(format!(
            "**{}** — {:.1} mm in the {pose_name}, zero-load length {:.1} mm; strain with the forearm turning about the fitted axis:{}",
            ligament.name,
            mm(length(hinge.reference_angle)?),
            mm(zero_load_length),
            table.trim_end_matches(';')
        ));
        let mut sources = vec![
            provenance("path", "derived", placed.0, placed.1),
            provenance(
                "stiffness",
                "assumed",
                &ligament.stiffness.source,
                &ligament.stiffness.note,
            ),
            provenance(
                "zero_load_length",
                slack_kind,
                &ligament.slack.source,
                &ligament.slack.note,
            ),
            provenance("toe_strain and damping", "assumed", &law.source, &law.note),
        ];
        let mut also = |of: &str, source: &str, note: &str| {
            sources.push(provenance(of, "derived", source, note));
        };
        match ligament.place {
            Place::AnteriorBand | Place::PosteriorBand => {
                let (area, lengths) = (
                    &wanted.anterior_bundle_origin_area,
                    &wanted.anterior_bundle_lengths,
                );
                let second = &wanted.anterior_bundle_origin_check;
                also("origin within the footprint", &area.source, &area.note);
                also("origin", &lengths.source, &lengths.note);
                also("origin, second study", &second.source, &second.note);
            }
            Place::PosteriorBundle => {
                let lengths = &wanted.posterior_bundle_lengths;
                also("insertion", &lengths.source, &lengths.note);
            }
            Place::Radial => {
                let insertion = &wanted.radial_insertion;
                also("insertion", &insertion.source, &insertion.note);
            }
            Place::LateralUlnar => {
                let insertion = &wanted.lateral_ulnar_insertion;
                also("insertion", &insertion.source, &insertion.note);
            }
        }
        if ligament.medial {
            sources.push(provenance(
                "failure_strain",
                "measured",
                &spec.failure_strain.source,
                &spec.failure_strain.note,
            ));
        }
        ligaments.push(LigamentDefinition {
            name: ligament.name.clone(),
            points: vec![point(humerus_body, &origin), point(ulna_body, &insertion)],
            wraps: ball
                .map(|(centre, radius)| WrapDefinition {
                    after_point: 0,
                    body: ulna_body.clone(),
                    surface: Surface::Sphere {
                        centre: list(centre),
                        radius: round(*radius),
                    },
                })
                .into_iter()
                .collect(),
            stiffness: ligament.stiffness_n_per_mm * 1e3,
            zero_load_length: round(zero_load_length),
            toe_strain: law.toe_strain,
            damping: law.damping_n_s_per_mm * 1e3,
            failure_strain: ligament.medial.then_some(spec.failure_strain.medial),
            provenance: sources,
            group: None,
            replaced_by: Vec::new(),
        });
    }

    let hinge_axis = Axis {
        point: frames.elbow,
        direction: frames.elbow_axis,
    };
    let fits = SurfaceFits {
        trochlea_rms: round(humeral.trochlea_rms),
        trochlea_points: humeral.trochlea_points,
        capitellum_rms: round(humeral.capitellum_rms),
        capitellum_points: humeral.capitellum_points,
        axis_angle_to_hinge: round(humeral.axis.direction.angle(&frames.elbow_axis)),
        axis_offset_from_hinge: round(hinge_axis.radial(&humeral.axis.point).norm()),
        notch_space_mean: round(notch.space[0]),
        notch_space_min: round(notch.space[1]),
        notch_space_max: round(notch.space[2]),
        notch_points: notch.points,
        notch_seated_rms: round(notch.seated[0]),
        notch_seated_space: round(notch.seated[1]),
        notch_seated_shift: round(notch.seated[2]),
        notch_seated_turn: round(notch.seated[3]),
        dish_space_mean: round(head.space[0]),
        dish_space_min: round(head.space[1]),
        dish_space_max: round(head.space[2]),
        dish_points: head.points,
    };
    let contact = &spec.contact;
    let definition = ElbowDefinition {
        schema: ELBOW_SCHEMA,
        name: spec.name.clone(),
        humerus: humerus_body.clone(),
        ulna: ulna_body.clone(),
        radius: spec.bones.radius.body.clone(),
        joints,
        humeroulnar,
        humeroradial,
        ligaments,
        fits: fits.clone(),
        provenance: vec![
            provenance(
                "joint surfaces of the humerus",
                "derived",
                "bodyparts3d-2009",
                &format!(
                    "One axis, a polynomial profile for the trochlea and a ball for the \
                     capitellum centred on the axis, fitted together to the surface points of \
                     the atlas humerus. {}",
                    spec.fit.note
                ),
            ),
            provenance(
                "trochlea beyond its crests",
                "constructed",
                "",
                &spec.fit.profile_ramp_note,
            ),
            provenance(
                "joint surfaces of the ulna and radius",
                "chosen",
                "",
                &contact.clearance_note,
            ),
            provenance(
                "cartilage thickness",
                "measured",
                &contact.thickness.source,
                &contact.thickness.note,
            ),
            provenance(
                "cartilage stiffness",
                "assumed",
                &contact.material.source,
                &contact.material.note,
            ),
            provenance(
                "contact damping",
                "assumed",
                &contact.damping.source,
                &contact.damping.note,
            ),
            if contact.stiffening.on {
                provenance(
                    "cartilage pressure law",
                    "derived",
                    &contact.stiffening.source,
                    &contact.stiffening.note,
                )
            } else {
                provenance(
                    "cartilage pressure law",
                    "measured",
                    "bei2004",
                    &contact.large_strain_note,
                )
            },
            provenance(
                "ranges of the added coordinates",
                "chosen",
                "",
                &spec.joints.note,
            ),
        ],
        seating: None,
        radial_play: None,
    };
    // The definition must assemble before it is written.
    RealElbow::assemble(
        arm_definition.clone(),
        definition.clone(),
        Tendon::Rigid,
        &ElbowOptions::default(),
    )
    .map_err(|error| BuildError::Spec(format!("the built elbow does not assemble: {error}")))?;

    // The report.
    let side = |p: &Vector3<f64>| {
        let offset = p - frames.elbow;
        format!(
            "{:.1} mm anterior, {:.1} mm proximal, {:.1} mm lateral of the elbow centre",
            mm(offset.dot(&triad.anterior)),
            mm(offset.dot(&triad.proximal)),
            mm(offset.dot(&triad.lateral))
        )
    };
    let epicondyle = atlas.landmark("medial_epicondyle")?;
    let proximal = (frames.shoulder - frames.elbow).normalize();
    let second = &wanted.anterior_bundle_origin_check;
    let lines = vec![
        format!(
            "Axis of the humeral joint surfaces: {:.2}° from the hinge axis of the arm definition and {:.2} mm from it at the elbow centre; direction ({:.4}, {:.4}, {:.4}).",
            fits.axis_angle_to_hinge.to_degrees(),
            mm(fits.axis_offset_from_hinge),
            humeral.axis.direction.x,
            humeral.axis.direction.y,
            humeral.axis.direction.z
        ),
        format!(
            "Trochlea (bone): solid of revolution with a profile of degree {}, fitted to {} surface points, root-mean-square misfit {:.2} mm. Radius {:.1} mm at the crest of the medial flange, {:.1} mm at the bottom of the groove, {:.1} mm at the crest of the lateral ridge; the joint surface is {:.1} mm wide between the crests.",
            spec.fit.profile_degree,
            fits.trochlea_points,
            mm(fits.trochlea_rms),
            mm(humeral.radii[0]),
            mm(humeral.radii[1]),
            mm(humeral.radii[2]),
            mm(2.0 * humeral.profile.half_width)
        ),
        {
            // Joint round J26: the seated elbow's ball may stand off the axis
            // (`[seated.capitellum_flexion] on`).
            let off = humeral.capitellum_centre - humeral.axis.point;
            let off = (off - humeral.axis.direction * off.dot(&humeral.axis.direction)).norm();
            let place = if off < 1e-6 {
                "centred on the axis".to_string()
            } else {
                format!("centred {:.2} mm off the axis", mm(off))
            };
            format!(
                "Capitellum (bone): ball of radius {:.2} mm {place}, fitted to {} surface points, root-mean-square misfit {:.2} mm; its centre is {:.2} mm from the atlas's landmark centre.",
                mm(humeral.capitellum_radius),
                fits.capitellum_points,
                mm(fits.capitellum_rms),
                mm((humeral.capitellum_centre - landmark_capitellum).norm())
            )
        },
        format!(
            "Trochlear notch: {} surface points of the atlas ulna face the trochlea, over {:.0}° about the axis. In the {pose_name} they lie {:.2} mm (mean; {:.2} to {:.2} mm) outside the trochlea's bone surface, against {:.2} mm of published cartilage. Moving the ulna rigidly by {:.1} mm and {:.1}° would leave them a uniform {:.2} mm outside it with a root-mean-square misfit of {:.2} mm{}.",
            fits.notch_points,
            (notch.angles[1] - notch.angles[0]).to_degrees(),
            mm(fits.notch_space_mean),
            mm(fits.notch_space_min),
            mm(fits.notch_space_max),
            thickness.trochlea_mm + notch_layer,
            mm(fits.notch_seated_shift),
            fits.notch_seated_turn.to_degrees(),
            mm(fits.notch_seated_space),
            mm(fits.notch_seated_rms),
            if pose_name == "atlas pose" {
                ": the atlas ulna is not seated on the atlas humerus"
            } else {
                ""
            }
        ),
        format!(
            "Radial head: radius {:.2} mm about the forearm's axis. The {} surface points of its proximal face lie {:.2} mm (mean; {:.2} to {:.2} mm) from the capitellum's bone surface in the {pose_name}, against {:.2} mm of published cartilage.",
            mm(head.radius),
            fits.dish_points,
            mm(fits.dish_space_mean),
            mm(fits.dish_space_min),
            mm(fits.dish_space_max),
            thickness.capitellum_mm + dish_layer
        ),
        format!(
            "Joint surfaces used: the trochlea's and capitellum's bone surfaces moved outward by their cartilage ({:.2} and {:.2} mm); the notch and the dish of the radial head are those surfaces again, {:.2} and {:.2} mm further out, over the part of each that the atlas ulna and radius cover, fixed to the ulna and radius in the {pose_name}. {}",
            thickness.trochlea_mm,
            thickness.capitellum_mm,
            mm(ulnar_clearance),
            mm(radial_clearance),
            contact.clearance_note
        ),
        format!(
            "Cartilage: Young's modulus {} MPa, Poisson's ratio {}, combined thickness {:.2} mm (humero-ulnar) and {:.2} mm (humero-radial): {:.1} and {:.1} N/mm³ of pressure per depth.",
            contact.material.youngs_modulus_mpa,
            contact.material.poisson_ratio,
            thickness.trochlea_mm + notch_layer,
            thickness.capitellum_mm + dish_layer,
            stiffness_per_depth(&definition.humeroulnar.cartilage),
            stiffness_per_depth(&definition.humeroradial.cartilage)
        ),
        format!(
            "Anterior bundle origin: {}; {:.1} mm from the medial epicondyle landmark, {:.1} mm distal and {:.1} mm lateral of it (a second study, source `{}`, gives {} and {} mm); its distances to the sublime tubercle differ from the measured ones by {:.2} mm (root mean square).",
            side(&attached.anterior_origin),
            mm((attached.anterior_origin - epicondyle).norm()),
            mm(-(attached.anterior_origin - epicondyle).dot(&proximal)),
            mm((attached.anterior_origin - epicondyle).dot(&triad.lateral)),
            second.source,
            second.distal_mm,
            second.lateral_mm,
            mm(attached.anterior_misfit)
        ),
        format!(
            "Sublime tubercle (most medial point of the upper ulna): {}.",
            side(&attached.tubercle)
        ),
        format!(
            "Posterior bundle: origin {}, {:.1} mm from the anterior bundle's; insertion {}, {:.1} mm from the olecranon tip landmark; the distances between them differ from the measured ones by {:.2} mm (root mean square).",
            side(&attached.posterior_origin),
            mm((attached.posterior_origin - attached.anterior_origin).norm()),
            side(&attached.posterior_insertion),
            mm((attached.posterior_insertion - atlas.landmark("olecranon_tip")?).norm()),
            mm(attached.posterior_misfit)
        ),
        format!(
            "Lateral origin (where the axis leaves the humerus): {}; {:.1} mm from the lateral epicondyle landmark.",
            side(&attached.lateral_origin),
            mm((attached.lateral_origin - atlas.landmark("lateral_epicondyle")?).norm())
        ),
        format!(
            "Annular ligament point: {}. Supinator crest: {}; lateral ulnar insertion {}.",
            side(&attached.annular),
            side(&attached.crest),
            side(&attached.crest_insertion)
        ),
    ];
    Ok(Built {
        definition,
        lines,
        ligament_notes,
        notch,
        head,
        attached,
        flexing,
        cartilage: cartilage(0.0),
    })
}

/// Pressure per unit depth of a cartilage pair, in N/mm³.
fn stiffness_per_depth(cartilage: &CartilageDefinition) -> f64 {
    let nu = cartilage.poisson_ratio;
    (1.0 - nu) * cartilage.youngs_modulus / ((1.0 + nu) * (1.0 - 2.0 * nu)) / cartilage.thickness
        * 1e-9
}
