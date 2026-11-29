//! The laboratory of the chapter "What a muscle is": an atlas muscle cut
//! across by a plane, read through the lab's controls, readouts, scene and
//! plots.
//!
//! No force or area of the lab is typed in here. Volumes are measured again
//! on the atlas's own files with `biomech`, fibre lengths and the measured
//! volumes are read from the tables in `reference/measurements`, the
//! specific tension from the arm model (58.7 N/cm² since the cleanup pass;
//! the published 50.8 from its table, for the chapter's comparison), and
//! everything else is worked out from those.
//! What is typed in is how the chapter prints those results.

// The helpers the arm model's own tests use to read the measurement tables.
// Some of them index into the model's lists, which nothing else here does.
#[allow(clippy::indexing_slicing)]
#[path = "../../biomech_arm/tests/common/mod.rs"]
mod common;

use std::path::Path;

use biomech::geometry::obj::parse_obj;
use biomech_labs::view::{ControlKind, Frame, Item, PlotData, Role, Series, SeriesKind};
use biomech_labs::{create, Lab};
use common::{measurements, number, row, TestResult};

type Failure = Box<dyn std::error::Error>;

const LAB: &str = "muscle-cross-section";

/// One muscle of the lab: what the lab calls it, its atlas surface, the
/// atlas surfaces of its other heads, its row in the fibre-length table and
/// its row in the table of measured volumes.
struct Muscle {
    name: &'static str,
    surface: &'static str,
    other_heads: &'static [&'static str],
    fibre_row: &'static str,
    volume_row: &'static str,
}

const MUSCLES: [Muscle; 4] = [
    Muscle {
        name: "Biceps, long head",
        surface: "FJ1478",
        other_heads: &["FJ1512"],
        fibre_row: "BIClong",
        volume_row: "BIC",
    },
    Muscle {
        name: "Brachialis",
        surface: "FJ1486",
        other_heads: &[],
        fibre_row: "BRA",
        volume_row: "BRA",
    },
    Muscle {
        name: "Brachioradialis",
        surface: "FJ1487",
        other_heads: &[],
        fibre_row: "BRD",
        volume_row: "BRD",
    },
    Muscle {
        name: "Triceps, long head",
        surface: "FJ1479",
        other_heads: &["FJ1477", "FJ1480"],
        fibre_row: "TRIlong",
        volume_row: "TRI",
    },
];

fn readout(frame: &Frame, label: &str) -> Result<f64, Failure> {
    frame
        .readouts
        .iter()
        .find(|readout| readout.label == label)
        .map(|readout| readout.value)
        .ok_or_else(|| format!("no readout `{label}`").into())
}

fn plot<'a>(frame: &'a Frame, name: &str) -> Result<&'a PlotData, Failure> {
    frame
        .plots
        .iter()
        .find(|plot| plot.name == name)
        .ok_or_else(|| format!("no plot `{name}`").into())
}

/// The series of one kind whose label starts with `starts`.
fn series<'a>(plot: &'a PlotData, kind: SeriesKind, starts: &str) -> Result<&'a Series, Failure> {
    plot.series
        .iter()
        .find(|series| series.kind == kind && series.label.starts_with(starts))
        .ok_or_else(|| format!("plot `{}` has no series `{starts}…`", plot.name).into())
}

/// Chooses a muscle by the name the choice control gives it.
fn choose(lab: &mut dyn Lab, muscle: &str) -> TestResult {
    let options = lab
        .describe()
        .controls
        .into_iter()
        .find(|control| control.name == "muscle")
        .and_then(|control| match control.kind {
            ControlKind::Choice { options } => Some(options),
            ControlKind::Range { .. } => None,
        })
        .ok_or("the lab has no muscle choice")?;
    let index = options
        .iter()
        .position(|option| option == muscle)
        .ok_or_else(|| format!("the lab offers no muscle `{muscle}`"))?;
    lab.set("muscle", index as f64)?;
    Ok(())
}

/// Volume enclosed by a surface of the anatomy atlas as the atlas gives it,
/// in cubic centimetres.
fn atlas_volume(file_id: &str) -> Result<f64, Failure> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/atlas/bodyparts3d/original/release4.0_isa_obj99")
        .join(format!("{file_id}.obj"));
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    // The atlas works in millimetres.
    Ok(parse_obj(&text)?.signed_volume() / 1000.0)
}

