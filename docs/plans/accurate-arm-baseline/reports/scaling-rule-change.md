# Scaling the arm to a person: fibre lengths no longer scaled

Round of 2026-11-17, on `feature/accurate-arm-baseline` at `569c7bab`. It carries out the owner's ruling of 2026-11-17: drop the rule that multiplies every optimal fibre length by the person's stature ratio, because research shows it is wrong (R14a2, `reports/r14a2-triceps-fibre-scaling.md`, section 2).

## The ruling and the rule that replaces it

Code: `ArmDefinition::scaled` in `crates/biomech_arm/src/scaling.rs`, which every scaled comparison calls: the `fit-to-person` and `elbow-strength` labs and the strength tests of `biomech_arm` (`scaled_atlas` in `tests/common/mod.rs`). `arm_builder` was not changed except that it now takes its shortest tendon, 1 mm, from `biomech_arm::SHORTEST_TENDON`, so the atlas build and the scaling share one floor.

| Quantity | Before | Now | Source, or label |
|---|---|---|---|
| Joint centres, centres of mass, landmarks, path points, wrapping centres and radii (so every path length and moment arm) | × λ | × λ (unchanged) | proportional segment scaling, `deleva1996`; attachments follow the bones (limits: `murray2002`) |
| Segment masses | × μ | × μ (unchanged) | `deleva1996` |
| Segment inertias | × μλ² | × μλ² (unchanged) | a mass times a length squared |
| Optimal fibre length | × λ | **unchanged** | `son2024` (34 legs: no muscle's normalised fibre length correlated with body mass, femur or tibia length; the authors advise models not to scale it); `murray2000` (10 arms: only brachioradialis and ECRL followed bone length, no triceps head) |
| Pennation angle at optimal length | unchanged | unchanged | kept with the fibres |
| Muscle volume | × μ | × μ (unchanged) | `holzbaur2007vol` (each muscle a nearly constant share of the total, 85 %); assumption that total volume follows body mass, as segment mass does |
| Peak force (σ V / l₀) | × μ/λ | **× μ** | follows from the two rows above with σ fixed (`saul2015`) |
| Tendon slack length | × λ | **l_s + (λ − 1)(l_s + l₀ cos α₀), at least 1 mm** | *derived*: the tendon takes up the whole growth of the path, so each muscle's fibres reach optimal length at the same joint angles as the atlas man's (rigid tendon); 1 mm is the atlas construction's own floor (`arm_builder`, "chosen", `ward2009`) |

Consequences, as the chapter now teaches them: near the pose where a muscle's fibres are at optimal length its torque grows by about μλ, not μ; elsewhere by less, because the same fibres move λ times as far along their force–length curve for the same turn of the joint. Stature no longer drops out of strength. The written formula is λ = 1-safe: at the atlas man's own size every value is returned bit for bit (tested).

**Where research did not decide and a choice was made** (owner may overrule):

1. **Tendon slack length.** No registered study measures how tendon length follows body size. The rule "tendon takes all the path change, fibres stay optimal at the same angles" is derived. The alternative, scaling the tendon with λ and letting the fibres absorb the difference, would shift every muscle's normalised fibre length by λ at every pose; it was not chosen because it moves every muscle's operating point by up to 9 % for the Holzbaur subjects without evidence for that either.
2. **The 1 mm floor.** For λ below about 0.97 (statures under about 1.66–1.67 m) the rule asks pronator quadratus, supinator and the medial head of triceps for a negative tendon; these get 1 mm and their fibres sit a little short of optimal at the atlas optimum pose. Below λ ≈ 0.83–0.86 brachialis, the pectoralis clavicular head and latissimus dorsi reach the floor too.
3. **Volume exponent.** Volume is kept proportional to body mass (exponent 1). `son2024` measured muscle mass ∝ body mass^1.30 and PCSA ∝ body mass^1.17 in the leg; `holzbaur2007vol`'s five men followed stature more closely. Neither was adopted: one is leg-only and cadaveric (ages 36–103), the other five people. The lab's "stature cubed" option is unchanged.
4. **Specific tension.** Under the new rule the least-squares refit of σ to Holzbaur's five men (saul2015's method, `the_specific_tension_is_the_best_fit_to_the_strength_of_holzbaurs_men`) is 0.977 of 50.8, i.e. **49.6 N/cm² (SE 3.7)**, against 51.0 (SE 3.8) under the old rule. 50.8 is kept, inside one SE; the test now pins 0.977 ± 0.005 and requires the kept value to lie within one SE. Refitting σ would change every force in the model; it is the owner's call.
5. **Brachialis tendon calibration.** Its slack length was calibrated (spec "calibrated", `freylaw2012`) with the model scaled to the 30 men under the old rule; with the new rule flexion at 15° is −1.93 SD (was −2.02), i.e. inside the 2 SD criterion that no value met before. The ignored sweep `sweep_the_elbow_flexors_operating_length_against_frey_law_2012` was not rerun and the provenance note in `arm.json` was not regenerated; a modelling round should redo the sweep.

## Measured effect (fit-to-person lab, five men, model ÷ measured)

