//! The build report (`models/arm/volume/volume-report.md`): what the volume
//! holds, how each label was placed, and the checks against the atlas and
//! the measurements.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::label::Volume;
use crate::rules::{BuildChoice, FillerChoice, Kind, Rules};
use crate::section::{section, Section};
use crate::sources::{self, Surface};
use crate::surface::{closed_and_oriented, enclosed_volume, quality, Quality};
use crate::{Built, VolumeError};

/// The levels R14f section 1.2 measured, atlas z in mm.
pub const R14F_LEVELS: [f64; 14] = [
    1280.0, 1249.0, 1220.0, 1183.0, 1150.0, 1117.0, 1100.0, 1078.0, 1065.0, 1052.0, 1035.0, 1020.0,
    1000.0, 966.0,
];

/// The atlas files R14f sliced (`slice2.py`): 32 muscle files of the right
/// arm and the humerus, radius and ulna (the last three).
pub const R14F_FILES: [&str; 35] = [
    "FJ1467", "FJ1468", "FJ1513", "FJ1488", "FJ1472", "FJ1473", "FJ1475", "FJ1477", "FJ1478",
    "FJ1479", "FJ1480", "FJ1484", "FJ1485", "FJ1486", "FJ1487", "FJ1489", "FJ1490", "FJ1491",
    "FJ1492", "FJ1493", "FJ1495", "FJ1496", "FJ1497", "FJ1498", "FJ1499", "FJ1502", "FJ1505",
    "FJ1512", "FJ1517", "FJ1518", "FJ1474", "FJ1516", "FJ3349", "FJ3368", "FJ3391",
];

/// The summary of one build, to compare the owner's choices.
#[derive(Clone, Debug)]
pub struct Summary {
    pub filler: FillerChoice,
    pub build: BuildChoice,
    /// Volume per label name, cm³.
    pub volumes: BTreeMap<String, f64>,
    /// At mid-humerus (z 1183): the space inside the fascia, the muscle and
    /// the filler, cm²; and the arm's circumference there, cm.
    pub mid_inside: f64,
    pub mid_muscle: f64,
    pub mid_filler: f64,
    pub mid_section: f64,
    /// The largest section of each composite group and its place.
    pub peaks: Vec<(String, f64, f64)>,
}

/// The area of each label in the voxel layer nearest `z`, mm².
fn layer_areas(volume: &Volume, z: f64) -> Vec<f64> {
    let mut areas = vec![0.0; volume.table.len()];
    let Some(k) = volume.grid.layer(z) else {
        return areas;
    };
    let size = volume.grid.n[0] * volume.grid.n[1];
    let cell = volume.grid.h * volume.grid.h;
    for &l in &volume.labels[k * size..(k + 1) * size] {
        areas[l as usize] += cell;
    }
    areas
}

fn envelope_area(volume: &Volume, z: f64) -> f64 {
    let Some(k) = volume.grid.layer(z) else {
        return 0.0;
    };
    let size = volume.grid.n[0] * volume.grid.n[1];
    volume.envelope[k * size..(k + 1) * size]
        .iter()
        .filter(|&&e| e)
        .count() as f64
        * volume.grid.h
        * volume.grid.h
}

fn sum_kind(volume: &Volume, areas: &[f64], kinds: &[Kind]) -> f64 {
    areas
        .iter()
        .enumerate()
        .filter(|(l, _)| volume.kind(*l as u8).is_some_and(|k| kinds.contains(&k)))
        .map(|(_, a)| a)
        .sum()
}

/// The largest section of a group of labels along z and its place as a
/// share of the group's length from its upper end.
fn peak(volume: &Volume, group: &[u8]) -> (f64, f64) {
    let size = volume.grid.n[0] * volume.grid.n[1];
    let cell = volume.grid.h * volume.grid.h;
    let mut areas = Vec::new();
    for k in 0..volume.grid.n[2] {
        let a = volume.labels[k * size..(k + 1) * size]
            .iter()
            .filter(|l| group.contains(l))
            .count() as f64
            * cell;
        areas.push(a);
    }
    let present: Vec<usize> = (0..areas.len()).filter(|&k| areas[k] > 0.0).collect();
    let (Some(&bottom), Some(&top)) = (present.first(), present.last()) else {
        return (0.0, f64::NAN);
    };
    let best = present
        .iter()
        .copied()
        .max_by(|&a, &b| areas[a].total_cmp(&areas[b]))
        .unwrap_or(bottom);
    let place = if top > bottom {
        (top - best) as f64 / (top - bottom) as f64
    } else {
        0.0
    };
    (areas[best], place)
}

