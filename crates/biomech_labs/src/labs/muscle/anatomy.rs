//! A muscle of the anatomy atlas, on its bones, cut across by a plane.
//!
//! The lab shows one idea: a muscle is a volume, and a volume can be cut
//! into a length and a cross-section. A plane slides along the muscle and
//! the area of each cut is measured on the atlas surface; added up along the
//! muscle those areas give its volume. The same volume divided by the
//! length of the fibres gives the physiological cross-sectional area, and
//! that area times a specific tension gives the maximum isometric force.
//!
//! The muscle surfaces are in `crates/biomech_labs/assets/muscles` (see the
//! README one folder up). The atlas gives positions in millimetres with x
//! toward the body's left, y toward its back and z up; the scene is in
//! metres with x forward, y up and z toward the body's right, measured from
//! the centre of the elbow, so `scene = (−y, z, −x) / 1000 − elbow`. Nothing
//! moves, so every surface is an asset placed where the atlas has it.
//!
//! The bones are the surfaces the whole-arm laboratories already carry, and
//! are taken from there so that the laboratories hold one copy of each.
//!
//! Optimal fibre lengths and the two ends of each muscle are read from the
//! arm model (`models/arm/arm.json`), which takes the fibre lengths from
//! Holzbaur, Murray & Delp (2005), Table 1.

use std::fmt::Display;

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::obj::parse_obj;
use biomech::geometry::section::{plane_section, PlaneSection};
use biomech::model::Tendon;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::Arm;
use nalgebra::{Matrix3, Vector3};

use super::stage_arm::centimetre_ruler;
use super::support::{
    dashed_series, label, line, measured_series, model_series, plot_spec, readout, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// The specific tension the arm model gives every muscle, in newtons per
/// square centimetre, read from the model (the tissue definition's
/// constant, which is the line muscles' own since the cleanup pass of
/// 2026-11-19: 58.7, Saul et al. 2015's method refitted to nine strength
/// studies of men).
fn specific_tension() -> Result<(f64, String), LabError> {
    let constant = TissueDefinition::atlas()
        .map_err(|error| LabError::Model(error.to_string()))?
        .constants
        .specific_tension;
    Ok((constant.value * 1e-4, constant.source))
}
/// Registry id of Holzbaur, Murray, Gold & Delp (2007), whose Table 2 gives
/// the muscle volumes measured by magnetic resonance imaging in ten adults.
const HOLZBAUR_2007: &str = "holzbaur2007vol";

/// Number of equal steps along a muscle at which its cut is measured for
/// the plots.
const STATIONS: u32 = 200;
/// Seconds the cut takes to travel the length of the muscle and back while
/// the lab plays.
const PERIOD: f64 = 30.0;
/// The cut drawn beside the arm is this many times life size.
const INSET_SCALE: f64 = 3.0;
/// Width of the ruler under that drawing, in centimetres of the cut itself.
const INSET_RULER_CM: f64 = 6.0;
/// Direction the camera looks from, in degrees about the vertical; the
/// enlarged cut faces this way.
const AZIMUTH: f64 = 25.0;

/// One muscle the lab can cut.
struct Choice {
    /// What the choice control calls it.
    label: &'static str,
    /// Atlas file id of its surface, which is also the asset's name.
    surface: &'static str,
    /// The surface file.
    text: &'static str,
    /// Its name in the arm model, which holds its optimal fibre length and
    /// the two ends of its path.
    model: &'static str,
    /// The whole muscle as the measurements name it.
    whole: &'static str,
    /// Enclosed volume, in cubic centimetres, of each other head of the same
    /// muscle on its own atlas surface (file id and volume). The
    /// measurements are of whole muscles, so these are added to the volume
    /// of the surface shown before the two are compared.
    other_heads: &'static [(&'static str, f64)],
    /// Mean and standard deviation of the whole muscle's volume in ten
    /// adults, in cubic centimetres (Holzbaur et al. 2007, Table 2).
    measured: [f64; 2],
}

const CHOICES: [Choice; 4] = [
    Choice {
        label: "Biceps, long head",
        surface: "FJ1478",
        text: include_str!("../../../assets/muscles/FJ1478.obj"),
        model: "biceps_long",
        whole: "biceps, both heads",
        other_heads: &[("FJ1512", 74.01)],
        measured: [143.7, 68.7],
    },
    Choice {
        label: "Brachialis",
        surface: "FJ1486",
        text: include_str!("../../../assets/muscles/FJ1486.obj"),
        model: "brachialis",
        whole: "brachialis",
        other_heads: &[],
        measured: [143.7, 63.7],
    },
    Choice {
        label: "Brachioradialis",
        surface: "FJ1487",
        text: include_str!("../../../assets/muscles/FJ1487.obj"),
        model: "brachioradialis",
        whole: "brachioradialis",
        other_heads: &[],
        measured: [65.1, 36.0],
    },
    Choice {
        label: "Triceps, long head",
        surface: "FJ1479",
        text: include_str!("../../../assets/muscles/FJ1479.obj"),
        model: "triceps_long",
        whole: "triceps, three heads",
        other_heads: &[("FJ1477", 129.89), ("FJ1480", 64.15)],
        measured: [372.1, 177.3],
    },
];

