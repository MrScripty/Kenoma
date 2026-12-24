//! Where the long head of biceps enters the groove between the tubercles of
//! the humerus (issue I54), measured on the model's own humerus.
//!
//! The tendon runs from above the socket over the top of the humeral head
//! and into the groove, whose walls keep it on that side of the head. A path
//! held only at the bottom of the head is free to take the shorter way round
//! the head's sphere, underneath it, which turns the tendon's leverage in
//! abduction the wrong way. The path is therefore also held where the groove
//! begins.
//!
//! The rule takes the place from the bone and two measured sizes of the
//! groove, and nothing from a lever or an excursion:
//!
//! 1. the tendon's centreline is followed down the arm from the top of the
//!    head, level by level;
//! 2. at each level the bone's outline round the humerus's long axis is read:
//!    the groove's floor is the outline's lowest point within half a groove's
//!    width of the tendon, and its lips are sought within a groove's width of
//!    the floor on either side;
//! 3. the groove's depth there is how far the floor lies below the straight
//!    line across its two lips, as it is measured on dry bones (on a convex
//!    outline, the crown of the head above all, no floor lies below such a
//!    line), and the groove begins at the first level where it is as deep as
//!    the shallowest normal groove.

use nalgebra::Vector3;

use crate::spec::BicipitalGrooveSpec;

/// The spacing of the levels searched (m), and of the outline's bearings
/// (radians): both well inside the mesh's own detail.
const LEVEL_STEP: f64 = 0.25e-3;
const BEARING_STEP: f64 = std::f64::consts::PI / 180.0;

/// The humerus's outline about its long axis: the distance from the axis to
/// the outermost bone along a direction square to it, at a point on it.
pub type Outline<'a> = &'a dyn Fn(&Vector3<f64>, &Vector3<f64>) -> Option<f64>;

/// The groove at one level.
struct Section {
    /// The floor's distance from the axis (m).
    floor: f64,
    /// How far the floor lies below the line across the two lips (m).
    depth: f64,
    /// The lips' distance from each other (m).
    width: f64,
}

/// The place found, and how it was found.
#[derive(Debug)]
pub struct Entrance {
    /// The centre of the tendon, on its centreline (world frame, m).
    pub at: Vector3<f64>,
    pub note: String,
}

fn section(
    outline: Outline,
    on_axis: &Vector3<f64>,
    axis: &Vector3<f64>,
    tendon: &Vector3<f64>,
    width: f64,
) -> Option<Section> {
    let away = tendon - on_axis;
    let across = away - axis * away.dot(axis);
    let forward = across.try_normalize(1e-6)?;
    let side = axis.cross(&forward);
    let reach = |bearing: f64| {
        outline(
            on_axis,
            &(forward * bearing.cos() + side * bearing.sin()).normalize(),
        )
    };
    // The outline over bearings `from` to `to`, as (bearing, distance).
    let over = |from: f64, to: f64| {
        let steps = ((to - from) / BEARING_STEP).ceil().max(1.0) as usize;
        (0..=steps)
            .filter_map(|i| {
                let bearing = from + (to - from) * i as f64 / steps as f64;
                reach(bearing).map(|r| (bearing, r))
            })
            .collect::<Vec<_>>()
    };
    // Near the head's crown a groove's width is a large part of a turn: a
    // lip lies no more than a quarter turn from the floor.
    let quarter = std::f64::consts::FRAC_PI_2;
    let half = (0.5 * width / across.norm()).min(quarter);
    let (middle, floor) = over(-half, half)
        .into_iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let whole = (width / floor.max(1e-3)).min(quarter);
    // Places on the outline, seen from the floor: along the way out from
    // the axis and across it.
    let seen = |(bearing, r): (f64, f64)| {
        let turned = bearing - middle;
        (r * turned.cos() - floor, r * turned.sin())
    };
    let one_side = over(middle - whole, middle);
    let other_side = over(middle, middle + whole);
    let mut best = Section {
        floor,
        depth: 0.0,
        width: 0.0,
    };
    for a in one_side.iter().copied().map(seen) {
        for b in other_side.iter().copied().map(seen) {
            let apart = (b.0 - a.0).hypot(b.1 - a.1);
            if apart < 1e-9 {
                continue;
            }
            let depth = (a.0 * b.1 - a.1 * b.0) / apart;
            if depth > best.depth {
                best.depth = depth;
                best.width = apart;
            }
        }
    }
    Some(best)
}

