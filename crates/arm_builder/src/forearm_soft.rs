//! How the forearm's soft tissue divides between the part that turns with
//! the radius in pronation and the part that stays with the ulna (line-model
//! round 2, wrist; owner's approval of 2026-11-18).
//!
//! The segment's mass, centre of mass and inertia are de Leva's
//! (`deleva1996`, with the pooled centre of mass) and stay so: only their
//! division between the two bodies is derived here.
//!
//! - **Bone.** Each body carries its own bone (`crate::forearm_mass`).
//! - **Muscle.** Each muscle's atlas surface is filled with cubes and the
//!   cubes between the elbow's and the wrist's joint centres (de Leva's
//!   segment ends, planes square to the line between them) are weighed at
//!   the density of muscle. A muscle whose two ends lie on bones that both
//!   stay with the ulna (humerus, ulna) is carried by the ulna; one whose
//!   ends both turn with the radius (radius, hand) by the radius. A muscle
//!   that crosses the radio-ulnar joints (one end on each) twists as the
//!   forearm turns: its fibres next to the fixed end stay, those next to the
//!   turning end turn with the radius. Taken as a uniform twist, a cube at
//!   fraction φ of the way from the fixed end's attachment to the turning
//!   end's turns through φ of the radius's angle, so its kinetic energy in
//!   pronation is φ² of what it would be on the radius: φ² of its mass is
//!   given to the radius and the rest to the ulna (**derived**: the twist's
//!   uniformity is assumed; no source measures how a forearm muscle twists
//!   along its length).
//! - **Skin, fat and the rest** (tendons outside the atlas surfaces,
//!   fascia, vessels, nerves, the interosseous membrane): the segment less
//!   the bones and the muscles, in mass, first moment and inertia. Skin and
//!   subcutaneous fat wrap the whole forearm and twist with it from the elbow
//!   (none) to the wrist (all), so the same rule along the forearm's length
//!   gives the radius ξ² of the tissue at fraction ξ of the way from the
//!   elbow; the rest's mass is taken to vary linearly along the segment so
//!   that its centre lies where the subtraction puts it.
//!
//! The two bodies together have exactly the segment's mass, centre of mass
//! and inertia in the atlas pose.

use std::collections::BTreeMap;

use biomech::geometry::mesh::TriangleMesh;
use nalgebra::{Matrix3, Vector3};

use crate::atlas::Atlas;
use crate::forearm_mass::MassProperties;
use crate::spec::Spec;
use crate::surface::{Bone, Surface};
use crate::BuildError;

/// Edge of the cubes muscles are filled with, in metres.
pub const CUBE: f64 = 0.0015;

/// Moments of a set of point masses with cube inertia: mass, first moment
/// (about the origin) and second moment ∫ x xᵀ dm (about the origin).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moments {
    pub mass: f64,
    pub first: Vector3<f64>,
    pub second: Matrix3<f64>,
}

impl Moments {
    fn add_cube(&mut self, mass: f64, at: &Vector3<f64>) {
        self.mass += mass;
        self.first += at * mass;
        // A cube's own second moment, h²/12 m on each axis.
        self.second +=
            at * at.transpose() * mass + Matrix3::identity() * (mass * CUBE * CUBE / 12.0);
    }

    pub fn plus(&self, other: &Self) -> Self {
        Self {
            mass: self.mass + other.mass,
            first: self.first + other.first,
            second: self.second + other.second,
        }
    }

    pub fn minus(&self, other: &Self) -> Self {
        Self {
            mass: self.mass - other.mass,
            first: self.first - other.first,
            second: self.second - other.second,
        }
    }

    /// Mass, centre and inertia about the centre (world axes).
    pub fn properties(&self) -> MassProperties {
        let centre = self.first / self.mass;
        let about = self.second - centre * centre.transpose() * self.mass;
        (
            self.mass,
            centre,
            Matrix3::identity() * about.trace() - about,
        )
    }

