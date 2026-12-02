//! The glenohumeral capsule as one membrane (capsule round C1;
//! `docs/plans/accurate-arm-baseline/reports/capsule-c1.md`).
//!
//! The builder lays a sleeve of triangles between the capsule's two
//! measured ends: on the glenoid, the rim at each clock (the lines' rule,
//! R18c's patch; `dekker2020`'s glenoid clocks), and on the humerus, the
//! band's centre beyond the head's articular margin at each clock (own-mesh
//! stage 7's head frame; `dekker2020`'s humeral clocks, half `momma2018`'s
//! widths). Between the lines' clocks both ends are interpolated round the
//! clock face.
//!
//! **The shape it is built in.** Each meridian (glenoid to humerus at one
//! clock) is laid in the capsule's measured strain-free posture
//! (`moore2010`: 60° of glenohumeral abduction and 10° of external
//! rotation, where the inflated capsule has no folds) as the shortest path
//! over the head's sphere. Its natural length is not fitted: it carries
//! the strain the capsule lines' measured taut postures give the lines at
//! that clock in this posture (`nourissat2024`, `moore2010`, `izumi2011`;
//! interpolated round the clock between the lines). A meridian longer
//! than its path is bowed outward from the head's centre by a half sine
//! until it has its natural length, as inflation bows the capsule (a
//! constructed rule); one shorter is built on its path and its triangles'
//! reference shortened along the meridian.
//!
//! **Its material.** Each region's Veronda–Westmann law (`rainis2012`,
//! `voycheck2010`) and thickness (pooled from `ciccone2000`, `itoi1993caps`
//! and `nourissat2024`) from the specification: nothing is calibrated.

use biomech_arm::capsule_membrane::CapsuleMembrane;
use biomech_arm::definition::{
    CapsuleMembraneDefinition, MembraneFibreDefinition, MembraneNodeDefinition,
    MembraneTriangleDefinition, Provenance,
};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};
use serde::Deserialize;

use crate::skeleton::round;
use crate::BuildError;

/// A posture against the scapula, degrees (internal rotation positive).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostureSpec {
    pub abduction: f64,
    pub rotation: f64,
}

/// One region of the capsule round the humeral clock face.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionSpec {
    pub name: String,
    /// Humeral clock hours at which the region starts and ends, going
    /// round from 12 through 3 (anterior on a right shoulder).
    pub from_clock: f64,
    pub to_clock: f64,
    pub c1_mpa: f64,
    pub c2: f64,
    pub thickness_mm: f64,
    /// Capsule round C2: the ratio of the tissue's tangent modulus along the
    /// bands' axis to that across it, for the fibre-reinforced membrane.
    #[serde(default)]
    pub transverse_ratio: Option<f64>,
    pub provenance: Vec<crate::girdle::ProvenanceSpec>,
}

/// `[girdle.capsule_membrane.fibre]` of `spec.toml` (capsule round C2): the
/// fibre-reinforced membrane, built beside the isotropic one on the same
/// ends, regions and joint volume.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FibreSpec {
    /// Whether it acts in the assembled arm (in the isotropic membrane's
    /// place, with the lines in `replaces` removed). Staged: off; it is then
    /// written to `capsule-fibre-membrane.json`.
    pub on: bool,
    /// The posture it is built in.
    pub construction_gh: PostureSpec,
    /// Further meshes `[around, along]` whose torque the build report gives
    /// beside the committed one (a convergence check; empty unless asked:
    /// each slows the build).
    #[serde(default)]
    pub check_meshes: Vec<[usize; 2]>,
    pub provenance: Vec<crate::girdle::ProvenanceSpec>,
}

/// `[girdle.capsule_membrane]` of `spec.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MembraneSpec {
    /// Whether the membrane acts in the assembled arm in place of the
    /// lines `replaces` names (staged: off).
    pub on: bool,
    pub replaces: Vec<String>,
    /// Meridians round the clock face and segments along each.
    pub around: usize,
    pub along: usize,
    /// A finer mesh, built for the report's convergence check only (off
    /// unless given: it slows every build).
    #[serde(default)]
    pub check_mesh: Option<[usize; 2]>,
    /// The posture the sheet is built in (its strain-free posture).
    pub construction_gh: PostureSpec,
    /// Penalty of the head's contact, pascals per metre.
    pub contact_stiffness_pa_per_m: f64,
    /// The joint's measured volume, millilitres: every meridian is bowed
    /// out at least as far as gives the cavity this volume in the
    /// construction posture (the inflated capsule of moore2010's
    /// reference). None leaves the bows the lines' strains give.
    #[serde(default)]
    pub joint_volume_ml: Option<f64>,
    pub regions: Vec<RegionSpec>,
    pub provenance: Vec<crate::girdle::ProvenanceSpec>,
    /// Capsule round C2: the fibre-reinforced membrane.
    #[serde(default)]
    pub fibre: Option<FibreSpec>,
}