/// Optimal fibre length in the table of Holzbaur et al. (2005), in centimetres.
fn published_fibre_length(abbreviation: &str) -> Result<f64, Failure> {
    let table = measurements("b_holzbaur2005_table1_muscle_parameters.csv")?;
    let found = row(&table, "abbreviation", abbreviation)?;
    Ok(100.0 * number(found, "optimal_fiber_length_m")?)
}

/// The specific tension of Saul et al. (2015), in newtons per square centimetre.
fn published_tension() -> Result<f64, Failure> {
    let table = measurements("b_specific_tension_used_by_models.csv")?;
    let found = row(&table, "source_id", "saul2015")?;
    assert_eq!(
        found.get("specific_tension_orig_unit").map(String::as_str),
        Some("N/cm2")
    );
    number(found, "specific_tension_orig")
}

/// The arm model's specific tension, N/cm², as the lab reads it: the tissue
/// definition's constant, which is the line model's own
/// (`models/arm/spec.toml`, `[specific_tension]`; both checked).
fn specific_tension() -> Result<f64, Failure> {
    let tissue = biomech_arm::tissue_definition::TissueDefinition::atlas()?
        .constants
        .specific_tension
        .value;
    let spec = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models/arm/spec.toml"),
    )?;
    let line: f64 = spec
        .split("[specific_tension]")
        .nth(1)
        .and_then(|rest| rest.lines().find(|l| l.starts_with("pa = ")))
        .and_then(|l| l.trim_start_matches("pa = ").trim().parse().ok())
        .ok_or("spec.toml has no [specific_tension] pa")?;
    assert_eq!(tissue, line, "the tissue's and the line model's tension");
    Ok(tissue * 1e-4)
}

/// The shortest and longest optimal fascicle of the long head of biceps
/// among the specimens of Murray et al. (2000), in centimetres.
fn published_range() -> Result<(f64, f64), Failure> {
    let table = measurements("b_murray2000_table3_published_architecture.csv")?;
    let found = table
        .iter()
        .find(|row| {
            row.get("muscle").map(String::as_str) == Some("biceps brachii long head")
                && row
                    .get("study_as_printed")
                    .is_some_and(|study| study.starts_with("this study"))
        })
        .ok_or("no row for the long head of biceps")?;
    Ok((
        100.0 * number(found, "optimal_fascicle_length_min_m")?,
        100.0 * number(found, "optimal_fascicle_length_max_m")?,
    ))
}

fn close(found: f64, expected: f64, relative: f64) -> bool {
    (found - expected).abs() <= relative * expected.abs()
}

/// What the book's viewer shows for a readout: three decimals below 10, two
/// below 100 and one above.
fn shown(value: f64) -> String {
    let decimals = if value.abs() >= 100.0 {
        1
    } else if value.abs() >= 10.0 {
        2
    } else {
        3
    };
    format!("{value:.decimals$}")
}

#[test]
fn the_worked_example_is_what_the_lab_reads_out() -> TestResult {
    let lab = create(LAB)?;
    let frame = lab.frame();
    // The long head of biceps: the volume inside its atlas surface, the
    // fibre length of the published table and the published specific tension.
    let volume = atlas_volume("FJ1478")?;
    let fibre_length = published_fibre_length("BIClong")?;
    let tension = specific_tension()?;
    let cross_section = volume / fibre_length;
    let force = tension * cross_section;

    let found = |label: &str| readout(&frame, label);
    assert!(close(found("Volume inside the surface")?, volume, 1e-9));
    assert!(close(found("Optimal fibre length")?, fibre_length, 1e-12));
    assert!(close(found("Specific tension")?, tension, 1e-12));
    assert!(close(
        found("Physiological cross-sectional area")?,
        cross_section,
        1e-9
    ));
    assert!(close(found("Maximum isometric force")?, force, 1e-9));

    // The chapter's table, to the figures it prints.
    assert_eq!(format!("{volume:.1}"), "95.5");
    assert_eq!(format!("{fibre_length:.1}"), "11.6");
    assert_eq!(format!("{tension:.1}"), "58.7");
    assert_eq!(format!("{cross_section:.2}"), "8.23");
    assert_eq!(format!("{force:.0}"), "483");
    // Done by hand with the rounded figures it comes to the same.
    assert_eq!(format!("{:.2}", 95.5_f64 / 11.6), "8.23");
    assert_eq!(format!("{:.0}", 8.23_f64 * 58.7), "483");
    // The published model's 50.8, which the chapter sets beside it.
    assert_eq!(format!("{:.1}", published_tension()?), "50.8");
    assert_eq!(format!("{:.0}", 8.23_f64 * 50.8), "418");
    Ok(())
}

