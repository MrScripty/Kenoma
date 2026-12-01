# Elbow round E3: every forearm muscle Ettema strung, like for like

Written on 2026-11-30 by elbow round E3, on branch `worktree-agent-a728dbceca4d68821`, fast-forwarded to `feature/accurate-arm-baseline` at `7cd29e64` (E2 merged). CPU limit 45 W; other lanes (GPU2, tissue round 22, ST5, R51a) were running, so no wall times are quoted. Every build and run used the main checkout's shared `target/`, release profile, `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. One research helper read the literature (marked "E3 helper").

**Labels.**
- **Measured** marks a value as a source prints it.
- **Derived** marks arithmetic on sourced or model values (`tools/research/e3/strings.py`).
- **Judged** marks a reading that no measurement decides.
- Every other number is the model's own output, from a test's print or a probe (`tools/research/e3/out_*.txt`).

**Terms.** The *elbow lever* (moment arm) is how far a muscle's line passes from the elbow's flexion axis; positive bends (flexes) the elbow. A *string from a point* h mm above (proximal of) the axis and a mm in front of it, running down the forearm, has the lever `h sin θ + a cos θ` at flexion θ (R50a's reading).

## Summary

1. **What Ettema measured.** `ettema1998` (Table 2, 3 embalmed arms, sex and age not reported, strings from screws, forearm −30 to +30°, hand plated neutral, included angles 120/95/70 = 60/85/110° of flexion) strung 23 segments. The forearm muscles that cross the elbow in the model: brachioradialis (proximal and distal strings), pronator teres, FCR, FCU, ECRL, ECRB and ECU. Supinator's intermediate and distal parts and pronator quadratus do not cross the elbow (the model's lines are zero), yet read up to 4.4 mm in Ettema's table: the method's scatter (judged). Supinator's proximal segment arises from the humerus; the model's supinator has no humeral part (a gap, section 4).
2. **Six new tests, by the ECRB line test's criterion** (inside the three arms' range at 60, 85 and 110°, mid-prone and as the ±30° mean), on one shared helper with the ECRB test:

   | Muscle | Model, mid-prone, 60 / 85 / 110° (mm) | Three arms (mm) | Result |
   |---|---|---|---|
   | brachioradialis | 56.6 / 71.6 / 76.8 | 29.6–79.9 / 49.7–115.7 / 52.4–175.5 (BR-p and BR-d) | passes |
   | ECRL | 19.1 / 24.3 / 25.4 | 14.1–26.9 / 20.4–35.7 / 23.6–51.1 | passes |
   | ECRB (E2's test, now on the helper) | 4.6 / 5.0 / 4.4 | 0.7–13.9 / 1.3–17.0 / 3.4–19.7 | passes |
   | pronator teres | 14.7 / 18.1 / 18.6 | 17.4–37.4 / 17.3–25.0 / 10.5–24.8 | **fails at 60°** |
   | FCR | 11.4 / 12.7 / 11.6 | −4.1–4.0 / 5.4–7.8 / 6.2–11.9 | **fails at 60, 85°** |
   | FCU | 0.8 / 5.0 / 8.4 | −1.6–1.4 / 3.7–5.4 / 5.6–7.3 | **fails at 110°** |
   | ECU | −5.5 / −4.9 / −3.4 | 1.3–4.4 / 4.2–14.4 / 3.2–15.9 | **fails at all three, on sign** |

   The ±30° means differ by 0.7 mm or less.
3. **ECU (the brief's first item).** The cause is the origin point, and no measured site fixes it.
   - The model's origin is the midpoint of `bernholt2020`'s ECU footprint (10 men): 8.5 to 13.8 mm below EL, wholly 3.7 to 9.0 mm below the model's axis. Every point of it gives an extending string (−1.9 to −8.9 mm, derived).
   - Fitted to Ettema's arms, the ECU strings start 3.8, 13.0 and 10.2 mm *above* the axis, beside the same arms' ECRB strings (2.2, 16.8, 13.6 mm above): at the common tendon on the epicondyle, not on ECU's own footprint (derived; judged).
   - The axis is not the cause: moved to `gan2024`'s measured exit (15 elbows, 8 M 7 F; 9.2 mm distal and 11.4 anterior of EL, against the model's 4.7 and 5.7), every footprint point still extends at 60° (−4.4 to −7.3 mm) and 85° (−0.3 to −5.0) (derived).
   - So two measurements disagree on where ECU arises; the test fails honestly and the origin was not moved. No study measured ECU's elbow excursion with its origin intact (E3 helper), so this goes to the data requests.
4. **Gray.** Gray (p. 456) has ECU extend the elbow; Ettema, the direct measurement, has it flex in all three arms. ECU is out of the Gray test, which is now `extensor_digitorum_assists_elbow_extension_as_gray_says` (ED only, which Ettema did not measure; passes). Not a loosening: ECU is now held to Ettema, where it fails.
5. **FCR, FCU, PT traced** (section 2). FCR and FCU keep the atlas's carried origins: no muscle-specific medial footprint is measured, and the one measured site, `frangiamore2018`'s common flexor centre, would improve FCR (6.9 / 8.4 / 8.5 mm, still failing) and make FCU fail at every angle. PT already arises at Frangiamore's measured PT centre; its peak (18.8 mm at 101°) matches `murray2002`'s ten arms of both sexes (17 ± 3 at 100°), and Ettema's three are larger.
6. **Triceps (item 4).** `sugisaki2010`'s full text is still closed (E3 helper: OpenAlex, Europe PMC, publisher, ResearchGate). The open series is `murray2002` Fig. 5 (10 unembalmed arms, 5 M and 5 F; tendon excursion). Read by eye by the helper (±0.3 mm, not re-checked): median 21.2, 22.1, 19.0 and 16.8 mm at 32, 60, 90 and 119°; ranges at 90° 15.0–20.5 and at 119° 10.8–19.0. The model's heads hold 24.5, 22.8 and 18.5 mm at every angle from 20° (`out_triceps_levers.txt`): the long and lateral heads lie above every one of Murray's arms at 90° and 119°. A build change is proposed (section 5); not built. The relaxed rest (51.4°, −2.16 SD) waits on it.
7. **Workspace: 1,551 passed, 50 failed, 141 ignored** (E2: 1,549 / 46 / 141). The difference is exactly the six new tests (2 pass, 4 fail); the other 46 failures are E2's list, by name. Nothing re-pinned; no measured test loosened.
8. **No model file changed.** `arm.json`, `tissue.json`, `tissue-forearm.json` and the volume are untouched, so tissue round 22 is not affected. `arm_builder --check` and `--volume --check` pass.

## 1. Like-for-like conditions

- **Strings from points.** Ettema's strings ran from screw to screw "along the pathway of the string"; the wrist muscles' strings ended on the radius or ulna "at the level of the carpal grooves/tunnels" with the hand plated to the radius. The model's FCR, FCU and ECU lines run from the humerus to their first forearm point at the level of the pronator quadratus or the ulnar groove, so the elbow lever is set by the same span. The model's own levers match a plain string from origin to first forearm point within 0.5 mm for FCR, FCU, ECU and ECRB (`out_strings.txt`); brachioradialis and PT add their elbow wraps (+5 mm and +2.6 mm at 60°).
- **Forearm and hand.** Ettema's truncated fit averages −30 to +30° about mid-prone; the test asks mid-prone and the mean of −30, 0, +30°, wrist straight, other joints zero.
- **Angles.** Table 2's printed 70/95/120 are included angles (R50a), so 110/85/60° of flexion.
- **Rows.** R14n had withdrawn Table 2's unused rows to `local/`. The elbow rows of BR-p, BR-d, PT, FCR, FCU, ECRL and ECU (53 rows) are restored from the local copy by `tools/research/e3/restore_rows.py`, as tissue round 20 restored ECRB's. `ettema1998` is a closed source; the rows are cited facts that tests read.
- **Brachioradialis** has one line in the model and two strings in Ettema (most proximal and most distal bundles); the line is held to the range of both (judged: its origin lies between them).

## 2. Where each failing line goes wrong (derived, `strings.py`)

Fitted screw positions (`h`, `a` in mm from each arm's axis; residuals ≤ 2.6 mm except PT arm 2, 5.7):

| Muscle | Ettema arm 1 | arm 2 | arm 3 | Model's origin | Measured alternatives tried (string levers 60/85/110) |
|---|---|---|---|---|---|
| ECU | +3.8, +0.5 | +13.0, −11.0 | +10.2, −16.4 | −4.8, −2.9 (Bernholt midpoint) | Bernholt proximal −5.3/−4.0/−1.9; distal −8.5/−8.9/−7.6; EL itself +1.1/+3.9/+6.1 (not a measured ECU site) |
| FCR | +6.8, −2.4 | +3.8, −11.9 | +8.4, −10.4 | +12.7, +1.1 (atlas) | Frangiamore common centre +6.9/+8.4/+8.5; EM itself +6.5/+10.0/+11.8 |
| FCU | +4.8, −4.9 | +3.7, −8.7 | +5.1, −6.6 | +5.8, −9.0 (atlas) | Frangiamore common centre +6.3/+8.2/+8.7 |
| PT | +24.3, +3.3 | +20.1, +33.7 | +23.2, −6.8 | +18.9, −4.3 (Frangiamore PT centre) | — (already measured) |

- **The model's axis** lies 4.7 mm distal and 5.7 mm anterior of EL, and 10.1 mm distal and 6.5 mm anterior of EM. `gan2024` (full, CT, 15 elbows, 8 M 7 F; results not by sex) measured the axis's exits at EL + 9.2 ± 5.2 distal, 11.4 ± 4.1 anterior and EM + 12.1 ± 5.3 distal, 14.1 ± 4.0 anterior: the model is within 0.9 and 1.4 SD laterally, and 0.4 and 1.9 SD medially. `stokdijk1999` (abstract, 10 living elbows) puts it 8.1 mm cranial and 18.6 ventral of EL, so the measurements themselves scatter. With the axis moved to Gan's exits (a translation; derived): ECU still extends at 60 and 85° from every footprint point; FCR's carried origin gives 10.0/14.2/16.0 (worse); PT 8.6/15.8/20.9 (worse at 60°). The axis was not moved: it is the whole joint's, not this round's.
- **FCU at 110°** is 1.1 mm above the largest arm: its atlas origin lies a little further behind the axis than Ettema's fits (a −9.0 against −4.9 to −8.7). `dragisic2025` (abstract) orders FCU most posterior on the epicondyle, so a posterior origin is anatomical; its own footprint is unmeasured.
- **PT** at 60°: the model and Murray's ten arms agree on the peak; Ettema's arms are larger at every angle (means 25.7, 21.2 and 18.9 mm at 60, 85 and 110°, against Murray's peak of 17). The E3 helper's reading of Murray 2002 Fig. 5 gives PT 7.2–15.3 mm at 60° (figure reading): the model's 14.7 lies inside Murray's spread there (not asserted; not checked).

## 3. Tests added or changed

| Test (`atlas_forearm.rs`) | Kind | Result |
|---|---|---|
| `the_brachioradialis_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured (`ettema1998`) | passes |
| `the_ecrl_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured | passes |
| `the_pronator_teres_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured | fails (60°) |
| `the_fcr_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured | fails (60, 85°) |
| `the_fcu_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured | fails (110°) |
| `the_ecu_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured | fails (all) |
| `the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do` | refactored onto the shared helper, same criterion | passes, same values |
| `extensor_digitorum_assists_elbow_extension_as_gray_says` | renamed from `ecu_and_extensor_digitorum_assist_…`; ECU out (Gray p. 456 against Ettema) | passes |

`arm_part.rs::joint_levers_steps_read_as_the_chapter_says`: comment only (the signs it checks are the model's own, and the chapter now says Ettema disagrees for ECU).

## 4. Gaps found, not built

- **Supinator's humeral part.** Ettema's proximal supinator string (humeral) bends the elbow by 4.5 to 21.8 mm; the model's one supinator line runs from the ulna and has no elbow lever. Gray (pp. 454–455) gives supinator a humeral origin. A humeral line would need its own measured footprint (none found here); listed for the build lane, not a test yet.
- **ECU's origin.** If Ettema's screw coordinates or an intact-origin excursion study (data requests) show ECU arising at the common tendon above the axis, the line should follow; until then Bernholt's footprint stands.

## 5. Proposed build change: a triceps lever that falls with flexion

**Evidence.** Measured triceps levers fall with flexion in every open series: `murray2002` Fig. 5 (10 arms, both sexes; about 21 % from 32° to 119°, helper's reading), `murray1995` Fig. 4 (2 arms; 38 % and 29 % variation, Table 2), `ettema1998` arms 1 and 2 (−20.3 → −15.4 and −36.1 → −14.1 mm from 60° to 110°; arm 3 rises), `sugisaki2010` (abstract; 23.9 → 17.4 mm, 30° → 110°, MRI, 18 subjects). `murray2002` relates the peak to the olecranon's front-to-back size (r = 0.78, Table 1, measured), and `murray1995` (p. 517, model design) has the tendon wrap the olecranon beyond 40°.

**Proposal (not built; for the lead).**
1. Replace each triceps head's humerus-fixed cylinder centred on the flexion axis (constant lever by construction) with an **ulna-fixed surface over the olecranon's back**, taken from the model's own ulna mesh: in the sagittal slices through the insertion, fit the olecranon's posterior-proximal profile (a cylinder or ellipse whose axis is parallel to the flexion axis but not on it), offset by half the tendon's measured thickness. Because the surface turns with the ulna about an axis it is not centred on, the lever is the distance from the flexion axis to the tangent line and falls as the olecranon rotates forward. Keep a humerus-fixed surface only where the tendon must clear the posterior humerus in extension (the olecranon fossa's edge).
2. Nothing is fitted to a lever curve: the geometry comes from the mesh and the measured insertion (19.9 mm from the tip, stage 4b).
3. **Validate, not fit:** digitise Murray 2002 Fig. 5's ten curves properly with each arm's sex (data request; open paper), weight the sexes equally, and test the lever at 30, 60, 90 and 120° within the arms' spread; add `sugisaki2010`'s five angles when obtained. Keep Murray 2002 Table 3's peak test.
4. Then re-run Holzbaur's extension (0.81, model-own window), the relaxed rest (51.4°, −2.16 SD), its stiffness, and Pinter's extension shape; report each as it falls. `tissue.json` would change (triceps paths); tissue rounds must take it.

## 6. Workspace run and failures

`cargo test --release --workspace --no-fail-fast` (45 W, other lanes running): **1,551 passed, 50 failed, 141 ignored.** The 50 are:
- the 4 new failing tests above (against measurement);
- E2's 46, unchanged by name: 42 against measurement or a source (the wrist's muscles 10, the wrist's bones against CT 2, the elbow 14, the shoulder 1, the hand 11, soft tissue 2, nerves 2), two tissue consistency checks in `tissue_belly`, the real elbow's curl past its chosen 25 % overlap, and the desktop window check (`every_lab_renders_as_a_whole_window`).

So 46 fail against measurement or a source (E2's 42 plus 4).

## 7. Checks

- Workspace (release): above.
- `cargo clippy --release -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean. `rustfmt --check` on the two changed test files: clean.
- `arm_builder --check` and `arm_builder --volume --check`: pass (no model file changed).
- `python3 tools/book/sources.py check`: 2,612 sources ok (2 new).
- `./book/build.sh`: built (its usual warnings: mdbook-katex's version note, the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched; no tissue run.

## Sources

Used: `ettema1998` (re-read in full here: Methods 2.2 on the strings' ends, Table 2, Table 3, Discussion), `bernholt2020`, `frangiamore2018`, `dragisic2025` (abstract), `murray1995`, `murray2002`, `gray1918` (p. 456 as R50a quoted it), `sugisaki2010` (abstract), `stokdijk1999` (abstract), `zoner2010` (abstract).

New, in `reference/sources/elbow-e3.toml` (Crossref-checked):

| Id | Read | Used for |
|---|---|---|
| `gan2024` | full (CC BY 4.0; E3 helper, Table 2 checked in the Europe PMC XML) | where the flexion axis leaves the bone (15 elbows, 8 M 7 F): the axis-sensitivity of the ECU, FCR and PT levers |
| `gerbeaux1996` | abstract | a lead for the olecranon geometry behind the triceps's falling lever |

Data requests: `data-requests.md` 1.E3 (listed, not sent).