/// A bone drawn with the muscles: its atlas file id, which is the name of
/// its asset in the whole-arm laboratories, the name shown beside it, and
/// where the name stands in the picture as the camera first sees it (metres
/// to the right of the elbow and metres above it).
struct BoneName {
    surface: &'static str,
    name: &'static str,
    name_at: [f64; 2],
}

const BONES: [BoneName; 4] = [
    BoneName {
        surface: "FJ3384",
        name: "shoulder blade",
        name_at: [-0.02, 0.328],
    },
    BoneName {
        surface: "FJ3368",
        name: "humerus",
        name_at: [-0.078, 0.19],
    },
    BoneName {
        surface: "FJ3391",
        name: "ulna",
        name_at: [-0.065, -0.13],
    },
    BoneName {
        surface: "FJ3349",
        name: "radius",
        name_at: [0.03, -0.272],
    },
];

fn model_error(error: impl Display) -> LabError {
    LabError::Model(error.to_string())
}

fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

/// The direction that is to the right of the picture as the camera first
/// sees it.
fn picture_right() -> Vector3<f64> {
    let azimuth = AZIMUTH.to_radians();
    Vector3::new(azimuth.cos(), 0.0, -azimuth.sin())
}

/// The direction square to a muscle that points most nearly to the right
/// of the picture.
fn beside(along: &Vector3<f64>) -> Vector3<f64> {
    let right = picture_right();
    (right - along * along.dot(&right))
        .try_normalize(1e-9)
        .unwrap_or_else(|| across(along).0)
}

/// Reads a surface file into scene coordinates: atlas millimetres turned
/// into metres with x forward, y up and z to the right, measured from
/// `anchor`. The muscle files give each position once, so the surface is
/// one sheet as it stands.
fn surface(name: &str, text: &str, anchor: &Vector3<f64>) -> Result<TriangleMesh, LabError> {
    let atlas = parse_obj(text)
        .map_err(|error| LabError::Model(format!("the surface {name} is malformed: {error}")))?;
    let to_scene = Matrix3::new(0.0, -1.0, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0) * 1e-3;
    atlas
        .transformed(&to_scene, &(-anchor))
        .map_err(model_error)
}

/// The surface as an asset. Positions are kept to a hundredth of a
/// millimetre, finer than any screen, and a triangle that names one vertex
/// twice, which has no area, is dropped.
fn asset(name: &str, mesh: &TriangleMesh) -> Result<MeshAsset, LabError> {
    let round = |value: f64| (value * 1e5).round() / 1e5;
    let found = MeshAsset {
        name: name.into(),
        vertices: mesh
            .vertices()
            .iter()
            .map(|vertex| [round(vertex.x), round(vertex.y), round(vertex.z)])
            .collect(),
        triangles: mesh
            .triangles()
            .iter()
            .copied()
            .filter(|[a, b, c]| a != b && b != c && c != a)
            .collect(),
    };
    found.validate().map_err(model_error)?;
    Ok(found)
}

/// A point on the long axis of a surface and the axis's direction: the
/// direction along which the surface is most spread out, found from the
/// centres of its triangles weighted by their areas.
fn long_axis(mesh: &TriangleMesh) -> Result<(Vector3<f64>, Vector3<f64>), LabError> {
    let patches: Vec<(f64, Vector3<f64>)> = mesh
        .triangles()
        .iter()
        .filter_map(|triangle| {
            let [a, b, c] = triangle.map(|index| mesh.vertices().get(index as usize).copied());
            let (a, b, c) = (a?, b?, c?);
            Some((0.5 * (b - a).cross(&(c - a)).norm(), (a + b + c) / 3.0))
        })
        .collect();
    let area: f64 = patches.iter().map(|(area, _)| area).sum();
    if area <= 0.0 {
        return Err(LabError::Model("a muscle surface has no area".into()));
    }
    let centre = patches
        .iter()
        .fold(Vector3::zeros(), |sum, (area, at)| sum + at * *area)
        / area;
    let spread = patches.iter().fold(Matrix3::zeros(), |sum, (area, at)| {
        let from_centre = at - centre;
        sum + from_centre * from_centre.transpose() * *area
    });
    // Multiplying a direction by the spread matrix turns it towards the
    // direction of greatest spread, and a muscle is so much longer than it
    // is wide that a few dozen turns settle it to the last digit.
    let mut along = Vector3::new(1.0, 1.0, 1.0);
    for _ in 0..60 {
        along = (spread * along)
            .try_normalize(0.0)
            .ok_or_else(|| LabError::Model("a muscle surface has no long axis".into()))?;
    }
    Ok((centre, along))
}