impl MembraneSpec {
    /// The region at humeral clock `clock`.
    pub fn region(&self, clock: f64) -> Result<&RegionSpec, BuildError> {
        let c = clock.rem_euclid(12.0);
        self.regions
            .iter()
            .find(|r| {
                let (a, b) = (r.from_clock.rem_euclid(12.0), r.to_clock.rem_euclid(12.0));
                if a <= b {
                    (a..b).contains(&c)
                } else {
                    c >= a || c < b
                }
            })
            .ok_or_else(|| {
                BuildError::Spec(format!(
                    "[girdle.capsule_membrane]: no region covers clock {clock:.2}"
                ))
            })
    }
}

/// Linear interpolation round the clock face between `anchors`
/// `(clock, value)`.
pub fn periodic(anchors: &[(f64, f64)], clock: f64) -> f64 {
    let mut sorted: Vec<(f64, f64)> = anchors
        .iter()
        .map(|(c, v)| (c.rem_euclid(12.0), *v))
        .collect();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(&first) = sorted.first() else {
        return 0.0;
    };
    if sorted.len() == 1 {
        return first.1;
    }
    let c = clock.rem_euclid(12.0);
    for pair in sorted.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.0..=b.0).contains(&c) {
            let t = if b.0 > a.0 {
                (c - a.0) / (b.0 - a.0)
            } else {
                0.0
            };
            return a.1 + t * (b.1 - a.1);
        }
    }
    // Across 12 o'clock: from the last anchor to the first plus 12.
    let last = sorted[sorted.len() - 1];
    let span = first.0 + 12.0 - last.0;
    let c = if c < first.0 { c + 12.0 } else { c };
    let t = if span > 0.0 { (c - last.0) / span } else { 0.0 };
    last.1 + t * (first.1 - last.1)
}

/// The shortest path from `a` to `b` over the sphere of `centre` and
/// `radius` (straight where the segment clears it), sampled at `count + 1`
/// points equally spaced along it, with its length.
pub fn wrapped_path(
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    centre: &Vector3<f64>,
    radius: f64,
    count: usize,
) -> (Vec<Vector3<f64>>, f64) {
    let (ga, gb) = (a - centre, b - centre);
    let (la, lb) = (ga.norm(), gb.norm());
    let e1 = ga / la;
    let across = gb - e1 * e1.dot(&gb);
    let e2 = across
        .try_normalize(1e-12)
        .unwrap_or_else(|| e1.cross(&Vector3::y()).normalize());
    let phi = gb.dot(&e2).atan2(gb.dot(&e1));
    let alpha_a = (radius / la).min(1.0).acos();
    let alpha_b = (radius / lb).min(1.0).acos();
    let arc = phi - alpha_a - alpha_b;
    let point = |s: f64| -> Vector3<f64> {
        if arc <= 0.0 {
            return a + (b - a) * s;
        }
        let ta = centre + (e1 * alpha_a.cos() + e2 * alpha_a.sin()) * radius;
        let angle_b = phi - alpha_b;
        let tb = centre + (e1 * angle_b.cos() + e2 * angle_b.sin()) * radius;
        let (sa, sb) = (
            (la * la - radius * radius).sqrt(),
            (lb * lb - radius * radius).sqrt(),
        );
        let total = sa + radius * arc + sb;
        let d = s * total;
        if d <= sa {
            a + (ta - a) * (d / sa)
        } else if d <= sa + radius * arc {
            let angle = alpha_a + (d - sa) / radius;
            centre + (e1 * angle.cos() + e2 * angle.sin()) * radius
        } else {
            tb + (b - tb) * ((d - sa - radius * arc) / sb)
        }
    };
    let length = if arc <= 0.0 {
        (b - a).norm()
    } else {
        (la * la - radius * radius).sqrt() + radius * arc + (lb * lb - radius * radius).sqrt()
    };
    (
        (0..=count)
            .map(|j| point(j as f64 / count as f64))
            .collect(),
        length,
    )
}

