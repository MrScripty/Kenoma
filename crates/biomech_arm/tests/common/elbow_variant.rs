//! `ELBOW_VARIANT`: switches parts of an elbow definition for experiments
//! (joint rounds 5 and 6), `+`-separated:
//!
//! - `large` / `small`: the large-strain (`bei2004`) or the linear
//!   foundation for both joints;
//! - `uncapped`: the notch's incongruity without its tip cap;
//! - `straight`: the trochlea's straight continuation beyond its crests;
//! - `rigid`: no radial play;
//! - `congruent`: no notch incongruity;
//! - `thin`: half the humero-ulnar cartilage (a sensitivity only);
//! - `olecranon:D` / `coronoid:D`: the notch's arc lengthened by D degrees
//!   at that tip (joint round 6);
//! - `lateral:D` / `medial:D`: the notch widened by D mm at that edge
//!   (joint round 7).
//!
//! Unset, the definition is unchanged.

use biomech_arm::real_elbow::ElbowDefinition;

/// Applies `ELBOW_VARIANT` to `definition` and returns its text.
pub fn apply(definition: &mut ElbowDefinition) -> String {
    let asked = std::env::var("ELBOW_VARIANT").unwrap_or_default();
    for part in asked.split('+').filter(|p| !p.is_empty()) {
        match part {
            "large" => {
                definition.humeroulnar.cartilage.large_strain = true;
                definition.humeroradial.cartilage.large_strain = true;
            }
            "small" => {
                definition.humeroulnar.cartilage.large_strain = false;
                definition.humeroradial.cartilage.large_strain = false;
            }
            "uncapped" => {
                if let Some(gap) = &mut definition.humeroulnar.incongruity {
                    gap.tip_cap = None;
                }
            }
            "straight" => definition.humeroulnar.profile_ramp = None,
            "rigid" => definition.radial_play = None,
            "congruent" => definition.humeroulnar.incongruity = None,
            "thin" => definition.humeroulnar.cartilage.thickness *= 0.5,
            other => match other.split_once(':') {
                // `olecranon:D` / `coronoid:D`: the notch's arc lengthened
                // (or, negative, shortened) by D degrees at that tip (joint
                // round 6's geometry experiments).
                Some((tip @ ("olecranon" | "coronoid"), degrees)) => {
                    let extra = degrees
                        .parse::<f64>()
                        .unwrap_or_else(|_| panic!("ELBOW_VARIANT part `{other}`"))
                        .to_radians();
                    lengthen(definition, tip == "olecranon", extra);
                }
                // `lateral:D` / `medial:D`: the notch widened (or, negative,
                // narrowed) by D millimetres along the trochlear axis at that
                // edge (joint round 7's width experiments); the trochlea
                // beyond its fitted range is its profile's continuation.
                Some((edge @ ("lateral" | "medial"), millimetres)) => {
                    let extra = millimetres
                        .parse::<f64>()
                        .unwrap_or_else(|_| panic!("ELBOW_VARIANT part `{other}`"))
                        * 1e-3;
                    let notch = &mut definition.humeroulnar;
                    // The axis points laterally: the last position is lateral.
                    if edge == "lateral" {
                        notch.notch_along[1] += extra;
                    } else {
                        notch.notch_along[0] -= extra;
                    }
                    notch.articular_cells = None;
                }
                _ => panic!("ELBOW_VARIANT part `{other}`"),
            },
        }
    }
    asked
}

/// Lengthens the notch's arc by `extra` radians at its olecranon or its
/// coronoid end, keeping the incongruity's tip angle on the coronoid tip.
fn lengthen(definition: &mut ElbowDefinition, olecranon: bool, extra: f64) {
    let notch = &mut definition.humeroulnar;
    let [first, last] = notch.notch_angles;
    // The coronoid tip is the end the incongruity names (else the last).
    let coronoid_is_last = notch
        .incongruity
        .as_ref()
        .is_none_or(|gap| (gap.coronoid_angle - last).abs() < (gap.coronoid_angle - first).abs());
    let grow_last = coronoid_is_last != olecranon;
    if grow_last {
        notch.notch_angles[1] = last + extra;
    } else {
        notch.notch_angles[0] = first - extra;
    }
    let coronoid = if coronoid_is_last {
        notch.notch_angles[1]
    } else {
        notch.notch_angles[0]
    };
    if let Some(gap) = &mut notch.incongruity {
        gap.coronoid_angle = coronoid;
    }
    // The outline's cells no longer match the grid's positions.
    notch.articular_cells = None;
}