#[test]
fn the_fibre_length_slider_trades_cross_section_against_length() -> TestResult {
    let mut lab = create(LAB)?;
    let volume = atlas_volume("FJ1478")?;
    let published = published_fibre_length("BIClong")?;
    let tension = specific_tension()?;
    // Half the fibre length, and the two ends of the range measured in six
    // cadaver arms: 7.8 and 16.6 cm are 67 % and 143 % of the 11.6 cm.
    let (shortest, longest) = published_range()?;
    assert_eq!(format!("{:.0}", 100.0 * shortest / published), "67");
    assert_eq!(format!("{:.0}", 100.0 * longest / published), "143");
    for (percent, area_shown, force_shown) in [
        (50.0, "16.46", "966.1"),
        (67.0, "12.28", "721.0"),
        (143.0, "5.755", "337.8"),
    ] {
        lab.set("fibre", percent)?;
        let frame = lab.frame();
        let fibre_length = published * percent / 100.0;
        assert!(close(
            readout(&frame, "Optimal fibre length")?,
            fibre_length,
            1e-12
        ));
        let cross_section = readout(&frame, "Physiological cross-sectional area")?;
        let force = readout(&frame, "Maximum isometric force")?;
        assert!(close(cross_section, volume / fibre_length, 1e-9));
        assert!(close(force, tension * volume / fibre_length, 1e-9));
        // Whatever the fibre length, cross-section times length is the volume.
        assert!(close(cross_section * fibre_length, volume, 1e-9));
        assert_eq!(shown(cross_section), area_shown);
        assert_eq!(shown(force), force_shown);

        // The dashed block on the first plot is one fibre long and as tall
        // as the physiological cross-section, so it holds the same volume.
        let block = series(plot(&frame, "area")?, SeriesKind::Exact, "The same volume")?;
        let (mut low, mut high, mut top) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
        for [x, y] in &block.points {
            low = low.min(*x);
            high = high.max(*x);
            top = top.max(*y);
        }
        assert!(close(high - low, fibre_length, 1e-9));
        assert!(close(top, cross_section, 1e-12));
    }
    Ok(())
}

#[test]
fn adding_up_the_cuts_along_a_muscle_gives_its_volume() -> TestResult {
    // Two independent measurements of one surface: its enclosed volume, from
    // the tetrahedra under its triangles, and the areas of plane cuts
    // through it, added up along its length (Cavalieri's principle).
    let mut lab = create(LAB)?;
    for muscle in &MUSCLES {
        choose(lab.as_mut(), muscle.name)?;
        let frame = lab.frame();
        let volume = readout(&frame, "Volume inside the surface")?;
        let length = readout(&frame, "Length of the surface")?;

        // Through the slider: the cut at the middle of each of 200 slices.
        let slices = 200;
        let thickness = length / f64::from(slices);
        let mut sum = 0.0;
        for slice in 0..slices {
            let middle = f64::from(slice) + 0.5;
            lab.set("cut", 100.0 * middle / f64::from(slices))?;
            let frame = lab.frame();
            assert!(close(
                readout(&frame, "Cut: distance from the origin end")?,
                thickness * middle,
                1e-9
            ));
            sum += readout(&frame, "Cut: area")? * thickness;
        }
        assert!(
            close(sum, volume, 2e-3),
            "{}: the cuts add up to {sum} cm³, the surface encloses {volume} cm³",
            muscle.name
        );

        // Through the plots: the area curve by the trapezium rule, and the
        // running total the lab draws from it.
        let frame = lab.frame();
        let areas = &series(plot(&frame, "area")?, SeriesKind::Model, "Area of the cut")?.points;
        let under: f64 = areas
            .windows(2)
            .filter_map(|pair| match pair {
                [[x0, y0], [x1, y1]] => Some(0.5 * (y0 + y1) * (x1 - x0)),
                _ => None,
            })
            .sum();
        assert!(
            close(under, volume, 2e-3),
            "{}: {under} against {volume}",
            muscle.name
        );
        let filled = &series(plot(&frame, "volume")?, SeriesKind::Model, "Volume from")?.points;
        let [end, total] = *filled.last().ok_or("the running total is empty")?;
        assert!(close(end, length, 1e-12) && close(total, under, 1e-9));
        // It never falls: every slice adds volume.
        assert!(filled.windows(2).all(|pair| match pair {
            [[_, before], [_, after]] => after >= before,
            _ => true,
        }));
    }
    Ok(())
}

