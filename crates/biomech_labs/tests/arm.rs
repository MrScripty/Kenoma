//! The whole-arm labs: the model built from the anatomy atlas, read through
//! each lab's controls, readouts and plots.
//!
//! Nothing here types in a force, torque or energy of the model. Expected
//! values are worked out from the model file with `biomech_arm`, or come
//! from the tables of published measurements in `reference/measurements`.
//! The one exception holds the numbers a chapter quotes from a lab's runs,
//! which are typed as the chapter prints them (`Quotes`).

#![allow(clippy::indexing_slicing)] // see the biomech crate root

// The helpers the arm model's own tests use to read the measurement tables
// and to evaluate the model.
#[path = "../../biomech_arm/tests/common/mod.rs"]
mod common;
// Where a viewer would show each point and label of a scene.
mod layout;

use std::collections::HashMap;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::model::{ModelError, Tendon};
use biomech::muscle::curves::active_force_length;
use biomech::task::{Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use biomech_labs::view::{
    Camera, ControlKind, Frame, Item, MeshAsset, PlotData, Role, Series, SeriesKind,
    CALLOUT_CLEARANCE, CALLOUT_MARGIN,
};
use biomech_labs::{create, Lab};
use common::{measurements, moment_arm, number, path_length, pose, row, TestResult};
use layout::{
    bounding_box, callout_labels, check_view_in, drawn_points, in_pixels, on_screen, overlap,
    overlapping_labels, phone_view, view_of, PHONE_VIEW_WIDTHS, TYPICAL_LETTER_WIDTH,
};
use nalgebra::{DVector, Vector3};

type Failure = Box<dyn std::error::Error>;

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

/// The value of a plotted curve at `x`, which must be one of its points.
fn at(series: &Series, x: f64) -> Result<f64, Failure> {
    series
        .points
        .iter()
        .find(|point| (point[0] - x).abs() < 1e-9)
        .map(|point| point[1])
        .ok_or_else(|| format!("`{}` has no point at {x}", series.label).into())
}

/// The options of a lab's choice control.
fn options(lab: &dyn Lab, control: &str) -> Result<Vec<String>, Failure> {
    lab.describe()
        .controls
        .into_iter()
        .find(|found| found.name == control)
        .and_then(|found| match found.kind {
            ControlKind::Choice { options } => Some(options),
            ControlKind::Range { .. } => None,
        })
        .ok_or_else(|| format!("no choice control `{control}`").into())
}

/// The text of every label of a frame: those anchored in the scene and
/// those the viewers set beside the drawing.
fn labels(frame: &Frame) -> Vec<&str> {
    frame
        .scene
        .iter()
        .flat_map(|item| match item {
            Item::Label { text, .. } => vec![text.as_str()],
            Item::Callouts { labels, .. } => {
                labels.iter().map(|label| label.text.as_str()).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}

fn atlas_definition() -> Result<ArmDefinition, Failure> {
    Ok(serde_json::from_str(ATLAS_ARM_JSON)?)
}

/// Sets a choice control to the option with this text.
fn choose(lab: &mut dyn Lab, control: &str, option: &str) -> TestResult {
    let index = options(lab, control)?
        .iter()
        .position(|found| found == option)
        .ok_or_else(|| format!("`{control}` has no option `{option}`"))?;
    lab.set(control, index as f64)?;
    Ok(())
}

// ------------------------------------------------- what a viewer would show
/// The sizes, in pixels, of the 3D view as the book lays it out beside the
/// controls on a wide page and above them on a narrow one, and of the
/// desktop application's view in a window of its default size.
const VIEW_SIZES: [[f64; 2]; 3] = [[460.0, 438.0], [340.0, 324.0], [700.0, 420.0]];
/// Of those, the views in which a column of labels has room beside the arm
/// seen from the lab's own direction: all but the phone's, where the
/// longest labels reach a little over the arm.
const ROOMY_VIEW_SIZES: [[f64; 2]; 2] = [[460.0, 438.0], [700.0, 420.0]];
/// Directions, as azimuth and elevation in degrees added to the lab's own,
/// from which a reader may turn to look: from the other three sides, from
/// well above, from below and from a slant.
const TURNED: [[f64; 2]; 6] = [
    [90.0, 0.0],
    [180.0, 0.0],
    [-90.0, 0.0],
    [30.0, 70.0],
    [140.0, -55.0],
    [-135.0, 25.0],
];

/// Controls to set, by name, and the value to give each.
type Settings = &'static [(&'static str, f64)];

/// Checks one state of a lab: everything drawn is inside the view the lab
/// asks for, with room to spare, and no two labels are drawn over one
/// another; and, seen from the lab's own direction and turned far from it,
/// its callouts keep clear of the arm (see [`check_callouts`]).
fn check_view(lab: &dyn Lab, assets: &[MeshAsset], state: &str) -> TestResult {
    check_view_in(lab, assets, state, &VIEW_SIZES)?;
    check_callouts(lab, assets, state)
}

/// Everything a frame draws apart from its labels, as points in a view of
/// this size: the arm, as seen from in front of the camera.
fn drawing_in_pixels(
    frame: &Frame,
    assets: &[MeshAsset],
    camera: &Camera,
    size: [f64; 2],
) -> Vec<[f64; 2]> {
    let mut drawn = frame.clone();
    drawn
        .scene
        .retain(|item| !matches!(item, Item::Label { .. } | Item::Callouts { .. }));
    drawn_points(&drawn, assets)
        .iter()
        .filter_map(|at| in_pixels(camera, size, at))
        .collect()
}

/// Checks the callouts of one state of a lab, in every size of view, seen
/// from the lab's own direction and from each of [`TURNED`]: no label is
/// drawn over another, the callouts lie inside the view, and the points they
/// keep clear of mark out everything drawn, to within a pixel and a half
/// (a muscle's path bends round its wrapping surfaces a little outside the
/// points that lead it). Wherever the side of the drawing the column goes
/// on has room for the widest label as the viewers draw it, no label covers
/// the box round what is drawn; seen from the lab's own direction, except
/// in a phone's view, there is that room.
fn check_callouts(lab: &dyn Lab, assets: &[MeshAsset], state: &str) -> TestResult {
    let frame = lab.frame();
    let own = view_of(lab);
    let directions = std::iter::once([0.0, 0.0]).chain(TURNED);
    for [azimuth, elevation] in directions {
        let camera = Camera {
            azimuth: own.azimuth + azimuth,
            elevation: own.elevation + elevation,
            ..own
        };
        let turned = format!(
            "{state}, seen from {azimuth:+}° round and {elevation:+}° up from the lab's own view"
        );
        for size in VIEW_SIZES {
            let [width, height] = size;
            let in_view = format!("{turned}, in a view of {width} by {height} pixels");
            if let Some(found) = overlapping_labels(&frame, &camera, size) {
                return Err(format!("{turned}: {found}").into());
            }
            let drawing = drawing_in_pixels(&frame, assets, &camera, size);
            for (labels, marked) in callout_labels(&frame, &camera, size, TYPICAL_LETTER_WIDTH) {
                for label in &labels {
                    let [left, top, right, bottom] = label.edges;
                    assert!(
                        left >= CALLOUT_MARGIN - 1e-9
                            && top >= CALLOUT_MARGIN - 1e-9
                            && right <= width - CALLOUT_MARGIN + 1e-9
                            && bottom <= height - CALLOUT_MARGIN + 1e-9,
                        "{in_view}: `{}` is not inside the view",
                        label.text
                    );
                }
                let (Some(drawn), Some(marked)) = (bounding_box(&drawing), marked) else {
                    continue;
                };
                assert!(
                    drawn[0] >= marked[0] - 1.5 && drawn[2] <= marked[2] + 1.5,
                    "{in_view}: the drawing reaches from {:.1} to {:.1} pixels across, the \
                     points the labels keep clear of from {:.1} to {:.1}",
                    drawn[0],
                    drawn[2],
                    marked[0],
                    marked[2]
                );
                // The box as the viewers cut it to the view.
                let (left, right) = (marked[0].clamp(0.0, width), marked[2].clamp(0.0, width));
                let room = left.max(width - right);
                let widest = labels
                    .iter()
                    .map(|label| label.edges[2] - label.edges[0])
                    .fold(0.0, f64::max);
                let roomy = room >= widest + CALLOUT_CLEARANCE + CALLOUT_MARGIN;
                if azimuth == 0.0 && elevation == 0.0 && ROOMY_VIEW_SIZES.contains(&size) {
                    assert!(
                        roomy,
                        "{in_view}: {room:.0} pixels beside the arm, too few for the labels"
                    );
                }
                if roomy {
                    let clear = [drawn[0], f64::NEG_INFINITY, drawn[2], f64::INFINITY];
                    for label in &labels {
                        assert!(
                            !overlap(label.edges, clear),
                            "{in_view}: `{}` is drawn over the arm",
                            label.text
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// The least share of the smaller side of a view that an arm should span,
/// across the view or up it.
const LEAST_FILL: f64 = 0.6;

/// Checks that the arm, with whatever is drawn with it but without the
/// labels and the lines that lead to them, spans at least [`LEAST_FILL`] of
/// the smaller side of each view.
fn check_fill(lab: &dyn Lab, assets: &[MeshAsset], state: &str) -> TestResult {
    let mut frame = lab.frame();
    frame.scene.retain(|item| {
        !matches!(
            item,
            Item::Label { .. }
                | Item::Callouts { .. }
                | Item::Line {
                    role: Role::Guide,
                    ..
                }
        )
    });
    let camera = view_of(lab);
    for [width, height] in VIEW_SIZES {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for at in drawn_points(&frame, assets) {
            let shown = on_screen(&camera, width / height, &at);
            for axis in 0..2 {
                low[axis] = low[axis].min(shown[axis]);
                high[axis] = high[axis].max(shown[axis]);
            }
        }
        // From the range -1 to 1 of each axis to pixels.
        let across = (high[0] - low[0]) / 2.0 * width;
        let up = (high[1] - low[1]) / 2.0 * height;
        let fill = across.max(up) / width.min(height);
        if fill < LEAST_FILL {
            return Err(format!(
                "{state}: the arm spans {:.0} % of a view of {width} by {height} pixels",
                100.0 * fill
            )
            .into());
        }
    }
    Ok(())
}

#[test]
fn every_arm_lab_draws_each_bone_of_the_model_file_once() -> TestResult {
    // The bones are the surfaces the model file lists for its bodies. Each is
    // an asset named by its atlas file id, sent once and placed in every frame.
    let listed: Vec<String> = atlas_definition()?
        .bodies
        .into_iter()
        .flat_map(|body| body.meshes)
        .collect();
    assert!(listed.len() >= 30, "the arm and hand have dozens of bones");
    for name in ["whole-arm", "elbow-strength", "weight-curl"] {
        let mut lab = create(name)?;
        let assets: Vec<String> = lab.assets().into_iter().map(|asset| asset.name).collect();
        assert_eq!(assets, listed, "{name}");
        for _ in 0..3 {
            let placed: Vec<String> = lab
                .frame()
                .scene
                .into_iter()
                .filter_map(|item| match item {
                    Item::Asset { name, .. } => Some(name),
                    _ => None,
                })
                .collect();
            assert_eq!(placed, listed, "{name}");
            lab.advance(0.1)?;
        }
        // The frames carry no bone geometry of their own.
        assert!(!lab
            .frame()
            .scene
            .iter()
            .any(|item| matches!(item, Item::Mesh { .. })));
    }
    Ok(())
}

// ---------------------------------------------------------------- whole-arm

#[test]
fn whole_arm_offers_every_coordinate_and_every_muscle_of_the_model_file() -> TestResult {
    let lab = create("whole-arm")?;
    let definition = atlas_definition()?;
    let description = lab.describe();
    let joints: Vec<_> = definition
        .bodies
        .iter()
        .flat_map(|body| &body.joints)
        .collect();
    assert!(joints.len() >= 7);
    for joint in &joints {
        let control = description
            .controls
            .iter()
            .find(|control| control.name == joint.coordinate)
            .ok_or_else(|| format!("no slider for {}", joint.coordinate))?;
        let ControlKind::Range { min, max, .. } = control.kind else {
            return Err("a joint coordinate is not a slider".into());
        };
        // The slider stays inside the joint's range and uses all but the
        // last fraction of a degree of it.
        let [low, high] = joint.range.map(f64::to_degrees);
        assert!(min >= low && max <= high, "{}", joint.coordinate);
        assert!(min - low < 1.0 && high - max < 1.0, "{}", joint.coordinate);
    }
    // The arm's own muscles, then those of the shoulder blade.
    let muscles: Vec<String> = Arm::atlas(Tendon::Rigid)?
        .muscle_definitions
        .iter()
        .map(|muscle| muscle.name.replace('_', " "))
        .collect();
    assert_eq!(options(lab.as_ref(), "muscle")?, muscles);
    assert!(description
        .summary
        .contains(&format!("{} muscle paths", muscles.len())));
    // Every muscle of the model file is drawn: each is at least one round bar.
    let bars = lab
        .frame()
        .scene
        .iter()
        .filter(|item| matches!(item, Item::Capsule { .. }))
        .count();
    assert!(bars >= muscles.len());
    Ok(())
}

/// How many round bars of each kind a frame draws: those of the chosen
/// muscle and those of the other muscles, which are drawn pale behind it.
fn muscle_bars(frame: &Frame) -> (usize, usize) {
    let count = |wanted: Role| {
        frame
            .scene
            .iter()
            .filter(|item| matches!(item, Item::Capsule { role, .. } if *role == wanted))
            .count()
    };
    (count(Role::Accent), count(Role::Reference))
}

#[test]
fn whole_arm_draws_the_chosen_muscle_and_the_group_asked_for() -> TestResult {
    let mut lab = create("whole-arm")?;
    // The option texts are the ones the chapter tells the reader to pick.
    let groups = options(lab.as_ref(), "shown")?;
    assert_eq!(
        groups,
        [
            "all",
            "shoulder",
            "elbow",
            "forearm and wrist",
            "fingers and thumb",
            "none"
        ]
    );
    let arm = Arm::atlas(Tendon::Rigid)?;
    let count = arm.model.muscles().len();

    // With every muscle drawn there is at least one bar for each of the
    // others, all thinner than the chosen one's.
    let (chosen, others) = muscle_bars(&lab.frame());
    assert!(chosen >= 1 && others >= count - 1);
    let radius = |frame: &Frame, wanted: Role| {
        frame
            .scene
            .iter()
            .find_map(|item| match item {
                Item::Capsule { radius, role, .. } if *role == wanted => Some(*radius),
                _ => None,
            })
            .unwrap_or(f64::NAN)
    };
    let frame = lab.frame();
    assert!(radius(&frame, Role::Reference) < 0.5 * radius(&frame, Role::Accent));

    // Each smaller group draws fewer, and the chosen muscle always.
    let mut drawn = Vec::new();
    for group in &groups {
        choose(lab.as_mut(), "shown", group)?;
        let (chosen, others) = muscle_bars(&lab.frame());
        assert!(chosen >= 1, "{group}: the chosen muscle is not drawn");
        drawn.push(others);
    }
    let [all, shoulder, elbow, forearm, hand, only] = drawn[..] else {
        return Err("six groups".into());
    };
    assert_eq!(only, 0);
    for some in [shoulder, elbow, forearm, hand] {
        assert!(some > 0 && some < all);
    }

    // A muscle outside the group asked for is drawn all the same when it is
    // the chosen one: deltoid among the muscles of the fingers and thumb.
    choose(lab.as_mut(), "shown", &groups[4])?;
    choose(lab.as_mut(), "muscle", "deltoid acromial")?;
    let (chosen, others) = muscle_bars(&lab.frame());
    assert!(chosen >= 1);
    assert_eq!(others, hand);
    Ok(())
}

#[test]
fn whole_arm_groups_follow_the_joints_each_muscle_crosses() -> TestResult {
    // The groups are found from the model, not typed in: a muscle is among
    // those of the elbow when its length changes as the elbow bends. With
    // only the elbow's group drawn, the bars drawn must be those of the
    // muscles that have a moment arm about the elbow somewhere in its range.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let mut expected = 0;
    for muscle in arm.model.muscles() {
        let mut crosses = false;
        for angle in [5.0, 30.0, 60.0, 90.0, 120.0, 140.0] {
            let q = pose(&arm, &[("elbow_flexion", angle)])?;
            crosses |= moment_arm(&arm, &muscle.name, "elbow_flexion", &q)?.abs() > 1e-9;
        }
        if crosses && muscle.name != "biceps_long" {
            expected += 1;
        }
    }
    assert!(expected >= 10, "{expected} muscles cross the elbow");

    let mut lab = create("whole-arm")?;
    choose(lab.as_mut(), "shown", "elbow")?;
    // Count muscles, not bars: a path of several pieces is several bars, so
    // count the paths that start a new chain of bars.
    let frame = lab.frame();
    let mut chains = 0;
    let mut last_end: Option<[f64; 3]> = None;
    for item in &frame.scene {
        if let Item::Capsule { from, to, role, .. } = item {
            if *role != Role::Reference {
                continue;
            }
            if last_end != Some(*from) {
                chains += 1;
            }
            last_end = Some(*to);
        }
    }
    assert_eq!(chains, expected);
    Ok(())
}

#[test]
fn whole_arm_stays_in_view_with_its_labels_apart_in_every_pose_of_the_chapter() -> TestResult {
    let mut lab = create("whole-arm")?;
    let assets = lab.assets();
    check_view(lab.as_ref(), &assets, "the default pose")?;
    check_fill(lab.as_ref(), &assets, "the default pose")?;

    // The steps of the chapter, in order.
    let steps: [(&str, Settings, Option<&str>); 9] = [
        ("elbow at 30°", &[("elbow_flexion", 30.0)], None),
        (
            "palm up",
            &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
            None,
        ),
        (
            "shoulder raised forward 60°",
            &[("forearm_pronation", 0.0), ("shoulder_flexion", 60.0)],
            None,
        ),
        (
            "triceps long",
            &[("shoulder_flexion", 0.0)],
            Some("triceps long"),
        ),
        ("brachioradialis", &[], Some("brachioradialis")),
        ("flexor carpi radialis", &[], Some("flexor carpi radialis")),
        (
            "extensor carpi ulnaris, palm up",
            &[("forearm_pronation", -75.0)],
            Some("extensor carpi ulnaris"),
        ),
        (
            "deltoid clavicular",
            &[("forearm_pronation", 0.0)],
            Some("deltoid clavicular"),
        ),
        (
            "shoulder raised forward 120°",
            &[("shoulder_flexion", 120.0)],
            None,
        ),
    ];
    for (state, settings, muscle) in steps {
        for (control, value) in settings {
            lab.set(control, *value)?;
        }
        if let Some(muscle) = muscle {
            choose(lab.as_mut(), "muscle", muscle)?;
        }
        check_view(lab.as_ref(), &assets, state)?;
        check_fill(lab.as_ref(), &assets, state)?;
    }

    // Poses far from the default: the arm straight up, out to the side,
    // behind the trunk, and every joint at one end of its range.
    let far: [(&str, Settings); 4] = [
        (
            "arm straight up",
            &[("shoulder_flexion", 168.0), ("elbow_flexion", 0.0)],
        ),
        (
            "arm out to the side",
            &[("shoulder_flexion", 0.0), ("shoulder_abduction", 90.0)],
        ),
        (
            "arm behind the trunk",
            &[
                ("shoulder_abduction", 0.0),
                ("shoulder_flexion", -65.0),
                ("elbow_flexion", 144.0),
            ],
        ),
        (
            "wrist bent and turned",
            &[
                ("shoulder_flexion", 0.0),
                ("elbow_flexion", 90.0),
                ("forearm_pronation", 76.0),
                ("wrist_flexion", 86.0),
                ("wrist_deviation", 28.0),
            ],
        ),
    ];
    for (state, settings) in far {
        for (control, value) in settings {
            lab.set(control, *value)?;
        }
        check_view(lab.as_ref(), &assets, state)?;
        check_fill(lab.as_ref(), &assets, state)?;
    }
    // Every group of muscles, and the chosen one alone.
    for group in options(lab.as_ref(), "shown")? {
        choose(lab.as_mut(), "shown", &group)?;
        let state = format!("muscles drawn: {group}");
        check_view(lab.as_ref(), &assets, &state)?;
        check_fill(lab.as_ref(), &assets, &state)?;
    }
    Ok(())
}

#[test]
fn whole_arm_view_follows_the_pose_and_moves_only_a_little_at_a_time_while_playing() -> TestResult {
    let mut lab = create("whole-arm")?;
    let assets = lab.assets();
    let at_rest = view_of(lab.as_ref());
    // The view looks from the lab's own direction.
    let described = lab.describe().camera;
    assert_eq!(at_rest.azimuth, described.azimuth);
    assert_eq!(at_rest.elevation, described.elevation);

    // Raising the arm forward carries the hand up, and the view with it.
    lab.set("shoulder_flexion", 90.0)?;
    let raised = view_of(lab.as_ref());
    assert!(raised.target[1] > at_rest.target[1] + 0.05);
    lab.set("shoulder_flexion", 0.0)?;
    let back = view_of(lab.as_ref());
    assert_eq!(back.target, at_rest.target);
    assert_eq!(back.extent, at_rest.extent);

    // While the lab plays, the elbow goes up and down its whole range and
    // the view is fitted to each pose in turn, so that a folded arm fills
    // it as an outstretched one does. The viewers glide from one view to
    // the next; for that to look like following and not like jumping, a
    // quarter of a second moves the view's middle by less than a tenth of
    // its size and changes its size by less than a tenth.
    let mut last = view_of(lab.as_ref());
    let mut extents = Vec::new();
    for _ in 0..60 {
        lab.advance(0.25)?;
        let now = view_of(lab.as_ref());
        let size = now.extent[1];
        let moved = (Vector3::from(now.target) - Vector3::from(last.target)).norm();
        assert!(moved < 0.1 * size, "the view's middle moved {moved:.3} m");
        assert!(
            (size / last.extent[1] - 1.0).abs() < 0.1,
            "the view went from {:.3} m to {size:.3} m",
            last.extent[1]
        );
        assert_eq!(
            (now.azimuth, now.elevation),
            (at_rest.azimuth, at_rest.elevation)
        );
        check_view(lab.as_ref(), &assets, "while playing")?;
        check_fill(lab.as_ref(), &assets, "while playing")?;
        extents.push(size);
        last = now;
    }
    // A folded arm is shown closer than an outstretched one.
    let (smallest, largest) = extents
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(low, high), size| {
            (low.min(*size), high.max(*size))
        });
    assert!(smallest < 0.9 * largest, "{smallest} {largest}");
    // Reset returns to the view of the pose the sliders set.
    lab.reset();
    assert_eq!(view_of(lab.as_ref()).target, at_rest.target);
    Ok(())
}

#[test]
fn whole_arm_defaults_reproduce_the_worked_example() -> TestResult {
    // The chapter's example: the long head of biceps with the elbow at 90°
    // and every other joint at zero.
    let lab = create("whole-arm")?;
    let frame = lab.frame();
    let arm = Arm::atlas(Tendon::Rigid)?;
    let q = pose(&arm, &[("elbow_flexion", 90.0)])?;
    assert_eq!(readout(&frame, "Elbow angle")?, 90.0);
    assert_eq!(
        options(lab.as_ref(), "muscle")?.get(arm.muscle("biceps_long").ok_or("no biceps")?),
        Some(&"biceps long".to_string())
    );

    let length = path_length(&arm, "biceps_long", &q)?;
    assert!((readout(&frame, "Path length")? - 1e3 * length).abs() < 1e-9);
    let lever = moment_arm(&arm, "biceps_long", "elbow_flexion", &q)?;
    assert!((readout(&frame, "Moment arm: elbow flexion")? - 1e3 * lever).abs() < 1e-9);

    // By hand, as the chapter does it: the tendon keeps its slack length, so
    // the fibres have what is left of the path, and their length is read as a
    // fraction of the optimal length. (This muscle's fibres lie along it.)
    let muscle = arm
        .muscle_definitions
        .iter()
        .find(|muscle| muscle.name == "biceps_long")
        .ok_or("no biceps")?;
    assert_eq!(muscle.pennation, 0.0);
    let by_hand = (length - muscle.tendon_slack_length) / muscle.optimal_fibre_length;
    assert!((readout(&frame, "Fibre length ÷ optimal length")? - by_hand).abs() < 1e-9);
    // The lab shows the three numbers of the model file that go into this.
    assert!(
        (readout(&frame, "Tendon slack length")? - 1e3 * muscle.tendon_slack_length).abs() < 1e-9
    );
    assert!(
        (readout(&frame, "Optimal fibre length")? - 1e3 * muscle.optimal_fibre_length).abs() < 1e-9
    );
    assert_eq!(
        readout(&frame, "Maximum isometric force")?,
        muscle.peak_force
    );
    // Fully active and held still, the fibres give their maximum isometric
    // force times the length factor, plus the passive factor (the fibre
    // model of the earlier chapters, on the arm's own passive curve since
    // passive round M1); that force times the moment arm is the torque about
    // the elbow.
    let passive = atlas_definition()?.fibres.passive.curve().value(by_hand).0;
    let force = muscle.peak_force * (active_force_length(by_hand).0 + passive);
    assert!((readout(&frame, "Force when fully active, held still")? - force).abs() < 1e-9 * force);
    assert!(
        (readout(&frame, "Its torque about the elbow")? - force * lever).abs()
            < 1e-9 * force * lever
    );

    // The plot's cursor is the same moment arm, and lies on the curve.
    let leverage = plot(&frame, "moment-arm")?;
    assert_eq!(leverage.cursor, Some([90.0, 1e3 * lever]));
    assert!((at(&leverage.series[0], 90.0)? - 1e3 * lever).abs() < 1e-9);
    assert_eq!(leverage.series[0].kind, SeriesKind::Model);
    // The chosen muscle's length is written in the scene, and each of its
    // three wrapping surfaces has its radius: the ball at the shoulder and
    // the cylinders at the elbow and round the radius.
    let written = labels(&frame);
    assert!(written.contains(&format!("path {:.1} mm", 1e3 * length).as_str()));
    let radii: Vec<&&str> = written
        .iter()
        .filter(|text| text.starts_with("radius "))
        .collect();
    assert_eq!(radii.len(), muscle.wraps.len());
    assert_eq!(radii.len(), 3);
    Ok(())
}

#[test]
fn whole_arm_worked_example_and_steps_read_as_the_chapter_says() -> TestResult {
    // The numbers "A worked example" and steps 1, 2, 4 and 5 of "Try it: the
    // arm in any pose" quote for the long head of biceps. Pinned in Q1
    // (2026-11-29) on passive round M1's model: the tendon slack length
    // 215.32 → 203.85 mm (the measured operating length), so 0.858 → 0.957
    // of optimal and 323.84 → 352.70 N at 90°; at 30°, 1.180 → 1.279 and
    // 320.3 → 229.4 N; with the shoulder forward 60°, 0.779 → 0.878.
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b put
    // the biceps's insertion 34 mm below the radial head and −144° from the
    // styloid (R44a): the path at 90° is 314.90 → 320.23 mm and the slack
    // length, re-derived by the measured operating length, 203.85 → 207.74
    // mm, so 0.9573 → 0.9697 of optimal and 352.70 → 355.14 N; the lever
    // 45.57 → 46.68 mm and the torque 16.07 → 16.58 N·m. At 30° the
    // measured insertion stays on the elbow's cylinder longer: the lever
    // 20.75 → 17.82 mm and the torque 4.762 → 4.063 N·m (1.279 → 1.281,
    // 229.4 → 228.0 N). Palm up 304.2 → 311.3 mm and 48.00 → 48.51 mm;
    // shoulder forward 60°, 305.7 → 311.0 mm and 0.878 → 0.891.
    // Re-pinned in own-mesh stage 11 (2026-12-02; model-own, "OM11 was" in
    // the comments): the long head's origin at its measured scapular site
    // (`arm_origins`, veeger2024-4tu) shortens the path at 90° by 6.1 mm,
    // and the slack length, re-derived by the measured operating length (at
    // 85° of abduction), grows by 0.6 mm, so the fibres sit at 0.912 of
    // optimal; at 30° the fibres are shorter and pull harder.
    let mut quotes = Quotes::default();
    let mut lab = create("whole-arm")?;
    let frame = lab.frame();
    quotes.check("path, mm", readout(&frame, "Path length")?, 339.52, 2); // I55 was 339.56; I54 was 314.14; OM11 was 320.23
    quotes.check(
        "slack, mm",
        readout(&frame, "Tendon slack length")?,
        216.87, // I55 was 216.91; I54 was 208.36; OM11 was 207.74
        2,
    );
    quotes.check(
        "fibre ÷ optimal",
        readout(&frame, "Fibre length ÷ optimal length")?,
        1.0573, // I54 was 0.9120; OM11 was 0.9697
        4,
    );
    let force = readout(&frame, "Force when fully active, held still")?;
    quotes.check("force, N", force, 354.75, 2); // I54 was 340.14; OM11 was 355.14
    quotes.check(
        "length factor",
        force / readout(&frame, "Maximum isometric force")?,
        0.9890, // I54 was 0.9483; OM11 was 0.9901
        4,
    );
    quotes.check(
        "torque, N·m",
        readout(&frame, "Its torque about the elbow")?,
        16.56, // I54 was 15.88; OM11 was 16.58
        2,
    );
    quotes.check(
        "moment arm, mm",
        readout(&frame, "Moment arm: elbow flexion")?,
        46.68,
        2,
    );
    lab.set("elbow_flexion", 30.0)?;
    let frame = lab.frame();
    quotes.check(
        "30°: fibre ÷ optimal",
        readout(&frame, "Fibre length ÷ optimal length")?,
        1.369, // I54 was 1.223; OM11 was 1.281
        3,
    );
    quotes.check(
        "30°: force, N",
        readout(&frame, "Force when fully active, held still")?,
        184.4, // I54 was 269.2; OM11 was 228.0
        1,
    );
    quotes.check(
        "30°: moment arm, mm",
        readout(&frame, "Moment arm: elbow flexion")?,
        17.82,
        2,
    );
    quotes.check(
        "30°: torque, N·m",
        readout(&frame, "Its torque about the elbow")?,
        3.287, // I54 was 4.798; OM11 was 4.063
        3,
    );
    lab.set("elbow_flexion", 90.0)?;
    lab.set("forearm_pronation", -75.0)?;
    let frame = lab.frame();
    quotes.check(
        "palm up: path, mm",
        readout(&frame, "Path length")?,
        330.5, // I55 was 330.6; I54 was 305.2; OM11 was 311.3
        1,
    );
    quotes.check(
        "palm up: moment arm, mm",
        readout(&frame, "Moment arm: elbow flexion")?,
        48.51,
        2,
    );
    lab.set("forearm_pronation", 0.0)?;
    lab.set("shoulder_flexion", 60.0)?;
    let frame = lab.frame();
    quotes.check(
        "shoulder 60°: path, mm",
        readout(&frame, "Path length")?,
        336.5, // I55 was 333.7; I54 was 309.3; OM11 was 311.0
        1,
    );
    quotes.check(
        "shoulder 60°: fibre ÷ optimal",
        readout(&frame, "Fibre length ÷ optimal length")?,
        1.032, // I55 was 1.007; I54 was 0.870; OM11 was 0.891
        3,
    );
    quotes.check(
        "shoulder 60°: moment arm about shoulder flexion, mm",
        readout(&frame, "Moment arm: shoulder flexion")?,
        1.34, // I55 was 3.16; I54 was 7.07; OM11 was 11.07
        2,
    );
    quotes.result()
}

#[test]
fn every_moment_arm_is_the_rate_at_which_the_path_shortens() -> TestResult {
    // A muscle's moment arm about a joint is minus the change of its path
    // length per radian of that joint (An et al. 1984). The lab reports both,
    // so the law is checked through its readouts alone: move the elbow one
    // degree either side and compare the change in length with the readout.
    let mut lab = create("whole-arm")?;
    let muscles = options(lab.as_ref(), "muscle")?;
    let degree = 1.0_f64.to_radians();
    for (index, muscle) in muscles.iter().enumerate() {
        lab.set("muscle", index as f64)?;
        for (elbow, turn) in [(30.0, 0.0), (75.0, -40.0), (120.0, 35.0)] {
            lab.set("forearm_pronation", turn)?;
            let mut lengths = [0.0; 2];
            for (slot, offset) in lengths.iter_mut().zip([-1.0, 1.0]) {
                lab.set("elbow_flexion", elbow + offset)?;
                *slot = readout(&lab.frame(), "Path length")?;
            }
            lab.set("elbow_flexion", elbow)?;
            let frame = lab.frame();
            let reported = readout(&frame, "Moment arm: elbow flexion")?;
            let slope = -(lengths[1] - lengths[0]) / (2.0 * degree);
            // Where the path leaves or meets its wrapping surface the moment
            // arm has a corner, and a two-degree chord rounds it.
            assert!(
                (reported - slope).abs() < 0.5,
                "{muscle} at {elbow}°: moment arm {reported} mm, path slope {slope} mm"
            );
            // The plotted curve passes through the readout.
            let curve = &plot(&frame, "moment-arm")?.series[0];
            if let Ok(plotted) = at(curve, elbow) {
                assert!((plotted - reported).abs() < 1e-9, "{muscle} at {elbow}°");
            }
        }
    }
    Ok(())
}

/// The row of Murray et al. (2002), Table 3, for a muscle of the model: the
/// study measured biceps and triceps as whole muscles.
fn murray_row<'a>(
    table: &'a [HashMap<String, String>],
    model_muscle: &str,
) -> Option<&'a HashMap<String, String>> {
    let name = match model_muscle.split(' ').next() {
        Some("biceps") => "biceps brachii".to_string(),
        Some("triceps") => "triceps brachii".to_string(),
        _ => model_muscle.to_string(),
    };
    row(table, "muscle", &name).ok()
}

#[test]
fn whole_arm_marks_the_peaks_measured_by_murray_2002() -> TestResult {
    let table = measurements("a_murray2002_table3_peak_moment_arms.csv")?;
    let mut lab = create("whole-arm")?;
    let mut measured_muscles = 0;
    for (index, muscle) in options(lab.as_ref(), "muscle")?.iter().enumerate() {
        lab.set("muscle", index as f64)?;
        let frame = lab.frame();
        let measured: Vec<&Series> = plot(&frame, "moment-arm")?
            .series
            .iter()
            .filter(|series| series.kind == SeriesKind::Measured)
            .collect();
        let Some(found) = murray_row(&table, muscle) else {
            assert!(measured.is_empty(), "{muscle} was not measured");
            continue;
        };
        measured_muscles += 1;
        assert_eq!(measured.len(), 2, "{muscle}");
        for series in &measured {
            assert_eq!(series.source.as_deref(), Some("murray2002"));
        }
        let millimetres = |column: &str| number(found, column).map(|metres| 1e3 * metres);
        // The mean peak at the mean angle of the peak.
        let mean = [
            number(found, "angle_of_peak_mean_orig")?,
            millimetres("peak_moment_arm_mean_m")?,
        ];
        assert_eq!(measured[0].points.len(), 1);
        for (plotted, expected) in measured[0].points[0].iter().zip(mean) {
            assert!((plotted - expected).abs() < 1e-9, "{muscle}: mean peak");
        }
        assert!(measured[0]
            .label
            .contains(&format!("{} arms", number(found, "n_specimens")?)));
        // The corners of the range of peak size and of peak angle.
        let sizes = [
            millimetres("peak_moment_arm_range_from_m")?,
            millimetres("peak_moment_arm_range_to_m")?,
        ];
        let angles = [
            number(found, "angle_of_peak_min_orig")?,
            number(found, "angle_of_peak_max_orig")?,
        ];
        assert_eq!(measured[1].points.len(), 4, "{muscle}");
        for angle in angles {
            for size in sizes {
                assert!(
                    measured[1]
                        .points
                        .iter()
                        .any(|p| (p[0] - angle).abs() < 1e-9 && (p[1] - size).abs() < 1e-9),
                    "{muscle}: no corner at {angle}°, {size} mm"
                );
            }
        }
        // Model and measurement agree on which way the muscle turns the elbow.
        let peak = plot(&frame, "moment-arm")?.series[0]
            .points
            .iter()
            .map(|point| point[1])
            .fold(0.0, |peak: f64, value| {
                if value.abs() > peak.abs() {
                    value
                } else {
                    peak
                }
            });
        assert_eq!(peak > 0.0, mean[1] > 0.0, "{muscle}");
    }
    // The six muscles of the study are nine muscles of the model.
    assert!(measured_muscles >= 9);
    Ok(())
}

// ----------------------------------------------------------- elbow-strength

/// Largest isometric elbow flexion and extension torque in pose `q`, as the
/// arm model's own comparison with Frey-Law et al. computes it since passive
/// round M2 (`atlas_arm.rs`, `elbow_strength_compared_with_frey_law_2012`):
/// the muscles driven as the men drove theirs (`Protocol::Elbow`), each
/// tendon in balance, and the relaxed muscles' moment subtracted as the men's
/// relaxed torque was.
fn elbow_strength(arm: &Arm, q: &DVector<f64>) -> Result<(f64, f64), Failure> {
    Ok(biomech_arm::strength::strength_less_relaxed(
        arm,
        "elbow_flexion",
        q,
        biomech_arm::strength::Protocol::Elbow,
    )?)
}

/// The posture Frey-Law et al. measured in, with the elbow at `angle` degrees.
fn measured_posture(arm: &Arm, angle: f64) -> Result<DVector<f64>, Failure> {
    pose(
        arm,
        &[
            ("shoulder_flexion", 25.0),
            ("elbow_flexion", angle),
            ("forearm_pronation", -75.0),
        ],
    )
}

/// Mean stature (m) and body mass (kg) of the men Frey-Law et al. measured.
fn measured_men() -> Result<(f64, f64), Failure> {
    let subjects = measurements("c_freylaw2012_table1_subjects.csv")?;
    let men = row(&subjects, "group", "men")?;
    Ok((
        number(men, "height_mean_m")?,
        number(men, "body_mass_mean_kg")?,
    ))
}

/// Frey-Law's isometric torques of men in one direction: angle (°), mean, SD.
fn measured_torques(direction: &str) -> Result<Vec<(f64, f64, f64)>, Failure> {
    measurements("c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv")?
        .iter()
        .filter(|row| {
            row.get("direction").map(String::as_str) == Some(direction)
                && row.get("contraction").map(String::as_str) == Some("isometric")
                && row.get("sex").map(String::as_str) == Some("male")
        })
        .map(|row| {
            Ok((
                number(row, "elbow_angle_orig")?,
                number(row, "peak_torque_mean_Nm")?,
                number(row, "peak_torque_sd_Nm")?,
            ))
        })
        .collect()
}

#[test]
fn elbow_strength_starts_at_the_size_of_the_measured_men() -> TestResult {
    let lab = create("elbow-strength")?;
    let (stature, mass) = measured_men()?;
    let description = lab.describe();
    let default = |name: &str| {
        description
            .controls
            .iter()
            .find(|control| control.name == name)
            .map(|control| control.default)
    };
    assert_eq!(default("stature"), Some(stature));
    assert_eq!(default("mass"), Some(mass));
    // The readouts say how much larger that is than the model's own subject.
    let subject = atlas_definition()?.subject;
    let frame = lab.frame();
    assert!(
        (readout(&frame, "Stature ÷ the model's own")? - stature / subject.stature_m).abs() < 1e-12
    );
    assert!(
        (readout(&frame, "Body mass ÷ the model's own")? - mass / subject.body_mass_kg).abs()
            < 1e-12
    );
    Ok(())
}

#[test]
fn elbow_strength_plots_the_models_strength_at_both_sizes() -> TestResult {
    let mut lab = create("elbow-strength")?;
    let (stature, mass) = measured_men()?;
    let own = Arm::atlas(Tendon::Rigid)?;
    let scaled = Arm::assemble(atlas_definition()?.scaled(stature, mass)?, Tendon::Rigid)?;
    let ratio = mass / own.definition.subject.body_mass_kg;
    // The men's stature at the model's own body mass.
    let tall = Arm::assemble(
        atlas_definition()?.scaled(stature, own.definition.subject.body_mass_kg)?,
        Tendon::Rigid,
    )?;
    for (angle, _, _) in measured_torques("flexion")? {
        lab.set("elbow", angle)?;
        let frame = lab.frame();
        let (flexion, extension) = elbow_strength(&scaled, &measured_posture(&scaled, angle)?)?;
        let (own_flexion, own_extension) = elbow_strength(&own, &measured_posture(&own, angle)?)?;
        let (tall_flexion, tall_extension) =
            elbow_strength(&tall, &measured_posture(&tall, angle)?)?;
        for (name, direction, model, model_own, model_tall) in [
            ("flexion", "Bending", flexion, own_flexion, tall_flexion),
            (
                "extension",
                "Straightening",
                extension,
                own_extension,
                tall_extension,
            ),
        ] {
            let close = |found: f64, expected: f64| (found - expected).abs() < 1e-9 * expected;
            // Readouts and both plotted curves are the model's own numbers.
            assert!(close(
                readout(&frame, &format!("{direction}: largest torque"))?,
                model
            ));
            assert!(close(
                readout(&frame, &format!("{direction}: at the model's own size"))?,
                model_own
            ));
            let plotted = plot(&frame, name)?;
            assert!(
                close(at(&plotted.series[0], angle)?, model),
                "{name} {angle}°"
            );
            assert!(close(at(&plotted.series[1], angle)?, model_own));
            let cursor = plotted.cursor.ok_or("the strength plot has no cursor")?;
            assert!(
                cursor[0] == angle && close(cursor[1], model),
                "{name} {angle}°"
            );
            // Body mass enters only through muscle volume, and so peak force:
            // at one stature, strength is in proportion to body mass. Stature
            // changes it too (owner's ruling of 2026-11-17: the fibres keep
            // their length while the paths and moment arms grow), by an amount
            // that depends on the angle: checked at 90° below.
            assert!(close(model, ratio * model_tall), "{name} {angle}°");
        }
    }
    // Stature alone changes strength; at one stature, body mass changes it
    // in proportion.
    lab.set("elbow", 90.0)?;
    let at_measured_stature = readout(&lab.frame(), "Bending: largest torque")?;
    lab.set("stature", 1.6)?;
    let before = readout(&lab.frame(), "Bending: largest torque")?;
    assert!(
        before < 0.99 * at_measured_stature,
        "{before} {at_measured_stature}"
    );
    lab.set("mass", 0.75 * mass)?;
    assert!(
        (readout(&lab.frame(), "Bending: largest torque")? - 0.75 * before).abs() < 1e-9 * before
    );
    // At the model's own stature and body mass the two curves coincide.
    let subject = &own.definition.subject;
    lab.set("stature", subject.stature_m)?;
    lab.set("mass", subject.body_mass_kg)?;
    let frame = lab.frame();
    assert!(
        (readout(&frame, "Bending: largest torque")?
            - readout(&frame, "Bending: at the model's own size")?)
        .abs()
            < 1e-9 * before
    );
    Ok(())
}

#[test]
fn elbow_strength_plots_frey_laws_means_and_standard_deviations() -> TestResult {
    let mut lab = create("elbow-strength")?;
    for (name, direction, words) in [
        ("flexion", "flexion", "Bending"),
        ("extension", "extension", "Straightening"),
    ] {
        let table = measured_torques(direction)?;
        assert_eq!(table.len(), 5);
        let frame = lab.frame();
        let measured: Vec<&Series> = plot(&frame, name)?
            .series
            .iter()
            .filter(|series| series.kind == SeriesKind::Measured)
            .collect();
        assert_eq!(measured.len(), 2);
        for series in &measured {
            assert_eq!(series.source.as_deref(), Some("freylaw2012"));
        }
        assert_eq!(measured[0].points.len(), table.len());
        assert_eq!(measured[1].points.len(), 2 * table.len());
        for (angle, mean, deviation) in &table {
            assert!((at(measured[0], *angle)? - mean).abs() < 1e-9);
            for bound in [mean - deviation, mean + deviation] {
                assert!(measured[1]
                    .points
                    .iter()
                    .any(|p| (p[0] - angle).abs() < 1e-9 && (p[1] - bound).abs() < 1e-9));
            }
            // At a measured angle the readouts set the model against the mean.
            lab.set("elbow", *angle)?;
            let frame = lab.frame();
            let model = readout(&frame, &format!("{words}: largest torque"))?;
            assert_eq!(readout(&frame, &format!("{words}: measured mean"))?, *mean);
            let apart = readout(&frame, &format!("{words}: model above the mean by"))?;
            assert!((apart - (model - mean) / deviation).abs() < 1e-12);
        }
        lab.set("elbow", 90.0)?;
    }
    Ok(())
}

#[test]
fn elbow_strength_shows_the_relaxed_moment_it_subtracts() -> TestResult {
    // Like for like with Frey-Law et al. (passive round M2): the lab's
    // strength is the model's strength as built less the relaxed muscles'
    // moment in bending and plus it in straightening, and the readout shows
    // that moment, worked out here with `biomech_arm` directly.
    use biomech_arm::strength::{relaxed_moment, strength, Protocol};
    let mut lab = create("elbow-strength")?;
    let (stature, mass) = measured_men()?;
    let scaled = Arm::assemble(atlas_definition()?.scaled(stature, mass)?, Tendon::Rigid)?;
    for angle in [15.0, 40.0, 90.0, 110.0] {
        lab.set("elbow", angle)?;
        let frame = lab.frame();
        let q = measured_posture(&scaled, angle)?;
        let relaxed = relaxed_moment(&scaled, "elbow_flexion", &q)?;
        let (built_bending, built_straightening) =
            strength(&scaled, "elbow_flexion", &q, Protocol::Elbow)?;
        let shown = readout(
            &frame,
            "Relaxed muscles' moment, toward bending (subtracted)",
        )?;
        assert!(
            (shown - relaxed).abs() < 1e-9,
            "{angle}°: {shown} {relaxed}"
        );
        let bending = readout(&frame, "Bending: largest torque")?;
        let straightening = readout(&frame, "Straightening: largest torque")?;
        assert!(
            (bending - (built_bending - relaxed)).abs() < 1e-9,
            "{angle}°"
        );
        assert!(
            (straightening - (built_straightening + relaxed)).abs() < 1e-9,
            "{angle}°"
        );
    }
    Ok(())
}

#[test]
fn elbow_strength_bars_add_up_to_the_strength() -> TestResult {
    // Each bar's label reads "… N·m, … %", after the muscle's name in the
    // narrow chart. The bars under a heading add up to what the heading says
    // those muscles supply above their relaxed pull, to the rounding of the
    // labels; and that, less what the co-contracting muscles on the other
    // side hold back, is the strength. So it is in the chart for the book's
    // width and in the one for a phone.
    let mut lab = create("elbow-strength")?;
    for width in [460.0, 300.0] {
        lab.set_view_width(width);
        for angle in [15.0, 65.0, 110.0] {
            lab.set("elbow", angle)?;
            check_bars(&lab.frame(), angle)?;
        }
    }
    Ok(())
}

#[test]
fn elbow_strength_steps_read_as_the_chapter_says() -> TestResult {
    // Steps 1 to 4 of "Try it: strength at each angle" in "Stage 3: the whole
    // arm in one dimension". Re-pinned in L1 (2026-11-29), when the lab took
    // the like-for-like reckoning of passive round M2: the muscles driven as
    // the men drove theirs (`Protocol::Elbow`) and the relaxed moment
    // subtracted (`strength_less_relaxed`), as `atlas_arm.rs`'s Frey-Law test
    // does. These are regression pins on the model's own values, not a
    // measured window. Before (Q1, on passive round M1's model, every
    // prime mover at 0.96 and the others at rest, the relaxed pull counted)
    // the chapter printed 87.52 N·m (+2.16 SD) and 48.72 N·m (−0.17 SD),
    // 68.18 N·m and 0.779, 82.17 N·m at 1.6 m; at 15° brachialis 36 %, the
    // biceps heads 24 % and 18 %; at 110° brachialis 33 %, brachioradialis
    // 23 %, biceps long 7 %. Carpus round 7 (the measured pisiform, which
    // re-sets the tendon of flexor carpi ulnaris, an elbow flexor too) had
    // moved those old-rule values to 87.66 N·m (+2.17 SD), 68.28 and 82.28
    // N·m; the values below were measured after merging it.
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b's
    // measured elbow attachments (the model's own values): before it 68.81
    // N·m (+0.68 SD) bending and 45.45 N·m (−0.45 SD) straightening, −0.01
    // N·m relaxed at 90°, 53.86 N·m and 0.783 at the reader's own size,
    // 65.34 N·m at 1.6 m; at 15°, 27.86 N·m (−2.11 SD), 1.10 N·m relaxed,
    // 4.45 N·m held back; shares at 15° brachialis 40 %, biceps 27 % and 20
    // %, at 110° brachialis 42 %, brachioradialis 29 %, biceps long 9 %.
    // The straightening rose with the triceps's larger levers (elbow round
    // E1); at 15° the biceps's measured insertion has a smaller lever.
    // Re-pinned in elbow round E2 (2026-11-30), ECRB's line now bending
    // the elbow from the proximal point of its measured footprint
    // (model-own values): before it 69.60 N·m (+0.74 SD) bending, 49.40 N·m
    // (−0.11 SD) straightening, −0.04 N·m relaxed at 90°, 54.36 N·m at the
    // reader's own size, 65.67 N·m at 1.6 m, 24.26 N·m (−2.38 SD) at 15°.
    // Re-pinned in elbow round E4 (2026-11-30), the triceps wrapping the
    // olecranon on the ulna, its lever falling with flexion (model-own
    // values): before it 69.95 N·m (+0.77 SD) bending, 49.13 N·m (−0.14 SD)
    // straightening, −0.03 N·m relaxed at 90°, 54.62 N·m at the reader's own
    // size, 65.98 N·m at 1.6 m, 24.09 N·m (−2.39 SD) at 15°, 4.71 N·m held
    // back there.
    // Re-pinned in own-mesh stage 11 (2026-12-02), the biceps's and the long
    // triceps's origins at their measured scapular sites (`arm_origins`;
    // model-own values, "OM11 was" in the comments): the long head's fibres
    // sit shorter at 90° (0.912 of optimal, was 0.970), so bending falls
    // 70.60 → 67.11 N·m.
    let mut quotes = Quotes::default();
    let mut lab = create("elbow-strength")?;
    let frame = lab.frame();
    let bending = readout(&frame, "Bending: largest torque")?;
    quotes.check("bending, N·m", bending, 71.54, 2); // I55 was 70.89; I54 was 67.11; OM11 was 70.60
    quotes.check(
        "bending, SD",
        readout(&frame, "Bending: model above the mean by")?,
        0.89, // I55 was 0.84; I54 was 0.54; OM11 was 0.82
        2,
    );
    quotes.check(
        "straightening, N·m",
        readout(&frame, "Straightening: largest torque")?,
        42.83, // I55 was 42.81; I54 was 42.87; OM11 was 42.69
        2,
    );
    quotes.check(
        "straightening, SD",
        readout(&frame, "Straightening: model above the mean by")?,
        -0.68, // OM11 was -0.69
        2,
    );
    quotes.check(
        "90°: relaxed, N·m",
        readout(
            &frame,
            "Relaxed muscles' moment, toward bending (subtracted)",
        )?,
        -0.04,
        2,
    );
    lab.set("mass", 65.0)?;
    lab.set("stature", 1.72)?;
    let own = readout(&lab.frame(), "Bending: largest torque")?;
    quotes.check("own size, N·m", own, 55.45, 2); // I55 was 54.94; I54 was 52.60; OM11 was 55.11
    quotes.check("own size ÷ men's size", own / bending, 0.775, 3); // I54 was 0.784; OM11 was 0.781
    lab.set("mass", 81.5)?;
    lab.set("stature", 1.6)?;
    quotes.check(
        "1.6 m, N·m",
        readout(&lab.frame(), "Bending: largest torque")?,
        66.48, // I55 was 65.88; I54 was 64.00; OM11 was 66.54
        2,
    );
    lab.set("stature", 1.801)?;
    // Step 4: the bars' shares, as their labels print them.
    let share = |frame: &Frame, muscle: &str| -> Option<String> {
        let names = labels(frame);
        let at = names.iter().position(|text| *text == muscle)?;
        let bar = names.get(at + 1)?;
        Some(bar.rsplit(", ").next()?.to_string())
    };
    lab.set("elbow", 15.0)?;
    let straight = lab.frame();
    lab.set("elbow", 110.0)?;
    let bent = lab.frame();
    let relaxed = "Relaxed muscles' moment, toward bending (subtracted)";
    quotes.check(
        "15°: bending, N·m",
        readout(&straight, "Bending: largest torque")?,
        21.97, // I55 was 22.11; I54 was 23.60; OM11 was 23.67
        2,
    );
    quotes.check(
        "15°: bending, SD",
        readout(&straight, "Bending: model above the mean by")?,
        -2.55, // I55 was -2.54; I54 was -2.43; OM11 was -2.42
        2,
    );
    quotes.check("15°: relaxed, N·m", readout(&straight, relaxed)?, 1.41, 2); // I55 was 1.37; I54 was 1.07; OM11 was 1.12
    quotes.check(
        "15°: held back by triceps, N·m",
        readout(&straight, "Bending: held back by the other side")?,
        5.12, // I55 was 5.18; OM11 was 5.13
        2,
    );
    let found = [
        share(&straight, "brachialis"),
        share(&straight, "biceps long"),
        share(&straight, "biceps short"),
        share(&bent, "brachialis"),
        share(&bent, "brachioradialis"),
        share(&bent, "biceps long"),
        share(&bent, "biceps short"),
    ];
    // Elbow round E2: biceps long at 15° 23 → 24 %, brachialis at 110°
    // 42 → 41 % (model-own).
    // Own-mesh stage 11 (2026-12-02; model-own): with the biceps's measured
    // scapular origins (`arm_origins`) biceps short at 15° 17 → 16 %, and at
    // 110° brachialis 41 → 43 %, brachioradialis 29 → 30 %, biceps long
    // 11 → 8 %.
    // Issue I54 (2026-12-23; model-own): with the biceps's long head led over
    // the humeral head and both heads' tendons set with the shoulder blade
    // turning, their fibres are longer: at 15° brachialis 45 → 48 %, biceps
    // long 24 → 21 %; at 110° brachialis 43 → 39 %, brachioradialis 30 → 27 %,
    // biceps long 8 → 17 %.
    // Issue I55 (2026-12-23; model-own): with the shoulder blade moving, biceps
    // long at 15° 21 → 20 %.
    let quoted = [
        Some("48 %"),
        Some("20 %"),
        Some("16 %"),
        Some("39 %"),
        Some("27 %"),
        Some("17 %"),
        None, // among the smaller muscles at the foot of the list
    ];
    println!("shares at 15° and 110°: {found:?}");
    for (found, quoted) in found.iter().zip(quoted) {
        assert_eq!(found.as_deref(), quoted);
    }
    quotes.result()
}

/// Checks that the bars of the elbow-strength lab's frame add up as
/// [`elbow_strength_bars_add_up_to_the_strength`] says.
fn check_bars(frame: &Frame, angle: f64) -> TestResult {
    // The number just before " N·m", and the one after its ", ".
    let value = |text: &str| -> Option<f64> {
        let (before, _) = text.split_once(" N·m")?;
        before.rsplit(' ').next()?.parse().ok()
    };
    let share = |text: &str| -> Option<f64> {
        let (_, after) = text.split_once(" N·m, ")?;
        after.split(' ').next()?.parse().ok()
    };
    let mut groups: Vec<(f64, f64, f64, usize)> = Vec::new();
    for text in labels(frame) {
        if text.ends_with('%') {
            let found = value(text).ok_or("a bar without its value")?;
            let part = share(text).ok_or("a bar without its share")?;
            let group = groups.last_mut().ok_or("a bar before any heading")?;
            group.1 += found;
            group.2 += part;
            group.3 += 1;
        } else if let Some(supplied) = value(text) {
            groups.push((supplied, 0.0, 0.0, 0));
        }
    }
    assert_eq!(groups.len(), 2, "one group for each direction");
    {
        for (direction, (supplied, sum, shares, bars)) in
            ["Bending", "Straightening"].iter().zip(&groups)
        {
            assert!(*bars >= 2, "{direction} at {angle}°");
            let rounding = 0.05 * (*bars as f64 + 1.0);
            assert!(
                (supplied - sum).abs() <= rounding,
                "{direction} at {angle}°: bars add up to {sum}, heading says {supplied}"
            );
            assert!(
                (shares - 100.0).abs() <= 0.5 * *bars as f64,
                "{direction}: {shares} %"
            );
            let strength = readout(frame, &format!("{direction}: largest torque"))?;
            let held_back = readout(frame, &format!("{direction}: held back by the other side"))?;
            // The muscles on the other side co-contract a little against the
            // active ones: more than nothing, and far less than the active
            // ones.
            assert!(held_back >= 0.0 && held_back < 0.2 * supplied);
            assert!((supplied - held_back - strength).abs() <= 0.051);
        }
    }
    Ok(())
}

// -------------------------------------------------------------- weight-curl

/// Runs a lab until its clock stops, in steps of one displayed frame.
fn run_to_the_end(lab: &mut dyn Lab) -> Result<Frame, Failure> {
    let mut last = -1.0;
    for _ in 0..2000 {
        let time = lab.frame().time;
        if time == last {
            return Ok(lab.frame());
        }
        last = time;
        lab.advance(1.0 / 60.0)?;
    }
    Err("the lab never stopped".into())
}

#[test]
fn weight_curl_defaults_reproduce_the_worked_example() -> TestResult {
    // A 2 kg weight raised from 20° to 110° of elbow flexion in one second.
    let mut lab = create("weight-curl")?;
    let start = lab.frame();
    assert_eq!(start.time, 0.0);
    assert!((readout(&start, "Elbow angle")? - 20.0).abs() < 1e-9);
    assert_eq!(readout(&start, "Work done by the active fibres")?, 0.0);
    assert!(start.notice.is_empty());
    assert!(labels(&start).contains(&"2 kg"));

    let end = run_to_the_end(lab.as_mut())?;
    // The move takes one second and is followed by a half-second hold.
    assert!((end.time - 1.5).abs() < 1e-9, "stopped at {}", end.time);
    assert!(end.notice.contains("Reset"), "{}", end.notice);
    assert!((readout(&end, "Elbow angle")? - 110.0).abs() < 0.5);
    assert!((readout(&end, "Target angle")? - 110.0).abs() < 1e-9);
    assert!(readout(&end, "Largest distance from the target so far")? < 2.0);

    // The energy account closes: what the active fibres did is what the arm
    // and weight gained plus what joint damping took.
    let work = readout(&end, "Work done by the active fibres")?;
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    assert!(work > 0.0 && lost > 0.0 && lost < work);
    assert!(
        (work - gained - lost).abs() < 1e-4 * work,
        "work {work} J, gained {gained} J, lost {lost} J"
    );
    assert!(
        (readout(&end, "Work − energy gained − energy lost")? - (work - gained - lost)).abs()
            < 1e-12
    );
    // The energy gained is shown in its three parts, which add up to it. At
    // the end of the hold the arm is at rest, so none of it is motion.
    let height = readout(&end, "Gained as height")?;
    let motion = readout(&end, "Gained as motion")?;
    let stretch = readout(&end, "Gained as stretch of fibres and tendons")?;
    assert!((height + motion + stretch - gained).abs() < 1e-12);
    assert!(motion.abs() < 1e-3, "still moving: {motion} J");
    // By hand: raising the weight alone takes its mass times gravity times
    // the height gained. The arm's own forearm and hand rise as well, but by
    // less than the weight does, so the energy of height gained lies between
    // that and the same again for their mass.
    let raised = readout(&end, "Weight raised by")?;
    let definition = atlas_definition()?;
    let gravity = -definition.gravity[1];
    let below_elbow: f64 = definition
        .bodies
        .iter()
        .filter(|body| ["ulna", "radius", "hand"].contains(&body.name.as_str()))
        .map(|body| body.mass)
        .sum();
    assert!(raised > 0.2 && raised < 0.5, "raised {raised} m");
    let weight_alone = 2.0 * gravity * raised;
    assert!(
        height > weight_alone && height < weight_alone + below_elbow * gravity * raised,
        "height gained {height} J; the weight alone needs {weight_alone} J"
    );

    // The plots end where the readouts do.
    let energy = plot(&end, "energy")?;
    assert_eq!(energy.series.len(), 3);
    let last = |series: &Series| series.points.last().map(|point| point[1]);
    assert_eq!(last(&energy.series[0]), Some(work));
    assert_eq!(last(&energy.series[1]), Some(gained));
    let accounted = last(&energy.series[2]).ok_or("no points")?;
    assert!((accounted - work).abs() < 1e-4 * work);
    let angle = plot(&end, "angle")?;
    assert_eq!(angle.series[1].kind, SeriesKind::Exact);
    assert!((at(&angle.series[1], 1.5)? - 110.0).abs() < 1e-9);
    // Up to four muscles are plotted, and each was active at some time.
    let activation = plot(&end, "activation")?;
    assert!(!activation.series.is_empty() && activation.series.len() <= 4);
    for series in &activation.series {
        let peak = series.points.iter().map(|p| p[1]).fold(0.0, f64::max);
        assert!(peak > 0.02 && peak <= 1.0, "{}: peak {peak}", series.label);
    }
    Ok(())
}

#[test]
fn weight_curl_agrees_with_the_adaptive_integrator() -> TestResult {
    // The lab steps the rigid-tendon model with a fixed step. The same
    // experiment integrated here with the adaptive implicit method, to a
    // tolerance of 1e-8, must end in the same place.
    let mut lab = create("weight-curl")?;
    let end = run_to_the_end(lab.as_mut())?;

    let whole = Arm::atlas(Tendon::Rigid)?;
    let held: Vec<&str> = whole
        .coordinates
        .iter()
        .map(|coordinate| coordinate.name.as_str())
        .filter(|name| *name != "elbow_flexion")
        .collect();
    let definition = atlas_definition()?.holding(&held).carrying("grip", 2.0)?;
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    let model = arm.model.with_damping(DVector::from_element(1, 0.2))?;
    let from = DVector::from_element(1, 20.0_f64.to_radians());
    let to = DVector::from_element(1, 110.0_f64.to_radians());
    let tracking = Tracking::critically_damped(20.0, 0.02);
    let count = model.muscles().len();
    let guess = model.pack(&from, &DVector::zeros(1), &vec![0.02; count], &[])?;
    let still = Target::hold(from.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking)?
        .wanted_activations;
    let start = model.pack(&from, &DVector::zeros(1), &holding, &[])?;
    let n = start.len();
    let mut state = DVector::zeros(n + 2);
    state.rows_mut(0, n).copy_from(&start);
    let mut rate = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let now = y.rows(0, n).into_owned();
        let target = Target::minimum_jerk(&from, &to, 1.0, t);
        let ahead = Target::minimum_jerk(&from, &to, 1.0, t + tracking.activation_horizon);
        let command = model.track_ahead(&now, &target, &ahead, tracking)?;
        let evaluation = model.evaluate(&now, &command.excitations)?;
        let mut dy = DVector::zeros(n + 2);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.active_power;
        dy[n + 1] = evaluation.damping_power;
        Ok(dy)
    };
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    };
    let (reference, _) = tr_bdf2(&mut rate, 0.0, 1.5, &state, tolerance, &mut |_, _| {})?;

    let angle = readout(&end, "Elbow angle")?;
    let work = readout(&end, "Work done by the active fibres")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    println!(
        "fixed step against adaptive: angle {:.2e}°, work {:.2e} J, damping loss {:.2e} J",
        angle - reference[0].to_degrees(),
        work - reference[n],
        lost - reference[n + 1]
    );
    // The chapter says: within a millionth of a degree of the same angle
    // and within 0.00001 J of the same work.
    assert!((angle - reference[0].to_degrees()).abs() < 1e-6);
    assert!((work - reference[n]).abs() < 1e-5);
    assert!((lost - reference[n + 1]).abs() < 1e-3 * reference[n + 1]);
    Ok(())
}

#[test]
fn weight_curl_raises_its_heaviest_weight_with_muscles_at_their_voluntary_ceiling() -> TestResult {
    // The heaviest weight the control allows is within the model's strength
    // for the default move. The controller asks no muscle for more than a
    // person's voluntary activation, 0.96 (`arney2025`; the owner's ruling
    // of 2026-11-19, `Tracking::maximum_activation`): the run must reach that
    // ceiling and never pass it, and still finish, follow its target and
    // keep its energy account. (Until the cleanup pass of 2026-11-19 the
    // controller had no ceiling and the test asked for full activation.)
    // The heaviest weight is 8.5 kg since the owner's ruling of 2026-11-19,
    // on R19d's measured basis (see `weight_curl.rs`); 9 kg stopped at
    // 0.20 s, 0.2 N·m short, from tissue round 14.
    let mut lab = create("weight-curl")?;
    lab.set("weight", 8.5)?;
    // The control goes no higher.
    assert!(lab.set("weight", 9.0).is_err());
    let end = run_to_the_end(lab.as_mut())?;
    assert!((end.time - 1.5).abs() < 1e-9, "{}", end.notice);
    assert!(end.notice.contains("Reset"), "{}", end.notice);
    assert!((readout(&end, "Elbow angle")? - 110.0).abs() < 0.5);
    assert!(readout(&end, "Largest distance from the target so far")? < 2.0);
    let activation = plot(&end, "activation")?;
    let peak = activation
        .series
        .iter()
        .flat_map(|series| series.points.iter().map(|point| point[1]))
        .fold(0.0, f64::max);
    let ceiling = biomech_arm::strength::VOLUNTARY;
    println!("8.5 kg: peak activation {peak:.6} against the ceiling {ceiling}");
    assert!(
        peak > ceiling - 1e-3 && peak <= ceiling + 1e-9,
        "peak activation {peak}"
    );
    let work = readout(&end, "Work done by the active fibres")?;
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    assert!(
        (work - gained - lost).abs() < 1e-4 * work,
        "work {work} J, gained {gained} J, lost {lost} J"
    );

    // Asked to do it in half the shortest time, the muscles fall short at
    // the start, and the lab says so.
    lab.set("duration", 0.5)?;
    let end = run_to_the_end(lab.as_mut())?;
    assert!(end.time < 0.1, "stopped at {}", end.time);
    assert!(end.notice.contains("cannot supply"), "{}", end.notice);
    Ok(())
}

#[test]
fn weight_curl_stays_in_view_with_its_labels_apart_through_the_run() -> TestResult {
    for (weight, from, to) in [(2.0, 20.0, 110.0), (8.5, 5.0, 130.0), (0.0, 60.0, 65.0)] {
        let mut lab = create("weight-curl")?;
        lab.set("weight", weight)?;
        lab.set("from", from)?;
        lab.set("to", to)?;
        let assets = lab.assets();
        let mut last = view_of(lab.as_ref());
        let state = format!("{weight} kg from {from}° to {to}°");
        check_view(lab.as_ref(), &assets, &state)?;
        check_fill(lab.as_ref(), &assets, &state)?;
        // The same things are named for the whole run: the four most active
        // muscles and the elbow's angle. The viewers set them in order of
        // height (see `check_callouts`).
        let named = |frame: &Frame| -> Vec<String> {
            labels(frame)
                .iter()
                .filter(|text| !text.ends_with(" kg"))
                .filter_map(|text| text.rsplit_once(' ').map(|(name, _)| name.to_owned()))
                .collect()
        };
        let first = named(&lab.frame());
        assert!(first.contains(&"elbow".to_owned()), "{first:?}");
        assert!(first.len() >= 2 && first.len() <= 5, "{first:?}");
        for _ in 0..30 {
            lab.advance(0.05)?;
            check_view(lab.as_ref(), &assets, &state)?;
            check_fill(lab.as_ref(), &assets, &state)?;
            assert_eq!(named(&lab.frame()), first, "{state}");
            // The view is fitted to each pose in turn. Even at the fastest
            // point of the move it changes so little in a twentieth of a
            // second that the viewers' glide shows it as following.
            let now = view_of(lab.as_ref());
            let size = now.extent[1];
            let moved = (Vector3::from(now.target) - Vector3::from(last.target)).norm();
            assert!(
                moved < 0.1 * size,
                "{state}: the view's middle moved {moved:.3} m"
            );
            assert!(
                (size / last.extent[1] - 1.0).abs() < 0.1,
                "{state}: the view went from {:.3} m to {size:.3} m",
                last.extent[1]
            );
            last = now;
        }
    }
    Ok(())
}

#[test]
fn elbow_strength_labels_stay_apart_at_every_angle_of_the_chapter() -> TestResult {
    // In the book's view and the desktop's the chart has its names in a
    // column beside the bars; in a phone's, each bar its name and value
    // above it, in a view up to twice as tall as it is wide. Every label is
    // in view and apart from the others at every angle the chapter visits,
    // at the measured men's size, the model's own and the extremes of the
    // stature slider, where the small figure of the arm is largest.
    let mut lab = create("elbow-strength")?;
    let assets = lab.assets();
    let wide = [[460.0, 438.0], [700.0, 420.0]];
    for width in [700.0, 460.0].into_iter().chain(PHONE_VIEW_WIDTHS) {
        lab.set_view_width(width);
        let camera = view_of(lab.as_ref());
        let sizes = if width >= 400.0 {
            wide.to_vec()
        } else {
            vec![phone_view(&camera, width)]
        };
        for (mass, stature) in [(81.5, 1.801), (65.0, 1.72), (110.0, 2.0), (45.0, 1.5)] {
            lab.set("mass", mass)?;
            lab.set("stature", stature)?;
            for angle in [15.0, 40.0, 65.0, 90.0, 110.0] {
                lab.set("elbow", angle)?;
                let state = format!("{width} px wide, {stature} m, {mass} kg, elbow at {angle}°");
                check_view_in(lab.as_ref(), &assets, &state, &sizes)?;
            }
        }
    }
    Ok(())
}

/// The numbers a chapter quotes from a lab's runs, each set beside what the
/// lab shows, rounded to the digits quoted. Every number is printed, and
/// every one that differs is reported together.
#[derive(Default)]
struct Quotes {
    differ: Vec<String>,
}

impl Quotes {
    fn check(&mut self, what: &str, found: f64, quoted: f64, decimals: usize) {
        let finer = decimals + 2;
        println!("{what}: {found:.finer$} (quoted {quoted:.decimals$})");
        let (found, said) = (
            format!("{found:.decimals$}"),
            format!("{quoted:.decimals$}"),
        );
        if found != said {
            self.differ.push(format!("{what}: {found} against {said}"));
        }
    }

    fn result(self) -> TestResult {
        if self.differ.is_empty() {
            Ok(())
        } else {
            Err(self.differ.join("; ").into())
        }
    }
}

/// The activation curve of one muscle in the `activation` plot.
fn activation_of<'a>(frame: &'a Frame, muscle: &str) -> Result<&'a Series, Failure> {
    plot(frame, "activation")?
        .series
        .iter()
        .find(|series| series.label == muscle)
        .ok_or_else(|| format!("`{muscle}` is not plotted").into())
}

/// The largest value of a curve from `from` to `to` seconds.
fn peak(series: &Series, from: f64, to: f64) -> f64 {
    series
        .points
        .iter()
        .filter(|point| point[0] >= from - 1e-9 && point[0] <= to + 1e-9)
        .map(|point| point[1])
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The value of a curve at its first and at its last point.
fn ends(series: &Series) -> Result<(f64, f64), Failure> {
    match (series.points.first(), series.points.last()) {
        (Some(first), Some(last)) => Ok((first[1], last[1])),
        _ => Err(format!("`{}` has no points", series.label).into()),
    }
}

/// Runs a lab to its end and prints how far the arm strayed from its
/// target motion and how far from its target it ended.
fn reported_run(lab: &mut dyn Lab) -> Result<Frame, Failure> {
    let end = run_to_the_end(lab)?;
    println!(
        "{}: strayed {:.4}° at most, ended {:.4}° from the target",
        lab.describe().name,
        readout(&end, "Largest distance from the target so far")?,
        readout(&end, "Elbow angle")? - readout(&end, "Target angle")?
    );
    Ok(end)
}

#[test]
fn weight_curl_gives_the_numbers_its_chapter_quotes() -> TestResult {
    // The steps of "Try it: raising a weight" in "Stage 3: the whole arm in
    // one dimension", run as a reader runs them. The numbers are those since
    // modelling round M-A of the arm's muscles and segments; the chapter is
    // to follow (the values it prints are in the comments).
    // Re-measured in carpus round 3 (brachioradialis and pronator teres at
    // their measured attachment distances; deactivation 0.068 s).
    // Re-pinned in the book pass 2026-11-28, on the model of joint round 16
    // and the forearm share round; the chapter quotes these now (the values
    // before are in the comments, "was"). Re-pinned again after R26a's
    // forearm fibre lengths (book pass 2026-11-28, "R26a was"), and after
    // R26b's pronator teres fibres ("R26b was").
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b's
    // measured elbow attachments ("4b was"): the biceps's insertion 34 mm
    // below the radial head, triceps long and lateral 19.9 mm from the
    // olecranon's tip, the forearm extensors on `bernholt2020`'s footprints
    // and pronator teres at `frangiamore2018`'s centre. Every run of the
    // chapter still completes; only the too-fast heaviest move (step 7's
    // last) stops, as it is meant to, now 7.8 N·m short.
    // Re-pinned in elbow round E2 (2026-11-30), ECRB's line origin at the
    // proximal point of its measured footprint (model-own values): before
    // it 10.90 / -0.34 J (fibre work and stretch), 3.33 / -0.34 J with no
    // weight, 11.62 J and 0.48° in the fast move, 10.97 / 10.26 J with
    // stretching tendons, the too-fast move 7.8 N·m short.
    // Re-pinned in elbow round E4 (2026-11-30), the triceps wrapping the
    // olecranon on the ulna (model-own values; "E4 was" in the comments).
    // Re-pinned in own-mesh stage 11 (2026-12-02), the biceps's and the long
    // triceps's origins at their measured scapular sites (`arm_origins`;
    // model-own values, "OM11 was" in the comments).
    let mut quotes = Quotes::default();
    let mut lab = create("weight-curl")?;

    // Steps 1 to 3: the worked example.
    let end = reported_run(lab.as_mut())?;
    quotes.check(
        "weight raised, m",
        readout(&end, "Weight raised by")?,
        0.386, // was 0.387; 0.383 before the cleanup pass of 2026-11-19
        3,
    );
    quotes.check(
        "elbow at the end, °",
        readout(&end, "Elbow angle")?,
        110.0,
        1,
    );
    let strayed = readout(&end, "Largest distance from the target so far")?;
    quotes.check("largest distance from the target, °", strayed, 0.02, 2); // 0.01
    quotes.check("height, J", readout(&end, "Gained as height")?, 10.54, 2); // was 10.57; 10.45; 10.54
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("fibre work, J", work, 10.83, 2); // I54 was 10.95; OM11 was 10.90; E4 was 10.89; 4b was 10.88; 8.61 before passive round M1 (re-pinned in Q1, 2026-11-29); R26b was 8.57; R26a was 8.59; was 8.62; 8.95 before the cleanup pass of 2026-11-19; 8.69 before tissue round 14; 8.67 before the line-model round wrist-hand; // 9.51; 8.58 before P17's 85 mm medial head
    let stretch = readout(&end, "Gained as stretch of fibres and tendons")?;
    quotes.check("stretch, J", stretch, -0.41, 2); // I54 was -0.30; OM11 was -0.34; E4 was -0.35; 4b was -0.36; -2.63 before passive round M1 (Q1); -2.64 before carpus round 4 (ECU in its groove; re-pinned by integration lane I1, 2026-11-28); R26b was -2.67; R26a was -2.65; // -2.20 before the cleanup pass; -2.47 before tissue round 14; -2.49 before the line-model round wrist-hand; // -1.74; -2.58
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    quotes.check("energy gained, J", gained, 10.12, 2); // I54 was 10.24; OM11 was 10.19; 4b was 10.17; 7.90 before passive round M1 (Q1); R26b was 7.86; R26a was 7.89; was 7.91; 8.25 before the cleanup pass; 7.98 before tissue round 14; 7.96 before the line-model round wrist-hand; // 8.80; 7.87
    let lost = readout(&end, "Energy lost to joint damping")?;
    quotes.check("damping loss, J", lost, 0.71, 2);
    // The account, by the section "Check: the energy account": to within
    // 0.00002 J, as the chapter says (re-pinned in the book pass 2026-11-28;
    // 0.00001 J before, the account now closing to 1.08e-5 J).
    assert!(
        (work - gained - lost).abs() < 2e-5,
        "{}",
        work - gained - lost
    );
    let biceps = activation_of(&end, "biceps long")?;
    let brachioradialis = activation_of(&end, "brachioradialis")?;
    let brachialis = activation_of(&end, "brachialis")?;
    let (biceps_start, biceps_end) = ends(biceps)?;
    quotes.check("biceps long at 20°", biceps_start, 0.06, 2); // I54 was 0.09; OM11 was 0.08; 0.03 before passive round M1 (Q1); R26b was 0.02; // 0.07 before the cleanup pass; 0.08 before tissue round 14; 0.12
                                                               // The muscle that starts the lift most active: the long head of biceps
                                                               // until tissue round 14; with the elbow muscles at their measured
                                                               // shares (holzbaur2007vol), brachialis.
    let mut first = ("", f64::NEG_INFINITY);
    for series in &plot(&end, "activation")?.series {
        let start = ends(series)?.0;
        println!("{} at 20°: {start:.4}", series.label);
        if start > first.1 {
            first = (series.label.as_str(), start);
        }
    }
    assert_eq!(first.0, "brachialis", "{first:?}");
    // Step 3 quotes it; since passive round M1 (Q1, 2026-11-29): 0.04 before,
    // when the stretched flexors held most of the weight at 20°.
    quotes.check("brachialis at 20°", first.1, 0.20, 2); // I54 was 0.22; E4 was 0.21; 4b was 0.19
    quotes.check("biceps long in the lift", peak(biceps, 0.0, 1.0), 0.24, 2); // I54 was 0.28; OM11 was 0.26; 4b was 0.27; 0.20 before passive round M1 (Q1); 0.30 before the cleanup pass; 0.32 before tissue round 14; 0.29; 0.3150, written 0.32 in round M-A; 0.31 before P17
    let radial = peak(brachioradialis, 0.0, 1.0);
    quotes.check("brachioradialis in the lift", radial, 0.13, 2); // 0.12 before the cleanup pass; 0.18 before tissue round 14; 0.28; 0.17
    quotes.check("brachioradialis at 110°", ends(brachioradialis)?.1, 0.11, 2); // I54 was 0.12; OM11 was 0.11; 0.14 before passive round M1 (Q1); 0.12 before the cleanup pass; 0.18 before tissue round 14; 0.28
    quotes.check("brachialis at 110°", ends(brachialis)?.1, 0.16, 2); // 0.19 before passive round M1 (Q1); 0.20 before carpus round 4 (0.1948 now; re-pinned by integration lane I1, 2026-11-28); R26b was 0.19 (0.1950 now); was 0.20; 0.25 before the cleanup pass; 0.16 before tissue round 14; 0.22
    quotes.check("biceps long at 110°", biceps_end, 0.11, 2); // I54 was 0.10; OM11 was 0.11; 4b was 0.10; 0.09 before passive round M1 (Q1); was 0.10; 0.12 before the cleanup pass; 0.17 before tissue round 14; 0.16 before the line-model round wrist-hand; // 0.09

    // Step 4: no weight.
    lab.set("weight", 0.0)?;
    let end = reported_run(lab.as_mut())?;
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("no weight: fibre work, J", work, 3.26, 2); // I54 was 3.38; OM11 was 3.33; E4 was 3.32; 4b was 3.31; 1.04 before passive round M1 (Q1); R26b was 1.00; R26a was 1.02; was 1.03; 1.45 before the cleanup pass; 1.18 before tissue round 14; 1.16 before the line-model round wrist-hand; // 2.00; 1.07
    let height = readout(&end, "Gained as height")?;
    quotes.check("no weight: height, J", height, 2.97, 2); // was 2.98; 2.95 before the cleanup pass; 3.04
    let stretch = readout(&end, "Gained as stretch of fibres and tendons")?;
    quotes.check("no weight: stretch, J", stretch, -0.41, 2); // I54 was -0.30; OM11 was -0.34; E4 was -0.35; 4b was -0.36; -2.63 before passive round M1 (Q1); -2.64 before carpus round 4 (re-pinned by integration lane I1, 2026-11-28); R26b was -2.67; R26a was -2.65; // -2.20 before the cleanup pass; -2.47 before tissue round 14; -2.49 before the line-model round wrist-hand; // -1.74; -2.58
    let lost = readout(&end, "Energy lost to joint damping")?;
    quotes.check("no weight: damping loss, J", lost, 0.71, 2); // 0.70 before passive round M1 (Q1)

    // Step 5: faster.
    lab.set("weight", 2.0)?;
    lab.set("duration", 0.5)?;
    let end = reported_run(lab.as_mut())?;
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("fast: fibre work, J", work, 11.55, 2); // I54 was 11.66; OM11 was 11.62; E4 was 11.61; 4b was 11.60; 9.32 before passive round M1 (Q1); R26b was 9.28; R26a was 9.31; was 9.33; 9.68 before the cleanup pass; 9.41 before tissue round 14; 9.39 before the line-model round wrist-hand; // 10.22; 9.30
    let lost = readout(&end, "Energy lost to joint damping")?;
    quotes.check("fast: damping loss, J", lost, 1.42, 2); // T24 was 1.43 (the controller reckons the fibres at the target speed by default; model-own, re-pinned); 4b was 1.42; 1.43 before the cleanup pass; 1.42
    let strayed = readout(&end, "Largest distance from the target so far")?;
    quotes.check("fast: largest distance, °", strayed, 0.42, 2); // I54 was 0.47; OM11 was 0.48; T24 was 0.50 (the fibres at the target speed: their damping left on the error; model-own, re-pinned); E4 was 0.49; 4b was 0.47; 0.28 before passive round M1 (Q1); R26b was 0.27; // was 0.30; 0.75 before the cleanup pass; 0.61 before tissue round 14; 0.16; 0.62
    let biceps = peak(activation_of(&end, "biceps long")?, 0.0, 1.0);
    quotes.check("fast: biceps long", biceps, 0.50, 2); // I54 was 0.58; E4 was 0.57; 4b was 0.54; 0.50 before passive round M1 (Q1); R26b was 0.49; // was 0.50; 0.77 before the cleanup pass; 0.91 before tissue round 14; 0.71; 0.90

    // Step 6: stretching tendons.
    lab.set("duration", 1.0)?;
    choose(lab.as_mut(), "tendon", "stretching")?;
    let end = reported_run(lab.as_mut())?;
    let strayed = readout(&end, "Largest distance from the target so far")?;
    quotes.check("stretching: largest distance, °", strayed, 0.01, 2); // I54 was 0.02; OM11 was 0.01; 4b was 0.02; 0.01 before passive round M1 (Q1); 0.03 before the cleanup pass; 0.22 before tissue round 14 (P21 reckoning); 0.21 before P17; 0.06; 0.20 with each tendon reckoned as held still
    let work = readout(&end, "Work done by the active fibres")?;
    quotes.check("stretching: fibre work, J", work, 10.92, 2); // I54 was 10.95; OM11 was 10.96; 4b was 10.93; 8.86 before passive round M1 (Q1); R26b was 8.83; R26a was 8.85; was 8.88; 9.14 before the cleanup pass; 8.94 before tissue round 14; 8.92 before the line-model round wrist-hand; // 8.83 before P17; 9.61; 8.84 with each tendon reckoned as held still
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    quotes.check("stretching: energy gained, J", gained, 10.22, 2); // I54 was 10.25; OM11 was 10.26; E4 was 10.25; 4b was 10.23; 8.15 before passive round M1 (Q1); R26b was 8.12; R26a was 8.14; was 8.17; 8.44 before the cleanup pass; 8.24 before tissue round 14; 8.22 before the line-model round wrist-hand; // 8.91; 8.13

    // Step 7: the limit, 8.5 kg since the owner's ruling of 2026-11-19 (R19d:
    // the mean of freylaw2012's men, scaled to the atlas man, moves 8.8 kg
    // in this move). 9 kg until then, which stops at 0.20 s, 0.2 N·m short,
    // since tissue round 14.
    choose(lab.as_mut(), "tendon", "rigid")?;
    lab.set("weight", 8.5)?;
    let end = reported_run(lab.as_mut())?;
    assert!((end.time - 1.5).abs() < 1e-9, "{}", end.notice);
    let work = readout(&end, "Work done by the active fibres")?;
    // 9 kg: 34.95; 34.93 before the line-model round wrist-hand; 10 kg:
    // 39.52; 34.84 before P17.
    quotes.check("8.5 kg: fibre work, J", work, 35.42, 2); // I54 was 35.54; OM11 was 35.49; 4b was 35.47; 33.20 before passive round M1 (Q1); R26b was 33.16; R26a was 33.19; was 33.27; 33.34 before the cleanup pass
    quotes.check(
        "8.5 kg: largest distance, °",
        readout(&end, "Largest distance from the target so far")?,
        0.02, // 0.04 before the cleanup pass
        2,
    );
    // Since the cleanup pass of 2026-11-19 the controller asks no muscle for
    // more than the voluntary activation, 0.96 (`arney2025`), so "fully on"
    // is at that ceiling. Before it the long head of biceps was fully on for
    // a fifth of the lift (a third at 9 kg before tissue round 14).
    let ceiling = biomech_arm::strength::VOLUNTARY;
    let full = |series: &Series, from: f64, to: f64| -> f64 {
        series
            .points
            .windows(2)
            .filter(|pair| pair[0][0] >= from - 1e-9 && pair[1][0] <= to + 1e-9)
            .filter(|pair| pair[0][1] > ceiling - 1e-3 && pair[1][1] > ceiling - 1e-3)
            .map(|pair| pair[1][0] - pair[0][0])
            .sum()
    };
    for series in &plot(&end, "activation")?.series {
        println!(
            "8.5 kg: {} at the ceiling for {:.3} s of the lift, at most {:.4}",
            series.label,
            full(series, 0.0, 1.0),
            peak(series, 0.0, 1.0)
        );
    }
    let biceps = full(activation_of(&end, "biceps long")?, 0.0, 1.0);
    // Since passive round M1 (re-pinned in Q1, 2026-11-29) the long head of
    // biceps reaches the ceiling again: the stretched flexors no longer help
    // at the start. From the book pass 2026-11-28 until M1 it never reached
    // it (peak 0.94); 0.02 s before that.
    quotes.check("8.5 kg: biceps long at the ceiling, s", biceps, 0.18, 2); // I54 was 0.20; OM11 was 0.21; E4 was 0.20; 4b was 0.16
    let brachialis = full(activation_of(&end, "brachialis")?, 0.0, 1.0);
    quotes.check("8.5 kg: brachialis at the ceiling, s", brachialis, 0.417, 3); // I54 was 0.408; 49 steps of 1/120 s; OM11 was 0.417 (50 steps); 4b was 0.375 (45 steps); 0.25 before passive round M1 (Q1); R26b was 0.24; // was 0.26
                                                                                // At 10 kg (before the arm's fibres and tendons were derived from the
                                                                                // measurements in modelling round M-A) brachioradialis was also fully on
                                                                                // for most of the hold, to its end; at 9 kg before tissue round 14, and
                                                                                // at 8.5 kg, no muscle is at the ceiling in the hold. Brachialis ends
                                                                                // highest at 8.5 kg (brachioradialis at 0.59 at 9 kg before tissue
                                                                                // round 14).
    let mut highest = ("", f64::NEG_INFINITY);
    for series in &plot(&end, "activation")?.series {
        let held = full(series, 1.0, 1.5);
        let (_, last) = ends(series)?;
        println!(
            "8.5 kg: {} at the ceiling for {held:.3} s of the hold, {last:.2} at its end",
            series.label
        );
        assert!(held < 1e-9, "{}", series.label);
        if last > highest.1 {
            highest = (series.label.as_str(), last);
        }
    }
    assert_eq!(highest.0, "brachialis", "{highest:?}");
    quotes.check("8.5 kg: brachialis at the end", highest.1, 0.51, 2); // I54 was 0.53; OM11 was 0.51; 4b was 0.52; 0.59 before passive round M1 (Q1); R26a was 0.58; was 0.59; 0.77 before the cleanup pass
    lab.set("duration", 0.5)?;
    let end = reported_run(lab.as_mut())?;
    println!("8.5 kg in 0.5 s: {}", end.notice);
    assert!(end.time < 0.1, "stopped at {}", end.time);
    // 9 kg: 9.8 N·m; 9.9 N·m before the line-model round wrist-hand held
    // the wrist's tendons (the elbow-crossing wrist muscles' slack lengths
    // moved).
    // 8.3 N·m before the cleanup pass of 2026-11-19; 2.9 N·m before carpus
    // round 3 put brachioradialis and pronator teres at their measured
    // attachment distances (more leverage, so less short in the too-fast move).
    // 2.3 N·m until the book pass 2026-11-28 (re-pinned: 1.7 N·m on joint
    // round 16's model).
    // 1.7 N·m before R26b's pronator teres fibres (book pass 2026-11-28).
    // 2.1 N·m before passive round M1 (re-pinned in Q1, 2026-11-29).
    // 6.1 N·m before own-mesh stage 4b (re-pinned in quotes lane Q2,
    // 2026-11-30): the biceps's measured insertion stays on the elbow's
    // cylinder longer, so its lever near the start is smaller (at 20°, 23.5
    // → 18.3 mm palm up), and the move asks most of it there.
    // 7.8 N·m before elbow round E2 (2026-11-30) moved ECRB's line origin to
    // the proximal point of its measured footprint: a model-own quote,
    // re-pinned.
    // 8.1 N·m before own-mesh stage 11 (2026-12-02) put the biceps's and
    // the long triceps's origins at their measured sites (`arm_origins`):
    // a model-own quote, re-pinned. Own-mesh stage 8 read this stop as the
    // worked example's; it is this too-fast move's, as meant.
    // 7.1 N·m before issue I54 (2026-12-23): the biceps's fibres start
    // longer, past the top of their curve near a straight elbow; re-pinned.
    assert!(end.notice.contains("fall 7.9 N·m short"), "{}", end.notice);
    quotes.result()
}

#[test]
fn weight_curl_with_stretching_tendons_follows_the_same_motion() -> TestResult {
    let mut lab = create("weight-curl")?;
    let rigid = run_to_the_end(lab.as_mut())?;
    lab.set("tendon", 1.0)?;
    assert_eq!(
        lab.frame().time,
        0.0,
        "changing the tendons restarts the run"
    );
    let end = reported_run(lab.as_mut())?;
    assert!((end.time - 1.5).abs() < 1e-9, "{}", end.notice);
    assert!((readout(&end, "Elbow angle")? - 110.0).abs() < 0.5);
    assert!(readout(&end, "Largest distance from the target so far")? < 2.0);
    let work = readout(&end, "Work done by the active fibres")?;
    let gained = readout(&end, "Energy gained by the arm and the weight")?;
    let lost = readout(&end, "Energy lost to joint damping")?;
    // The implicit integrator works to a tolerance of 1e-5, so the account
    // closes less tightly than with the fixed step, though still to a
    // thousandth of the work.
    assert!(
        (work - gained - lost).abs() < 1e-3 * work,
        "work {work} J, gained {gained} J, lost {lost} J"
    );
    // The weight ends at the same height, so much the same energy is gained;
    // stretched tendons hold a little more.
    let rigid_gained = readout(&rigid, "Energy gained by the arm and the weight")?;
    assert!((gained - rigid_gained).abs() < 0.05 * rigid_gained);
    Ok(())
}

#[test]
fn weight_curl_ends_with_a_reason_in_every_corner_of_its_controls() -> TestResult {
    let mut lab = create("weight-curl")?;
    let limits: Vec<(String, f64, f64)> = lab
        .describe()
        .controls
        .iter()
        .filter_map(|control| match control.kind {
            ControlKind::Range { min, max, .. } => Some((control.name.clone(), min, max)),
            ControlKind::Choice { .. } => None,
        })
        .collect();
    assert_eq!(limits.len(), 4);
    for corner in 0..(1 << limits.len()) {
        let mut wanted = HashMap::new();
        for (bit, (name, low, high)) in limits.iter().enumerate() {
            let value = if corner >> bit & 1 == 0 { *low } else { *high };
            lab.set(name, value)?;
            wanted.insert(name.as_str(), value);
        }
        let end = run_to_the_end(lab.as_mut())?;
        let describe = format!("{wanted:?}");
        assert!(
            !end.notice.is_empty(),
            "{describe}: stopped without a reason"
        );
        assert!(
            end.readouts.iter().all(|readout| readout.value.is_finite()),
            "{describe}"
        );
        let full_time = wanted["duration"] + 0.5;
        if end.notice.contains("Reset") {
            // The run reached its end: the elbow is where it was sent.
            assert!((end.time - full_time).abs() < 1e-9, "{describe}");
            assert!(
                (readout(&end, "Elbow angle")? - wanted["to"]).abs() < 1.0,
                "{describe}: ended at {}°",
                readout(&end, "Elbow angle")?
            );
        } else {
            // It stopped early, and says that the muscles were not strong enough.
            assert!(end.time < full_time, "{describe}");
            assert!(end.notice.contains("cannot supply"), "{}", end.notice);
        }
    }
    Ok(())
}

// ----------------------------------------------------------- wrist-strength

/// Delp et al.'s posture in the model: elbow 90°, the forearm at
/// `pronation` degrees and the wrist at `flexion` and `deviation` degrees,
/// as `atlas_forearm.rs`'s Delp tests pose it.
fn delp_posture(
    arm: &Arm,
    pronation: f64,
    flexion: f64,
    deviation: f64,
) -> Result<DVector<f64>, Failure> {
    pose(
        arm,
        &[
            ("elbow_flexion", 90.0),
            ("forearm_pronation", pronation),
            ("wrist_flexion", flexion),
            ("wrist_deviation", deviation),
        ],
    )
}

/// The model's palm-down forearm: the end of its pronation range.
fn palm_down(arm: &Arm) -> Result<f64, Failure> {
    let forearm = arm.coordinate("forearm_pronation").ok_or("no forearm")?;
    Ok(arm.coordinates[forearm].range[1].to_degrees())
}

/// The row of `delp1996`'s table of wrist moments for one quantity and
/// muscle group whose wrist position starts with `position`.
fn delp_row(
    quantity: &str,
    position: &str,
    group: &str,
) -> Result<HashMap<String, String>, Failure> {
    measurements("c_delp1996_wrist_isometric_moments.csv")?
        .into_iter()
        .find(|row| {
            row.get("quantity").is_some_and(|q| q.starts_with(quantity))
                && row
                    .get("wrist_position")
                    .is_some_and(|p| p.starts_with(position))
                && row.get("muscle_group").map(String::as_str) == Some(group)
        })
        .ok_or_else(|| format!("no {quantity} at {position} for {group}").into())
}

/// Delp's Fig. 2 row at 40°, where its 95 per cent interval was read.
fn delp_curve_at_40() -> Result<HashMap<String, String>, Failure> {
    measurements("c_delp1996_fig2_flexion_moment_by_wrist_angle.csv")?
        .into_iter()
        .find(|row| row.get("wrist_angle_deg").map(String::as_str) == Some("40"))
        .ok_or_else(|| "no 40° row".into())
}

#[test]
fn wrist_strength_plots_delps_tables() -> TestResult {
    // Every measured point the lab plots is a value of the committed tables:
    // Fig. 2's mean bending curve and its 95 per cent interval at 40°, and
    // Table 1's means, least and largest at the three tilts (plotted at the
    // ten men's mean limits, 29° toward the thumb and 35° toward the little
    // finger).
    let lab = create("wrist-strength")?;
    let frame = lab.frame();
    let bending = plot(&frame, "bending")?;
    let measured: Vec<&Series> = bending
        .series
        .iter()
        .filter(|series| series.kind == SeriesKind::Measured)
        .collect();
    assert_eq!(measured.len(), 2);
    let curve = measurements("c_delp1996_fig2_flexion_moment_by_wrist_angle.csv")?;
    assert_eq!(measured[0].points.len(), curve.len());
    for row in &curve {
        let angle = number(row, "wrist_angle_deg")?;
        assert!((at(measured[0], angle)? - number(row, "moment_mean_Nm")?).abs() < 1e-9);
    }
    let row = delp_curve_at_40()?;
    assert_eq!(
        measured[1].points,
        vec![
            [40.0, number(&row, "ci95_low_Nm")?],
            [40.0, number(&row, "ci95_high_Nm")?]
        ]
    );
    let tilting = plot(&frame, "tilting")?;
    let measured: Vec<&Series> = tilting
        .series
        .iter()
        .filter(|series| series.kind == SeriesKind::Measured)
        .collect();
    assert_eq!(measured.len(), 4);
    for (series, group) in [(0, "ulnar deviators"), (2, "radial deviators")] {
        for (position, angle) in [
            ("full radial", -29.0),
            ("neutral", 0.0),
            ("full ulnar", 35.0),
        ] {
            let row = delp_row("maximum isometric moment", position, group)?;
            assert!((at(measured[series], angle)? - number(&row, "moment_mean_Nm")?).abs() < 1e-9);
            for column in ["moment_min_Nm", "moment_max_Nm"] {
                let value = number(&row, column)?;
                assert!(
                    measured[series + 1]
                        .points
                        .iter()
                        .any(|p| p[0] == angle && (p[1] - value).abs() < 1e-9),
                    "{group} {position} {column}"
                );
            }
        }
    }
    for series in bending.series.iter().chain(&tilting.series) {
        if series.kind == SeriesKind::Measured {
            assert_eq!(series.source.as_deref(), Some("delp1996"));
        }
    }
    Ok(())
}

#[test]
fn wrist_strength_shows_the_moments_of_the_models_delp_tests() -> TestResult {
    // The lab's model moments are those of `atlas_forearm.rs`'s three Delp
    // tests, worked out here with `biomech_arm` in the same postures and
    // under the same activation rules: bending thumb up, tilting palm down at
    // the model's pronation limit, at Table 1's positions inside the model's
    // range of tilt; and its measured readouts are the tables' values.
    use biomech_arm::strength::{strength, Protocol};
    let arm = Arm::atlas(Tendon::Rigid)?;
    let mut lab = create("wrist-strength")?;
    for flexion in [-79.0, -20.0, 0.0, 40.0, 87.0] {
        lab.set("flexion", flexion)?;
        let frame = lab.frame();
        let q = delp_posture(&arm, 0.0, flexion, 0.0)?;
        let (bending, straightening) = strength(
            &arm,
            "wrist_flexion",
            &q,
            Protocol::Delp1996FlexionExtension,
        )?;
        assert!((readout(&frame, "Thumb up: bending moment")? - bending).abs() < 1e-9);
        assert!((readout(&frame, "Thumb up: straightening moment")? - straightening).abs() < 1e-9);
        let cursor = plot(&frame, "bending")?.cursor.ok_or("no cursor")?;
        assert!(cursor[0] == flexion && (cursor[1] - bending).abs() < 1e-9);
    }
    // At 40° the SD comes from Fig. 2's 95 per cent interval with t of nine
    // degrees of freedom, as the test derives it.
    lab.set("flexion", 40.0)?;
    let frame = lab.frame();
    let row = delp_curve_at_40()?;
    let (low, high) = (number(&row, "ci95_low_Nm")?, number(&row, "ci95_high_Nm")?);
    let sd = (high - low) / 2.0 * number(&row, "n_subjects")?.sqrt() / 2.262;
    let mean = number(&row, "moment_mean_Nm")?;
    assert_eq!(readout(&frame, "Bending: the ten men's mean here")?, mean);
    assert!(
        (readout(
            &frame,
            "Bending: the ten men's SD here (from the 95 % interval)"
        )? - sd)
            .abs()
            < 1e-9
    );
    assert!(
        (readout(&frame, "Bending: model above the men's mean by")?
            - (readout(&frame, "Thumb up: bending moment")? - mean) / sd)
            .abs()
            < 1e-9
    );
    for (name, group) in [
        ("Bending", "wrist flexors"),
        ("Straightening", "wrist extensors"),
    ] {
        let row = delp_row("peak maximum isometric moment", "over flexion", group)?;
        assert_eq!(
            readout(
                &frame,
                &format!("{name}: least of the ten men's own greatest")
            )?,
            number(&row, "moment_min_Nm")?
        );
        assert_eq!(
            readout(
                &frame,
                &format!("{name}: largest of the ten men's own greatest")
            )?,
            number(&row, "moment_max_Nm")?
        );
    }
    let pronation = palm_down(&arm)?;
    let mut inside = 0;
    let mut most = [0.0_f64, 0.0];
    lab.set("test", 1.0)?;
    for (position, angle) in [
        ("full radial", -24.0),
        ("neutral", 0.0),
        ("full ulnar", 35.0),
    ] {
        lab.set("deviation", angle)?;
        let frame = lab.frame();
        let q = delp_posture(&arm, pronation, 0.0, angle)?;
        let (ulnar, radial) = strength(&arm, "wrist_deviation", &q, Protocol::Delp1996Deviation)?;
        assert!(
            (readout(&frame, "Palm down: moment toward the little finger")? - ulnar).abs() < 1e-9
        );
        assert!((readout(&frame, "Palm down: moment toward the thumb")? - radial).abs() < 1e-9);
        for (side, group, model) in [
            ("Toward the little finger", "ulnar deviators", ulnar),
            ("Toward the thumb", "radial deviators", radial),
        ] {
            let row = delp_row("maximum isometric moment", position, group)?;
            let (least, largest) = (
                number(&row, "moment_min_Nm")?,
                number(&row, "moment_max_Nm")?,
            );
            assert_eq!(
                readout(&frame, &format!("{side}: the ten men's mean here"))?,
                number(&row, "moment_mean_Nm")?
            );
            assert_eq!(
                readout(&frame, &format!("{side}: the least of the ten"))?,
                least
            );
            assert_eq!(
                readout(&frame, &format!("{side}: the largest of the ten"))?,
                largest
            );
            inside += usize::from((least..=largest).contains(&model));
        }
        most = [most[0].max(ulnar), most[1].max(radial)];
    }
    let frame = lab.frame();
    assert_eq!(
        readout(
            &frame,
            "Table 1: the model's moments inside the ten men's range"
        )?,
        inside as f64
    );
    for (side, group, model) in [
        ("Toward the little finger", "ulnar deviators", most[0]),
        ("Toward the thumb", "radial deviators", most[1]),
    ] {
        let row = delp_row("peak maximum isometric moment", "over radial-ulnar", group)?;
        let z = (model - number(&row, "moment_mean_Nm")?) / number(&row, "moment_sd_Nm")?;
        let greatest = readout(
            &frame,
            &format!("{side}: the model's greatest of the three positions"),
        )?;
        assert!((greatest - model).abs() < 1e-9, "{side}");
        let shown = readout(
            &frame,
            &format!("{side}: model above the men's mean greatest by"),
        )?;
        assert!((shown - z).abs() < 1e-9, "{side}");
    }
    Ok(())
}

#[test]
fn wrist_strength_runs_with_every_control_at_its_ends() -> TestResult {
    // Both tests, each slider at both ends of its range and at its default,
    // playing and still: the lab draws its figure, fits its view, and every
    // readout and plotted point is a number.
    let mut lab = create("wrist-strength")?;
    for test in [0.0, 1.0] {
        lab.set("test", test)?;
        for control in lab.describe().controls {
            let ControlKind::Range { min, max, .. } = control.kind else {
                continue;
            };
            for value in [min, max, control.default] {
                lab.set(&control.name, value)?;
                for _ in 0..3 {
                    let frame = lab.frame();
                    assert!(frame.notice.is_empty(), "{}", frame.notice);
                    assert!(frame.readouts.iter().all(|r| r.value.is_finite()));
                    assert!(frame.plots.iter().all(|p| p.series.iter().all(|s| s
                        .points
                        .iter()
                        .flatten()
                        .all(|v| v.is_finite()))));
                    assert!(frame
                        .scene
                        .iter()
                        .any(|item| matches!(item, Item::Asset { .. })));
                    assert!(lab.view().is_some());
                    lab.advance(1.3)?;
                }
                lab.reset();
            }
        }
    }
    Ok(())
}

#[test]
fn wrist_strength_steps_read_as_the_chapter_says() -> TestResult {
    // The steps of "Try it: Delp's tests" in "The wrist as two rows of
    // bones" (L1, 2026-11-29, on the committed model after carpus round 7: joint round 15's
    // carpal seat, the pisiform turning as measured on its Brown seat). Regression pins
    // on the model's own values; the measured verdicts are
    // `atlas_forearm.rs`'s tests. Re-pinned in hand round H2k (the thumb ray
    // seated on the trapezium, which moves the four long thumb tendons, all
    // crossing the wrist): before it 17.06 N·m and 1.63 SD at 40°, 19.54 N·m
    // greatest, straightening's greatest 6.78 N·m at -29°, 18.74 N·m at
    // -40°, Table 1 6.66 / 5.88, 3.98 / 10.54, 7.94 / -1.85 N·m, the greatest
    // of three 7.94 (-0.71 SD) and 10.54 (-0.23 SD).
    // Re-pinned in hand round H2r (the long finger flexors' measured wrist
    // levers, larger in flexion than in extension, and their operating
    // length at maximal effort): before it 16.98 N·m and 1.60 SD at 40°,
    // 19.17 N·m greatest at -41°, straightening's greatest 6.83 N·m at -24°,
    // 18.36 N·m at -40°, Table 1 6.71 / 5.83, 4.04 / 10.48, 7.89 / -1.80
    // N·m, the greatest of three 7.89 (-0.73 SD) and 10.48 (-0.26 SD).
    // Re-pinned in quotes lane Q2 (2026-11-30) after own-mesh stage 4b put
    // the origins of ECRL, ECRB, ED, EDM and ECU on `bernholt2020`'s
    // footprints, which changes their slack lengths and so their wrist
    // moments: before it 19.78 N·m and 2.37 SD at 40°, 23.03 N·m greatest
    // at 9°, straightening's greatest 6.89 N·m at -15°, Table 1 6.80 / 5.74,
    // 4.02 / 10.50, 8.65 / -2.56 N·m, the greatest of three 8.65 (-0.38 SD)
    // and 10.50 (-0.25 SD).
    // Re-pinned in elbow round E2 (2026-11-30), when ECRB's line origin
    // moved to the proximal point of `bernholt2020`'s footprint and its
    // slack length with it (model-own values): before it 19.66 N·m and
    // 2.34 SD at 40°, 23.11 N·m greatest, straightening's greatest 6.77 N·m
    // at -30°, 18.37 N·m at -40°, Table 1 6.86 / 5.59, 4.27 / 10.51, 8.41 /
    // -2.42 N·m, the greatest of three 8.41 (-0.49 SD) and 10.51 (-0.24 SD).
    // Re-pinned on 2026-12-25, when extensor pollicis brevis was led in front
    // of the wrist's flexion axis, where it was measured (issue I63): before
    // it 19.76 N·m and 2.36 SD at 40°, 23.03 N·m greatest, straightening's
    // greatest 6.78 N·m at -17°, 18.35 N·m at -40°, Table 1 6.78 / 5.80,
    // 4.20 / 10.58, 8.40 / -2.35 N·m, the greatest of three 8.40 (-0.50 SD)
    // and 10.58 (-0.21 SD).
    let mut quotes = Quotes::default();
    let mut lab = create("wrist-strength")?;
    let frame = lab.frame();
    for (what, label, quoted, decimals) in [
        ("40°: bending, N·m", "Thumb up: bending moment", 19.83, 2),
        (
            "40°: SD, N·m",
            "Bending: the ten men's SD here (from the 95 % interval)",
            3.66,
            2,
        ),
        ("40°: z", "Bending: model above the men's mean by", 2.38, 2),
        (
            "bending: greatest, N·m",
            "Bending: the model's greatest",
            23.26,
            2,
        ),
        (
            "bending: greatest at, °",
            "Bending: the model's greatest, with the wrist bent",
            10.0,
            0,
        ),
        (
            "straightening: greatest, N·m",
            "Straightening: the model's greatest",
            6.15,
            2,
        ),
        (
            "straightening: greatest at, °",
            "Straightening: the model's greatest, with the wrist bent",
            -10.0,
            0,
        ),
    ] {
        quotes.check(what, readout(&frame, label)?, quoted, decimals);
    }
    // Bent back 40°, where the men were weak.
    lab.set("flexion", -40.0)?;
    let frame = lab.frame();
    quotes.check(
        "−40°: bending, N·m",
        readout(&frame, "Thumb up: bending moment")?,
        18.54,
        2,
    );
    quotes.check(
        "−40°: the men's mean, N·m",
        readout(&frame, "Bending: the ten men's mean here")?,
        6.5,
        1,
    );
    lab.set("test", 1.0)?;
    for (deviation, ulnar, radial) in [(0.0, 6.80, 5.79), (-24.0, 4.31, 10.46), (35.0, 8.34, -2.29)]
    {
        lab.set("deviation", deviation)?;
        let frame = lab.frame();
        quotes.check(
            &format!("{deviation}°: toward the little finger, N·m"),
            readout(&frame, "Palm down: moment toward the little finger")?,
            ulnar,
            2,
        );
        quotes.check(
            &format!("{deviation}°: toward the thumb, N·m"),
            readout(&frame, "Palm down: moment toward the thumb")?,
            radial,
            2,
        );
    }
    let frame = lab.frame();
    for (what, label, quoted, decimals) in [
        (
            "Table 1 inside",
            "Table 1: the model's moments inside the ten men's range",
            2.0,
            0,
        ),
        (
            "toward the little finger: greatest of three, N·m",
            "Toward the little finger: the model's greatest of the three positions",
            8.34,
            2,
        ),
        (
            "toward the little finger: z",
            "Toward the little finger: model above the men's mean greatest by",
            -0.53,
            2,
        ),
        (
            "toward the thumb: greatest of three, N·m",
            "Toward the thumb: the model's greatest of the three positions",
            10.46,
            2,
        ),
        (
            "toward the thumb: z",
            "Toward the thumb: model above the men's mean greatest by",
            -0.27,
            2,
        ),
    ] {
        quotes.check(what, readout(&frame, label)?, quoted, decimals);
    }
    quotes.result()
}
