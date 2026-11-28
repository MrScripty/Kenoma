//! `RELAXED_MUSCLES` (joint round 19): what the relaxed muscles carry in a
//! rig's balance (`RelaxedMuscles`). `passive`: their passive tension;
//! `slack`: nothing. Unset, empty or `default`: the rig's own choice, which
//! for the cadaver rigs is `slack`, their specimens having been stripped of
//! muscle (`reports/joint-round19.md` section 3).

use biomech_arm::real_elbow::RelaxedMuscles;

pub fn muscles(default: RelaxedMuscles) -> RelaxedMuscles {
    match std::env::var("RELAXED_MUSCLES").as_deref() {
        Ok("passive") => RelaxedMuscles::Passive,
        Ok("slack") => RelaxedMuscles::Slack,
        Ok("" | "default") | Err(_) => default,
        Ok(other) => panic!("RELAXED_MUSCLES: `{other}` is neither `passive` nor `slack`"),
    }
}
