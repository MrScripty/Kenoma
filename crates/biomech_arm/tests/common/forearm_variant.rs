//! `FOREARM_PATHS` (joint rounds 9-10): the forearm's axial load paths for
//! the seated-elbow tests, `+`-separated: `slide` (the radius's axial slide
//! on the ulna and the radio-ulnar spring), `membrane` (the interosseous
//! membrane's central band), `seat:MM` (the radial head's seat height in
//! neutral rotation, mm, towards the elbow), `pron:MM` and `sup:MM` (how far
//! the seat rises towards the elbow at 60° of pronation and at 60° of
//! supination, mm; linear in the angle on each side), `off` (every path
//! off, whatever the default), `restraints` (joint round 11: the radius's
//! distal restraints), `restrained` (`ForearmPaths::RESTRAINED`), `measured` (joint round 10's
//! `ForearmPaths::MEASURED`). Unset or empty, the model's default.

use biomech_arm::forearm_paths::ForearmPaths;

pub fn paths() -> ForearmPaths {
    let mut paths = ForearmPaths::default();
    let asked = std::env::var("FOREARM_PATHS").unwrap_or_default();
    let sixty = 60f64.to_radians();
    for part in asked.split('+').filter(|p| !p.is_empty()) {
        let mm = |text: &str| match text.parse::<f64>() {
            Ok(mm) => 1e-3 * mm,
            Err(_) => panic!("FOREARM_PATHS: `{part}` needs a number of millimetres"),
        };
        match part.split_once(':') {
            None if part == "slide" => paths.slide = true,
            None if part == "membrane" => paths.membrane = true,
            None if part == "off" => paths = ForearmPaths::OFF,
            None if part == "measured" => paths = ForearmPaths::MEASURED,
            None if part == "restraints" => paths.restraints = true,
            None if part == "restrained" => paths = ForearmPaths::RESTRAINED,
            Some(("seat", text)) => paths.seat_height = mm(text),
            Some(("pron", text)) => paths.seat_rotation[1] = mm(text) / sixty,
            // Rising by MM in supination (a negative angle) is a slope of -MM / 60°.
            Some(("sup", text)) => paths.seat_rotation[0] = -mm(text) / sixty,
            _ => panic!("FOREARM_PATHS: unknown part `{part}`"),
        }
    }
    paths
}

/// Joint round 11: in `solitro2021`'s rig (full, PMC8178616) the forearm was
/// potted with the radius and the ulna as one unit, so the radius keeps the
/// axial position it had when potted, its unloaded rest. This takes the
/// radius's axial slide out of the rig's free coordinates (like for like),
/// unless `FOREARM_POTTED=free` asks for the earlier reading.
#[allow(dead_code)]
pub fn potted(free: &mut Vec<usize>, axial: Option<usize>) {
    if std::env::var("FOREARM_POTTED").as_deref() == Ok("free") {
        return;
    }
    free.retain(|index| Some(*index) != axial);
}