/// One muscle, measured once when the lab is made.
struct Muscle {
    choice: &'static Choice,
    /// The surface in scene coordinates.
    mesh: TriangleMesh,
    /// The same surface as the asset the scene places.
    asset: MeshAsset,
    /// The point of the long axis at the muscle's origin end.
    start: Vector3<f64>,
    /// Unit vector along the muscle, from its origin end to its insertion end.
    along: Vector3<f64>,
    /// Length of the surface along that direction, in metres.
    length: f64,
    /// Volume enclosed by the surface, in cubic centimetres.
    volume: f64,
    /// Area of the cut at each station, in square centimetres.
    areas: Vec<f64>,
    /// Volume between the origin end and each station, in cubic
    /// centimetres: the areas added up by the trapezium rule.
    filled: Vec<f64>,
    /// Optimal fibre length in the arm model, in centimetres.
    fibre_length: f64,
    /// The two ends of the muscle's path in the arm model.
    origin: Vector3<f64>,
    insertion: Vector3<f64>,
    /// How far to the right of the long axis, square to the muscle, a ruler
    /// must stand to clear the muscle and every bone alongside it.
    ruler_gap: f64,
}

impl Muscle {
    fn measure(
        choice: &'static Choice,
        arm: &Arm,
        anchor: &Vector3<f64>,
    ) -> Result<Self, LabError> {
        let mesh = surface(choice.surface, choice.text, anchor)?;
        let definition = arm
            .definition
            .muscles
            .iter()
            .find(|muscle| muscle.name == choice.model)
            .ok_or_else(|| {
                LabError::Model(format!("the arm model has no muscle `{}`", choice.model))
            })?;
        let end = |found: Option<&biomech_arm::definition::PointDefinition>| {
            found
                .map(|point| Vector3::from(point.at) - anchor)
                .ok_or_else(|| {
                    LabError::Model(format!("the muscle `{}` has no path", choice.model))
                })
        };
        let origin = end(definition.points.first())?;
        let insertion = end(definition.points.last())?;

        let (centre, mut along) = long_axis(&mesh)?;
        if along.dot(&(insertion - origin)) < 0.0 {
            along = -along;
        }
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for vertex in mesh.vertices() {
            let height = along.dot(&(vertex - centre));
            low = low.min(height);
            high = high.max(height);
        }
        let length = high - low;
        if length.is_nan() || length <= 0.0 {
            return Err(LabError::Model(format!(
                "the surface {} has no length",
                choice.surface
            )));
        }
        let start = centre + along * low;
        let volume = 1e6 * mesh.signed_volume();
        if volume.is_nan() || volume <= 0.0 {
            return Err(LabError::Model(format!(
                "the surface {} encloses no volume",
                choice.surface
            )));
        }

        let mut muscle = Self {
            choice,
            asset: asset(choice.surface, &mesh)?,
            mesh,
            start,
            along,
            length,
            volume,
            areas: Vec::new(),
            filled: Vec::new(),
            fibre_length: 100.0 * definition.optimal_fibre_length,
            origin,
            insertion,
            ruler_gap: 0.0,
        };
        let step = 100.0 * length / f64::from(STATIONS);
        let mut filled = 0.0;
        let mut before = 0.0;
        for station in 0..=STATIONS {
            let at = length * f64::from(station) / f64::from(STATIONS);
            let area = 1e4 * muscle.cut(at)?.signed_area.max(0.0);
            if station > 0 {
                filled += 0.5 * (before + area) * step;
            }
            muscle.areas.push(area);
            muscle.filled.push(filled);
            before = area;
        }
        Ok(muscle)
    }

    /// The cut `distance` metres from the origin end, square to the muscle.
    fn cut(&self, distance: f64) -> Result<PlaneSection, LabError> {
        plane_section(
            &self.mesh,
            &(self.start + self.along * distance),
            &self.along,
        )
        .map_err(model_error)
    }

    /// Centimetres from the origin end at a station.
    fn station_cm(&self, station: usize) -> f64 {
        100.0 * self.length * station as f64 / f64::from(STATIONS)
    }