| | Raise sideways | Pull down | Elbow bend | Elbow straighten | Wrist to palm | Wrist back |
|---|---|---|---|---|---|---|
| Mean, now | 0.41 | 1.29 | 0.90 | 0.64 | 1.01 | 0.69 |
| Mean, before | 0.40 | 1.25 | 0.89 | 0.63 | 0.98 | 0.67 |

M1, elbow bending: 62.55 N·m (0.800 of his 78.2), before 62.46 (0.799); M4, same mass and 5 cm taller: 63.15 N·m (before 62.46, the same as M1); F5 (M4's size): 2.08 times her strength (before 2.06). Spread from man to man: 1.4, 1.7, 1.9 (bending, straightening, wrist flexion; 1.9 was 1.8). Stature cubed: M2 0.872 (0.867), mean 0.795 (0.786). Women, elbow bend / straighten: F1 1.77/0.90, F2 1.19/0.76, F3 1.31/1.06, F4 1.37/0.98, F5 2.08/1.30.

Elbow-strength lab at Frey-Law's men (1.801 m, 81.5 kg), bending / straightening N·m and SD from their mean, now (before): 15° 30.3, −1.93 (29.2, −2.02) / 35.7, −0.40 (35.6, −0.41); 40° 49.5, −0.91 (47.7, −1.02) / 36.0, −0.99 (35.1, −1.05); 65° 67.1, +0.32 (65.2, +0.17) / 36.5, −1.20 (35.4, −1.28); 90° 65.2, +0.39 (64.7, +0.35) / 39.9, −0.93 (38.3, −1.07); 110° 54.9, −0.11 (54.0, −0.17) / 41.3, −0.38 (39.4, −0.56). At 90° with stature 1.6 m and 81.5 kg the model now bends with 63.83 N·m (before: unchanged by stature).

## Book

- `book/src/arm/scaling.md` rewritten: a new section "What follows body size, and what does not" (bones and attachments, masses, muscle volume, fibre length with `son2024` and `murray2000` and their limits, the derived tendon rule and its floor); the rule table; "From the rule to strength" re-derived (F₀ × μ, r × λ, the fibres' wider travel, τ ≈ μλτ near optimum, r/l₀ × λ and Son's force-versus-excursion conclusion); the worked example with a hand estimate (62.71) beside the model (62.55) and why they differ; the lab steps (step 3 now asks how much stature adds: 1.010 by the model against 1.030 by hand); both check tables; leaves-out and summary; "Next" now leads to `shape-variation.md` (B5's note).
- Lab `fit-to-person`: new readout "Every optimal fibre length ×" (1); "Every maximum isometric force ×" is now μ; summary sentence and sources (`son2024`, `murray2000`). Lab `elbow-strength`: summary sentence and `son2024` cited.
- Registry: `son2024` in new `reference/sources/book-arm-scaling.toml` (DOI 10.1242/jeb.246567 checked against Crossref: title, authors Son J, Ward SR, Lieber RL, J Exp Biol 227(6):jeb246567, 2024-03-15; read depth `full` from R14a2; abstract re-read from Europe PMC). Credits group line in `tools/book/sources.py`.
- Other chapters and model files that assume the old rule: `book-pass-numbers.md`, section "From the scaling-rule change".

## Tests

Changed to the new rule's values, none loosened:

- `biomech_arm/tests/scaling.rs`: fibre length and pennation unchanged, peak force × μ, path and moment arm × λ, fibres optimal at λ times the atlas optimum path length with force × μ; at 0.9 of the stature every tendon follows the formula and the three named muscles sit on the 1 mm floor; identity at the atlas size.
- `biomech_labs/tests/arm_part.rs`: the three `fit_to_person_*` tests (new values; body mass enters only through force, checked against the model scaled to M1's stature at the atlas mass; fibre lengths unchanged; step 5 checks M1 ≠ M4 = F5 on the plot instead of a straight line).
- `biomech_labs/tests/arm.rs` `elbow_strength_plots_the_models_strength_at_both_sizes`: strength is body-mass ratio × the model at the men's stature and atlas mass; stature now changes strength.
- `biomech_arm/tests/muscle_dynamics.rs`: the σ refit pinned at 0.977 ± 0.005 and within one SE of 1 (see choice 4).
- `biomech_arm/tests/atlas_forearm.rs` `wrist_strength_compared_with_each_man_of_holzbaur_2007`: flexion mean ratio 1.01 (was 0.98); range (0.75–1.0) → (0.9–1.1).

## Checks

- `cargo test --no-fail-fast -p biomech_arm -p biomech_labs -p arm_builder`: all pass except four tests that fail identically on the base `569c7bab` (run there for comparison) and do not call the scaling: `atlas_forearm::wrist_strength_compared_with_measurements` (I47, unscaled model), `atlas_lift::the_atlas_arm_curls_a_two_kilogram_weight`, `atlas_shoulder::shoulder_fibre_lengths_over_the_ranges_of_motion`, `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`.
- `cargo clippy -p biomech_arm -p biomech_labs -p arm_builder --all-targets -- -D warnings` clean; `cargo fmt --check` clean.
- `./book/build.sh` passes; `node tools/labcheck/labcheck.mjs`: 79 laboratories, 0 failed; `proofs/check.sh`: OK, 71 theorems (no Lean change); `python3 tools/book/sources.py check`: 1349 sources ok.
- Built with a private `CARGO_TARGET_DIR` (this worktree's `target/`), not the shared one.