    /// From mass, centre and inertia about the centre.
    pub fn from_properties((mass, centre, inertia): &MassProperties) -> Self {
        // ∫ x xᵀ about the centre from the inertia: I = tr(S) 1 − S, so
        // tr(I) = 2 tr(S).
        let about = Matrix3::identity() * (inertia.trace() / 2.0) - inertia;
        Self {
            mass: *mass,
            first: centre * *mass,
            second: about + centre * centre.transpose() * *mass,
        }
    }
}

/// The centres of the cubes of edge [`CUBE`] that lie inside a closed
/// surface (winding number positive along rays parallel to z, so overlaps
/// of a surface with itself count once).
pub fn cubes_inside(mesh: &TriangleMesh) -> Vec<Vector3<f64>> {
    let Some(bounds) = mesh.bounds() else {
        return Vec::new();
    };
    let (low, size) = (bounds.centre() - bounds.size() / 2.0, bounds.size());
    // A small offset of the grid keeps rays off vertices and edges.
    let offset = Vector3::new(0.500_137, 0.500_291, 0.5) * CUBE;
    let columns = [
        (size.x / CUBE).ceil() as usize + 1,
        (size.y / CUBE).ceil() as usize + 1,
    ];
    let mut crossings: BTreeMap<(usize, usize), Vec<(f64, i32)>> = BTreeMap::new();
    for index in 0..mesh.triangles().len() {
        let [a, b, c] = mesh.triangle(index);
        let normal_z = (b - a).cross(&(c - a)).z;
        if normal_z == 0.0 {
            continue;
        }
        let (min_x, max_x) = (a.x.min(b.x).min(c.x), a.x.max(b.x).max(c.x));
        let (min_y, max_y) = (a.y.min(b.y).min(c.y), a.y.max(b.y).max(c.y));
        let first = |value: f64, origin: f64, shift: f64| {
            ((value - origin - shift) / CUBE).ceil().max(0.0) as usize
        };
        let last = |value: f64, origin: f64, shift: f64| ((value - origin - shift) / CUBE).floor();
        let (i0, j0) = (first(min_x, low.x, offset.x), first(min_y, low.y, offset.y));
        let (i1, j1) = (last(max_x, low.x, offset.x), last(max_y, low.y, offset.y));
        if i1 < 0.0 || j1 < 0.0 {
            continue;
        }
        for i in i0..=(i1 as usize).min(columns[0]) {
            for j in j0..=(j1 as usize).min(columns[1]) {
                let (x, y) = (
                    low.x + offset.x + i as f64 * CUBE,
                    low.y + offset.y + j as f64 * CUBE,
                );
                // Barycentric coordinates in the xy projection.
                let d = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
                let u = ((b.y - c.y) * (x - c.x) + (c.x - b.x) * (y - c.y)) / d;
                let v = ((c.y - a.y) * (x - c.x) + (a.x - c.x) * (y - c.y)) / d;
                let w = 1.0 - u - v;
                if u < 0.0 || v < 0.0 || w < 0.0 {
                    continue;
                }
                let z = u * a.z + v * b.z + w * c.z;
                crossings
                    .entry((i, j))
                    .or_default()
                    .push((z, if normal_z > 0.0 { 1 } else { -1 }));
            }
        }
    }
    let mut inside = Vec::new();
    for ((i, j), mut list) in crossings {
        list.sort_by(|p, q| p.0.total_cmp(&q.0));
        let (x, y) = (
            low.x + offset.x + i as f64 * CUBE,
            low.y + offset.y + j as f64 * CUBE,
        );
        // Going up a ray, an outward surface facing down (−z) is entered.
        let mut winding = 0;
        for pair in list.windows(2) {
            winding -= pair[0].1;
            if winding > 0 {
                let start = ((pair[0].0 - low.z - offset.z) / CUBE).ceil() as i64;
                let end = ((pair[1].0 - low.z - offset.z) / CUBE).floor() as i64;
                for k in start..=end {
                    let z = low.z + offset.z + k as f64 * CUBE;
                    if z > pair[0].0 && z < pair[1].0 {
                        inside.push(Vector3::new(x, y, z));
                    }
                }
            }
        }
    }
    inside
}