/// The length of the polyline `points`.
fn polyline(points: &[Vector3<f64>]) -> f64 {
    points.windows(2).map(|w| (w[1] - w[0]).norm()).sum()
}

/// The path bowed outward from `centre` by `bow` (m) at its middle, as a
/// half sine along it.
fn bowed(path: &[Vector3<f64>], centre: &Vector3<f64>, bow: f64) -> Vec<Vector3<f64>> {
    let last = (path.len() - 1) as f64;
    path.iter()
        .enumerate()
        .map(|(j, p)| {
            let out = (p - centre).try_normalize(1e-12).unwrap_or(Vector3::x());
            p + out * (bow * (std::f64::consts::PI * j as f64 / last).sin())
        })
        .collect()
}

/// Grid step of the head's share of the cavity, m.
const VOLUME_STEP: f64 = 0.6e-3;

/// The volume of the joint's cavity enclosed by the meridians `shape`
/// (each glenoid to humerus, in order round the clock face): the volume
/// inside the sleeve closed by flat fans across its two rings, less the
/// part of the head's sphere (`centre`, `radius`) inside it, counted on a
/// grid of [`VOLUME_STEP`].
pub fn cavity_volume(
    shape: &[Vec<Vector3<f64>>],
    centre: &Vector3<f64>,
    radius: f64,
) -> Result<f64, BuildError> {
    let around = shape.len();
    let along = shape.first().map_or(0, |m| m.len() - 1);
    let mut vertices: Vec<Vector3<f64>> = shape.iter().flatten().copied().collect();
    let index = |k: usize, j: usize| ((k % around) * (along + 1) + j) as u32;
    let ring = |j: usize| -> Vector3<f64> {
        shape.iter().map(|m| m[j]).sum::<Vector3<f64>>() / around as f64
    };
    let (glenoid_centre, humeral_centre) = (vertices.len() as u32, vertices.len() as u32 + 1);
    vertices.push(ring(0));
    vertices.push(ring(along));
    let mut triangles = Vec::with_capacity(2 * around * (along + 1));
    for k in 0..around {
        for j in 0..along {
            let (a, b, c, d) = (
                index(k, j),
                index(k + 1, j),
                index(k + 1, j + 1),
                index(k, j + 1),
            );
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
        triangles.push([index(k + 1, 0), index(k, 0), glenoid_centre]);
        triangles.push([index(k, along), index(k + 1, along), humeral_centre]);
    }
    let enclosed: f64 = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| vertices[i as usize] - centre);
            a.dot(&b.cross(&c)) / 6.0
        })
        .sum::<f64>()
        .abs();
    let mesh = biomech::geometry::mesh::TriangleMesh::new(vertices, triangles)
        .map_err(|e| BuildError::Spec(format!("the capsule membrane's closed sleeve: {e}")))?;
    let tree = biomech::geometry::winding::WindingTree::new(&mesh)
        .map_err(|e| BuildError::Spec(format!("the capsule membrane's closed sleeve: {e:?}")))?;
    let steps = (radius / VOLUME_STEP).ceil() as i64;
    let mut inside = 0_usize;
    for i in -steps..=steps {
        for j in -steps..=steps {
            for k in -steps..=steps {
                let offset = Vector3::new(i as f64, j as f64, k as f64) * VOLUME_STEP;
                if offset.norm() < radius && tree.winding_number(&(centre + offset)).abs() > 0.5 {
                    inside += 1;
                }
            }
        }
    }
    Ok(enclosed - inside as f64 * VOLUME_STEP.powi(3))
}

/// One meridian's ends in the atlas pose, at humeral clock `clock`.
#[derive(Clone, Debug)]
pub struct MeridianEnds {
    pub clock: f64,
    /// On the scapula.
    pub glenoid: Vector3<f64>,
    /// On the humerus.
    pub humerus: Vector3<f64>,
}