#[test]
fn each_surface_holds_the_volume_the_atlas_gives_it() -> TestResult {
    let mut lab = create(LAB)?;
    for muscle in &MUSCLES {
        choose(lab.as_mut(), muscle.name)?;
        let frame = lab.frame();
        let in_atlas = atlas_volume(muscle.surface)?;
        let in_lab = readout(&frame, "Volume inside the surface")?;
        // The long head of biceps is the atlas surface itself. The other
        // three are simplified and then brought back to the atlas volume,
        // which they hold to a hundredth of a millimetre in every position.
        let allowed = if muscle.surface == "FJ1478" {
            1e-9
        } else {
            1e-4
        };
        assert!(
            close(in_lab, in_atlas, allowed),
            "{}: {in_lab} cm³ in the lab, {in_atlas} cm³ in the atlas",
            muscle.name
        );
        // The whole muscle: this surface and its other heads. The lab holds
        // the other heads' volumes to a hundredth of a cubic centimetre.
        let mut others = 0.0;
        for head in muscle.other_heads {
            others += atlas_volume(head)?;
        }
        let whole = readout(&frame, "Whole muscle in the atlas")?;
        let rounding = 0.005 * muscle.other_heads.len() as f64 + 1e-9;
        assert!(
            (whole - (in_lab + others)).abs() <= rounding,
            "{}: whole muscle {whole} cm³ against {}",
            muscle.name,
            in_lab + others
        );
    }
    Ok(())
}

#[test]
fn every_muscle_gets_its_force_from_its_volume_and_its_published_fibre_length() -> TestResult {
    let mut lab = create(LAB)?;
    let tension = specific_tension()?;
    // What the chapter's steps quote for each muscle, as the viewer shows
    // it: volume, fibre length, cross-section and force.
    let quoted = [
        ["95.46", "11.60", "8.229", "483.0"],
        ["76.71", "8.600", "8.920", "523.6"],
        ["79.09", "17.30", "4.572", "268.4"],
        ["133.2", "13.40", "9.943", "583.7"],
    ];
    for (muscle, expected) in MUSCLES.iter().zip(quoted) {
        choose(lab.as_mut(), muscle.name)?;
        let frame = lab.frame();
        let volume = readout(&frame, "Volume inside the surface")?;
        let fibre_length = published_fibre_length(muscle.fibre_row)?;
        let cross_section = readout(&frame, "Physiological cross-sectional area")?;
        let force = readout(&frame, "Maximum isometric force")?;
        assert!(close(
            readout(&frame, "Optimal fibre length")?,
            fibre_length,
            1e-12
        ));
        assert!(close(cross_section, volume / fibre_length, 1e-12));
        assert!(close(force, tension * volume / fibre_length, 1e-12));
        let found = [volume, fibre_length, cross_section, force].map(shown);
        assert_eq!(found, expected.map(String::from), "{}", muscle.name);
    }
    Ok(())
}

