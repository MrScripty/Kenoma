//! Joint round J23: the rigs' check that every cartilage contact stays
//! within its pressure law's validity bound
//! ([`biomech_arm::real_elbow::RealElbow::overlap_checks`]).
//!
//! A rig reading taken with a contact pressed past its law's range rests on
//! the law outside what it was written for, so a measured check that passes
//! there is a fault pass (owner, 2026-11-29) and does not count.

use biomech_arm::real_elbow::OverlapCheck;

/// Whether every check is within its bound, and a text naming each contact
/// past it.
pub fn validity(checks: &[OverlapCheck]) -> (bool, String) {
    let past: Vec<String> = checks
        .iter()
        .filter(|c| !c.valid())
        .map(|c| {
            format!(
                "{} {:.1} % > {:.0} %",
                c.contact,
                100.0 * c.share,
                100.0 * c.bound
            )
        })
        .collect();
    if past.is_empty() {
        (true, "every contact within its law's bound".into())
    } else {
        (
            false,
            format!("past the law's bound: {} FAIL", past.join(", ")),
        )
    }
}

/// Keeps, per contact, the deepest of `worst` and `checks`.
pub fn keep_worst(worst: &mut Vec<OverlapCheck>, checks: &[OverlapCheck]) {
    for check in checks {
        match worst.iter_mut().find(|w| w.contact == check.contact) {
            Some(w) if w.share < check.share => *w = *check,
            Some(_) => {}
            None => worst.push(*check),
        }
    }
}