/// What the build needs from the girdle.
pub struct Inputs<'a> {
    pub arm: &'a Arm,
    /// The head's centre and the sphere's radius the capsule wraps.
    pub head: Vector3<f64>,
    pub radius: f64,
    /// The construction posture's pose.
    pub construction: DVector<f64>,
    /// The meridians' strain in the construction posture, by humeral clock
    /// (interpolated from the lines'), as anchors `(clock, strain)`.
    pub strain_anchors: Vec<(f64, f64)>,
    /// The construction posture as the specification states it.
    pub posture: PostureSpec,
    /// Capsule round C2: whether the triangles are fibre-reinforced along
    /// their meridians (each region's `transverse_ratio`).
    pub fibre: bool,
}

/// The built membrane and a description for the build report.
pub struct Built {
    pub definition: CapsuleMembraneDefinition,
    pub notes: Vec<String>,
}

/// World position of atlas point `p` of body `name` in `kinematics`.
fn carried(
    arm: &Arm,
    name: &str,
    p: &Vector3<f64>,
    kinematics: &biomech::multibody::Kinematics,
) -> Result<Vector3<f64>, BuildError> {
    let body = arm
        .body(name)
        .ok_or_else(|| BuildError::Spec(format!("no body `{name}`")))?;
    Ok(arm.carried(body, p, kinematics)?)
}

/// The atlas point of body `name` that `kinematics` carries to world `x`.
fn atlas_of(
    arm: &Arm,
    name: &str,
    x: &Vector3<f64>,
    kinematics: &biomech::multibody::Kinematics,
) -> Result<Vector3<f64>, BuildError> {
    let body = arm
        .body(name)
        .ok_or_else(|| BuildError::Spec(format!("no body `{name}`")))?;
    let rotation = kinematics
        .rotation(body.link)
        .map_err(|e| BuildError::Spec(e.to_string()))?;
    let origin = kinematics
        .origin(body.link)
        .map_err(|e| BuildError::Spec(e.to_string()))?;
    Ok(body.reference_origin + rotation.transpose() * (x - origin))
}

fn provenance(list: &[crate::girdle::ProvenanceSpec]) -> Vec<Provenance> {
    list.iter()
        .map(|p| Provenance {
            of: p.of.clone(),
            kind: p.kind.clone(),
            source: p.source.clone(),
            note: p.note.clone(),
        })
        .collect()
}