#[test]
fn the_cut_is_wide_in_the_belly_and_thin_at_the_tendons() -> TestResult {
    let mut lab = create(LAB)?;
    let frame = lab.frame();
    // The cut starts half way along the long head of biceps.
    let length = readout(&frame, "Length of the surface")?;
    assert_eq!(shown(length), "35.25");
    assert_eq!(
        shown(readout(&frame, "Cut: distance from the origin end")?),
        "17.63"
    );
    assert_eq!(shown(readout(&frame, "Cut: area")?), "7.840");
    let largest = readout(&frame, "Largest area of any cut")?;
    assert_eq!(shown(largest), "7.886");
    // No straight cut is as large as the physiological cross-section.
    assert!(largest < readout(&frame, "Physiological cross-sectional area")?);
    let areas = &series(plot(&frame, "area")?, SeriesKind::Model, "Area of the cut")?.points;
    assert!(areas
        .iter()
        .all(|[_, area]| *area <= largest && *area >= 0.0));

    lab.set("cut", 51.5)?;
    let moved = lab.frame();
    assert_eq!(
        shown(readout(&moved, "Cut: distance from the origin end")?),
        "18.15"
    );
    assert!(close(readout(&moved, "Cut: area")?, largest, 1e-9));
    lab.set("cut", 10.0)?;
    assert_eq!(shown(readout(&lab.frame(), "Cut: area")?), "0.181");

    // The thick part, where the cut is at least a tenth of the largest, and
    // the two thin ends beside it, which the atlas draws as tendon.
    let thick = |[_, area]: &[f64; 2]| *area >= 0.1 * largest;
    let widest = areas
        .iter()
        .position(|[_, area]| *area == largest)
        .ok_or("the largest cut is not on the curve")?;
    let from = areas
        .iter()
        .take(widest)
        .rposition(|point| !thick(point))
        .map_or(0, |index| index + 1);
    let to = areas
        .iter()
        .skip(widest)
        .position(|point| !thick(point))
        .map_or(areas.len() - 1, |index| widest + index - 1);
    let at = |index: usize| -> Result<f64, Failure> {
        let [distance, _] = areas.get(index).ok_or("no such station")?;
        Ok(*distance)
    };
    let filled = &series(plot(&frame, "volume")?, SeriesKind::Model, "Volume from")?.points;
    let upto = |index: usize| -> Result<f64, Failure> {
        let [_, volume] = filled.get(index).ok_or("no such station")?;
        Ok(*volume)
    };
    let total = upto(filled.len() - 1)?;
    assert_eq!(format!("{:.1}", at(from)?), "9.5");
    assert_eq!(format!("{:.1}", length - at(to)?), "7.6");
    assert_eq!(format!("{:.1}", at(to)? - at(from)?), "18.2");
    let thin_ends = upto(from)? + (total - upto(to)?);
    assert_eq!(format!("{thin_ends:.1}"), "5.6");
    assert_eq!(format!("{:.0}", 100.0 * thin_ends / total), "6");
    // The fibres are about two thirds as long as the thick part.
    let fibres = published_fibre_length("BIClong")?;
    assert!(close(fibres / (at(to)? - at(from)?), 2.0 / 3.0, 0.05));
    Ok(())
}

#[test]
fn the_measured_volumes_are_those_of_the_published_table() -> TestResult {
    let table = measurements("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")?;
    let mut lab = create(LAB)?;
    let mut outside = Vec::new();
    for muscle in &MUSCLES {
        choose(lab.as_mut(), muscle.name)?;
        let frame = lab.frame();
        let found = row(&table, "abbreviation", muscle.volume_row)?;
        assert_eq!(
            found.get("volume_mean_orig_unit").map(String::as_str),
            Some("cm3")
        );
        let mean = number(found, "volume_mean_orig")?;
        let deviation = number(found, "volume_sd_orig")?;
        assert_eq!(readout(&frame, "Whole muscle measured: mean")?, mean);
        assert_eq!(readout(&frame, "Whole muscle measured: SD")?, deviation);

        // The markers stand at the end of the muscle, where the running
        // total has reached the whole volume.
        let length = readout(&frame, "Length of the surface")?;
        let volumes = plot(&frame, "volume")?;
        let mut marked: Vec<f64> = Vec::new();
        for series in &volumes.series {
            if series.kind != SeriesKind::Measured {
                continue;
            }
            assert_eq!(series.source.as_deref(), Some("holzbaur2007vol"));
            for [x, y] in &series.points {
                assert!(close(*x, length, 1e-12));
                marked.push(*y);
            }
        }
        marked.sort_by(f64::total_cmp);
        assert_eq!(marked.len(), 3);
        for (found, expected) in marked
            .iter()
            .zip([mean - deviation, mean, mean + deviation])
        {
            assert!(close(*found, expected, 1e-12));
        }

        // A head of a larger muscle is compared through a dashed line at
        // the atlas volume of the whole muscle.
        let whole = readout(&frame, "Whole muscle in the atlas")?;
        let line = volumes
            .series
            .iter()
            .find(|series| series.kind == SeriesKind::Exact);
        assert_eq!(
            line.is_none(),
            muscle.other_heads.is_empty(),
            "{}",
            muscle.name
        );
        if let Some(line) = line {
            assert!(line
                .points
                .iter()
                .all(|[_, volume]| close(*volume, whole, 1e-12)));
        }
        if (whole - mean).abs() > deviation {
            outside.push(muscle.name);
        }
    }
    // Of the four, only the atlas's brachialis lies more than one standard
    // deviation from the mean of the ten adults.
    assert_eq!(outside, ["Brachialis"]);
    Ok(())
}

