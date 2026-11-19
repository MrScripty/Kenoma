//! `ELBOW_VARIANT`: switches parts of an elbow definition for experiments
//! (joint rounds 5 and 6), `+`-separated:
//!
//! - `large` / `small`: the large-strain (`bei2004`) or the linear
//!   foundation for both joints;
//! - `uncapped`: the notch's incongruity without its tip cap;
//! - `straight`: the trochlea's straight continuation beyond its crests;
//! - `rigid`: no radial play;
//! - `congruent`: no notch incongruity;
//! - `thin`: half the humero-ulnar cartilage (a sensitivity only).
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
            other => panic!("ELBOW_VARIANT part `{other}`"),
        }
    }
    asked
}