/// Which way a muscle's tissue turns as the forearm turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turning {
    /// Both ends on bones that stay with the ulna.
    Stays,
    /// Both ends on bones that turn with the radius.
    Turns,
    /// One end on each: twists uniformly from `fixed` (stays) to `turning`.
    Twists {
        fixed: Vector3<f64>,
        turning: Vector3<f64>,
    },
}

impl Turning {
    /// The share of the tissue at `at` given to the radius.
    pub fn radius_share(&self, at: &Vector3<f64>) -> f64 {
        match self {
            Self::Stays => 0.0,
            Self::Turns => 1.0,
            Self::Twists { fixed, turning } => {
                let span = turning - fixed;
                let along = ((at - fixed).dot(&span) / span.norm_squared()).clamp(0.0, 1.0);
                along * along
            }
        }
    }
}

/// One muscle's tissue in the segment, divided between the two bodies.
#[derive(Clone, Debug)]
pub struct MusclePart {
    pub name: String,
    /// Its whole volume as filled, and the atlas surface's own, in m³.
    pub filled_volume: f64,
    pub surface_volume: f64,
    /// What lies within the segment, for the ulna and for the radius.
    pub ulna: Moments,
    pub radius: Moments,
}

/// The segment's frame: a point at the elbow's joint centre and the unit
/// direction to the wrist's, with the length between them.
#[derive(Clone, Copy, Debug)]
pub struct SegmentAxis {
    pub elbow: Vector3<f64>,
    pub direction: Vector3<f64>,
    pub length: f64,
}

impl SegmentAxis {
    pub fn new(elbow: &Vector3<f64>, wrist: &Vector3<f64>) -> Self {
        let span = wrist - elbow;
        Self {
            elbow: *elbow,
            direction: span.normalize(),
            length: span.norm(),
        }
    }

    /// Fraction of the way from the elbow's plane to the wrist's.
    pub fn fraction(&self, at: &Vector3<f64>) -> f64 {
        (at - self.elbow).dot(&self.direction) / self.length
    }
}

/// A muscle's tissue within the segment at `density` (kg/m³), divided by
/// `turning`.
pub fn muscle_part(
    name: &str,
    mesh: &TriangleMesh,
    axis: &SegmentAxis,
    density: f64,
    turning: Turning,
) -> MusclePart {
    let cubes = cubes_inside(mesh);
    let mass = density * CUBE.powi(3);
    let (mut ulna, mut radius) = (Moments::default(), Moments::default());
    for at in &cubes {
        let xi = axis.fraction(at);
        if !(0.0..=1.0).contains(&xi) {
            continue;
        }
        let share = turning.radius_share(at);
        if share > 0.0 {
            radius.add_cube(mass * share, at);
        }
        if share < 1.0 {
            ulna.add_cube(mass * (1.0 - share), at);
        }
    }
    MusclePart {
        name: name.into(),
        filled_volume: cubes.len() as f64 * CUBE.powi(3),
        surface_volume: mesh.signed_volume(),
        ulna,
        radius,
    }
}

