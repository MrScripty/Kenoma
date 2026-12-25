//! How a muscle body is shaped against the humerus, read as the
//! ultrasound of `herbert1995` and the outlines of `akagi2011` read it:
//! shared by `transverse_shape.rs` (the flexors alone) and
//! `solver_cost.rs` (the whole arm held still).

use std::error::Error;

use biomech::tissue::regions::Region;
use biomech_arm::tissue_arm::TissueArm;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::Arm;
use nalgebra::Vector3;

/// The arm's directions and lengths in the atlas pose (the humerus is held,
/// so they hold throughout).
pub struct Frame {
    pub shoulder: Vector3<f64>,
    pub axis: Vector3<f64>,
    pub anterior: Vector3<f64>,
    pub lateral: Vector3<f64>,
    /// Level along the axis of the top of the humeral head, and the upper
    /// arm's length from there to the lateral epicondyle, m.
    pub top: f64,
    pub length: f64,
    pub humerus: (Vec<Vector3<f64>>, Vec<[u32; 3]>),
}

impl Frame {
    pub fn level(&self, p: &Vector3<f64>) -> f64 {
        (p - self.shoulder).dot(&self.axis)
    }
}

/// The section of a closed surface by the plane at `level` along the
/// frame's axis: its points (forward, lateral; m) and its area (m²), by
/// ½ ∮ r·n ds with n the outward normal of the section in the plane.
pub fn section(
    frame: &Frame,
    vertices: &[Vector3<f64>],
    triangles: &[[u32; 3]],
    level: f64,
) -> (Vec<(f64, f64)>, f64) {
    let mut points = Vec::new();
    let mut area = 0.0;
    for corners in triangles {
        let p = corners.map(|v| vertices[v as usize]);
        let d = p.map(|q| frame.level(&q) - level);
        let mut cut = Vec::new();
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            if (d[a] < 0.0) != (d[b] < 0.0) {
                let t = d[a] / (d[a] - d[b]);
                cut.push(p[a] + (p[b] - p[a]) * t);
            }
        }
        let [q0, q1] = cut[..] else { continue };
        let to_plane = |q: &Vector3<f64>| {
            let r = q - frame.shoulder;
            (r.dot(&frame.anterior), r.dot(&frame.lateral))
        };
        let (a, b) = (to_plane(&q0), to_plane(&q1));
        points.push(a);
        points.push(b);
        let normal = (p[1] - p[0]).cross(&(p[2] - p[0]));
        let n = (normal.dot(&frame.anterior), normal.dot(&frame.lateral));
        let n_norm = (n.0 * n.0 + n.1 * n.1).sqrt();
        if n_norm > 0.0 {
            let length = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            let middle = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
            area += 0.5 * (middle.0 * n.0 + middle.1 * n.1) / n_norm * length;
        }
    }
    (points, area)
}

/// Brachialis's pennation against the humerus: in the sagittal plane
/// through its mid-belly (cubes within a cube of it), and over the whole
/// mid-belly unprojected; each as (reference, now), radians.
pub fn pennation(frame: &Frame, bodies: &TissueArm, index: usize) -> Option<[(f64, f64); 2]> {
    let info = bodies.bodies.get(index)?;
    let body = bodies.tissue.body(index)?;
    let touch = body.touch.as_ref()?;
    let lattice = &touch.lattice;
    let x = bodies.tissue.positions(index);
    let h = lattice.spacing();
    let (first, last) = info.belly_stations?;
    let span = (last - first).max(1) as f64;
    let middle = |cube: usize| {
        let share = (info.station_of_cube[cube] as f64 - first as f64) / span;
        info.regions[cube] == Region::Muscle && (0.3..=0.7).contains(&share)
    };
    let centre_of = |cube: usize| lattice.cell_corner(cube) + Vector3::repeat(0.5 * h);
    let (mut sum, mut weight) = (Vector3::zeros(), 0.0);
    for (cube, cell) in lattice.cells().iter().enumerate() {
        if middle(cube) {
            sum += centre_of(cube) * cell.fill;
            weight += cell.fill;
        }
    }
    if weight <= 0.0 {
        return None;
    }
    let plane = (sum / weight).dot(&frame.lateral);
    let angle = |fibre: &Vector3<f64>, projected: bool| {
        let along = fibre.dot(&frame.axis).abs();
        let across = if projected {
            fibre.dot(&frame.anterior).abs()
        } else {
            (fibre - frame.axis * fibre.dot(&frame.axis)).norm()
        };
        across.atan2(along)
    };
    let mut totals = [[0.0; 3]; 2];
    for (cube, cell) in lattice.cells().iter().enumerate() {
        if !middle(cube) {
            continue;
        }
        let mut gradient = nalgebra::Matrix3::zeros();
        for (corner, &node) in cell.nodes.iter().enumerate() {
            let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
            let shape = Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
            gradient += x[node] * shape.transpose();
        }
        let reference = body.solid.elements()[cube].fibre;
        let now = gradient * reference;
        let in_plane = (centre_of(cube).dot(&frame.lateral) - plane).abs() <= h;
        for (slot, wanted) in [(0, in_plane), (1, true)] {
            if wanted {
                totals[slot][0] += cell.fill * angle(&reference, slot == 0);
                totals[slot][1] += cell.fill * angle(&now, slot == 0);
                totals[slot][2] += cell.fill;
            }
        }
    }
    let mean = |t: [f64; 3]| (t[0] / t[2].max(1e-30), t[1] / t[2].max(1e-30));
    Some([mean(totals[0]), mean(totals[1])])
}

