//! `FOREARM_PATHS` (joint rounds 9-10): the forearm's axial load paths for
//! the seated-elbow tests, `+`-separated: `slide` (the radius's axial slide
//! on the ulna and the radio-ulnar spring), `membrane` (the interosseous
//! membrane's central band), `seat:MM` (the radial head's seat height in
//! neutral rotation, mm, towards the elbow), `pron:MM` and `sup:MM` (how far
//! the seat rises towards the elbow at 60° of pronation and at 60° of
//! supination, mm; linear in the angle on each side), `off` (every path
//! off, whatever the default), `restraints` (joint round 11: the radius's
//! distal restraints), `restrained` (`ForearmPaths::RESTRAINED`, joint round 12:
//! with the ring net of the fibres), `restrained-jr11` (joint round 11's, the
//! ring whole), `ring` / `whole-ring` (the ring net of the fibres, or not),
//! `pivot` (joint round 13: the play pivots on the distal radio-ulnar
//! joint), `pivoted` (`ForearmPaths::PIVOTED`: restrained, pivoting, with
//! its refitted ring), `ring-pivot` (the ring fitted with the pivot),
//! `druj` (joint round 14: the pivot lax, at the distal radio-ulnar joint's
//! measured stiffness), `pin` (the pivot a pin again), `pivoted-lax`
//! (`ForearmPaths::PIVOTED_LAX`),
//! `druj-contact` (joint round 17: the distal radio-ulnar joint's cartilage
//! contact), `pivoted-contact` (`ForearmPaths::PIVOTED_CONTACT`), `no-contact`
//! (the contact off),
//! `measured` (joint round 10's
//! `ForearmPaths::MEASURED`), and for joint round 16's weighted fit
//! `ring-net:A,P,L` (the ring net's anterior, posterior and lateral
//! stiffness, N/mm) and `druj-across:K` (the lax distal radio-ulnar joint's
//! stiffness across the joint, N/mm; after `druj`). Parts build on every
//! path off. Unset, empty or `default`: the model's default (joint round 12:
//! `ForearmPaths::RESTRAINED` for the seated elbow,
//! `ElbowOptions::default_forearm`).

use biomech_arm::druj_laxity::DRUJ_MEASURED;
use biomech_arm::forearm_paths::{ForearmPaths, RingNet, RING_NET_PIVOT, RING_NET_RESTRAINED};

pub fn paths() -> Option<ForearmPaths> {
    let asked = std::env::var("FOREARM_PATHS").unwrap_or_default();
    if asked.is_empty() || asked == "default" {
        return None;
    }
    let mut paths = ForearmPaths::OFF;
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
            None if part == "restrained-jr11" => paths = ForearmPaths::RESTRAINED_JR11,
            None if part == "ring" => paths.ring = Some(RING_NET_RESTRAINED),
            None if part == "whole-ring" => paths.ring = None,
            None if part == "pivot" => paths.pivot = true,
            None if part == "pivoted" => paths = ForearmPaths::PIVOTED,
            None if part == "ring-pivot" => paths.ring = Some(RING_NET_PIVOT),
            None if part == "druj" => paths.druj = Some(DRUJ_MEASURED),
            None if part == "pin" => paths.druj = None,
            None if part == "pivoted-lax" => paths = ForearmPaths::PIVOTED_LAX,
            None if part == "druj-contact" => paths.druj_contact = true,
            None if part == "pivoted-contact" => paths = ForearmPaths::PIVOTED_CONTACT,
            None if part == "no-contact" => paths.druj_contact = false,
            Some(("seat", text)) => paths.seat_height = mm(text),
            Some(("ring-net", text)) => {
                let k: Vec<f64> = text
                    .split(',')
                    .map(|v| match v.parse::<f64>() {
                        Ok(n_per_mm) => 1e3 * n_per_mm,
                        Err(_) => panic!("FOREARM_PATHS: `{part}` needs three stiffnesses in N/mm"),
                    })
                    .collect();
                let [anterior, posterior, lateral] = k[..] else {
                    panic!("FOREARM_PATHS: `{part}` needs three stiffnesses in N/mm");
                };
                paths.ring = Some(RingNet {
                    anterior,
                    posterior,
                    lateral,
                });
            }
            Some(("druj-across", text)) => {
                let Ok(n_per_mm) = text.parse::<f64>() else {
                    panic!("FOREARM_PATHS: `{part}` needs a stiffness in N/mm");
                };
                let Some(laxity) = paths.druj.as_mut() else {
                    panic!("FOREARM_PATHS: `{part}` needs `druj` (or `pivoted-lax`) before it");
                };
                laxity.across = 1e3 * n_per_mm;
            }
            Some(("pron", text)) => paths.seat_rotation[1] = mm(text) / sixty,
            // Rising by MM in supination (a negative angle) is a slope of -MM / 60°.
            Some(("sup", text)) => paths.seat_rotation[0] = -mm(text) / sixty,
            _ => panic!("FOREARM_PATHS: unknown part `{part}`"),
        }
    }
    Some(paths)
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
