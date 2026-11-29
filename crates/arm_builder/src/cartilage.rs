//! The elbow's joint cartilage as solid layers (issue I39, round 3).
//!
//! The real elbow presses its fitted joint surfaces together through an
//! elastic foundation (`elbow.rs`). Here the same surfaces are given their
//! cartilage as layers of bricks: on the humerus over the trochlea (the
//! fitted surface of revolution) and the capitellum (the fitted ball), on
//! the ulna over the trochlear notch, on the radius over the dish of its
//! head. Each humeral layer covers the part of its bone the opposite layer
//! passes over as the elbow flexes through the stated arc; each forearm
//! layer is the mate of the humeral layer in the atlas pose, the elbow's
//! clearance off it, as the foundation's patches are. The thickness is the
//! measured regional median (Miyamura et al. 2019) at each point, the deep
//! face is bonded to the bone, and the articular faces of a pair press on
//! each other (`biomech::tissue::layer_contact`). Written to
//! `models/arm/cartilage.json` with a report beside it.

use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::Path;

use biomech::joint::contact::Profile;
use biomech::spatial::rotation_about;
use biomech::tissue::element::Brick;
use biomech_arm::cartilage_layers::{
    CartilageLayersDefinition, LayerContactDefinition, LayerDefinition, CARTILAGE_SCHEMA,
};
use biomech_arm::definition::Provenance;
use biomech_arm::ligament_solids::MatrixDefinition;
use biomech_arm::real_elbow::ElbowDefinition;
use nalgebra::Vector3;
use serde::Deserialize;

use crate::skeleton::round;
use crate::{emit, read, BuildError};