/// The tissue outside the bones and muscles, divided as a sleeve that
/// twists from none at the elbow to all at the wrist: the radius takes ξ²
/// of the tissue at fraction ξ, with the tissue's mass per length linear in
/// ξ so that its centre lies at `rest`'s. Returns the ulna's and the
/// radius's parts, each with its own centre and a share of `rest`'s
/// inertia, together exactly `rest`.
pub fn sleeve_split(
    rest: &Moments,
    axis: &SegmentAxis,
) -> Result<([Moments; 2], SleeveReport), BuildError> {
    let (mass, centre, inertia) = rest.properties();
    let mean = axis.fraction(&centre);
    // Density ∝ 1 + k (ξ − ½) on [0, 1]: its mean ξ is ½ + k/12.
    let k = (12.0 * (mean - 0.5)).clamp(-2.0, 2.0);
    let moment = |power: i32| -> f64 {
        // ∫ ξ^p (1 + k (ξ − ½)) dξ
        let p = f64::from(power);
        1.0 / (p + 1.0) + k * (1.0 / (p + 2.0) - 0.5 / (p + 1.0))
    };
    let share = moment(2);
    // Where the radius's part lies along the segment: its mean ξ.
    let radius_mean = moment(3) / share;
    let radius_centre = centre + axis.direction * ((radius_mean - mean) * axis.length);
    let ulna_centre = (centre * mass - radius_centre * (mass * share)) / (mass * (1.0 - share));
    let shift = |m: f64, at: &Vector3<f64>| {
        let d = at - centre;
        (Matrix3::identity() * d.norm_squared() - d * d.transpose()) * m
    };
    let own =
        inertia - shift(mass * share, &radius_centre) - shift(mass * (1.0 - share), &ulna_centre);
    if own.symmetric_eigenvalues().min() <= 0.0 {
        return Err(BuildError::Spec(
            "the forearm's soft tissue outside its muscles has too little inertia to divide".into(),
        ));
    }
    let radius = Moments::from_properties(&(mass * share, radius_centre, own * share));
    let ulna = Moments::from_properties(&(mass * (1.0 - share), ulna_centre, own * (1.0 - share)));
    Ok((
        [ulna, radius],
        SleeveReport {
            mean_fraction: mean,
            radius_share: share,
        },
    ))
}

/// What the sleeve rule found.
#[derive(Clone, Copy, Debug)]
pub struct SleeveReport {
    /// Where the tissue's centre lies along the segment, as a fraction.
    pub mean_fraction: f64,
    /// Share of it given to the radius.
    pub radius_share: f64,
}

/// Every atlas muscle's tissue within the forearm segment, divided by the
/// bodies its two ends turn with. Bodies that turn with the radius are the
/// radius and the hand; the rest stay with the ulna. A fixed end's place is
/// the centre of the muscle's surface where it lies on that bone (within
/// `spec.contact_reach_mm`), or the elbow's joint centre when the bone's
/// body lies above the humerus (the shoulder girdle); a turning end's is the
/// centre where the surface lies on the radius, or the wrist's joint centre
/// for a hand bone, beyond which a tendon turns with the hand.
pub fn muscle_parts(
    atlas: &Atlas,
    spec: &Spec,
    axis: &SegmentAxis,
    wrist: &Vector3<f64>,
    density: f64,
) -> Result<Vec<MusclePart>, BuildError> {
    let reach = spec.contact_reach_mm * 1e-3;
    let body_of = |bone: &str| -> Result<String, BuildError> {
        spec.bones
            .get(bone)
            .map(|b| b.body.clone())
            .ok_or_else(|| BuildError::Spec(format!("no bone `{bone}` in the specification")))
    };
    let turns = |body: &str| body == "radius" || body == "hand";
    let mut bones: BTreeMap<String, Bone> = BTreeMap::new();
    let mut parts = Vec::new();
    for muscle in &spec.muscles {
        let Some(file) = &muscle.mesh else { continue };
        let mesh = atlas.mesh(file)?;
        // Only muscles that reach into the segment.
        let reaches = mesh
            .vertices()
            .iter()
            .any(|v| (0.0..=1.0).contains(&axis.fraction(v)));
        if !reaches {
            continue;
        }
        let origin = body_of(&muscle.origin.bone)?;
        let insertion = body_of(&muscle.insertion.bone)?;
        let turning = match (turns(&origin), turns(&insertion)) {
            (false, false) => Turning::Stays,
            (true, true) => Turning::Turns,
            (origin_turns, _) => {
                let (fixed_bone, turning_bone) = if origin_turns {
                    (&muscle.insertion.bone, &muscle.origin.bone)
                } else {
                    (&muscle.origin.bone, &muscle.insertion.bone)
                };
                let surface = Surface::new(mesh.clone());
                let mut centre_on = |bone: &str| -> Result<Option<Vector3<f64>>, BuildError> {
                    if !bones.contains_key(bone) {
                        let files = spec
                            .bones
                            .get(bone)
                            .map(|b| b.files.clone())
                            .unwrap_or_default();
                        let meshes = files
                            .iter()
                            .map(|f| atlas.mesh(f))
                            .collect::<Result<Vec<_>, _>>()?;
                        bones.insert(bone.to_string(), Bone::new(bone, meshes)?);
                    }
                    Ok(bones
                        .get(bone)
                        .and_then(|found| surface.centre_of(&surface.touching(found, reach))))
                };
                let fixed = match body_of(fixed_bone)?.as_str() {
                    "humerus" | "ulna" => centre_on(fixed_bone)?.unwrap_or(axis.elbow),
                    _ => axis.elbow,
                };
                let turning = match body_of(turning_bone)?.as_str() {
                    "radius" => centre_on(turning_bone)?.unwrap_or(*wrist),
                    _ => *wrist,
                };
                Turning::Twists { fixed, turning }
            }
        };
        parts.push(muscle_part(&muscle.name, &mesh, axis, density, turning));
    }
    Ok(parts)
}

