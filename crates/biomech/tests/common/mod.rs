//! Helpers shared by tests that compare against OpenSim-generated tables.

#![allow(dead_code)] // each test file uses a different subset

use std::collections::HashMap;
use std::error::Error;
use std::path::PathBuf;

use biomech::model::{Model, Muscle, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::muscle::unit::MuscleParameters;
use biomech::path::{MusclePath, PathPoint};
use biomech::spatial::rotation_about;
use nalgebra::{Matrix3, Vector3};
use serde_json::Value;

pub type TestResult = Result<(), Box<dyn Error>>;

/// Path of a file under `reference/opensim/<model>/`.
pub fn fixture(model: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference/opensim")
        .join(model)
        .join(name)
}

/// Rows of a CSV fixture as maps from column name to text.
pub fn rows(model: &str, name: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn Error>> {
    let text = std::fs::read_to_string(fixture(model, name))?;
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().ok_or("empty fixture")?.split(',').collect();
    Ok(lines
        .filter(|line| !line.is_empty())
        .map(|line| {
            header
                .iter()
                .zip(line.split(','))
                .map(|(k, v)| ((*k).to_string(), v.to_string()))
                .collect()
        })
        .collect())
}

pub fn number(row: &HashMap<String, String>, column: &str) -> Result<f64, Box<dyn Error>> {
    Ok(row
        .get(column)
        .ok_or_else(|| format!("no column {column}"))?
        .parse()?)
}

pub fn facts(model: &str) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_str(&std::fs::read_to_string(fixture(
        model,
        "g_model_facts.json",
    ))?)?)
}

fn vector(value: &Value) -> Result<Vector3<f64>, Box<dyn Error>> {
    let list = value.as_array().ok_or("expected a list of three numbers")?;
    let get = |i: usize| {
        list.get(i)
            .and_then(Value::as_f64)
            .ok_or("expected a number")
    };
    Ok(Vector3::new(get(0)?, get(1)?, get(2)?))
}

/// A skeleton built from OpenSim's description of a model, with the link
/// index of every body.
pub struct Skeleton {
    pub multibody: Multibody,
    pub link_of_body: HashMap<String, usize>,
    /// Coordinate names in the order of the multibody's coordinates.
    pub coordinates: Vec<String>,
}

/// The link specifications, the link index of every body and the coordinate names.
pub type Links = (Vec<LinkSpec>, HashMap<String, usize>, Vec<String>);

pub fn link_specs(facts: &Value, locked: &HashMap<String, f64>) -> Result<Links, Box<dyn Error>> {
    let bodies: HashMap<&str, &Value> = facts["bodies"]
        .as_array()
        .ok_or("no bodies")?
        .iter()
        .filter_map(|body| body["name"].as_str().map(|name| (name, body)))
        .collect();
    let mut specs = Vec::new();
    let mut link_of_body = HashMap::new();
    let mut coordinates = Vec::new();
    // Joints are listed parents first in the fixtures.
    for joint in facts["joints"].as_array().ok_or("no joints")? {
        let parent_body = joint["parent_frame"]["base_frame"]
            .as_str()
            .ok_or("parent frame")?;
        let child_body = joint["child_frame"]["base_frame"]
            .as_str()
            .ok_or("child frame")?;
        let origin = vector(&joint["parent_frame"]["translation_in_parent_m"])?;
        let moving: Vec<&Value> = joint["spatial_transform_axes"]
            .as_array()
            .map(|axes| {
                axes.iter()
                    .filter(|axis| {
                        axis["coordinates"]
                            .as_array()
                            .is_some_and(|c| !c.is_empty())
                    })
                    .collect()
            })
            .unwrap_or_default();
        let (joint_kind, rotation) = match moving.as_slice() {
            [] => (Joint::Fixed, Matrix3::identity()),
            [axis] => {
                let direction = vector(&axis["axis"])?.normalize();
                let name = axis["coordinates"][0]
                    .as_str()
                    .ok_or("coordinate name")?
                    .to_string();
                match locked.get(&name) {
                    Some(angle) => (Joint::Fixed, rotation_about(&direction, *angle)),
                    None => {
                        coordinates.push(name);
                        (Joint::Revolute { axis: direction }, Matrix3::identity())
                    }
                }
            }
            _ => return Err("joints with several moving axes are not supported here".into()),
        };
        let body = bodies.get(child_body).ok_or("unknown child body")?;
        let inertia = &body["inertia_about_mass_center_kg_m2"];
        let entry = |key: &str| inertia[key].as_f64().ok_or("inertia entry");
        let (xy, xz, yz) = (entry("xy")?, entry("xz")?, entry("yz")?);
        link_of_body.insert(child_body.to_string(), specs.len());
        specs.push(LinkSpec {
            name: child_body.to_string(),
            parent: link_of_body.get(parent_body).copied(),
            joint: joint_kind,
            rotation_in_parent: rotation,
            origin_in_parent: origin,
            mass: body["mass_kg"].as_f64().ok_or("mass")?,
            com: vector(&body["mass_center_in_body_m"])?,
            inertia_about_com: Matrix3::new(
                entry("xx")?,
                xy,
                xz,
                xy,
                entry("yy")?,
                yz,
                xz,
                yz,
                entry("zz")?,
            ),
        });
    }
    Ok((specs, link_of_body, coordinates))
}