/// The angle to the humerus of brachialis's mean fibre direction over the
/// whole mid-belly, seen from the side, as (reference, now), radians;
/// positive where the fibres run forward as they run down the arm. Each
/// cube's fibre counts by the tissue it holds, with its sign: in
/// [`pennation`], which averages the sizes of the angles, cubes tilted
/// forward and back add up instead of cancelling, and a scattered field
/// reads steeper than any fascicle runs.
pub fn mean_fibre_angle(frame: &Frame, bodies: &TissueArm, index: usize) -> Option<(f64, f64)> {
    let info = bodies.bodies.get(index)?;
    let body = bodies.tissue.body(index)?;
    let lattice = &body.touch.as_ref()?.lattice;
    let x = bodies.tissue.positions(index);
    let h = lattice.spacing();
    let (first, last) = info.belly_stations?;
    let span = (last - first).max(1) as f64;
    let mut sums = [Vector3::zeros(); 2];
    for (cube, cell) in lattice.cells().iter().enumerate() {
        let share = (info.station_of_cube[cube] as f64 - first as f64) / span;
        if info.regions[cube] != Region::Muscle || !(0.3..=0.7).contains(&share) {
            continue;
        }
        let mut gradient = nalgebra::Matrix3::zeros();
        for (corner, &node) in cell.nodes.iter().enumerate() {
            let sign = |axis: usize| if (corner >> axis) & 1 == 1 { 1.0 } else { -1.0 };
            let shape = Vector3::new(sign(0), sign(1), sign(2)) / (4.0 * h);
            gradient += x[node] * shape.transpose();
        }
        let mut reference = body.solid.elements()[cube].fibre;
        if reference.dot(&frame.axis) < 0.0 {
            reference = -reference;
        }
        for (sum, fibre) in sums.iter_mut().zip([reference, gradient * reference]) {
            if let Some(unit) = fibre.try_normalize(0.0) {
                *sum += unit * cell.fill;
            }
        }
    }
    let angle = |v: Vector3<f64>| v.dot(&frame.anterior).atan2(v.dot(&frame.axis));
    Some((angle(sums[0]), angle(sums[1])))
}

/// The arm's frame, from the humerus and the bodies in the atlas pose.
pub fn frame(
    arm: &Arm,
    tissue: &TissueDefinition,
    bodies: &TissueArm,
) -> Result<Frame, Box<dyn Error>> {
    let shoulder = arm.body("humerus").ok_or("no humerus")?.reference_origin;
    let elbow = arm.body("ulna").ok_or("no ulna")?.reference_origin;
    let axis = (elbow - shoulder).normalize();
    let centroid = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        let index = bodies.body(name).ok_or("no such body")?;
        let points = bodies.tissue.surface_positions(index);
        Ok(points.iter().sum::<Vector3<f64>>() / points.len() as f64)
    };
    let off_axis = |p: Vector3<f64>| {
        let r = p - shoulder;
        r - axis * r.dot(&axis)
    };
    let anterior = off_axis(centroid("biceps_long")?).normalize();
    let mut lateral = axis.cross(&anterior);
    if off_axis(centroid("brachioradialis")?).dot(&lateral) < 0.0 {
        lateral = -lateral;
    }
    let bone = tissue
        .bones
        .iter()
        .find(|b| b.name == "humerus")
        .ok_or("no humerus surface")?;
    let mesh = bone.surface.mesh()?;
    let vertices = mesh.vertices().to_vec();
    let levels: Vec<f64> = vertices.iter().map(|p| (p - shoulder).dot(&axis)).collect();
    let top = levels.iter().copied().fold(f64::INFINITY, f64::min);
    let bottom = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let epicondyle = vertices
        .iter()
        .zip(&levels)
        .filter(|(_, &level)| level > bottom - 0.2 * (bottom - top))
        .max_by(|a, b| {
            (a.0 - shoulder)
                .dot(&lateral)
                .total_cmp(&(b.0 - shoulder).dot(&lateral))
        })
        .map(|(_, &level)| level)
        .ok_or("no distal humerus")?;
    Ok(Frame {
        shoulder,
        axis,
        anterior,
        lateral,
        top,
        length: epicondyle - top,
        humerus: (vertices, mesh.triangles().to_vec()),
    })
}
