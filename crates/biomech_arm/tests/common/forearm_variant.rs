//! `FOREARM_PATHS` (joint round 9): the forearm's axial load paths for the
//! seated-elbow tests, `+`-separated: `slide` (the radius's axial slide on
//! the ulna and the radio-ulnar spring), `membrane` (the interosseous
//! membrane's central band), `seat:MM` (the radial head's seat height, mm,
//! towards the elbow). Unset or empty, every path is off.

use biomech_arm::forearm_paths::ForearmPaths;

pub fn paths() -> ForearmPaths {
    let mut paths = ForearmPaths::default();
    let asked = std::env::var("FOREARM_PATHS").unwrap_or_default();
    for part in asked.split('+').filter(|p| !p.is_empty()) {
        match part.split_once(':') {
            None if part == "slide" => paths.slide = true,
            None if part == "membrane" => paths.membrane = true,
            Some(("seat", mm)) => match mm.parse::<f64>() {
                Ok(mm) => paths.seat_height = 1e-3 * mm,
                Err(_) => panic!("FOREARM_PATHS: `{part}` needs a number of millimetres"),
            },
            _ => panic!("FOREARM_PATHS: unknown part `{part}`"),
        }
    }
    paths
}