/// Builds the skeleton of a model whose joints are welds or single-axis
/// rotations. Coordinates named in `locked` (radians) are frozen at that angle.
pub fn skeleton(facts: &Value, locked: &HashMap<String, f64>) -> Result<Skeleton, Box<dyn Error>> {
    let (specs, link_of_body, coordinates) = link_specs(facts, locked)?;
    let gravity = vector(&facts["model"]["gravity_m_per_s2"])?;
    Ok(Skeleton {
        multibody: Multibody::new(&specs, gravity)?,
        link_of_body,
        coordinates,
    })
}

/// The muscles of a model whose paths are fixed points only, in file order.
pub fn muscles(facts: &Value, skeleton: &Skeleton) -> Result<Vec<Muscle>, Box<dyn Error>> {
    let mut out = Vec::new();
    for muscle in facts["muscles"].as_array().ok_or("no muscles")? {
        let p = &muscle["parameters"];
        let get = |key: &str| p[key].as_f64().ok_or_else(|| format!("missing {key}"));
        let mut parameters = MuscleParameters::new(
            get("max_isometric_force")?,
            get("optimal_fiber_length")?,
            get("tendon_slack_length")?,
            get("pennation_angle_at_optimal")?,
        );
        parameters.max_contraction_velocity = get("max_contraction_velocity")?;
        parameters.passive_force_length.strain_at_one =
            get("passive_fiber_strain_at_one_norm_force")?;
        parameters.tendon_strain_at_one_norm_force = get("tendon_strain_at_one_norm_force")?;
        let mut points = Vec::new();
        for point in muscle["path_points"].as_array().ok_or("no path points")? {
            let body = point["body"].as_str().ok_or("path point body")?;
            points.push(PathPoint {
                link: *skeleton
                    .link_of_body
                    .get(body)
                    .ok_or("path point on unknown body")?,
                location: vector(&point["properties"]["location"])?,
            });
        }
        out.push(Muscle {
            name: muscle["name"].as_str().ok_or("unnamed muscle")?.to_string(),
            parameters,
            path: MusclePath::new(points)?,
            activation_time: get("activation_time_constant")?,
            deactivation_time: get("deactivation_time_constant")?,
            activation_smoothing: get("activation_dynamics_smoothing")?,
        });
    }
    Ok(out)
}

/// A muscle-driven model built from OpenSim's description.
pub fn model(
    name: &str,
    locked: &HashMap<String, f64>,
    tendon: Tendon,
) -> Result<(Model, Skeleton), Box<dyn Error>> {
    let facts = facts(name)?;
    let skeleton = skeleton(&facts, locked)?;
    let muscles = muscles(&facts, &skeleton)?;
    Ok((
        Model::new(skeleton.multibody.clone(), muscles, tendon),
        skeleton,
    ))
}
