//! The tissue simulation's default physics and solver path (round P17,
//! approved by the owner on 2026-11-17), as items of a list such as the
//! measurements' `TISSUE_PATH`.
//!
//! Until round P17 every technique was off unless named. Since then a run
//! starts from [`DEFAULT_ITEMS`], the researched physics and the solver path
//! measured with it:
//!
//! - `gravity`, `dynamics=bossak:0.5`, `start=consistent`: the tissue's own
//!   weight and inertia (round P5), Bossak ρ∞ = 0.5 (R14j), a step from rest
//!   started with its consistent acceleration (P15);
//! - `matrix=prony`, `matrix-anisotropic:forearm`, `tendon=prony`,
//!   `damping=tendon`, `voigt-rate=backward`: the muscle matrix's Prony
//!   series on Green branches with an exact free energy (P14, P17),
//!   transversely isotropic with each muscle's cross-fibre ratio (P17), the
//!   forearm's muscles at their own (R53a's 0.61, an abstract-only input on
//!   the gap list; default since soft-tissue round ST8, after its staged
//!   curl met every check; `matrix-anisotropic` restores brachialis's 0.2696
//!   for them), the tendon fibres' Prony
//!   branches (P14, R14d), Kelvin–Voigt damping of the tendon matrix with
//!   the backward strain rate (P9);
//! - `ncg`, `lm=100`: Newton–CG with a Levenberg–Marquardt shift (P11);
//! - `estop=1e-6`, `balance-cap=0.01`: the balance's stopping rule (P16,
//!   P17): an energy test near the balance, taken only while no node is
//!   left with more than 1 % of the smallest active muscle pull;
//! - `predict-carry` (round P19, made a default by round SOLVE1,
//!   `docs/plans/accurate-arm-baseline/reports/solve1-fewer-iterations.md`):
//!   a step whose first search cannot start (a brick inside out in the
//!   extrapolated shape, or the bound nodes' move too large) carries its
//!   bound nodes again from the tangent prediction of their move, which
//!   moves the free nodes with them, instead of from the start shape with
//!   the bound nodes moved alone. On the default curl it took 0.71–0.74 of
//!   the Newton iterations and 0.70–0.76 of the assemblies and
//!   factorisations (two CPU runs and one GPU run against the default's),
//!   meeting the curl's claim and its contact, work and energy checks as
//!   the old default's runs do.
//! - `shift-certify` (round SOLVE2, made a default by round GPU7 at the
//!   lead's decision,
//!   `docs/plans/accurate-arm-baseline/reports/gpu7-brick-kernels.md`):
//!   before factorising the Levenberg–Marquardt shifts `K + σᵢI`, a
//!   Rayleigh-quotient bound on the stiffness's lowest eigenvalue skips the
//!   rungs that cannot factorise. The rung taken is the plain search's, so
//!   the step is the same bit for bit (SOLVE2: the setup and 12 steps write
//!   the same 28 state files on the CPU and on the GPU) with about a
//!   quarter fewer factorisations. Native builds only; the browser build
//!   has no factor and ignores it.
//!
//! `volume-tolerance` (the force test per unit of node volume, P17) is an
//! option, not a default: it took 4.1 times the iterations for a result
//! 0.03° from the plain force test (the coordinator's ruling, 2026-11-17).
//!
//! **The list a run takes** ([`resolve`]): the defaults, then the named
//! items. A named item replaces the default of the same key (the text
//! before `=`, or before `:` for an item without `=`), so `lm=200` or
//! `damping=voigt:20` change one default; `-key` drops it (`-gravity`,
//! `-estop`). **`legacy`** drops every default: the list is the named items
//! alone, which restores the path before round P17 bit for bit (with the
//! model of that time, `KENOMA_VARIANT=medial-114`).

/// The default items (see the module description).
pub const DEFAULT_ITEMS: [&str; 14] = [
    "gravity",
    "dynamics=bossak:0.5",
    "start=consistent",
    "matrix=prony",
    "matrix-anisotropic:forearm",
    "tendon=prony",
    "damping=tendon",
    "voigt-rate=backward",
    "ncg",
    "lm=100",
    "estop=1e-6",
    "balance-cap=0.01",
    "predict-carry",
    "shift-certify",
];

/// The item that drops every default.
pub const LEGACY: &str = "legacy";

/// The key of an item: the text before `=`, or before `:` when it has no
/// `=`; the whole item otherwise.
fn key(item: &str) -> &str {
    match item.split_once('=') {
        Some((key, _)) => key,
        None => item.split_once(':').map_or(item, |(key, _)| key),
    }
}

/// The items a run takes for the comma-separated list `named` (`None`
/// when nothing is named): see the module description.
pub fn resolve(named: Option<&str>) -> Vec<String> {
    let named: Vec<&str> = named
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect();
    if named.contains(&LEGACY) {
        return named
            .into_iter()
            .filter(|item| *item != LEGACY)
            .map(String::from)
            .collect();
    }
    let mut items: Vec<String> = DEFAULT_ITEMS.iter().map(|item| item.to_string()).collect();
    for item in named {
        match item.strip_prefix('-') {
            Some(dropped) => items.retain(|kept| key(kept) != key(dropped)),
            None => {
                items.retain(|kept| key(kept) != key(item));
                items.push(item.to_string());
            }
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_items_replace_or_drop_the_defaults_and_legacy_drops_them_all() {
        assert_eq!(resolve(None), DEFAULT_ITEMS.to_vec());
        assert_eq!(resolve(Some("")), DEFAULT_ITEMS.to_vec());
        let items = resolve(Some("lm=200,-gravity,damping=voigt:20,ledger"));
        assert!(items.contains(&"lm=200".to_string()));
        assert!(!items
            .iter()
            .any(|item| item == "lm=100" || item == "gravity"));
        assert!(items.contains(&"damping=voigt:20".to_string()));
        assert!(!items.contains(&"damping=tendon".to_string()));
        assert!(items.contains(&"ledger".to_string()));
        assert_eq!(items.len(), DEFAULT_ITEMS.len() + 1 - 1);
        let items = resolve(Some("matrix-anisotropic:0.5,matrix=prony-qlv"));
        assert!(items.contains(&"matrix-anisotropic:0.5".to_string()));
        assert!(!items.contains(&"matrix-anisotropic".to_string()));
        // The default's own form (ST8) is replaced too.
        assert!(!items.contains(&"matrix-anisotropic:forearm".to_string()));
        assert!(items.contains(&"matrix=prony-qlv".to_string()));
        assert_eq!(resolve(Some("legacy")), Vec::<String>::new());
        assert_eq!(resolve(Some("ncg,legacy,lm=100")), vec!["ncg", "lm=100"]);
        // Round SOLVE1's default is dropped as any other.
        assert!(!resolve(Some("-predict-carry")).contains(&"predict-carry".to_string()));
        // Round GPU7's default (SOLVE2's certified ladder) likewise.
        assert!(resolve(None).contains(&"shift-certify".to_string()));
        assert!(!resolve(Some("-shift-certify")).contains(&"shift-certify".to_string()));
    }
}