/// The ulna and radius bodies: `soft` is the segment less both bones,
/// `bones` each body's bone (ulna, radius), `muscles` the muscles' parts.
/// Returns the bodies, the tissue outside the muscles and how the sleeve
/// rule divided it.
pub fn bodies(
    soft: &Moments,
    bones: [&MassProperties; 2],
    muscles: &[MusclePart],
    axis: &SegmentAxis,
) -> Result<([MassProperties; 2], Moments, SleeveReport), BuildError> {
    let (mut ulna, mut radius) = (Moments::default(), Moments::default());
    for part in muscles {
        ulna = ulna.plus(&part.ulna);
        radius = radius.plus(&part.radius);
    }
    let rest = soft.minus(&ulna).minus(&radius);
    if rest.mass <= 0.0 {
        return Err(BuildError::Spec(format!(
            "the forearm's muscles ({:.3} kg) outweigh its soft tissue ({:.3} kg)",
            ulna.mass + radius.mass,
            soft.mass
        )));
    }
    let ([rest_ulna, rest_radius], report) = sleeve_split(&rest, axis)?;
    let ulna_body = Moments::from_properties(bones[0])
        .plus(&ulna)
        .plus(&rest_ulna);
    let radius_body = Moments::from_properties(bones[1])
        .plus(&radius)
        .plus(&rest_radius);
    let positive = |m: &Moments| m.properties().2.symmetric_eigenvalues().min() > 0.0;
    if !positive(&ulna_body) || !positive(&radius_body) {
        return Err(BuildError::Spec(
            "a forearm body's inertia is not positive".into(),
        ));
    }
    Ok((
        [ulna_body.properties(), radius_body.properties()],
        rest,
        report,
    ))
}