    /// Volume between the origin end and a cut of `area` square centimetres
    /// `distance` metres along, in cubic centimetres.
    fn filled_to(&self, distance: f64, area: f64) -> f64 {
        let stations = f64::from(STATIONS);
        let station = ((distance / self.length) * stations)
            .floor()
            .clamp(0.0, stations) as usize;
        let (Some(filled), Some(before)) = (self.filled.get(station), self.areas.get(station))
        else {
            return self.volume;
        };
        filled + 0.5 * (before + area) * (100.0 * distance - self.station_cm(station))
    }

    /// The largest area of any cut, in square centimetres.
    fn largest_cut(&self) -> f64 {
        self.areas.iter().copied().fold(0.0, f64::max)
    }

    /// Volume of the whole muscle in the atlas, in cubic centimetres: this
    /// surface and the muscle's other heads.
    fn whole_volume(&self) -> f64 {
        self.volume
            + self
                .choice
                .other_heads
                .iter()
                .map(|(_, volume)| volume)
                .sum::<f64>()
    }
}

/// A bone as an asset, with where the asset's own origin is in the scene
/// and where the bone's name is written.
struct Bone {
    asset: MeshAsset,
    at: Vector3<f64>,
    name: &'static str,
    name_at: Vector3<f64>,
}

pub(crate) struct MuscleCrossSectionLab {
    panel: Panel,
    time: f64,
    muscles: Vec<Muscle>,
    bones: Vec<Bone>,
    /// The model's specific tension, N/cm², and its source's registry id.
    specific_tension: (f64, String),
}

impl MuscleCrossSectionLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = Arm::atlas(Tendon::Rigid).map_err(model_error)?;
        let anchor = arm
            .definition
            .landmarks
            .iter()
            .find(|mark| mark.name == "elbow_centre")
            .map(|mark| Vector3::from(mark.at))
            .ok_or_else(|| {
                LabError::Model("the arm model has no landmark `elbow_centre`".into())
            })?;

        let mut muscles = CHOICES
            .iter()
            .map(|choice| Muscle::measure(choice, &arm, &anchor))
            .collect::<Result<Vec<_>, _>>()?;
        // The whole-arm laboratories give each bone in the frame of the body
        // that carries it, whose origin is that body's joint centre.
        let carried = crate::create("whole-arm")?.assets();
        let mut bones = Vec::new();
        for bone in &BONES {
            let missing =
                || LabError::Model(format!("the arm model draws no surface {}", bone.surface));
            let asset = carried
                .iter()
                .find(|asset| asset.name == bone.surface)
                .cloned()
                .ok_or_else(missing)?;
            let joint_centre = arm
                .definition
                .bodies
                .iter()
                .find(|body| body.meshes.iter().any(|mesh| mesh == bone.surface))
                .map(|body| Vector3::from(body.joint_centre))
                .ok_or_else(missing)?;
            let [to_right, up] = bone.name_at;
            bones.push(Bone {
                asset,
                at: joint_centre - anchor,
                name: bone.name,
                name_at: picture_right() * to_right + Vector3::y() * up,
            });
        }
        // The ruler of each muscle stands to the right of everything that
        // lies alongside the muscle, so that it crosses no surface.
        for muscle in &mut muscles {
            let beside = beside(&muscle.along);
            let reach = bones
                .iter()
                .flat_map(|bone| {
                    let at = bone.at;
                    bone.asset
                        .vertices
                        .iter()
                        .map(move |vertex| Vector3::from(*vertex) + at)
                })
                .chain(muscle.mesh.vertices().iter().copied())
                .map(|vertex| vertex - muscle.start)
                .filter(|offset| (0.0..=muscle.length).contains(&muscle.along.dot(offset)))
                .map(|offset| beside.dot(&offset))
                .fold(0.0, f64::max);
            muscle.ruler_gap = reach + 0.02;
        }

        let labels: Vec<&str> = CHOICES.iter().map(|choice| choice.label).collect();
        let panel = Panel::new()
            .choice("muscle", "Muscle", &labels, 0)
            .range(
                "cut",
                "Where the cut is, from the muscle's origin end",
                "% of its length",
                (0.0, 100.0, 0.5),
                50.0,
                true,
            )
            .range(
                "fibre",
                "Fibre length, as a share of the published value",
                "%",
                (50.0, 150.0, 1.0),
                100.0,
                false,
            );
        Ok(Self {
            panel,
            time: 0.0,
            muscles,
            bones,
            specific_tension: specific_tension()?,
        })
    }

    fn muscle(&self) -> Option<&Muscle> {
        self.muscles.get(self.panel.get("muscle") as usize)
    }

    /// Where the cut is, as a share of the muscle's length. While the lab
    /// plays the cut travels to the insertion end, back to the origin end,
    /// and round again.
    fn cut_share(&self) -> f64 {
        let set = self.panel.get("cut") / 100.0;
        let travelled = (set + 2.0 * self.time / PERIOD).rem_euclid(2.0);
        if travelled <= 1.0 {
            travelled
        } else {
            2.0 - travelled
        }
    }

    /// Fibre length in centimetres: the published value times the slider.
    fn fibre_length(&self, muscle: &Muscle) -> f64 {
        muscle.fibre_length * self.panel.get("fibre") / 100.0
    }
}

