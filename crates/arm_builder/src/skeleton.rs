//! The skeleton: joint centres and axes measured from the atlas bones, and
//! segment mass properties from published body-segment proportions.

use std::collections::BTreeMap;

use biomech::anthropometry::{SegmentProportions, DE_LEVA_1996_MALE};
use biomech::geometry::mesh::TriangleMesh;
use biomech::spatial::rotation_about;
use biomech_arm::definition::{BodyDefinition, JointDefinition, LandmarkDefinition};
use nalgebra::{Matrix3, Vector3};

use crate::atlas::Atlas;
use crate::spec::Spec;
use crate::BuildError;

/// Atlas files of the bones that landmarks are measured on.
const ULNA: &str = "FJ3391";
const CAPITATE: &str = "FJ3361";
const THIRD_METACARPAL: &str = "FJ3354";

/// Joint centres and axes in the reference pose, in the world frame.
#[derive(Clone, Debug)]
pub struct Frames {
    pub shoulder: Vector3<f64>,
    pub elbow: Vector3<f64>,
    /// Elbow flexion axis, pointing to the subject's right (lateral).
    pub elbow_axis: Vector3<f64>,
    /// A point on the forearm's rotation axis (the centre of the radial head).
    pub radial_head: Vector3<f64>,
    pub ulnar_head: Vector3<f64>,
    /// Forearm rotation axis, pointing towards the elbow.
    pub forearm_axis: Vector3<f64>,
    pub wrist: Vector3<f64>,
    pub wrist_flexion_axis: Vector3<f64>,
    pub wrist_deviation_axis: Vector3<f64>,
    pub knuckle: Vector3<f64>,
}

/// The skeleton part of the arm definition, with a record of how it was made.
pub struct Skeleton {
    pub bodies: Vec<BodyDefinition>,
    pub landmarks: Vec<LandmarkDefinition>,
    pub frames: Frames,
    /// Lines for the build report.
    pub notes: Vec<String>,
}

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

/// Rounds to ten decimal places, which keeps the definition file stable
/// against rounding noise in the last digits.
pub fn round(value: f64) -> f64 {
    (value * 1e10).round() / 1e10
}

/// The part of `v` perpendicular to the unit vector `axis`, as a unit vector.
pub(crate) fn across(v: &Vector3<f64>, axis: &Vector3<f64>) -> Vector3<f64> {
    (v - axis * v.dot(axis)).normalize()
}

/// The angle from `from` to `to` about the unit vector `axis` by the
/// right-hand rule, using the parts of both that are perpendicular to it.
pub(crate) fn angle_about(axis: &Vector3<f64>, from: &Vector3<f64>, to: &Vector3<f64>) -> f64 {
    let (a, b) = (across(from, axis), across(to, axis));
    axis.dot(&a.cross(&b)).atan2(a.dot(&b))
}

/// Mean position of the vertices whose distance along `direction`, measured
/// back from the vertex furthest along it, lies between `near` and `far`.
pub(crate) fn end_centre(
    mesh: &TriangleMesh,
    direction: &Vector3<f64>,
    (near, far): (f64, f64),
) -> Option<(Vector3<f64>, usize)> {
    let reach = |v: &Vector3<f64>| v.dot(direction);
    let furthest = mesh
        .vertices()
        .iter()
        .map(reach)
        .fold(f64::NEG_INFINITY, f64::max);
    let chosen: Vec<&Vector3<f64>> = mesh
        .vertices()
        .iter()
        .filter(|v| (near..=far).contains(&(furthest - reach(v))))
        .collect();
    if chosen.is_empty() {
        return None;
    }
    let sum: Vector3<f64> = chosen.iter().copied().sum();
    Some((sum / chosen.len() as f64, chosen.len()))
}

/// Mass, centre of mass and inertia (world axes) of a segment that runs from
/// `proximal` to `distal`, with `side` roughly along its side-to-side axis.
fn segment(
    proportions: &SegmentProportions,
    body_mass: f64,
    share: f64,
    proximal: &Vector3<f64>,
    distal: &Vector3<f64>,
    side: &Vector3<f64>,
) -> (f64, Vector3<f64>, Matrix3<f64>) {
    let length = (distal - proximal).norm();
    let mass = share * body_mass * proportions.mass_fraction;
    let com = proximal + (distal - proximal) * proportions.com_fraction;
    let along = (proximal - distal) / length;
    let transverse = across(side, &along);
    let sagittal = along.cross(&transverse);
    let [about_sagittal, about_transverse, about_long] = proportions
        .gyration
        .map(|radius| mass * (radius * length).powi(2));
    let axes = Matrix3::from_columns(&[sagittal, along, transverse]);
    let inertia = axes
        * Matrix3::from_diagonal(&Vector3::new(about_sagittal, about_long, about_transverse))
        * axes.transpose();
    (mass, com, inertia)
}