const MM: f64 = 1e-3;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Noted {
    #[serde(default)]
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spec {
    name: String,
    mesh: MeshSpec,
    material: MaterialSpec,
    contact: ContactSpec,
    sweep: SweepSpec,
    thickness: ThicknessSpec,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeshSpec {
    element_length_mm: f64,
    through: usize,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialSpec {
    youngs_modulus_mpa: f64,
    poisson_ratio: f64,
    source: String,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactSpec {
    stiffness_pa_per_m: f64,
    reach_mm: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SweepSpec {
    flexion_deg: [f64; 2],
    margin_deg: f64,
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThicknessSpec {
    /// Anterior, inferior and posterior zones.
    trochlea_mm: [f64; 3],
    capitellum_mm: [f64; 3],
    /// Coronoid and olecranon ends of the notch.
    notch_mm: [f64; 2],
    /// From the dish's deepest point to its rim, at 0, 25, 50, 75 and 100 %.
    dish_mm: [f64; 5],
    humeral: Noted,
    forearm: Noted,
}

/// What the cartilage needs of the elbow's build.
pub struct Context<'a> {
    pub directory: &'a Path,
    pub check: bool,
    pub definition: &'a ElbowDefinition,
    pub anterior: Vector3<f64>,
    pub proximal: Vector3<f64>,
    /// The elbow's flexion joint axis and its value in the atlas pose.
    pub flexion_axis: Vector3<f64>,
    pub reference_angle: f64,
    /// How far outside the fitted bone surfaces the elbow puts the
    /// cartilage surfaces of the trochlea and the capitellum.
    pub trochlea_mm: f64,
    pub capitellum_mm: f64,
}

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

/// Piecewise-linear interpolation of `values` at evenly spaced `t` in [0, 1].
fn interpolate(values: &[f64], t: f64) -> f64 {
    let last = values.len().saturating_sub(1);
    if last == 0 {
        return values.first().copied().unwrap_or(0.0);
    }
    let x = t.clamp(0.0, 1.0) * last as f64;
    let i = (x.floor() as usize).min(last - 1);
    let f = x - i as f64;
    values[i] * (1.0 - f) + values[i + 1] * f
}

/// Thickness at a direction of the humerus from its zones: anterior,
/// inferior (distal) and posterior medians at 90°, 0° and −90° of the
/// direction's angle from distal towards anterior in the plane square to
/// the axis, straight between and constant beyond (constructed).
fn zone_thickness(
    zones: &[f64; 3],
    direction: &Vector3<f64>,
    axis: &Vector3<f64>,
    anterior: &Vector3<f64>,
    distal: &Vector3<f64>,
) -> f64 {
    let flat = direction - axis * direction.dot(axis);
    if flat.norm() < 1e-9 {
        return zones[1];
    }
    let angle = flat.dot(anterior).atan2(flat.dot(distal));
    let [front, below, back] = *zones;
    if angle >= 0.0 {
        below + (front - below) * (angle / (0.5 * PI)).min(1.0)
    } else {
        below + (back - below) * (-angle / (0.5 * PI)).min(1.0)
    }
}

/// A structured layer: nodes on a grid of `columns` × `rows` points through
/// `through + 1` levels, `position(i, j, level)` with level 0 the articular
/// face.
struct Grid {
    columns: usize,
    rows: usize,
    through: usize,
    nodes: Vec<Vector3<f64>>,
}

impl Grid {
    fn index(&self, i: usize, j: usize, k: usize) -> usize {
        (k * self.rows + j) * self.columns + i
    }

    fn build(
        columns: usize,
        rows: usize,
        through: usize,
        position: impl Fn(usize, usize, usize) -> Vector3<f64>,
    ) -> Self {
        let mut nodes = Vec::with_capacity(columns * rows * (through + 1));
        for k in 0..=through {
            for j in 0..rows {
                for i in 0..columns {
                    nodes.push(position(i, j, k));
                }
            }
        }
        Self {
            columns,
            rows,
            through,
            nodes,
        }
    }

    /// Bricks with corners ordered by the bits of the corner number (+i,
    /// then +j, then +k), and the layer's volume; every brick must be
    /// right-handed.
    fn bricks(&self, name: &str) -> Result<(Vec<[usize; 8]>, f64), BuildError> {
        let mut elements = Vec::new();
        let mut volume = 0.0;
        // Corners ordered so that +i, +j, +k is right-handed at the middle.
        let (mi, mj) = (self.columns / 2, self.rows / 2);
        let e_i = self.nodes[self.index(mi + 1, mj, 0)] - self.nodes[self.index(mi, mj, 0)];
        let e_j = self.nodes[self.index(mi, mj + 1, 0)] - self.nodes[self.index(mi, mj, 0)];
        let e_k = self.nodes[self.index(mi, mj, 1)] - self.nodes[self.index(mi, mj, 0)];
        let flip = e_i.cross(&e_j).dot(&e_k) < 0.0;
        for k in 0..self.through {
            for j in 0..self.rows - 1 {
                for i in 0..self.columns - 1 {
                    let mut corners = [0; 8];
                    for (corner, node) in corners.iter_mut().enumerate() {
                        let (a, b) = (corner & 1, (corner >> 1) & 1);
                        let (a, b) = if flip { (b, a) } else { (a, b) };
                        *node = self.index(i + a, j + b, k + ((corner >> 2) & 1));
                    }
                    let brick =
                        Brick::new(&corners.map(|node| self.nodes[node])).map_err(|error| {
                            BuildError::Atlas(format!("{name}: brick at {i}, {j}, {k}: {error}"))
                        })?;
                    volume += brick.reference_volume();
                    elements.push(corners);
                }
            }
        }
        Ok((elements, volume))
    }

    /// The articular face (level 0) as a grid of nodes row by row, the
    /// columns reversed when `reversed`, and the area each node stands for.
    fn face(&self, reversed: bool) -> (Vec<usize>, Vec<f64>) {
        let at = |i: usize, j: usize| self.nodes[self.index(i, j, 0)];
        let mut areas = vec![0.0; self.columns * self.rows];
        for j in 0..self.rows - 1 {
            for i in 0..self.columns - 1 {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                let area = 0.5 * ((b - a).cross(&(c - a)).norm() + (b - d).cross(&(c - d)).norm());
                for (ii, jj) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)] {
                    areas[jj * self.columns + ii] += 0.25 * area;
                }
            }
        }
        let mut face = Vec::with_capacity(areas.len());
        let mut face_areas = Vec::with_capacity(areas.len());
        for j in 0..self.rows {
            for n in 0..self.columns {
                let i = if reversed { self.columns - 1 - n } else { n };
                face.push(self.index(i, j, 0));
                face_areas.push(round(areas[j * self.columns + i]));
            }
        }
        (face, face_areas)
    }

    /// Nodes of the deep face (the last level).
    fn deep(&self) -> Vec<usize> {
        (0..self.rows)
            .flat_map(|j| (0..self.columns).map(move |i| (i, j)))
            .map(|(i, j)| self.index(i, j, self.through))
            .collect()
    }
}

/// Whether the face (articular level, columns reversed when `reversed`)
/// faces along `towards` at the grid's middle.
fn faces(grid: &Grid, reversed: bool, towards: &Vector3<f64>) -> bool {
    let (i, j) = (grid.columns / 2, grid.rows / 2);
    let at = |i: usize, j: usize| grid.nodes[grid.index(i, j, 0)];
    let along_columns = at(i + 1, j) - at(i, j);
    let along_rows = at(i, j + 1) - at(i, j);
    let normal = along_columns.cross(&along_rows) * if reversed { -1.0 } else { 1.0 };
    normal.dot(towards) > 0.0
}

/// One built layer.
struct Built {
    layer: LayerDefinition,
    volume: f64,
    area: f64,
    line: String,
}

#[allow(clippy::too_many_arguments)]
fn finish(
    name: &str,
    body: &str,
    grid: &Grid,
    reversed: bool,
    thickness: Vec<f64>,
    matrix: MatrixDefinition,
    description: String,
) -> Result<Built, BuildError> {
    let (elements, volume) = grid.bricks(name)?;
    let (face, face_areas) = grid.face(reversed);
    let area: f64 = face_areas.iter().sum();
    let (thin, thick) = thickness
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(a, b), t| (a.min(*t), b.max(*t)));
    let mean = thickness.iter().sum::<f64>() / thickness.len().max(1) as f64;
    let line = format!(
        "**{name}** ({body}) — {description}; {} × {} × {} bricks, articular face {:.0} mm², thickness {:.2} to {:.2} mm (mean over the face's nodes {:.2} mm), volume {:.0} mm³.",
        grid.columns - 1,
        grid.rows - 1,
        grid.through,
        area * 1e6,
        thin * 1e3,
        thick * 1e3,
        mean * 1e3,
        volume * 1e9
    );
    Ok(Built {
        layer: LayerDefinition {
            name: name.into(),
            body: body.into(),
            nodes: grid.nodes.iter().map(list).collect(),
            elements,
            matrix,
            bound: grid.deep(),
            face_rows: grid.rows,
            face_columns: grid.columns,
            face,
            face_areas,
            thickness: thickness.iter().map(|t| round(*t)).collect(),
            divisions: [grid.columns - 1, grid.rows - 1, grid.through],
        },
        volume,
        area,
        line,
    })
}

/// The angle of `direction` about `axis` from `zero` by the right-hand rule.
fn angle_about(direction: &Vector3<f64>, axis: &Vector3<f64>, zero: &Vector3<f64>) -> f64 {
    let side = axis.cross(zero);
    direction.dot(&side).atan2(direction.dot(zero))
}

pub fn build(context: &Context<'_>) -> Result<(), BuildError> {
    let directory = context.directory;
    let spec: Spec = toml::from_str(&read(&directory.join("cartilage-spec.toml"))?)?;
    let definition = context.definition;
    let [humerus, ulna, radius] = [
        definition.humerus.as_str(),
        definition.ulna.as_str(),
        definition.radius.as_str(),
    ];
    let h = spec.mesh.element_length_mm * MM;
    let through = spec.mesh.through.max(1);
    let distal = -context.proximal.normalize();
    let anterior = context.anterior.normalize();
    // The material: Kahmann et al.'s linear elastic E and ν, as a neo-Hookean
    // matrix of the same small-strain shear and bulk moduli.
    let e = spec.material.youngs_modulus_mpa * 1e6;
    let nu = spec.material.poisson_ratio;
    let shear = e / (2.0 * (1.0 + nu));
    let bulk = e / (3.0 * (1.0 - 2.0 * nu));
    let matrix = MatrixDefinition {
        c1: round(0.5 * shear),
        bulk_modulus: round(bulk),
    };
    // The sweep of a forearm layer over its humeral layer: the forearm turns
    // about the flexion joint axis from the atlas pose to each end of the arc.
    let joint_axis = context.flexion_axis.normalize();
    let turns: Vec<f64> = spec
        .sweep
        .flexion_deg
        .iter()
        .map(|deg| deg.to_radians() - context.reference_angle)
        .collect();
    let margin = spec.sweep.margin_deg.to_radians();
    // Thickness of a forearm layer, from the measured values of the spec.
    let [coronoid, olecranon] = spec.thickness.notch_mm.map(|t| t * MM);
    let dish = spec.thickness.dish_mm.map(|t| t * MM);
    let trochlea_zones = spec.thickness.trochlea_mm.map(|t| t * MM);
    let capitellum_zones = spec.thickness.capitellum_mm.map(|t| t * MM);

    // ---- The trochlea and the trochlear notch.
    let pair = &definition.humeroulnar;
    let axis = vector(&pair.axis).normalize();
    let point = vector(&pair.axis_point);
    let zero = vector(&pair.zero_direction).normalize();
    let side = axis.cross(&zero);
    let mut coefficients = pair.profile_coefficients.clone();
    if let Some(first) = coefficients.first_mut() {
        *first -= context.trochlea_mm * MM;
    }
    let bone = Profile {
        centre: pair.profile_centre,
        half_width: pair.profile_half_width,
        coefficients,
        ramp: pair.profile_ramp.unwrap_or(0.0),
    };
    let (s_first, s_last) = (pair.notch_along[0], pair.notch_along[1]);
    let rows = ((s_last - s_first) / h).ceil().max(2.0) as usize + 1;
    let s_at = |j: usize| s_first + (s_last - s_first) * j as f64 / (rows - 1) as f64;
    // Where the notch's ends go round the trochlea over the arc.
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for &edge in &pair.notch_angles {
        let direction = zero * edge.cos() + side * edge.sin();
        for &turn in &turns {
            let carried = rotation_about(&joint_axis, turn) * direction;
            let mut angle = angle_about(&carried, &axis, &zero);
            // Unwrapped next to the edge it started from.
            while angle - edge > PI {
                angle -= 2.0 * PI;
            }
            while angle - edge < -PI {
                angle += 2.0 * PI;
            }
            low = low.min(angle);
            high = high.max(angle);
        }
    }
    let (theta_first, theta_last) = (low - margin, high + margin);
    if theta_last - theta_first >= 2.0 * PI {
        return Err(BuildError::Spec(
            "the trochlea's layer would wrap all the way round".into(),
        ));
    }
    let mean_radius = bone.at(0.5 * (s_first + s_last)).0 + context.trochlea_mm * MM;
    let columns = ((theta_last - theta_first) * mean_radius / h)
        .ceil()
        .max(2.0) as usize
        + 1;
    let theta_at =
        |i: usize| theta_first + (theta_last - theta_first) * i as f64 / (columns - 1) as f64;
    let trochlea_frame = |i: usize, j: usize| {
        let (s, theta) = (s_at(j), theta_at(i));
        let (r, slope, _) = bone.at(s);
        let outward = zero * theta.cos() + side * theta.sin();
        let normal = (outward - axis * slope) / (1.0 + slope * slope).sqrt();
        (point + axis * s + outward * r, normal, outward)
    };
    let humeral_thickness = |direction: &Vector3<f64>| {
        zone_thickness(&trochlea_zones, direction, &axis, &anterior, &distal)
    };
    // Humeral layer: level 0 the articular face, the last level on the bone.
    let trochlea = Grid::build(columns, rows, through, |i, j, k| {
        let (on_bone, normal, outward) = trochlea_frame(i, j);
        let t = humeral_thickness(&outward);
        on_bone + normal * (t * (1.0 - k as f64 / through as f64))
    });
    let trochlea_reversed = !faces(&trochlea, false, &trochlea_frame(columns / 2, rows / 2).1);
    let trochlea_thickness: Vec<f64> = (0..rows)
        .flat_map(|j| (0..columns).map(move |i| (i, j)))
        .map(|(i, j)| humeral_thickness(&trochlea_frame(i, j).2))
        .collect();
    let trochlea_built = finish(
        "cartilage_trochlea",
        humerus,
        &trochlea,
        trochlea_reversed,
        trochlea_thickness,
        matrix,
        format!(
            "on the fitted trochlea ({:.2} mm inside the elbow's cartilage surface), {:.1} mm along the axis and {:.0}° round it: the notch's {:.0}° and its sweep over {:.0} to {:.0}° of flexion, {:.0}° more each way",
            context.trochlea_mm,
            (s_last - s_first) * 1e3,
            (theta_last - theta_first).to_degrees(),
            (pair.notch_angles[1] - pair.notch_angles[0]).to_degrees(),
            spec.sweep.flexion_deg[0],
            spec.sweep.flexion_deg[1],
            spec.sweep.margin_deg
        ),
    )?;
    // The notch: the mate of the humeral layer in the atlas pose, the
    // elbow's clearance off it; level 0 its articular face, the last on the
    // ulna.
    let (n_first, n_last) = (pair.notch_angles[0], pair.notch_angles[1]);
    let notch_columns = ((n_last - n_first) * mean_radius / h).ceil().max(2.0) as usize + 1;
    let notch_theta =
        |i: usize| n_first + (n_last - n_first) * i as f64 / (notch_columns - 1) as f64;
    let notch_frame = |i: usize, j: usize| {
        let (s, theta) = (s_at(j), notch_theta(i));
        let (r, slope, _) = bone.at(s);
        let outward = zero * theta.cos() + side * theta.sin();
        let normal = (outward - axis * slope) / (1.0 + slope * slope).sqrt();
        (point + axis * s + outward * r, normal, outward, theta)
    };
    // The coronoid end of the notch is the one further in front.
    let front_end_is_first = {
        let at = |theta: f64| (zero * theta.cos() + side * theta.sin()).dot(&anterior);
        at(n_first) > at(n_last)
    };
    let notch_thickness = |theta: f64| {
        let t = (theta - n_first) / (n_last - n_first);
        let from_coronoid = if front_end_is_first { t } else { 1.0 - t };
        coronoid + (olecranon - coronoid) * from_coronoid
    };
    let notch = Grid::build(notch_columns, rows, through, |i, j, k| {
        let (on_bone, normal, outward, theta) = notch_frame(i, j);
        let articular = on_bone + normal * (humeral_thickness(&outward) + pair.clearance);
        articular + normal * (notch_thickness(theta) * k as f64 / through as f64)
    });
    let notch_reversed = !faces(
        &notch,
        false,
        &(-notch_frame(notch_columns / 2, rows / 2).1),
    );
    let notch_built = finish(
        "cartilage_notch",
        ulna,
        &notch,
        notch_reversed,
        (0..rows)
            .flat_map(|j| (0..notch_columns).map(move |i| (i, j)))
            .map(|(i, _)| notch_thickness(notch_theta(i)))
            .collect(),
        matrix,
        format!(
            "over the trochlear notch's {:.0}° in the atlas pose, its articular face {:.3} mm off the trochlea's",
            (n_last - n_first).to_degrees(),
            pair.clearance * 1e3
        ),
    )?;

    // ---- The capitellum and the dish of the radial head.
    let pair = &definition.humeroradial;
    let centre = vector(&pair.centre);
    let bone_radius = pair.radius - context.capitellum_mm * MM;
    let pole = vector(&pair.dish_pole).normalize();
    let helper = if pole.x.abs() < 0.9 {
        Vector3::x()
    } else {
        Vector3::y()
    };
    let first = pole.cross(&helper).normalize();
    let second = pole.cross(&first);
    // Longitude about the trochlea's axis from its zero direction, latitude
    // towards the axis.
    let longitude_latitude = |d: &Vector3<f64>| {
        let latitude = d.dot(&axis).clamp(-1.0, 1.0).asin();
        (angle_about(d, &axis, &zero), latitude)
    };
    let (mut lon_low, mut lon_high) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut lat_low, mut lat_high) = (f64::INFINITY, f64::NEG_INFINITY);
    let (pole_longitude, _) = longitude_latitude(&pole);
    // The grid's rows run up to this latitude either way (chosen).
    let limit = 60.0_f64.to_radians();
    for step in 0..72 {
        let azimuth = 2.0 * PI * step as f64 / 72.0;
        for fraction in [0.0, 0.5, 1.0] {
            let polar = pair.dish_half_angle * fraction;
            let direction =
                pole * polar.cos() + (first * azimuth.cos() + second * azimuth.sin()) * polar.sin();
            for &turn in &turns {
                let carried = rotation_about(&joint_axis, turn) * direction;
                let (mut lon, lat) = longitude_latitude(&carried);
                // Near the axis the longitude is not defined; the dish's rim
                // beyond the stated latitude is left without a face to press.
                if lat.abs() > limit {
                    continue;
                }
                let near = pole_longitude + turn;
                while lon - near > PI {
                    lon -= 2.0 * PI;
                }
                while lon - near < -PI {
                    lon += 2.0 * PI;
                }
                lon_low = lon_low.min(lon);
                lon_high = lon_high.max(lon);
                lat_low = lat_low.min(lat);
                lat_high = lat_high.max(lat);
            }
        }
    }
    let (lon_first, lon_last) = (lon_low - margin, lon_high + margin);
    let (lat_first, lat_last) = (
        (lat_low - margin).max(-limit),
        (lat_high + margin).min(limit),
    );
    if lon_last - lon_first >= 2.0 * PI {
        return Err(BuildError::Spec(format!(
            "the capitellum's layer would wrap all the way round ({:.0} to {:.0}°)",
            lon_first.to_degrees(),
            lon_last.to_degrees()
        )));
    }
    let cap_rows = ((lat_last - lat_first) * pair.radius / h).ceil().max(2.0) as usize + 1;
    // The widest row sets the spacing round.
    let equator = if lat_first <= 0.0 && lat_last >= 0.0 {
        0.0
    } else {
        lat_first.abs().min(lat_last.abs())
    };
    let cap_columns = ((lon_last - lon_first) * pair.radius * equator.cos() / h)
        .ceil()
        .max(2.0) as usize
        + 1;
    let capitellum_direction = |i: usize, j: usize| {
        let lon = lon_first + (lon_last - lon_first) * i as f64 / (cap_columns - 1) as f64;
        let lat = lat_first + (lat_last - lat_first) * j as f64 / (cap_rows - 1) as f64;
        (zero * lon.cos() + side * lon.sin()) * lat.cos() + axis * lat.sin()
    };
    let capitellum_thickness =
        |d: &Vector3<f64>| zone_thickness(&capitellum_zones, d, &axis, &anterior, &distal);
    let capitellum = Grid::build(cap_columns, cap_rows, through, |i, j, k| {
        let d = capitellum_direction(i, j);
        centre + d * (bone_radius + capitellum_thickness(&d) * (1.0 - k as f64 / through as f64))
    });
    let capitellum_reversed = !faces(
        &capitellum,
        false,
        &capitellum_direction(cap_columns / 2, cap_rows / 2),
    );
    let capitellum_built = finish(
        "cartilage_capitellum",
        humerus,
        &capitellum,
        capitellum_reversed,
        (0..cap_rows)
            .flat_map(|j| (0..cap_columns).map(move |i| (i, j)))
            .map(|(i, j)| capitellum_thickness(&capitellum_direction(i, j)))
            .collect(),
        matrix,
        format!(
            "on the fitted capitellum ({:.2} mm inside the elbow's cartilage ball), {:.0}° of longitude about the trochlea's axis and {:.0} to {:.0}° of latitude: the dish's sweep over the arc, {:.0}° more each way",
            context.capitellum_mm,
            (lon_last - lon_first).to_degrees(),
            lat_first.to_degrees(),
            lat_last.to_degrees(),
            spec.sweep.margin_deg
        ),
    )?;
    // The dish: a square grid mapped onto the cap within the dish's half
    // angle of its pole; level 0 its articular face, the mate of the
    // capitellum's articular face in the atlas pose (the elbow's clearance
    // off it), the last level on the radius.
    let across = ((2.0 * pair.dish_half_angle * pair.radius / h)
        .ceil()
        .max(2.0) as usize)
        + 1;
    let dish_point = |i: usize, j: usize| {
        let u = -1.0 + 2.0 * i as f64 / (across - 1) as f64;
        let v = -1.0 + 2.0 * j as f64 / (across - 1) as f64;
        let (x, y) = (
            u * (1.0 - 0.5 * v * v).sqrt(),
            v * (1.0 - 0.5 * u * u).sqrt(),
        );
        let rho = (x * x + y * y).sqrt().min(1.0);
        let polar = rho * pair.dish_half_angle;
        let azimuth = y.atan2(x);
        let d = pole * polar.cos() + (first * azimuth.cos() + second * azimuth.sin()) * polar.sin();
        (d, rho)
    };
    let dish_thickness = |rho: f64| interpolate(&dish, rho);
    let dish_grid = Grid::build(across, across, through, |i, j, k| {
        let (d, rho) = dish_point(i, j);
        let articular =
            pair.radius + capitellum_thickness(&d) - context.capitellum_mm * MM + pair.clearance;
        centre + d * (articular + dish_thickness(rho) * k as f64 / through as f64)
    });
    let dish_reversed = !faces(&dish_grid, false, &(-pole));
    let dish_built = finish(
        "cartilage_dish",
        radius,
        &dish_grid,
        dish_reversed,
        (0..across)
            .flat_map(|j| (0..across).map(move |i| (i, j)))
            .map(|(i, j)| dish_thickness(dish_point(i, j).1))
            .collect(),
        matrix,
        format!(
            "over the dish of the radial head, {:.1}° about its pole, its articular face {:.3} mm off the capitellum's in the atlas pose",
            pair.dish_half_angle.to_degrees(),
            pair.clearance * 1e3
        ),
    )?;

    let built = [trochlea_built, notch_built, capitellum_built, dish_built];
    let contacts = vec![
        LayerContactDefinition {
            name: "humeroulnar".into(),
            slave: "cartilage_notch".into(),
            master: "cartilage_trochlea".into(),
            stiffness: spec.contact.stiffness_pa_per_m,
            reach: round(spec.contact.reach_mm * MM),
        },
        LayerContactDefinition {
            name: "humeroradial".into(),
            slave: "cartilage_dish".into(),
            master: "cartilage_capitellum".into(),
            stiffness: spec.contact.stiffness_pa_per_m,
            reach: round(spec.contact.reach_mm * MM),
        },
    ];
    let provenance = vec![
        Provenance {
            of: "material".into(),
            kind: "measured".into(),
            source: spec.material.source.clone(),
            note: spec.material.note.clone(),
        },
        Provenance {
            of: "humeral thickness".into(),
            kind: "measured".into(),
            source: spec.thickness.humeral.source.clone(),
            note: spec.thickness.humeral.note.clone(),
        },
        Provenance {
            of: "forearm thickness".into(),
            kind: "measured".into(),
            source: spec.thickness.forearm.source.clone(),
            note: spec.thickness.forearm.note.clone(),
        },
        Provenance {
            of: "mesh".into(),
            kind: "chosen".into(),
            source: String::new(),
            note: spec.mesh.note.clone(),
        },
        Provenance {
            of: "contact".into(),
            kind: "chosen".into(),
            source: String::new(),
            note: spec.contact.note.clone(),
        },
        Provenance {
            of: "extent".into(),
            kind: "constructed".into(),
            source: String::new(),
            note: spec.sweep.note.clone(),
        },
    ];
    let mut report = String::from(
        "# Cartilage layers build report\n\nWritten by `cargo run -p arm_builder`. Do not edit. See `ligament-solid-report.md` (round 3) for what the layers do.\n\n## Layers\n\n",
    );
    for item in &built {
        let _ = writeln!(report, "- {}", item.line);
    }
    let bricks: usize = built.iter().map(|item| item.layer.elements.len()).sum();
    let nodes: usize = built.iter().map(|item| item.layer.nodes.len()).sum();
    let free: usize = built
        .iter()
        .map(|item| item.layer.nodes.len() - item.layer.bound.len())
        .sum();
    let _ = writeln!(
        report,
        "- In all {bricks} bricks and {nodes} nodes, {free} of them free (the deep faces are bonded to the bones); articular faces {:.0} mm² on the humerus and {:.0} mm² on the forearm, volume {:.0} mm³.",
        (built[0].area + built[2].area) * 1e6,
        (built[1].area + built[3].area) * 1e6,
        built.iter().map(|item| item.volume).sum::<f64>() * 1e9
    );
    let _ = writeln!(
        report,
        "- Material: neo-Hookean, shear modulus {:.3} MPa and bulk modulus {:.2} MPa, the small-strain moduli of E {} MPa and ν {} (confined modulus {:.2} MPa, our arithmetic).",
        shear * 1e-6,
        bulk * 1e-6,
        spec.material.youngs_modulus_mpa,
        nu,
        e * (1.0 - nu) / ((1.0 + nu) * (1.0 - 2.0 * nu)) * 1e-6
    );
    let _ = writeln!(
        report,
        "- Contacts: the notch's articular face on the trochlea's, the dish's on the capitellum's; penalty {:.1e} Pa/m, points within {} mm paired.",
        spec.contact.stiffness_pa_per_m, spec.contact.reach_mm
    );
    let definition = CartilageLayersDefinition {
        schema: CARTILAGE_SCHEMA,
        name: spec.name.clone(),
        layers: built.into_iter().map(|item| item.layer).collect(),
        contacts,
        provenance,
    };
    let mut json = serde_json::to_string(&definition).map_err(BuildError::Serialize)?;
    json.push('\n');
    emit(&directory.join("cartilage.json"), &json, context.check)?;
    emit(
        &directory.join("cartilage-build-report.md"),
        &report,
        context.check,
    )?;
    if !context.check {
        print!("{report}");
    }
    Ok(())
}