/// Triangles that cover a polygon whose corners are given counter-clockwise,
/// found by cutting off one corner at a time ("ear clipping"). The polygon
/// may be dented but must not cross itself.
fn triangulate(corners: &[[f64; 2]]) -> Vec<[u32; 3]> {
    let turn = |a: usize, b: usize, c: usize| -> Option<f64> {
        let (a, b, c) = (corners.get(a)?, corners.get(b)?, corners.get(c)?);
        let [ax, ay] = *a;
        let [bx, by] = *b;
        let [cx, cy] = *c;
        Some((bx - ax) * (cy - ay) - (by - ay) * (cx - ax))
    };
    let size = corners
        .iter()
        .flatten()
        .fold(0.0_f64, |size, value| size.max(value.abs()));
    let flat = 1e-12 * size * size;
    let mut left: Vec<usize> = (0..corners.len()).collect();
    let mut triangles = Vec::new();
    while left.len() > 3 {
        let count = left.len();
        let mut removed = None;
        for at in 0..count {
            let neighbours = (
                left.get((at + count - 1) % count),
                left.get(at),
                left.get((at + 1) % count),
            );
            let (Some(&a), Some(&b), Some(&c)) = neighbours else {
                continue;
            };
            let Some(bend) = turn(a, b, c) else { continue };
            if bend.abs() <= flat {
                // A corner on a straight side: drop it, it covers nothing.
                removed = Some(at);
                break;
            }
            if bend < 0.0 {
                continue;
            }
            // An ear holds no other corner of the polygon, inside it or on
            // its rim: a dent that just touches the ear's third side would
            // otherwise be covered over.
            let holds_another = left.iter().any(|&other| {
                other != a
                    && other != b
                    && other != c
                    && [(a, b), (b, c), (c, a)]
                        .iter()
                        .all(|&(from, to)| turn(from, to, other).is_some_and(|side| side >= -flat))
            });
            if !holds_another {
                triangles.push([a as u32, b as u32, c as u32]);
                removed = Some(at);
                break;
            }
        }
        match removed {
            Some(at) => {
                left.remove(at);
            }
            // No corner can be cut off: the outline crosses itself. What is
            // left is closed with a fan, below.
            None => break,
        }
    }
    if let Some((&first, rest)) = left.split_first() {
        for pair in rest.windows(2) {
            if let [b, c] = *pair {
                triangles.push([first as u32, b as u32, c as u32]);
            }
        }
    }
    triangles
}

/// Directions across a cut: `front` points to the front of the arm as
/// nearly as a direction square to the muscle can, and `side` completes the
/// pair so that, seen from the muscle's origin end, `front` is to the right
/// and `side` is up.
fn across(along: &Vector3<f64>) -> (Vector3<f64>, Vector3<f64>) {
    let forward = Vector3::x();
    let front = (forward - along * along.dot(&forward))
        .try_normalize(1e-9)
        .unwrap_or_else(|| along.cross(&Vector3::y()).normalize());
    (front, front.cross(along))
}

impl MuscleCrossSectionLab {
    /// The band round the muscle where the plane cuts it.
    fn band(section: &PlaneSection, along: &Vector3<f64>) -> Option<Item> {
        // Half the band's width, and how far it stands off the surface.
        let (half, proud) = (0.003, 0.0012);
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for outline in &section.outlines {
            let count = outline.len();
            if count < 3 {
                continue;
            }
            let first = vertices.len() as u32;
            for (index, at) in outline.iter().enumerate() {
                let before = outline.get((index + count - 1) % count)?;
                let after = outline.get((index + 1) % count)?;
                // Outward is to the right of the direction of travel.
                let outward = (after - before)
                    .cross(along)
                    .try_normalize(1e-12)
                    .unwrap_or_else(Vector3::zeros);
                let on_surface = at + outward * proud;
                vertices.push(point(&(on_surface - along * half)));
                vertices.push(point(&(on_surface + along * half)));
                let here = first + 2 * index as u32;
                let next = first + 2 * ((index + 1) % count) as u32;
                triangles.push([here, next, next + 1]);
                triangles.push([here, next + 1, here + 1]);
            }
        }
        (!triangles.is_empty()).then_some(Item::Mesh {
            vertices,
            triangles,
            role: Role::Accent,
        })
    }