pub fn summary(
    volume: &Volume,
    rules: &Rules,
    filler: FillerChoice,
    build: BuildChoice,
) -> Summary {
    let counts = {
        let mut c = vec![0usize; volume.table.len()];
        for &l in &volume.labels {
            c[l as usize] += 1;
        }
        c
    };
    let voxel = volume.grid.h.powi(3) * 1e-3;
    let volumes = volume
        .table
        .iter()
        .zip(&counts)
        .skip(1)
        .map(|(l, &c)| (l.name.clone(), c as f64 * voxel))
        .collect();
    let mid = 1183.0;
    let areas = layer_areas(volume, mid);
    let peaks = rules
        .composite
        .iter()
        .map(|t| {
            let group: Vec<u8> = t.muscles.iter().filter_map(|m| volume.label(m)).collect();
            let (a, p) = peak(volume, &group);
            (t.muscles.join(" + "), a, p)
        })
        .collect();
    Summary {
        filler,
        build,
        volumes,
        mid_inside: envelope_area(volume, mid) * 1e-2,
        mid_muscle: sum_kind(volume, &areas, &[Kind::Muscle]) * 1e-2,
        mid_filler: sum_kind(volume, &areas, &[Kind::Filler]) * 1e-2,
        mid_section: areas.iter().skip(1).sum::<f64>() * 1e-2,
        peaks,
    }
}

/// Quality of the atlas's own surface and of the surface the solver uses
/// today (models/arm/tissue.json), mm.
fn current_surfaces(root: &Path) -> Result<BTreeMap<String, ([f64; 3], Quality)>, VolumeError> {
    let path = root.join("models/arm/tissue.json");
    let value: serde_json::Value = serde_json::from_str(&sources::read(&path)?)
        .map_err(|error| VolumeError::Input(format!("{}: {error}", path.display())))?;
    let mut out = BTreeMap::new();
    for list in ["muscles", "bones"] {
        for entry in value
            .get(list)
            .and_then(|m| m.as_array())
            .into_iter()
            .flatten()
        {
            let (Some(name), Some(surface)) = (
                entry.get("name").and_then(|n| n.as_str()),
                entry.get("surface"),
            ) else {
                continue;
            };
            let parse3 = |v: &serde_json::Value| -> Vec<f64> {
                v.as_array()
                    .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                    .unwrap_or_default()
            };
            let vertices: Vec<[f64; 3]> = surface
                .get("vertices")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| <[f64; 3]>::try_from(parse3(v).as_slice()).ok())
                .map(sources::world_to_atlas)
                .collect();
            let triangles: Vec<[u32; 3]> = surface
                .get("triangles")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| {
                    let t: Vec<u32> = parse3(v).iter().map(|&x| x as u32).collect();
                    <[u32; 3]>::try_from(t.as_slice()).ok()
                })
                .collect();
            let volume = enclosed_volume(&vertices, &triangles);
            let q = quality(&vertices, &triangles);
            out.insert(name.to_string(), ([volume, q.mean_edge, 0.0], q));
        }
    }
    Ok(out)
}

fn quality_row(name: &str, what: &str, q: &Quality) -> String {
    format!(
        "| {name} | {what} | {} | {:.2} | {:.2} | {:.2}–{:.2} | {:.1} | {:.1} | {:.1} | {:.1} % | {:.2} % | {:.2} | {:.2} |",
        q.triangles,
        q.mean_edge,
        q.edge_cv,
        q.shortest_edge,
        q.longest_edge,
        q.min_angle,
        q.min_angle_p5,
        q.min_angle_mean,
        q.below_20 * 100.0,
        q.below_5 * 100.0,
        q.radius_ratio_p95,
        q.area_cv,
    )
}