/// The ulna and radius bodies from the forearm's bones and soft tissue
/// (`crate::forearm_mass::bones_and_soft`), with a note for the build
/// report that records the derivation.
pub fn divide(
    atlas: &Atlas,
    spec: &Spec,
    elbow: &Vector3<f64>,
    wrist: &Vector3<f64>,
    soft: &MassProperties,
    bones: [&MassProperties; 2],
) -> Result<([MassProperties; 2], String), BuildError> {
    let axis = SegmentAxis::new(elbow, wrist);
    let density = spec.segments.muscle_density_kg_m3;
    let parts = muscle_parts(atlas, spec, &axis, wrist, density)?;
    let soft_moments = Moments::from_properties(soft);
    let (bodies, rest, sleeve) = bodies(&soft_moments, bones, &parts, &axis)?;
    let segment_mass = soft.0 + bones[0].0 + bones[1].0;
    let (muscle_ulna, muscle_radius) = parts
        .iter()
        .fold((0.0, 0.0), |(u, r), p| (u + p.ulna.mass, r + p.radius.mass));
    let (skin, fat) = (
        spec.segments.forearm_skin_share * segment_mass,
        spec.segments.forearm_fat_share * segment_mass,
    );
    let mut lines: Vec<String> = parts
        .iter()
        .filter(|p| p.ulna.mass + p.radius.mass > 0.0)
        .map(|p| {
            let within = p.ulna.mass + p.radius.mass;
            format!(
                "{} {:.1} g ({:.2} to the radius; filled {:.1} of the surface's {:.1} cm³)",
                p.name,
                within * 1e3,
                p.radius.mass / within,
                p.filled_volume * 1e6,
                p.surface_volume * 1e6
            )
        })
        .collect();
    lines.sort();
    let pronation_axis_note = format!(
        "Segment {:.3} kg: bones {:.3} kg; atlas muscles within the segment {:.3} kg at {:.0} kg/m³ ({:.3} to the ulna, {:.3} to the radius); the rest {:.3} kg, of which skin {:.3} kg and subcutaneous fat {:.3} kg at the cadaver shares, other soft tissue {:.3} kg; the rest's centre lies at {:.3} of the segment from the elbow and the radius takes {:.3} of it. Bodies: ulna {:.3} kg, radius {:.3} kg ({:.3} of the segment). Muscles: {}.",
        segment_mass,
        bones[0].0 + bones[1].0,
        muscle_ulna + muscle_radius,
        density,
        muscle_ulna,
        muscle_radius,
        rest.mass,
        skin,
        fat,
        rest.mass - skin - fat,
        sleeve.mean_fraction,
        sleeve.radius_share,
        bodies[0].0,
        bodies[1].0,
        bodies[1].0 / segment_mass,
        lines.join("; ")
    );
    Ok((bodies, pronation_axis_note))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cuboid(low: Vector3<f64>, high: Vector3<f64>) -> TriangleMesh {
        let corner = |i: u32| {
            Vector3::new(
                if i & 1 == 0 { low.x } else { high.x },
                if i & 2 == 0 { low.y } else { high.y },
                if i & 4 == 0 { low.z } else { high.z },
            )
        };
        let vertices = (0..8).map(corner).collect();
        let triangles = vec![
            [0, 2, 1],
            [1, 2, 3],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 6, 3],
            [3, 6, 7],
            [0, 4, 2],
            [2, 4, 6],
            [1, 3, 5],
            [3, 7, 5],
        ];
        match TriangleMesh::new(vertices, triangles) {
            Ok(mesh) => mesh,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn a_box_is_filled_to_its_volume_and_centre() {
        let low = Vector3::new(0.01, -0.02, 0.1);
        let high = low + Vector3::new(0.03, 0.021, 0.201);
        let cubes = cubes_inside(&cuboid(low, high));
        let volume = cubes.len() as f64 * CUBE.powi(3);
        assert!(
            (volume / (0.03 * 0.021 * 0.201) - 1.0).abs() < 0.01,
            "{volume}"
        );
        let centre: Vector3<f64> = cubes.iter().sum::<Vector3<f64>>() / cubes.len() as f64;
        assert!((centre - (low + high) / 2.0).norm() < CUBE);
    }

    #[test]
    fn moments_round_trip_through_mass_properties() {
        let mut m = Moments::default();
        m.add_cube(0.3, &Vector3::new(0.1, 0.0, 0.2));
        m.add_cube(0.2, &Vector3::new(-0.05, 0.03, 0.25));
        let back = Moments::from_properties(&m.properties());
        assert!((back.mass - m.mass).abs() < 1e-15);
        assert!((back.first - m.first).norm() < 1e-15);
        assert!((back.second - m.second).norm() < 1e-15);
    }

    #[test]
    fn the_sleeve_parts_together_are_the_tissue() -> Result<(), BuildError> {
        let axis = SegmentAxis::new(&Vector3::zeros(), &Vector3::new(0.0, 0.0, 0.25));
        let rest = Moments::from_properties(&(
            0.5,
            Vector3::new(0.002, 0.001, 0.1),
            Matrix3::from_diagonal(&Vector3::new(0.004, 0.004, 0.0006)),
        ));
        let ([ulna, radius], report) = sleeve_split(&rest, &axis)?;
        let whole = ulna.plus(&radius);
        assert!((whole.mass - rest.mass).abs() < 1e-15);
        assert!((whole.first - rest.first).norm() < 1e-15);
        assert!((whole.second - rest.second).norm() < 1e-12);
        // Centre at 0.4 of the length: more mass near the elbow, so the
        // radius takes less than a uniform sleeve's third.
        assert!(report.radius_share < 1.0 / 3.0 && report.radius_share > 0.2);
        assert!(axis.fraction(&radius.properties().1) > 0.6);
        Ok(())
    }

    #[test]
    fn the_two_bodies_together_are_the_segment() -> Result<(), BuildError> {
        // A forearm-like soft tissue along z, two bones beside the axis and
        // one muscle twisting from the elbow to the wrist.
        let axis = SegmentAxis::new(&Vector3::zeros(), &Vector3::new(0.0, 0.0, 0.25));
        let soft = Moments::from_properties(&(
            0.94,
            Vector3::new(0.0, 0.0, 0.11),
            Matrix3::from_diagonal(&Vector3::new(0.0055, 0.0055, 0.0011)),
        ));
        let ulna_bone = (
            0.057,
            Vector3::new(-0.012, 0.0, 0.12),
            Matrix3::identity() * 1e-4,
        );
        let radius_bone = (
            0.058,
            Vector3::new(0.012, 0.0, 0.13),
            Matrix3::identity() * 1e-4,
        );
        let muscle = muscle_part(
            "box",
            &cuboid(
                Vector3::new(-0.01, 0.0, 0.02),
                Vector3::new(0.01, 0.02, 0.2),
            ),
            &axis,
            1060.0,
            Turning::Twists {
                fixed: Vector3::new(0.0, 0.01, 0.0),
                turning: Vector3::new(0.0, 0.01, 0.25),
            },
        );
        let ([ulna, radius], _, report) =
            bodies(&soft, [&ulna_bone, &radius_bone], &[muscle], &axis)?;
        let whole = Moments::from_properties(&ulna).plus(&Moments::from_properties(&radius));
        let segment = soft
            .plus(&Moments::from_properties(&ulna_bone))
            .plus(&Moments::from_properties(&radius_bone));
        assert!((whole.mass - segment.mass).abs() < 1e-12);
        assert!((whole.first - segment.first).norm() < 1e-12);
        assert!((whole.second - segment.second).norm() < 1e-12);
        assert!(report.radius_share > 0.0 && radius.0 < ulna.0);
        Ok(())
    }

    #[test]
    fn a_twisting_muscle_turns_more_towards_its_turning_end() {
        let turning = Turning::Twists {
            fixed: Vector3::zeros(),
            turning: Vector3::new(0.0, 0.0, 0.2),
        };
        assert_eq!(turning.radius_share(&Vector3::new(0.0, 0.0, -0.1)), 0.0);
        assert!((turning.radius_share(&Vector3::new(0.01, 0.0, 0.1)) - 0.25).abs() < 1e-12);
        assert_eq!(turning.radius_share(&Vector3::new(0.0, 0.0, 0.3)), 1.0);
    }
}