/// Total area of the triangles of a drawn surface, in square metres.
fn drawn_area(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    triangles
        .iter()
        .filter_map(|triangle| {
            let [a, b, c] = triangle.map(|index| vertices.get(index as usize).copied());
            let ([ax, ay, az], [bx, by, bz], [cx, cy, cz]) = (a?, b?, c?);
            let (ux, uy, uz) = (bx - ax, by - ay, bz - az);
            let (vx, vy, vz) = (cx - ax, cy - ay, cz - az);
            let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
            Some(0.5 * (nx * nx + ny * ny + nz * nz).sqrt())
        })
        .sum()
}

#[test]
fn the_scene_shows_the_chosen_muscle_on_its_bones_and_the_cut_three_times_life_size() -> TestResult
{
    let mut lab = create(LAB)?;
    // Four bones and the four muscles, each sent once.
    assert_eq!(lab.assets().len(), 8);
    for muscle in &MUSCLES {
        choose(lab.as_mut(), muscle.name)?;
        for cut in [20.0, 37.5, 50.0, 62.5, 80.0] {
            lab.set("cut", cut)?;
            let frame = lab.frame();
            let placed: Vec<(&str, Role)> = frame
                .scene
                .iter()
                .filter_map(|item| match item {
                    Item::Asset { name, role, .. } => Some((name.as_str(), *role)),
                    _ => None,
                })
                .collect();
            let muscles: Vec<&str> = placed
                .iter()
                .filter(|(_, role)| *role == Role::Muscle)
                .map(|(name, _)| *name)
                .collect();
            assert_eq!(muscles, [muscle.surface]);
            let bones = placed.iter().filter(|(_, role)| *role == Role::Bone);
            assert_eq!(bones.count(), 4);

            // Among the purple surfaces is the cut itself, flat and three
            // times life size: nine times the area the readout gives.
            let area = 1e-4 * readout(&frame, "Cut: area")?;
            let drawn: Vec<f64> = frame
                .scene
                .iter()
                .filter_map(|item| match item {
                    Item::Mesh {
                        vertices,
                        triangles,
                        role: Role::Accent,
                    } => Some(drawn_area(vertices, triangles)),
                    _ => None,
                })
                .collect();
            assert!(
                drawn.iter().any(|drawn| close(*drawn, 9.0 * area, 1e-6)),
                "{} at {cut} %: drawn {drawn:?}, cut {area}",
                muscle.name
            );
            // The label over the drawing gives the same distance and area.
            let wanted = format!(
                "cut at {:.1} cm: {:.2} cm²",
                readout(&frame, "Cut: distance from the origin end")?,
                readout(&frame, "Cut: area")?
            );
            assert!(frame.scene.iter().any(|item| matches!(
                item,
                Item::Label { text, .. } if *text == wanted
            )));
            assert!(frame.notice.is_empty());
        }
    }
    Ok(())
}

#[test]
fn playing_slides_the_cut_to_the_insertion_end_and_back() -> TestResult {
    let mut lab = create(LAB)?;
    let length = readout(&lab.frame(), "Length of the surface")?;
    let volume = readout(&lab.frame(), "Volume inside the surface")?;
    let distance = |lab: &dyn Lab| readout(&lab.frame(), "Cut: distance from the origin end");
    assert!(close(distance(lab.as_ref())?, 0.5 * length, 1e-12));
    // The whole way there and back takes 30 s: a fifth of the length in 3 s.
    lab.advance(3.0)?;
    assert!(close(distance(lab.as_ref())?, 0.7 * length, 1e-9));
    lab.advance(4.5)?;
    assert!(close(distance(lab.as_ref())?, length, 1e-9));
    assert!(readout(&lab.frame(), "Cut: area")? < 1e-6);
    lab.advance(7.5)?;
    assert!(close(distance(lab.as_ref())?, 0.5 * length, 1e-9));
    lab.advance(15.0)?;
    assert!(close(distance(lab.as_ref())?, 0.5 * length, 1e-9));
    // Nothing about the muscle changes while the cut moves.
    assert_eq!(readout(&lab.frame(), "Volume inside the surface")?, volume);
    lab.reset();
    assert_eq!(lab.frame().time, 0.0);
    assert!(close(distance(lab.as_ref())?, 0.5 * length, 1e-12));
    Ok(())
}