/// The report of `built`, with the other choices' summaries in `others`.
#[allow(clippy::too_many_arguments)]
pub fn write(
    root: &Path,
    rules: &Rules,
    built: &Built,
    filler: FillerChoice,
    build: BuildChoice,
    others: &[Summary],
    seconds: Option<f64>,
) -> Result<String, VolumeError> {
    let volume = &built.volume;
    let grid = &volume.grid;
    let table = &volume.table;
    let mut r = String::new();
    let _ = writeln!(
        r,
        "# Labelled volume of the arm: build report\n\nWritten by `cargo run --release -p arm_volume` from `{}`. Do not edit.\n",
        crate::RULES
    );
    let _ = writeln!(
        r,
        "Choices: filler `{}`, build `{}`. Voxels {} mm ({} × {} × {} = {} voxels, origin ({:.1}, {:.1}, {:.1}) mm in the atlas frame); surfaces on {} mm cells.{}\n",
        match filler {
            FillerChoice::Anatomy => "anatomy",
            FillerChoice::Atlas => "atlas",
        },
        match build {
            BuildChoice::Atlas => "atlas",
            BuildChoice::Composite => "composite",
        },
        grid.h,
        grid.n[0],
        grid.n[1],
        grid.n[2],
        grid.len(),
        grid.origin[0],
        grid.origin[1],
        grid.origin[2],
        rules.grid.surface_cell_mm,
        seconds.map_or(String::new(), |s| format!(" Built in {s:.0} s."))
    );
    let _ = writeln!(r, "**Licence.** {}\n", crate::file::ATTRIBUTION);
    let _ = writeln!(
        r,
        "Arm levels (atlas z): shoulder {:.1} mm (level 0), elbow {:.1} mm (level 1), wrist {:.1} mm (level 2).\n",
        volume.levels.shoulder, volume.levels.elbow, volume.levels.wrist
    );

    // Labels.
    let counts = {
        let mut c = vec![0usize; table.len()];
        for &l in &volume.labels {
            c[l as usize] += 1;
        }
        c
    };
    let voxel_cm3 = grid.h.powi(3) * 1e-3;
    let mut body_volume: BTreeMap<u8, (f64, bool)> = BTreeMap::new();
    for id in 1..table.len() as u8 {
        let (v, t, _) = built.surfaces.body(id);
        if t.is_empty() {
            continue;
        }
        body_volume.insert(
            id,
            (enclosed_volume(&v, &t) * 1e-3, closed_and_oriented(&t)),
        );
    }
    r.push_str("## Labels\n\nEach voxel carries one label. Volumes in cm³: the atlas surface's own; the voxels the body claims; after the overlaps are resolved; after keeping its largest piece (and the composite scaling, when chosen); at the end (after growing into the gaps); and enclosed by its final shared surface.\n\n");
    r.push_str("| # | label | kind | tissue | placed by | source | atlas | claimed | after overlaps | after pieces | final | surface | closed |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (id, label) in table.iter().enumerate().skip(1) {
        let log = volume.log.bodies.iter().find(|b| b.label as usize == id);
        let cell = |x: Option<f64>| x.map_or("—".to_string(), |v| format!("{v:.2}"));
        let (surface, closed) = body_volume
            .get(&(id as u8))
            .map_or(("—".to_string(), "—"), |(v, c)| {
                (format!("{v:.2}"), if *c { "yes" } else { "**no**" })
            });
        let _ = writeln!(
            r,
            "| {id} | {} | {} | {} | {} | `{}` | {} | {} | {} | {} | {:.2} | {surface} | {closed} |",
            label.name,
            label.kind.name(),
            label.tissue,
            label.rule,
            label.source,
            cell(log.and_then(|l| l.atlas_volume).map(|v| v * 1e-3)),
            cell(log.map(|l| l.claimed as f64 * voxel_cm3)),
            cell(log.map(|l| l.after_overlap as f64 * voxel_cm3)),
            cell(log.map(|l| l.after_composite as f64 * voxel_cm3)),
            counts[id] as f64 * voxel_cm3,
        );
    }

    // Overlaps.
    let name_of = |l: u8| table.get(l as usize).map_or("?", |x| x.name.as_str());
    let _ = writeln!(
        r,
        "\n## Overlaps\n\n{} voxels ({:.2} cm³) were claimed by more than one body. The largest pairs (voxels, cm³), each voxel given to the body of higher kind, or between two muscles to the one it lies deeper in:\n",
        volume.log.overlap_voxels,
        volume.log.overlap_voxels as f64 * voxel_cm3
    );
    let mut pairs: Vec<(&(u8, u8), &usize)> = volume.log.overlaps.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    r.push_str("| pair | cm³ |\n|---|---|\n");
    for ((a, b), n) in pairs.iter().take(20) {
        let _ = writeln!(
            r,
            "| {} / {} | {:.2} |",
            name_of(*a),
            name_of(*b),
            **n as f64 * voxel_cm3
        );
    }

    // Round V2: insertions, common tendons, obstacles.
    if !rules.insertions.is_empty() || !rules.tendons.is_empty() {
        r.push_str("\n## Round V2: insertions and common tendons\n\n");
        for (muscle, inside, surface, taken) in &volume.log.followed {
            let _ = writeln!(
                r,
                "- **{}** keeps its own insertion: the atlas draws it {:.2} cm³ into its bone, {:.2} cm² of it on the bone's surface (voxel faces); over that footprint it takes the layer its rule gives ({:.2} cm³).",
                name_of(*muscle),
                *inside as f64 * voxel_cm3,
                *surface as f64 * grid.h * grid.h * 1e-2,
                *taken as f64 * voxel_cm3,
            );
        }
        let mut kept: Vec<(&(u8, u8), &usize)> = volume.log.kept.iter().collect();
        kept.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for ((muscle, from), n) in kept {
            let _ = writeln!(
                r,
                "- {} kept {:.2} cm³ that the atlas also draws in {}.",
                name_of(*muscle),
                *n as f64 * voxel_cm3,
                name_of(*from)
            );
        }
        for tendon in &rules.tendons {
            let id = volume.label(&tendon.name).unwrap_or(0);
            let _ = writeln!(
                r,
                "- **{}** is one label of {:.2} cm³ (the tendon voxels of {} from level {}); the builder's body `{}` carries it and {} end on it.",
                tendon.name,
                counts[id as usize] as f64 * voxel_cm3,
                tendon.muscles.join(", "),
                tendon.from_level.value,
                tendon.carried_by,
                tendon.ending_on_it.join(", ")
            );
        }
    }
    if !built.obstacles.is_empty() {
        r.push_str("\n## Round V2: soft tissues given to the solver as rigid obstacles\n\n");
        for o in &built.obstacles {
            let parts: Vec<String> = o
                .by_label
                .iter()
                .map(|(l, n)| format!("{} {:.2}", name_of(*l), *n as f64 * voxel_cm3))
                .collect();
            let (closed, enclosed) = (
                closed_and_oriented(&o.triangles),
                enclosed_volume(&o.vertices, &o.triangles) * 1e-3,
            );
            let _ = writeln!(
                r,
                "- **{}** ({}), carried by `{}` (`{}`): {:.2} cm³ of voxels, by the label they carry in the volume (cm³): {}. Surface: {} vertices, {} triangles, {:.2} cm³ enclosed, closed and oriented: {}.",
                o.name,
                o.tissue,
                o.carried_by,
                o.source,
                o.voxels as f64 * voxel_cm3,
                parts.join(", "),
                o.vertices.len(),
                o.triangles.len(),
                enclosed,
                if closed { "yes" } else { "**no**" }
            );
        }
    }
    {
        // What the builder's muscles rest on that the solver does not see.
        let solver: Vec<u8> = rules
            .output
            .builder_bodies
            .iter()
            .chain(rules.tendons.iter().map(|t| &t.name))
            .filter_map(|n| volume.label(n))
            .collect();
        let bones: Vec<u8> = ["humerus", "ulna", "radius"]
            .iter()
            .filter_map(|n| volume.label(n))
            .collect();
        r.push_str("\n## Round V2: what the muscles rest on that the solver does not see\n\nFor each of the builder's muscles, the area of its voxel faces on a label that is no solver body (bones, the nine muscles, the common tendon) and lies within 10 mm of the humerus, ulna or radius (its deep side), by how far that neighbouring voxel lies from the nearest solver body or obstacle: within 2 mm (the solver meets something there), 2-5 mm, beyond 5 mm (empty space to the solver). cm².\n\n| muscle | neighbour | within 2 mm | 2-5 mm | beyond 5 mm |\n|---|---|---|---|---|\n");
        for name in &rules.output.builder_bodies {
            let Some(id) = volume.label(name) else {
                continue;
            };
            if volume.kind(id) != Some(Kind::Muscle) {
                continue;
            }
            for (l, bins) in
                crate::obstacle::resting(volume, &built.obstacles, id, &solver, &bones, 10.0)
            {
                if bins.iter().sum::<f64>() < 50.0 {
                    continue;
                }
                let _ = writeln!(
                    r,
                    "| {name} | {} | {:.2} | {:.2} | {:.2} |",
                    name_of(l),
                    bins[0] * 1e-2,
                    bins[1] * 1e-2,
                    bins[2] * 1e-2
                );
            }
        }
    }
    if !volume.log.shares.is_empty() {
        r.push_str("\n## Round V2: growth by measured share\n\nEach group's members grow toward (or, in an `atlas` group, give up to) their measured share of the group (volume-rules.toml `[[share]]`). Volumes in cm³: the atlas surface's, the voxels before the growth, the target, the final, and what the member took from the gap, took from other members and gave.\n\n| group | member | measured share | atlas | before | target | final | final ÷ target | from the gap | from members | given |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
        for s in &volume.log.shares {
            let target = s.target.map(|t| t * voxel_cm3);
            let _ =
                writeln!(
                r,
                "| {} | {} | {:.1} % | {:.1} | {:.1} | {} | {:.1} | {} | {:.1} | {:.1} | {:.1} |",
                s.group,
                s.labels.join(" + "),
                s.share,
                s.atlas * voxel_cm3,
                s.before as f64 * voxel_cm3,
                target.map_or("kept as drawn".into(), |t| format!("{t:.1}")),
                s.after as f64 * voxel_cm3,
                target.map_or("—".into(), |t| format!("{:.2}", s.after as f64 * voxel_cm3 / t)),
                s.from_gap as f64 * voxel_cm3,
                s.from_members as f64 * voxel_cm3,
                s.given as f64 * voxel_cm3,
            );
        }
        let _ = writeln!(
            r,
            "\nGap taken by the nearest muscle because no muscle below its share could reach it: {:.1} cm³. A member gives voxels only from its belly (the layers where its section is at least a quarter of its largest), in each layer its surplus in proportion to the section there (so that it shrinks evenly along its length), and never its tendon. Moved afterwards to keep each muscle in one piece (cm³): {}.",
            volume.log.grown_unshared as f64 * voxel_cm3,
            if volume.log.share_pieces_moved.is_empty() {
                "none".to_string()
            } else {
                volume
                    .log
                    .share_pieces_moved
                    .iter()
                    .map(|(l, n)| format!("{} {:.2}", name_of(*l), *n as f64 * voxel_cm3))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        );
    }

    // Tissue round 18: the vessels displacing the muscles.
    if !volume.log.displaced.is_empty() || !volume.log.displace_kept_tendon.is_empty() {
        let total: usize = volume.log.displaced.values().sum();
        let kept: usize = volume.log.displace_kept_tendon.values().sum();
        let _ = writeln!(
            r,
            "\n## Tissue round 18: the bundles displace the muscles the atlas draws over them\n\nThe bundles named by an around-bundles rule's `displace` take the muscle voxels within their tube (radius and sheath), where the bundle's centreline runs inside the deep fascia, in the rule's levels: {:.2} cm³ in all, besides the {:.2} cm³ they keep of the space no body claims. Tendon voxels left as tendon: {:.2} cm³. The members of the share groups grow their volume back elsewhere (above). By bundle and muscle (cm³):\n\n| bundle | muscle | displaced | tendon left |\n|---|---|---|---|",
            total as f64 * voxel_cm3,
            volume.log.bundle_empty_voxels as f64 * voxel_cm3,
            kept as f64 * voxel_cm3,
        );
        let mut keys: Vec<&(String, u8)> = volume
            .log
            .displaced
            .keys()
            .chain(volume.log.displace_kept_tendon.keys())
            .collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            let moved = volume.log.displaced.get(key).copied().unwrap_or(0);
            let left = volume
                .log
                .displace_kept_tendon
                .get(key)
                .copied()
                .unwrap_or(0);
            if (moved + left) as f64 * voxel_cm3 < 0.005 {
                continue;
            }
            let _ = writeln!(
                r,
                "| {} | {} | {:.2} | {:.2} |",
                key.0,
                name_of(key.1),
                moved as f64 * voxel_cm3,
                left as f64 * voxel_cm3
            );
        }
    }

    // Composite.
    if !volume.log.composite.is_empty() {
        r.push_str("\n## Composite build\n\n| muscles | atlas largest section (cm²) | target (cm²) | linear scale across |\n|---|---|---|---|\n");
        for (m, atlas, target, scale) in &volume.log.composite {
            let _ = writeln!(
                r,
                "| {m} | {:.2} | {:.2} | {scale:.3} |",
                atlas * 1e-2,
                target * 1e-2
            );
        }
    }

    // Growth.
    let _ = writeln!(
        r,
        "\n## The space between the muscles\n\nThe envelope of the deep fascia holds {:.1} cm³. In the levels of the grow-to-budget rule, section by section: the space inside the envelope, the space no body claims (the atlas's gap), the filler left, its share of the inside, and how far the muscles grew into the gap (the geodesic distance from the nearest muscle up to which the gap became muscle, smoothed over ±5 mm along the arm; 0 where the gap was already within the budget), the neurovascular bundles' filler, which counts toward the budget, and the share of both. Every 10th layer, and the R14f levels:\n",
        volume.log.envelope_voxels as f64 * voxel_cm3
    );
    if let Some(deep) = &rules.envelope.deep_vessels {
        let _ = writeln!(
            r,
            "Drawn round the {} vessels known to run under it as well, after the muscles have grown, the envelope gains {:.1} cm³ of loose tissue and vessel channel; no muscle changes (`{}`).\n",
            deep.vessels.len(),
            volume.log.deep_vessel_voxels as f64 * voxel_cm3,
            deep.source,
        );
    }
    r.push_str("| z (mm) | level | inside (cm²) | gap (cm²) | filler left (cm²) | share | grown up to (mm) | bundles (cm²) | filler + bundles share |\n|---|---|---|---|---|---|---|---|---|\n");
    let step = (10.0 / grid.h).round().max(1.0) as usize;
    for (i, g) in volume.log.growth.iter().enumerate() {
        let near_level = R14F_LEVELS.iter().any(|&z| (z - g.z).abs() < 0.5 * grid.h);
        if i % step != 0 && !near_level {
            continue;
        }
        let _ = writeln!(
            r,
            "| {:.1} | {:.2} | {:.1} | {:.2} | {:.2} | {:.1} % | {} | {:.2} | {:.1} % |",
            g.z,
            volume.levels.level(g.z),
            g.inside * 1e-2,
            g.gap * 1e-2,
            g.filler * 1e-2,
            100.0 * g.filler / g.inside.max(1e-9),
            if g.reach.is_finite() {
                format!("{:.1}", g.reach)
            } else {
                "all".into()
            },
            g.bundles * 1e-2,
            100.0 * (g.filler + g.bundles) / g.inside.max(1e-9),
        );
    }

    // Sections against the atlas.
    let files: Vec<Surface> = R14F_FILES
        .iter()
        .map(|id| sources::atlas_surface(root, id))
        .collect::<Result<_, _>>()?;
    let refs: Vec<&Surface> = files.iter().collect();
    r.push_str("\n## Sections against the atlas (R14f section 1.2)\n\nThe atlas columns repeat R14f's measurement (its slicing script, now `arm_volume::section`, on the same 35 files at 0.25 mm): the convex hull of the muscle and bone sections, the sum of the muscles' areas, the bones', the area claimed twice and the hull less the union. The volume columns are the voxel layer nearest each level: the envelope of the deep fascia (the volume's counterpart of the hull), the muscles, the bones, the filler, the fat inside the envelope (axilla and elbow), and the whole arm with its fat and skin. Areas in cm².\n\n");
    r.push_str("| z | atlas hull | atlas muscle | atlas bone | atlas overlap | atlas void | void share | envelope | muscle | bone | filler | fat inside | filler + fat share | whole section | subcutaneous fat | skin |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    let fat_layer = volume.label("subcutaneous_fat");
    let skin_layer = volume.label("skin");
    let mut atlas_sections: Vec<Section> = Vec::new();
    for &z in &R14F_LEVELS {
        let s = section(&refs, z, 0.25);
        let muscle: f64 = s.areas[..32].iter().sum();
        let bone: f64 = s.areas[32..].iter().sum();
        let areas = layer_areas(volume, z);
        let env = envelope_area(volume, z);
        let filler = sum_kind(volume, &areas, &[Kind::Filler]);
        let inner_fat: f64 = areas
            .iter()
            .enumerate()
            .filter(|(l, _)| {
                volume.kind(*l as u8) == Some(Kind::Fat) && Some(*l as u8) != fat_layer
            })
            .map(|(_, a)| a)
            .sum();
        let _ = writeln!(
            r,
            "| {z:.0} | {:.1} | {:.1} | {:.1} | {:.2} | {:.1} | {:.0} % | {:.1} | {:.1} | {:.1} | {:.2} | {:.2} | {:.1} % | {:.1} | {:.1} | {:.1} |",
            s.hull * 1e-2,
            muscle * 1e-2,
            bone * 1e-2,
            s.overlap * 1e-2,
            s.void() * 1e-2,
            100.0 * s.void() / s.hull.max(1e-9),
            env * 1e-2,
            sum_kind(volume, &areas, &[Kind::Muscle]) * 1e-2,
            sum_kind(volume, &areas, &[Kind::Bone, Kind::Cartilage, Kind::Ligament]) * 1e-2,
            filler * 1e-2,
            inner_fat * 1e-2,
            100.0 * (filler + inner_fat) / env.max(1e-9),
            areas.iter().skip(1).sum::<f64>() * 1e-2,
            fat_layer.map_or(0.0, |l| areas[l as usize]) * 1e-2,
            skin_layer.map_or(0.0, |l| areas[l as usize]) * 1e-2,
        );
        atlas_sections.push(s);
    }

    // Fat share against MULTIS.
    let rows = sources::table(
        root,
        "reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv",
    )?;
    r.push_str("\n## The fat's share of the section against MULTIS\n\n| segment | level (z) | subcutaneous fat share here | MULTIS young lean men |\n|---|---|---|---|\n");
    for (segment, place, group) in [
        (
            "upper arm",
            rules
                .levels
                .upper_arm
                .get("central")
                .copied()
                .unwrap_or(0.57),
            "upper arm, central level; MULTIS in vivo men aged 18-35 with BMI 18.5-25",
        ),
        (
            "forearm",
            1.0 + rules.levels.forearm.get("central").copied().unwrap_or(0.55),
            "forearm, central level; MULTIS in vivo men aged 18-35 with BMI 18.5-25",
        ),
    ] {
        let z = volume.levels.height(place);
        let areas = layer_areas(volume, z);
        let total: f64 = areas.iter().skip(1).sum();
        let fat = fat_layer.map_or(0.0, |l| areas[l as usize]);
        let measured = rows
            .iter()
            .find(|((q, g), _)| q.starts_with("subcutaneous fat share") && g == group)
            .map_or("—".to_string(), |(_, row)| {
                format!("{:.3} (`{}`)", row.value, row.source_id)
            });
        let _ = writeln!(
            r,
            "| {segment} | {z:.0} | {:.3} | {measured} |",
            fat / total.max(1e-9)
        );
    }

    // Kobayashi.
    r.push_str("\n## Largest sections against Kobayashi et al. 2026\n\nThe largest anatomical cross-section of each muscle group along the atlas z, and its place as a share of the group's length from its upper end; the atlas columns from the atlas surfaces (sections every 2 mm), the volume's from its voxels.\n\n| muscles | atlas (cm²) | atlas place | volume (cm²) | volume place | measured (cm²) | measured place | source |\n|---|---|---|---|---|---|---|---|\n");
    for target in &rules.composite {
        let group: Vec<u8> = target
            .muscles
            .iter()
            .filter_map(|m| volume.label(m))
            .collect();
        let surfaces: Vec<Surface> = target
            .muscles
            .iter()
            .filter_map(|m| rules.bodies.iter().find(|b| &b.name == m))
            .filter_map(|b| b.atlas.as_ref())
            .map(|id| sources::atlas_surface(root, id))
            .collect::<Result<_, _>>()?;
        let srefs: Vec<&Surface> = surfaces.iter().collect();
        let zs: Vec<f64> = surfaces
            .iter()
            .flat_map(|s| s.vertices.iter().map(|v| v[2]))
            .collect();
        let (zlo, zhi) = (
            zs.iter().copied().fold(f64::INFINITY, f64::min),
            zs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        );
        let mut best = (0.0, zhi);
        let mut z = zhi;
        while z > zlo {
            let s = section(&srefs, z, 0.25);
            if s.union > best.0 {
                best = (s.union, z);
            }
            z -= 2.0;
        }
        let (area, place) = peak(volume, &group);
        let _ = writeln!(
            r,
            "| {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.1} | {:.2} | `{}` |",
            target.muscles.join(" + "),
            best.0 * 1e-2,
            (zhi - best.1) / (zhi - zlo),
            area * 1e-2,
            place,
            target.peak_section.value,
            target.peak_place.value,
            target.peak_section.source
        );
    }

    // Surfaces.
    let s = &built.surfaces;
    let triangles: usize = s.interfaces.values().map(|l| l.len()).sum();
    let _ = writeln!(
        r,
        "\n## Shared surfaces\n\nThe surfaces are drawn on {4} mm cells, each labelled by the most common of its voxels. {6} cells joined a bone or muscle to reconnect pieces that coarsening broke it into (a path of cells that hold some of its voxels), and {5} cells in stray pieces of a bone or muscle joined their neighbours. To make every label edge-manifold {7} cells were changed ({8} problems left). The result: {0} interfaces, {1} triangles, {2} vertices ({3} free, {9} on junction lines, {10} fixed where junction lines meet).\n",
        s.interfaces.len(),
        triangles,
        s.vertices.len(),
        s.classes[0],
        rules.grid.surface_cell_mm,
        built.cell_pieces_moved,
        built.cells_bridged,
        s.repaired,
        s.unrepaired,
        s.classes[1],
        s.classes[2],
    );
    // Checks.
    let all_closed = body_volume.values().all(|(_, c)| *c);
    let total: f64 = body_volume.values().map(|(v, _)| v).sum();
    let outer = {
        let mut list = Vec::new();
        for (&(a, _), tris) in &s.interfaces {
            if a == 0 {
                list.extend(tris.iter().map(|t| [t[0], t[2], t[1]]));
            }
        }
        enclosed_volume(&s.vertices, &list) * 1e-3
    };
    let one_label = counts.iter().sum::<usize>() == grid.len();
    let _ = writeln!(
        r,
        "**Checks.**\n\n- Every voxel carries exactly one label: {}.\n- Every label's surface is closed and consistently oriented (each edge used by exactly two of its triangles, in opposite directions): {}.\n- The volumes enclosed by the labels' surfaces add up to the volume inside the outer surface: {:.3} cm³ against {:.3} cm³ (difference {:.1e}), so the surfaces leave no gap and no overlap.\n- Each triangle belongs to one interface, seen from its two sides (by construction).\n",
        if one_label { "yes" } else { "**no**" },
        if all_closed { "yes" } else { "**no**" },
        total,
        outer,
        (total - outer).abs() / outer.max(1e-12),
    );

    // Quality.
    let current = current_surfaces(root)?;
    r.push_str("### Triangle quality of the builder's bodies\n\nFor each body: the shared surface built here, the atlas's own surface, and the surface the solver uses today (`models/arm/tissue.json`, after its overlap relaxation). Edge lengths in mm; angles in degrees; the radius ratio R/2r is 1 for an equilateral triangle and 1.21 for a right isosceles one; the last column is the coefficient of variation of the triangle areas.\n\n| body | surface | triangles | mean edge | edge CV | edge range | smallest angle | 5th pct smallest angle | mean smallest angle | under 20° | under 5° | radius ratio, 95th pct | area CV |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for name in &rules.output.builder_bodies {
        let Some(id) = volume.label(name) else {
            continue;
        };
        let (v, t, _) = s.body(id);
        let _ = writeln!(
            r,
            "{}",
            quality_row(name, "shared (this build)", &quality(&v, &t))
        );
        if let Some(atlas) = rules
            .bodies
            .iter()
            .find(|b| &b.name == name)
            .and_then(|b| b.atlas.as_ref())
        {
            let a = sources::atlas_surface(root, atlas)?;
            let _ = writeln!(
                r,
                "{}",
                quality_row(
                    name,
                    &format!("atlas {atlas}"),
                    &quality(&a.vertices, &a.triangles)
                )
            );
        }
        if let Some((_, q)) = current.get(name) {
            let _ = writeln!(r, "{}", quality_row(name, "tissue.json", q));
        }
    }

    // Interfaces of the builder's bodies.
    r.push_str("\n### Interfaces of the builder's bodies\n\nEach interface is one set of triangles (area in cm²).\n\n| body | neighbours (area) |\n|---|---|\n");
    for name in &rules.output.builder_bodies {
        let Some(id) = volume.label(name) else {
            continue;
        };
        let mut list: Vec<(String, f64)> = s
            .interfaces
            .iter()
            .filter(|((a, b), _)| *a == id || *b == id)
            .map(|((a, b), tris)| {
                let other = if *a == id { *b } else { *a };
                let area: f64 = tris
                    .iter()
                    .map(|t| {
                        let [p, q, w] = t.map(|i| s.vertices[i as usize]);
                        let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                        let v = [w[0] - p[0], w[1] - p[1], w[2] - p[2]];
                        let c = [
                            u[1] * v[2] - u[2] * v[1],
                            u[2] * v[0] - u[0] * v[2],
                            u[0] * v[1] - u[1] * v[0],
                        ];
                        0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
                    })
                    .sum();
                (name_of(other).to_string(), area * 1e-2)
            })
            .collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1));
        let text: Vec<String> = list.iter().map(|(n, a)| format!("{n} {a:.1}")).collect();
        let _ = writeln!(r, "| {name} | {} |", text.join("; "));
    }

    // The choices compared.
    if !others.is_empty() {
        let this = summary(volume, rules, filler, build);
        let mut all = vec![this];
        all.extend(others.iter().cloned());
        r.push_str("\n## The owner's choices compared\n\nThe same rules with the other choices (`--filler`, `--build`). Volumes of the builder's muscles and of the filler in cm³; at mid-humerus (z 1183) the space inside the fascia, its muscle and filler, and the whole section, cm²; the largest sections, cm².\n\n");
        let head: Vec<String> = all
            .iter()
            .map(|s| format!("filler {:?}, build {:?}", s.filler, s.build).to_lowercase())
            .collect();
        let _ = writeln!(r, "| quantity | {} |", head.join(" | "));
        let _ = writeln!(r, "|---|{}", "---|".repeat(all.len()));
        let mut names: Vec<String> = rules
            .output
            .builder_bodies
            .iter()
            .filter(|n| {
                rules
                    .bodies
                    .iter()
                    .any(|b| &b.name == *n && b.kind == Kind::Muscle)
            })
            .cloned()
            .collect();
        names.extend(rules.gaps.iter().map(|g| g.name.clone()));
        names.extend(rules.layers.iter().map(|l| l.name.clone()));
        for n in &names {
            let cells: Vec<String> = all
                .iter()
                .map(|s| s.volumes.get(n).map_or("—".into(), |v| format!("{v:.1}")))
                .collect();
            let _ = writeln!(r, "| {n} (cm³) | {} |", cells.join(" | "));
        }
        for (label, f) in [
            ("inside the fascia at z 1183 (cm²)", 0usize),
            ("muscle at z 1183 (cm²)", 1),
            ("filler at z 1183 (cm²)", 2),
            ("whole section at z 1183 (cm²)", 3),
        ] {
            let cells: Vec<String> = all
                .iter()
                .map(|s| {
                    format!(
                        "{:.1}",
                        [s.mid_inside, s.mid_muscle, s.mid_filler, s.mid_section][f]
                    )
                })
                .collect();
            let _ = writeln!(r, "| {label} | {} |", cells.join(" | "));
        }
        for (i, target) in rules.composite.iter().enumerate() {
            let cells: Vec<String> = all
                .iter()
                .map(|s| {
                    s.peaks
                        .get(i)
                        .map_or("—".into(), |p| format!("{:.2} at {:.2}", p.1 * 1e-2, p.2))
                })
                .collect();
            let _ = writeln!(
                r,
                "| largest section, {} (measured {:.1}) | {} |",
                target.muscles.join(" + "),
                target.peak_section.value,
                cells.join(" | ")
            );
        }
    }
    let _ = atlas_sections;
    Ok(r)
}