/// Finds where the groove begins on the way down the arm.
///
/// `centreline` runs from the tendon's origin towards the elbow, `centre` is
/// the head's centre and `radius` its radius, and `axis` the unit direction
/// from the head to the elbow.
pub fn entrance(
    spec: &BicipitalGrooveSpec,
    outline: Outline,
    centreline: &[Vector3<f64>],
    (centre, radius, axis): (&Vector3<f64>, f64, &Vector3<f64>),
) -> Result<Entrance, String> {
    let shallowest = 1e-3 * (spec.depth_mm - 2.0 * spec.depth_sd_mm);
    let width = 1e-3 * spec.width_mm;
    if !(shallowest > 0.0 && width > 0.0) {
        return Err("the bicipital groove's width and least depth must be positive".into());
    }
    let levels = (2.0 * radius / LEVEL_STEP).ceil() as usize;
    for step in 0..=levels {
        let below = -radius + 2.0 * radius * step as f64 / levels as f64;
        let on_axis = centre + axis * below;
        let Some(at) = crate::muscles::at_level(centreline, &on_axis, axis) else {
            continue;
        };
        let Some(found) = section(outline, &on_axis, axis, &at, width) else {
            continue;
        };
        if found.depth < shallowest {
            continue;
        }
        let from_axis = {
            let away = at - on_axis;
            (away - axis * away.dot(axis)).norm()
        };
        return Ok(Entrance {
            at,
            note: format!(
                "held where the groove between the tubercles begins ({}): going down the arm, the \
                 first level at which its floor lies {:.1} mm below the line across its lips, the \
                 shallowest normal groove (depth {:.1} mm less two SD of {:.1}); {:.1} mm above \
                 the head's centre along the humerus, where the lips lie {:.1} mm apart, the floor \
                 {:.1} mm and the tendon's centre {:.1} mm from the long axis: {}",
                spec.source,
                shallowest * 1e3,
                spec.depth_mm,
                spec.depth_sd_mm,
                -below * 1e3,
                found.width * 1e3,
                found.floor * 1e3,
                from_axis * 1e3,
                spec.note
            ),
        });
    }
    Err(format!(
        "no level of the humeral head has a groove {:.1} mm deep under the tendon",
        shallowest * 1e3
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> BicipitalGrooveSpec {
        BicipitalGrooveSpec {
            width_mm: 9.0,
            depth_mm: 4.0,
            depth_sd_mm: 1.0,
            source: "test".into(),
            note: String::new(),
        }
    }

    /// A shaft of 20 mm radius along -y with a groove along +x that deepens
    /// steadily from nothing at the head's centre to 4 mm 20 mm below it.
    fn grooved(on_axis: &Vector3<f64>, direction: &Vector3<f64>) -> Option<f64> {
        let depth = (0.2 * -on_axis.y).clamp(0.0, 0.004);
        let bearing = direction.z.atan2(direction.x);
        let within = (1.0 - (0.020 * bearing / 0.0045).abs()).max(0.0);
        Some(0.020 - depth * within)
    }

    fn down_the_front() -> Vec<Vector3<f64>> {
        vec![
            Vector3::new(-0.01, 0.025, 0.0),
            Vector3::new(0.019, 0.024, 0.0),
            Vector3::new(0.019, -0.06, 0.0),
        ]
    }

    #[test]
    fn the_groove_begins_where_it_is_as_deep_as_the_shallowest_normal_one() -> Result<(), String> {
        let found = entrance(
            &spec(),
            &grooved,
            &down_the_front(),
            (&Vector3::zeros(), 0.023, &-Vector3::y()),
        )?;
        // The lips 4.5 mm round a 20 mm shaft either side of the floor: the
        // line across them passes 20 (1 - cos 0.225) = 0.50 mm inside the
        // outline, so the groove is 4 - 2 x 1 = 2 mm deep where it is cut
        // 2.50 mm in, 12.5 mm below the centre.
        assert!((found.at.y + 0.0125).abs() < 3.0 * LEVEL_STEP, "{found:?}");
        assert!((found.at.x - 0.019).abs() < 1e-9, "{found:?}");
        Ok(())
    }

    #[test]
    fn a_bone_without_a_groove_is_refused() {
        let round = |_: &Vector3<f64>, _: &Vector3<f64>| Some(0.020);
        let found = entrance(
            &spec(),
            &round,
            &down_the_front(),
            (&Vector3::zeros(), 0.023, &-Vector3::y()),
        );
        assert!(found.is_err());
    }

    /// The crown of a round head whose centre lies off the axis: its
    /// outline round the axis rises and falls, but nowhere is it hollow.
    #[test]
    fn the_crown_of_the_head_is_not_a_groove() {
        let head = |on_axis: &Vector3<f64>, d: &Vector3<f64>| {
            let to = on_axis - Vector3::new(0.003, 0.0, -0.002);
            let along = to.dot(d);
            let inside = along * along - to.norm_squared() + 0.023 * 0.023;
            (inside > 0.0)
                .then(|| -along + inside.sqrt())
                .filter(|r| *r > 0.0)
        };
        let found = entrance(
            &spec(),
            &head,
            &down_the_front(),
            (&Vector3::zeros(), 0.023, &-Vector3::y()),
        );
        assert!(found.is_err(), "{found:?}");
    }

    #[test]
    fn one_wall_alone_is_not_a_groove() {
        // The bone falls away from +z to -z: a step, not a channel.
        let step = |_: &Vector3<f64>, d: &Vector3<f64>| Some(0.020 + 0.005 * d.z);
        let found = entrance(
            &spec(),
            &step,
            &down_the_front(),
            (&Vector3::zeros(), 0.023, &-Vector3::y()),
        );
        assert!(found.is_err());
    }
}