fn matrix(m: &Matrix3<f64>) -> [[f64; 3]; 3] {
    let row = |i: usize| [round(m[(i, 0)]), round(m[(i, 1)]), round(m[(i, 2)])];
    [row(0), row(1), row(2)]
}

pub fn build(atlas: &Atlas, spec: &Spec) -> Result<Skeleton, BuildError> {
    let mut notes = Vec::new();
    let shoulder = atlas.landmark("humeral_head_centre")?;
    let capitellum = atlas.landmark("capitellum_centre")?;
    let trochlea = atlas.landmark("trochlea_centre")?;
    let radial_head = atlas.landmark("radial_head_centre")?;
    let radial_styloid = atlas.landmark("radial_styloid_tip")?;
    let ulnar_styloid = atlas.landmark("ulnar_styloid_tip")?;
    let olecranon = atlas.landmark("olecranon_tip")?;

    let elbow = (capitellum + trochlea) / 2.0;
    let elbow_axis = (capitellum - trochlea).normalize();
    if elbow_axis.z <= 0.0 {
        return Err(BuildError::Atlas(
            "the capitellum should lie to the right of the trochlea in a right arm".into(),
        ));
    }

    // Centre of the head of the ulna: the mean of the surface points between
    // 5 and 15 mm short of the styloid tip along the bone.
    let ulna = atlas.mesh(ULNA)?;
    let ulna_direction = (ulnar_styloid - olecranon).normalize();
    let (ulnar_head, count) = end_centre(&ulna, &ulna_direction, (0.005, 0.015))
        .ok_or_else(|| BuildError::Atlas("no ulna surface points near its distal end".into()))?;
    notes.push(format!(
        "Centre of the ulnar head: mean of {count} surface points 5–15 mm short of the styloid tip."
    ));
    if let (Some(shortened), Some(found)) = (atlas.ulna_length(), spec.ulna.as_ref()) {
        notes.push(format!(
            "Ulna shortened by {:.2} mm to the measured ulnar variance: {}",
            shortened.shortening() * 1e3,
            found.note
        ));
    }
    let forearm_axis = (radial_head - ulnar_head).normalize();

    // Knuckle of the middle finger: the far end of the third metacarpal.
    let styloid_middle = (radial_styloid + ulnar_styloid) / 2.0;
    let metacarpal = atlas.mesh(THIRD_METACARPAL)?;
    let metacarpal_centre = metacarpal
        .volume_centroid()
        .ok_or_else(|| BuildError::Atlas("the third metacarpal encloses no volume".into()))?;
    let hand_direction = (metacarpal_centre - styloid_middle).normalize();
    let (knuckle, count) =
        end_centre(&metacarpal, &hand_direction, (0.0, 0.008)).ok_or_else(|| {
            BuildError::Atlas("no metacarpal surface points at its distal end".into())
        })?;
    notes.push(format!(
        "Knuckle: mean of {count} surface points within 8 mm of the far end of the third metacarpal."
    ));
    // Wrist centre: the head (proximal third) of the capitate.
    let capitate = atlas.mesh(CAPITATE)?;
    let reach = |v: &Vector3<f64>| v.dot(&hand_direction);
    let (nearest, furthest) = capitate
        .vertices()
        .iter()
        .map(reach)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
            (low.min(value), high.max(value))
        });
    let (wrist, count) = end_centre(
        &capitate,
        &(-hand_direction),
        (0.0, (furthest - nearest) / 3.0),
    )
    .ok_or_else(|| BuildError::Atlas("no capitate surface points in its head".into()))?;
    notes.push(format!(
        "Wrist centre: mean of {count} surface points in the proximal third of the capitate."
    ));

    let hand_axis = (knuckle - wrist).normalize();
    let wrist_flexion_axis = across(&(radial_styloid - ulnar_styloid), &hand_axis);
    let wrist_deviation_axis = (-hand_axis).cross(&wrist_flexion_axis).normalize();

    // Reference angles: the pose of the atlas expressed in joint coordinates.
    let upper_arm = (elbow - shoulder).normalize();
    let abduction = upper_arm.z.asin();
    let flexion = upper_arm.x.atan2(-upper_arm.y);
    let turn = rotation_about(&Vector3::z(), flexion) * rotation_about(&-Vector3::x(), abduction);
    let abduction_axis = rotation_about(&Vector3::z(), flexion) * -Vector3::x();
    let long_axis = -upper_arm;
    let rotation = angle_about(&long_axis, &(turn * Vector3::z()), &elbow_axis);
    let forearm = styloid_middle - elbow;
    let elbow_flexion = angle_about(&elbow_axis, &upper_arm, &forearm);
    let pronation = angle_about(
        &forearm_axis,
        &elbow_axis,
        &(radial_styloid - ulnar_styloid),
    ) - std::f64::consts::FRAC_PI_2;
    let wrist_flexion = angle_about(&wrist_flexion_axis, &(wrist - elbow), &hand_axis);
    let wrist_deviation = angle_about(&wrist_deviation_axis, &(wrist - elbow), &hand_axis);

    let joint = |coordinate: &str, axis: &Vector3<f64>, reference: f64| {
        let found = spec.coordinates.get(coordinate).ok_or_else(|| {
            BuildError::Spec(format!("no coordinate `{coordinate}` in the specification"))
        })?;
        let [low, high] = found.range_deg.map(f64::to_radians);
        Ok::<_, BuildError>(JointDefinition {
            coordinate: coordinate.into(),
            kind: Default::default(),
            axis: list(axis),
            reference_angle: round(reference),
            range: [round(low.min(reference)), round(high.max(reference))],
            source: found.source.clone(),
        })
    };
    let meshes = |body: &str| spec.meshes.get(body).cloned().unwrap_or_default();

    // Segment mass properties.
    let mass = spec.subject.body_mass_kg;
    let groups = &DE_LEVA_1996_MALE;
    // The source's proportions, with the centres of mass of the upper arm and
    // forearm that the specification derives from all the evidence.
    let upper_arm = SegmentProportions {
        com_fraction: spec.segments.upper_arm_com_fraction,
        ..groups.upper_arm
    };
    let forearm = SegmentProportions {
        com_fraction: spec.segments.forearm_com_fraction,
        ..groups.forearm
    };
    let upper = segment(&upper_arm, mass, 1.0, &shoulder, &elbow, &elbow_axis);
    // Each forearm body carries its own bone and its share of the soft
    // tissue (crate::forearm_mass).
    let bone_mesh = |body: &str| -> Result<TriangleMesh, BuildError> {
        match meshes(body).as_slice() {
            [one] => atlas.mesh(one),
            _ => Err(BuildError::Spec(format!(
                "the {body} body needs exactly one atlas bone surface"
            ))),
        }
    };
    let ([ulna_bone, radius_bone], soft) = crate::forearm_mass::bones_and_soft(
        &segment(&forearm, mass, 1.0, &elbow, &wrist, &elbow_axis),
        [
            (spec.segments.ulna_bone_mass_kg, &bone_mesh("ulna")?),
            (spec.segments.radius_bone_mass_kg, &bone_mesh("radius")?),
        ],
    )?;
    let ([ulna_part, radius_part], soft_note) = crate::forearm_soft::divide(
        atlas,
        spec,
        &elbow,
        &wrist,
        &soft,
        [&ulna_bone, &radius_bone],
    )?;
    notes.push(soft_note);
    let hand = segment(
        &groups.hand,
        mass,
        1.0,
        &wrist,
        &knuckle,
        &wrist_flexion_axis,
    );
    let body =
        |name: &str,
         parent: Option<&str>,
         centre: &Vector3<f64>,
         joints: Vec<JointDefinition>,
         (mass, com, inertia): (f64, Vector3<f64>, Matrix3<f64>)| BodyDefinition {
            name: name.into(),
            parent: parent.map(str::to_string),
            joint_centre: list(centre),
            joints,
            mass: round(mass),
            centre_of_mass: list(&com),
            inertia: matrix(&inertia),
            meshes: meshes(name),
            source: spec.segments.source.clone(),
        };
    let bodies = vec![
        body(
            "thorax",
            None,
            &Vector3::zeros(),
            Vec::new(),
            (0.0, Vector3::zeros(), Matrix3::zeros()),
        ),
        body(
            "humerus",
            Some("thorax"),
            &shoulder,
            vec![
                joint("shoulder_flexion", &Vector3::z(), flexion)?,
                joint("shoulder_abduction", &abduction_axis, abduction)?,
                joint("shoulder_rotation", &long_axis, rotation)?,
            ],
            upper,
        ),
        body(
            "ulna",
            Some("humerus"),
            &elbow,
            vec![joint("elbow_flexion", &elbow_axis, elbow_flexion)?],
            ulna_part,
        ),
        body(
            "radius",
            Some("ulna"),
            &radial_head,
            vec![joint("forearm_pronation", &forearm_axis, pronation)?],
            radius_part,
        ),
        body(
            "hand",
            Some("radius"),
            &wrist,
            vec![
                joint("wrist_flexion", &wrist_flexion_axis, wrist_flexion)?,
                joint("wrist_deviation", &wrist_deviation_axis, wrist_deviation)?,
            ],
            hand,
        ),
    ];

    let grip = (wrist + knuckle) / 2.0 + wrist_deviation_axis * spec.segments.grip_offset_m;
    let mark = |name: &str, body: &str, at: &Vector3<f64>| LandmarkDefinition {
        name: name.into(),
        body: body.into(),
        at: list(at),
    };
    let landmarks = vec![
        mark("shoulder_centre", "humerus", &shoulder),
        mark("elbow_centre", "ulna", &elbow),
        mark("wrist_centre", "hand", &wrist),
        mark("knuckle", "hand", &knuckle),
        mark("grip", "hand", &grip),
        mark("radial_styloid", "radius", &radial_styloid),
        mark("ulnar_styloid", "ulna", &ulnar_styloid),
        mark("olecranon", "ulna", &olecranon),
    ];

    let degrees: BTreeMap<&str, f64> = BTreeMap::from([
        ("shoulder_flexion", flexion),
        ("shoulder_abduction", abduction),
        ("shoulder_rotation", rotation),
        ("elbow_flexion", elbow_flexion),
        ("forearm_pronation", pronation),
        ("wrist_flexion", wrist_flexion),
        ("wrist_deviation", wrist_deviation),
    ]);
    for (name, value) in &degrees {
        notes.push(format!(
            "Reference pose, {name}: {:.2}°",
            value.to_degrees()
        ));
    }
    notes.push(format!(
        "Segment lengths: shoulder–elbow {:.1} mm, elbow–wrist {:.1} mm, wrist–knuckle {:.1} mm.",
        1e3 * (elbow - shoulder).norm(),
        1e3 * (wrist - elbow).norm(),
        1e3 * (knuckle - wrist).norm()
    ));
    notes.push(format!(
        "Segment masses: upper arm {:.3} kg, forearm {:.3} kg (ulna {:.3}, radius {:.3}), hand {:.3} kg.",
        upper.0,
        ulna_part.0 + radius_part.0,
        ulna_part.0,
        radius_part.0,
        hand.0
    ));
    notes.push(format!(
        "Angle between the elbow axis and the humerus long axis: {:.1}°; between the elbow axis and the forearm axis: {:.1}°.",
        elbow_axis.angle(&long_axis).to_degrees(),
        elbow_axis.angle(&forearm_axis).to_degrees()
    ));

    let frames = Frames {
        shoulder,
        elbow,
        elbow_axis,
        radial_head,
        ulnar_head,
        forearm_axis,
        wrist,
        wrist_flexion_axis,
        wrist_deviation_axis,
        knuckle,
    };
    let millimetres =
        |v: &Vector3<f64>| format!("({:.1}, {:.1}, {:.1}) mm", 1e3 * v.x, 1e3 * v.y, 1e3 * v.z);
    let direction = |v: &Vector3<f64>| format!("({:.4}, {:.4}, {:.4})", v.x, v.y, v.z);
    notes.push(format!(
        "Joint centres: shoulder {}, elbow {}, wrist {}; knuckle {}.",
        millimetres(&frames.shoulder),
        millimetres(&frames.elbow),
        millimetres(&frames.wrist),
        millimetres(&frames.knuckle)
    ));
    notes.push(format!(
        "Elbow axis {}; forearm axis {} from the head of the ulna {} to the head of the radius {}.",
        direction(&frames.elbow_axis),
        direction(&frames.forearm_axis),
        millimetres(&frames.ulnar_head),
        millimetres(&frames.radial_head)
    ));
    notes.push(format!(
        "Wrist flexion axis {}, deviation axis {}.",
        direction(&frames.wrist_flexion_axis),
        direction(&frames.wrist_deviation_axis)
    ));
    notes.push(format!(
        "Subject: stature {} m, body mass {} kg (source `{}`).",
        spec.subject.stature_m, spec.subject.body_mass_kg, spec.subject.source
    ));
    notes.push(format!(
        "Upper arm centre of mass: {}",
        spec.segments.upper_arm_com_note
    ));
    notes.push(format!(
        "Forearm centre of mass: {}",
        spec.segments.forearm_com_note
    ));
    notes.push(format!(
        "Forearm soft tissue: {}",
        spec.segments.forearm_soft_note
    ));
    notes.push(format!(
        "Forearm bones: {} Ulna body: centre of mass ({:.1}, {:.1}, {:.1}) mm; radius body: ({:.1}, {:.1}, {:.1}) mm, {:.1} mm apart.",
        spec.segments.forearm_bones_note,
        ulna_part.1.x * 1e3,
        ulna_part.1.y * 1e3,
        ulna_part.1.z * 1e3,
        radius_part.1.x * 1e3,
        radius_part.1.y * 1e3,
        radius_part.1.z * 1e3,
        (ulna_part.1 - radius_part.1).norm() * 1e3
    ));
    notes.push(format!("Grip: {}", spec.segments.grip_note));
    for (name, coordinate) in &spec.coordinates {
        if !coordinate.note.is_empty() {
            notes.push(format!("Range of {name}: {}", coordinate.note));
        }
    }

    Ok(Skeleton {
        bodies,
        landmarks,
        frames,
        notes,
    })
}