    /// The cut seen from the muscle's origin end, enlarged and turned to
    /// face the camera, with its centre at `centre`.
    fn enlarged(
        section: &PlaneSection,
        along: &Vector3<f64>,
        centre: &Vector3<f64>,
        right: &Vector3<f64>,
    ) -> Option<Item> {
        let middle = section.centroid?;
        let (front, side) = across(along);
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for outline in &section.outlines {
            // Seen from the origin end the outline runs clockwise, so it is
            // taken backwards.
            let flat: Vec<[f64; 2]> = outline
                .iter()
                .rev()
                .map(|at| {
                    let from_middle = at - middle;
                    [from_middle.dot(&front), from_middle.dot(&side)]
                })
                .collect();
            let first = vertices.len() as u32;
            vertices.extend(flat.iter().map(|[across, up]| {
                point(
                    &(centre + right * (INSET_SCALE * across) + Vector3::y() * (INSET_SCALE * up)),
                )
            }));
            triangles.extend(
                triangulate(&flat)
                    .into_iter()
                    .map(|corners| corners.map(|corner| first + corner)),
            );
        }
        (!triangles.is_empty()).then_some(Item::Mesh {
            vertices,
            triangles,
            role: Role::Accent,
        })
    }

    fn scene(&self, muscle: &Muscle, distance: f64, section: Option<&PlaneSection>) -> Vec<Item> {
        let right = picture_right();
        let placed = |name: &str, at: &Vector3<f64>, role: Role| Item::Asset {
            name: name.into(),
            origin: point(at),
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 1.0,
            role,
        };
        let mut scene: Vec<Item> = Vec::new();
        for bone in &self.bones {
            scene.push(placed(&bone.asset.name, &bone.at, Role::Bone));
            scene.push(label(point(&bone.name_at), bone.name));
        }
        scene.push(placed(
            muscle.choice.surface,
            &Vector3::zeros(),
            Role::Muscle,
        ));

        let along = muscle.along;
        let (front, side) = across(&along);
        let beside = beside(&along);
        // Half the width of the muscle where it is widest, as a disc of the
        // same area would have it.
        let half_width = (1e-4 * muscle.largest_cut() / std::f64::consts::PI).sqrt();
        let on_axis = muscle.start + along * distance;
        let cut_centre = section
            .and_then(|section| section.centroid)
            .unwrap_or(on_axis);

        // The cutting plane, as a thin plate through the muscle.
        let plate = 1.5 * half_width + 0.012;
        scene.push(Item::Box {
            center: point(&cut_centre),
            half_extents: [plate, plate, 0.0004],
            axes: [point(&front), point(&side), point(&along)],
            role: Role::Reference,
        });
        if let Some(band) = section.and_then(|section| Self::band(section, &along)) {
            scene.push(band);
        }

        // A ruler along the muscle, zero at its origin end.
        let ruler_from = muscle.start + beside * muscle.ruler_gap;
        let ticks = (100.0 * muscle.length).floor() as u32;
        scene.extend(centimetre_ruler(ruler_from, along, beside, ticks, 5));
        for (end, name) in [(&muscle.origin, "origin"), (&muscle.insertion, "insertion")] {
            scene.push(Item::Sphere {
                center: point(end),
                radius: 0.004,
                role: Role::Tendon,
            });
            scene.push(label(point(&(end - beside * 0.045)), name));
        }

        // The cut itself, enlarged, beside the arm, under the muscle's name
        // and volume. A line runs from the cut square across to the ruler,
        // where it marks the cut's distance, and on to the enlarged drawing.
        let inset = Vector3::new(0.0, 0.04, 0.0) + right * 0.3;
        let reach = 0.01 * INSET_SCALE * 0.5 * INSET_RULER_CM;
        let area = section.map_or(0.0, |section| 1e4 * section.signed_area.max(0.0));
        let on_ruler = on_axis + beside * (muscle.ruler_gap + 0.012);
        let mut pointer = vec![point(&cut_centre), point(&on_ruler)];
        if let Some(face) =
            section.and_then(|section| Self::enlarged(section, &along, &inset, &right))
        {
            scene.push(face);
            pointer.push(point(&(inset - right * reach)));
        }
        scene.push(line(pointer, Role::Guide));
        let below = inset - Vector3::y() * (reach + 0.02);
        scene.push(Item::Ruler {
            from: point(&(below - right * reach)),
            to: point(&(below + right * reach)),
            ticks: INSET_RULER_CM as u32,
            major: 3,
            value_from: 0.0,
            value_to: INSET_RULER_CM,
            unit: "cm".into(),
        });
        scene.push(label(
            point(&(inset + Vector3::y() * (reach + 0.07))),
            format!("{}: {:.1} cm³", muscle.choice.label, muscle.volume),
        ));
        scene.push(label(
            point(&(inset + Vector3::y() * (reach + 0.03))),
            format!("cut at {:.1} cm: {area:.2} cm²", 100.0 * distance),
        ));
        scene.push(label(
            point(&(below - Vector3::y() * 0.045)),
            format!("drawn {INSET_SCALE:.0}× life size"),
        ));
        scene.push(label(
            point(&(below - Vector3::y() * 0.075)),
            "front of arm to the right",
        ));
        scene
    }
}