/// Builds the membrane on the meridians `ends` (one per meridian, in
/// order round the clock face) with `along` segments each.
pub fn build(
    spec: &MembraneSpec,
    ends: &[MeridianEnds],
    along: usize,
    inputs: &Inputs<'_>,
) -> Result<Built, BuildError> {
    let arm = inputs.arm;
    let kinematics = arm
        .model
        .skeleton()
        .kinematics(&inputs.construction)
        .map_err(|e| BuildError::Spec(e.to_string()))?;
    let centre = carried(arm, "humerus", &inputs.head, &kinematics)?;
    let around = ends.len();
    // Each meridian's path in the construction posture, its natural
    // length from the lines' strains, and the bow that gives it that length.
    struct Meridian {
        path: Vec<Vector3<f64>>,
        length: f64,
        natural: f64,
        /// Bow from the lines' strains (m), or none for one built shortened.
        bow: Option<f64>,
    }
    let mut meridians = Vec::with_capacity(around);
    for end in ends {
        let g = carried(arm, "scapula", &end.glenoid, &kinematics)?;
        let h = carried(arm, "humerus", &end.humerus, &kinematics)?;
        let (path, length) = wrapped_path(&g, &h, &centre, inputs.radius, 256);
        let strain = periodic(&inputs.strain_anchors, end.clock);
        let natural = length / (1.0 + strain);
        let bow = (natural > length).then(|| {
            let (mut low, mut high) = (0.0_f64, 0.1_f64);
            for _ in 0..60 {
                let middle = 0.5 * (low + high);
                if polyline(&bowed(&path, &centre, middle)) < natural {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            0.5 * (low + high)
        });
        meridians.push(Meridian {
            path,
            length,
            natural,
            bow,
        });
    }
    // The meridians sampled at `along + 1` nodes with every bow at least
    // `inflation` (m): the inflated capsule of moore2010's reference.
    let sample = |fine: &[Vector3<f64>]| -> Vec<Vector3<f64>> {
        (0..=along)
            .map(|j| {
                let s = j as f64 / along as f64 * (fine.len() - 1) as f64;
                let i = (s.floor() as usize).min(fine.len() - 2);
                let t = s - i as f64;
                fine[i] * (1.0 - t) + fine[i + 1] * t
            })
            .collect()
    };
    let shape = |inflation: f64| -> Vec<Vec<Vector3<f64>>> {
        meridians
            .iter()
            .map(|m| match m.bow {
                Some(bow) => sample(&bowed(&m.path, &centre, bow.max(inflation))),
                None => sample(&m.path),
            })
            .collect()
    };
    // Spec `joint_volume_ml`: the smallest common bow at which the joint's
    // cavity has the measured volume.
    let (inflation, volume) = match spec.joint_volume_ml {
        Some(wanted) => {
            let wanted = wanted * 1e-6;
            let (mut low, mut high) = (0.0_f64, 0.03_f64);
            if cavity_volume(&shape(high), &centre, inputs.radius)? < wanted {
                return Err(BuildError::Spec(format!(
                    "[girdle.capsule_membrane]: no bow up to {:.0} mm gives the joint {} mL",
                    high * 1e3,
                    wanted * 1e6
                )));
            }
            for _ in 0..24 {
                let middle = 0.5 * (low + high);
                if cavity_volume(&shape(middle), &centre, inputs.radius)? < wanted {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            let inflation = 0.5 * (low + high);
            (
                inflation,
                cavity_volume(&shape(inflation), &centre, inputs.radius)?,
            )
        }
        None => (0.0, cavity_volume(&shape(0.0), &centre, inputs.radius)?),
    };
    let samples_all = shape(inflation);
    let mut nodes = Vec::with_capacity(around * (along + 1));
    let mut scales = Vec::with_capacity(around);
    let (mut bowed_count, mut shortened_count, mut largest_bow) = (0, 0, 0.0_f64);
    let mut lengths = Vec::with_capacity(around);
    for ((end, m), samples) in ends.iter().zip(&meridians).zip(&samples_all) {
        let scale = match m.bow {
            Some(bow) => {
                bowed_count += 1;
                largest_bow = largest_bow.max(bow.max(inflation));
                1.0
            }
            None => {
                shortened_count += 1;
                m.natural / m.length
            }
        };
        lengths.push((end.clock, m.length, polyline(samples).max(m.natural)));
        scales.push(scale);
        for (j, x) in samples.iter().enumerate() {
            let share = j as f64 / along as f64;
            let bound = if j == 0 {
                Some("scapula".to_string())
            } else if j == along {
                Some("humerus".to_string())
            } else {
                None
            };
            let on_scapula = if j == 0 {
                end.glenoid
            } else {
                atlas_of(arm, "scapula", x, &kinematics)?
            };
            let on_humerus = if j == along {
                end.humerus
            } else {
                atlas_of(arm, "humerus", x, &kinematics)?
            };
            nodes.push(MembraneNodeDefinition {
                reference: x.map(round).into(),
                bound,
                on_scapula: on_scapula.map(round).into(),
                on_humerus: on_humerus.map(round).into(),
                share: round(share),
            });
        }
    }
    let index = |k: usize, j: usize| (k % around) * (along + 1) + j;
    let reference = |n: usize| Vector3::from(nodes[n].reference);
    let mut triangles = Vec::with_capacity(2 * around * along);
    let mut area_by_region: Vec<(String, f64)> = Vec::new();
    for k in 0..around {
        let clock = 0.5
            * (ends[k].clock
                + ends[(k + 1) % around].clock
                + if k + 1 == around { 12.0 } else { 0.0 });
        let region = spec.region(clock)?;
        let scale = 0.5 * (scales[k] + scales[(k + 1) % around]);
        for j in 0..along {
            let (a, b, c, d) = (
                index(k, j),
                index(k + 1, j),
                index(k + 1, j + 1),
                index(k, j + 1),
            );
            let meridian = (reference(c) + reference(d) - reference(a) - reference(b))
                .try_normalize(1e-12)
                .ok_or_else(|| {
                    BuildError::Spec("a capsule membrane meridian has no length".into())
                })?;
            for corners in [[a, b, c], [a, c, d]] {
                let area = 0.5
                    * (reference(corners[1]) - reference(corners[0]))
                        .cross(&(reference(corners[2]) - reference(corners[0])))
                        .norm();
                match area_by_region.iter_mut().find(|(n, _)| *n == region.name) {
                    Some((_, total)) => *total += area,
                    None => area_by_region.push((region.name.clone(), area)),
                }
                // Capsule round C2: the fibres run along the meridian, the
                // line from the band's glenoid attachment to its humeral one
                // (dekker2020's clocks), the axis along which moore2004 and
                // moore2005 measured the longitudinal modulus.
                let fibre = if inputs.fibre {
                    let ratio = region.transverse_ratio.ok_or_else(|| {
                        BuildError::Spec(format!(
                            "[girdle.capsule_membrane] region `{}` needs `transverse_ratio` for \
                             the fibre-reinforced membrane",
                            region.name
                        ))
                    })?;
                    Some(MembraneFibreDefinition {
                        direction: meridian.map(round).into(),
                        transverse_ratio: ratio,
                    })
                } else {
                    None
                };
                triangles.push(MembraneTriangleDefinition {
                    nodes: corners,
                    c1: round(region.c1_mpa * 1e6),
                    c2: region.c2,
                    thickness: round(region.thickness_mm * 1e-3),
                    meridian: meridian.map(round).into(),
                    meridian_scale: round(scale),
                    fibre,
                });
            }
        }
    }
    let mut definition_provenance = provenance(&spec.provenance);
    if inputs.fibre {
        if let Some(fibre) = &spec.fibre {
            definition_provenance.extend(provenance(&fibre.provenance));
        }
    }
    for region in &spec.regions {
        let mut entries = provenance(&region.provenance);
        // The isotropic sheet has no transverse ratio.
        entries.retain(|entry| inputs.fibre || entry.of != "transverse_ratio");
        for entry in &mut entries {
            entry.of = format!("region {}: {}", region.name, entry.of);
        }
        definition_provenance.extend(entries);
    }
    let definition = CapsuleMembraneDefinition {
        on: if inputs.fibre {
            spec.fibre.as_ref().is_some_and(|f| f.on)
        } else {
            spec.on
        },
        replaces: spec.replaces.clone(),
        nodes,
        triangles,
        head_centre: inputs.head.map(round).into(),
        head_radius: round(inputs.radius),
        contact_stiffness: spec.contact_stiffness_pa_per_m,
        provenance: definition_provenance,
    };
    // Check that it assembles.
    CapsuleMembrane::new(&definition, &arm.bodies, arm.model.skeleton().link_count())?;
    let total: f64 = area_by_region.iter().map(|(_, a)| a).sum();
    let shortest = lengths
        .iter()
        .map(|(_, l, n)| n / l)
        .fold(f64::INFINITY, f64::min);
    let longest = lengths
        .iter()
        .map(|(_, l, n)| n / l)
        .fold(f64::NEG_INFINITY, f64::max);
    let notes = vec![format!(
        "Capsule membrane ({}, {}): {} meridians by {} segments, {} nodes ({} free), \
         {} triangles, {:.0} mm² in the construction shape ({}); built at {}° of glenohumeral \
         abduction and {}° of rotation (internal positive) against the scapula; natural length \
         over the path there {:.3} to {:.3}, {} meridians bowed out (largest {:.1} mm; common \
         inflation bow {:.2} mm), {} built shortened; the joint's cavity {:.2} mL{}.",
        if inputs.fibre {
            "fibre-reinforced, capsule round C2"
        } else {
            "isotropic, capsule round C1"
        },
        if (inputs.fibre && spec.fibre.as_ref().is_some_and(|f| f.on)) || (!inputs.fibre && spec.on)
        {
            "on"
        } else {
            "staged, off"
        },
        around,
        along,
        around * (along + 1),
        around * (along - 1),
        2 * around * along,
        total * 1e6,
        area_by_region
            .iter()
            .map(|(n, a)| format!("{n} {:.0}", a * 1e6))
            .collect::<Vec<_>>()
            .join(", "),
        inputs.posture.abduction,
        inputs.posture.rotation,
        shortest,
        longest,
        bowed_count,
        largest_bow * 1e3,
        inflation * 1e3,
        shortened_count,
        volume * 1e6,
        spec.joint_volume_ml
            .map_or(String::new(), |v| format!(" (measured {v} mL)"))
    )];
    Ok(Built { definition, notes })
}