impl Lab for MuscleCrossSectionLab {
    fn describe(&self) -> Description {
        Description {
            name: "muscle-cross-section".into(),
            title: "A muscle cut across".into(),
            summary: "One muscle of the anatomy atlas on the bones of the same arm, cut by a \
                      plane square to its length. The areas of the cuts, added up along the \
                      muscle, give its volume; the volume divided by a fibre length gives the \
                      physiological cross-sectional area, and that area times one specific \
                      tension gives the maximum isometric force. The atlas draws each tendon as \
                      part of its muscle and shows no fibres, so the volume includes tendon, \
                      the fibre length is a published value, and the direction of the fibres \
                      is left out. Three of the four surfaces are simplified to 500 \
                      triangles each, with their volumes kept."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "area",
                    "Area of the cut along the muscle",
                    "distance from the origin end (cm)",
                    "area (cm²)",
                ),
                plot_spec(
                    "volume",
                    "Volume counted from the origin end",
                    "distance from the origin end (cm)",
                    "volume (cm³)",
                ),
            ],
            sources: vec![
                source(
                    "bodyparts3d-2009",
                    "The surfaces of the muscles and bones: one man's anatomy.",
                ),
                source(
                    "holzbaur2005",
                    "Optimal fibre length of each muscle (Table 1), as the arm model uses it.",
                ),
                source(
                    &self.specific_tension.1,
                    &format!(
                        "The arm model's specific tension, {:.1} N/cm²: the method of fitting it \
                         to the strength of five young men, refitted to the men of nine \
                         strength studies.",
                        self.specific_tension.0
                    ),
                ),
                source(
                    HOLZBAUR_2007,
                    "Muscle volumes measured by magnetic resonance imaging in ten adults (Table 2).",
                ),
                source(
                    "lieber2000",
                    "Physiological cross-sectional area as volume divided by fibre length, and why it is not the area of a slice.",
                ),
            ],
            camera: Camera {
                target: [0.1, 0.03, -0.047],
                extent: [0.62, 0.66],
                azimuth: AZIMUTH,
                elevation: 4.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        let bones = self.bones.iter().map(|bone| &bone.asset);
        let muscles = self.muscles.iter().map(|muscle| &muscle.asset);
        bones.chain(muscles).cloned().collect()
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.time = 0.0;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds;
        Ok(())
    }

    fn frame(&self) -> Frame {
        let Some(muscle) = self.muscle() else {
            return Frame {
                time: self.time,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "No such muscle.".into(),
            };
        };
        let distance = muscle.length * self.cut_share();
        let (section, notice) = match muscle.cut(distance) {
            Ok(section) => (Some(section), String::new()),
            Err(error) => (None, format!("The cut could not be measured: {error}.")),
        };
        let area = section
            .as_ref()
            .map_or(0.0, |section| 1e4 * section.signed_area.max(0.0));
        let fibre_length = self.fibre_length(muscle);
        let cross_section = muscle.volume / fibre_length;
        let [mean, deviation] = muscle.choice.measured;
        let length_cm = 100.0 * muscle.length;
        let distance_cm = 100.0 * distance;

        let along_muscle = |values: &[f64]| -> Vec<[f64; 2]> {
            values
                .iter()
                .enumerate()
                .map(|(station, value)| [muscle.station_cm(station), *value])
                .collect()
        };
        // The same volume as a block one fibre long, standing in the middle
        // of the muscle: its height is the physiological cross-section.
        let block_from = 0.5 * (length_cm - fibre_length);
        let block = vec![
            [block_from, 0.0],
            [block_from, cross_section],
            [block_from + fibre_length, cross_section],
            [block_from + fibre_length, 0.0],
        ];
        let mut volume_series = vec![
            model_series(
                "Volume from the origin end to the cut",
                along_muscle(&muscle.filled),
            ),
            measured_series(
                &format!("Measured in ten adults, {}: mean", muscle.choice.whole),
                vec![[length_cm, mean]],
                HOLZBAUR_2007,
            ),
            measured_series(
                "Measured: mean − 1 SD and + 1 SD",
                vec![[length_cm, mean - deviation], [length_cm, mean + deviation]],
                HOLZBAUR_2007,
            ),
        ];
        if !muscle.choice.other_heads.is_empty() {
            volume_series.push(dashed_series(
                &format!("Atlas, {}", muscle.choice.whole),
                vec![
                    [0.75 * length_cm, muscle.whole_volume()],
                    [length_cm, muscle.whole_volume()],
                ],
                None,
            ));
        }

        Frame {
            time: self.time,
            readouts: vec![
                readout("Volume inside the surface", muscle.volume, "cm³"),
                readout("Length of the surface", length_cm, "cm"),
                readout("Cut: distance from the origin end", distance_cm, "cm"),
                readout("Cut: area", area, "cm²"),
                readout("Largest area of any cut", muscle.largest_cut(), "cm²"),
                readout("Optimal fibre length", fibre_length, "cm"),
                readout("Physiological cross-sectional area", cross_section, "cm²"),
                readout("Specific tension", self.specific_tension.0, "N/cm²"),
                readout(
                    "Maximum isometric force",
                    self.specific_tension.0 * cross_section,
                    "N",
                ),
                readout("Whole muscle in the atlas", muscle.whole_volume(), "cm³"),
                readout("Whole muscle measured: mean", mean, "cm³"),
                readout("Whole muscle measured: SD", deviation, "cm³"),
            ],
            scene: self.scene(muscle, distance, section.as_ref()),
            plots: vec![
                PlotData {
                    name: "area".into(),
                    series: vec![
                        model_series(
                            "Area of the cut (anatomical cross-section)",
                            along_muscle(&muscle.areas),
                        ),
                        dashed_series(
                            "The same volume as a block one fibre long: its height is the physiological cross-section",
                            block,
                            None,
                        ),
                    ],
                    cursor: Some([distance_cm, area]),
                },
                PlotData {
                    name: "volume".into(),
                    series: volume_series,
                    cursor: Some([distance_cm, muscle.filled_to(distance, area)]),
                },
            ],
            notice,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(corners: &[[f64; 2]], triangles: &[[u32; 3]]) -> f64 {
        triangles
            .iter()
            .filter_map(|triangle| {
                let [a, b, c] = triangle.map(|index| corners.get(index as usize).copied());
                let ([ax, ay], [bx, by], [cx, cy]) = (a?, b?, c?);
                Some(0.5 * ((bx - ax) * (cy - ay) - (by - ay) * (cx - ax)))
            })
            .sum()
    }

    #[test]
    fn a_dented_polygon_is_covered_once_by_triangles_that_all_face_one_way() {
        // An L: a 2 × 2 square with its upper right quarter removed, and one
        // corner in the middle of a straight side.
        let corners = [
            [0.0, 0.0],
            [1.0, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 2.0],
            [0.0, 2.0],
        ];
        let triangles = triangulate(&corners);
        assert!((area(&corners, &triangles) - 3.0).abs() < 1e-12);
        for triangle in &triangles {
            assert!(area(&corners, &[*triangle]) > 0.0);
        }
        // No triangle reaches into the removed quarter.
        for triangle in &triangles {
            let middle = triangle
                .iter()
                .filter_map(|&index| corners.get(index as usize))
                .fold([0.0, 0.0], |[sum_x, sum_y], [x, y]| {
                    [sum_x + x / 3.0, sum_y + y / 3.0]
                });
            let [x, y] = middle;
            assert!(x < 1.0 || y < 1.0, "{middle:?}");
        }
        assert!(triangulate(&[[0.0, 0.0], [1.0, 0.0]]).is_empty());
    }

    #[test]
    fn across_a_muscle_front_is_right_and_side_is_up_seen_from_its_origin_end() {
        // A muscle running straight down the arm.
        let along = -Vector3::y();
        let (front, side) = across(&along);
        assert!((front - Vector3::x()).norm() < 1e-12);
        // Right × up points at the viewer, who looks along the muscle.
        assert!((front.cross(&side) + along).norm() < 1e-12);
        // A muscle running straight forward still gets a pair square to it.
        let (front, side) = across(&Vector3::x());
        assert!(front.dot(&Vector3::x()).abs() < 1e-12 && side.dot(&Vector3::x()).abs() < 1e-12);
        assert!((front.norm() - 1.0).abs() < 1e-12 && (side.norm() - 1.0).abs() < 1e-12);
    }
}
