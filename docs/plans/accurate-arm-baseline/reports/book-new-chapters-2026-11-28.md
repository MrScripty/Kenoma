# Book: three new chapters (nerves, vessels, fitting bones to CT), 2026-11-28

Book lane, on branch `worktree-agent-a5a77fc886478e4bb` from `feature/accurate-arm-baseline` (`f532fc30`), merged forward to `f7b81b71` (joint round 17, R27a and the base's other merges) before the final checks. One helper agent (branch `worktree-agent-a426276c4fd318adc`, merged here) wrote the vessels chapter and its lab. No model or solver code was changed. Existing chapters were touched only in their **Next** lines (`joints/real-elbow.md`, `arm/bone-bending.md`).

## Summary

| Chapter | Lab | Chapter-number test | Sources |
|---|---|---|---|
| `book/src/arm/nerves.md`, "Nerves that slide" | `nerve-bed` (`labs/arm/nerve_bed.rs`): the ulnar or median nerve laid out straight, followed from a start bend to a chosen bend in frictionless rings, the living bed or the cadaver bed; slide along the nerve against `novak2012` and `tomazin2026`, strain per piece between rings | `crates/biomech_labs/tests/arm_nerves.rs`: every quote measured on `NerveSet`, and the lab readouts of the six steps; an independent check (frictionless rings return to their start after a full bend and back, the cadaver bed does not) | reports `nerves-round1.md`, `nerves-round2.md`, `r18a-nerves.md`, `r23a-nerve-tethering.md` |
| `book/src/arm/vessels.md`, "Arteries and veins" (helper) | `vein-tube-law` (`labs/arm/vein_tube_law.rs`): the measured venous tube law with its validation points | `crates/biomech_labs/tests/arm_vessels.rs` (9 tests): the vessel manifest, the tube law and its checks, the blood column, the artery rod, the lab's steps | `r18b-vessels.md`, `vessels-geometry-interim.md`, `vessels-round2.md`, `vessels-round3.md`, and vessels round 4 (`neurovascular-volume.md`), merged during the lane |
| `book/src/joints/fitting-to-ct.md`, "Fitting bones to CT scans" | `weighted-fit` (`labs/joints/weighted_fit.rs`): one unknown (the olecranon's extension) against two relations with SD sliders, the misfit bowl and AIC | `crates/biomech_labs/tests/joints_ct_fit.rs`: every quote read from the joint fit's committed outputs and the seating file, checked against `ULNAR_VARIANCE_CORRECTION` and `OLECRANON_EXTENSION`; the built bones' M1 measured on `models/arm/bones/ulna.obj` and the atlas radius; the lab readouts of its steps; an independent grid search of the misfit | `joint-round15.md` §7–9, `joint-round16.md`, `r24a-elbow-end-lengths.md`, `r24b-multis-elbow-wrist.md`, `tools/research/jr15/`, `jr16/`, and joint round 17's olecranon contact (`jr17/out_olecranon_contact.txt`) |

SUMMARY.md: "Nerves that slide" and "Arteries and veins" after "How much does a bone bend?" in The arm; "Fitting bones to CT scans" after "Stage 4: the real elbow" in Real joints.

## 1. Nerves that slide

**Content.** The eight lines and their roots (C7 median and radial, C8 ulnar, C6 musculocutaneous, C5 axillary: judged); the AnatomicMaps courses and the measured landmarks that correct them (table with sources); tunnels and rings; the bed and excursion; $r\Delta\theta$ at the elbow (held radii 11.0 and 9.7 mm); in situ strain 0.08 (judged); the toe law ($A$ 1.583 kPa, $B$ 31.67, 0.47 MPa at the toe's end, 18.4 kPa in situ: derived); the bed's elastic-plastic grip (5 mm slip, judged); living 0.05 N/m (derived, fitted) and cadaver 18.7 N/m (derived, `kleinrensink1995`); why the living bed is small (0.15 N in situ, waviness `dilley2007`).

**Worked example** (all from the model): the ulnar nerve over a 90° bend: 15.3 mm round the elbow, the whole line 15.1 mm over 740 mm slack = 2.05 % frictionless; tied at Struthers and the FCU heads (81 mm) about 19 %; `mihata2025`'s 9.3 % between.

**Check against measurement** (like for like, in the subjects' bed): `tomazin2026` 3.81 mm (3.8 ± 1.2), `dilley2003` 5.17 mm (≤ 10.4) and the forearm strain 1.03 % (1.1, SEM 0.2), `mihata2025` 7.22 % (9.3 ± 2.6), `novak2012` 7.12 and 1.16 mm (7 ± 3, 2 ± 2). The replaced median target is explained: Dilley's 1.0–1.1 % are forearm strains for wrist extension and shoulder abduction, measured as Julius's difference of excursions; the model's 2.21 % whole-line elbow strain was an unlike comparison. The radial division at the subject-weighted mean of three full reads, 13.2 mm above the axis, and why inverse-variance weighting was rejected. The Wright series' conflict and `dilley2007`'s living ulnar nerve are stated as misses. One-way coupling: 0.18 % of the 2.29 N·m gravity moment (living, wrist motion), 0.99 % in the cadaver bed at 140°. Thresholds (`kwan1992`, `clark1992`): the largest strain beyond in situ in the wrist motion is 2.9 %.

**Not modelled** (stated): waviness, branches as tethers, the plexus's own bed, tunnel pressure, push-back, the two lines without a cross-section.

## 2. Arteries and veins (helper)

Measured calibres replacing the atlas's (15 atlas vessels, 18 surfaces; radial, ulnar, deep brachial and cephalic), the venae comitantes (the brachial pair from the atlas's 5.04 mm at the measured site, median 5.29, to `shima1992`/`decastrosantos2019`'s 2.82 ± 0.80 mm), the artery as a pressurised rod that can go slack and buckle (`biomech::vessel`), the tube law from scratch (transmural pressure, distension and collapse branches, the fitted constants, the two passing checks and two failing leads), and the veins in the tissue. **The brief's premise changed during the lane:** vessels round 4, merged by the helper, made the one-way channel reading (`veins=channels`) the default; only the two-way push-back (`veins=two-way`) is staged. The chapter says so and why the push-back stays staged. It quotes no tissue-run numbers.

The helper's notes for the lead:
- The brief's atlas 5.35 mm is not in the model files; the manifest records 5.04 mm at the measured site and 5.29 mm as the median, which the chapter uses.
- `cappelletti2022` is registered `read = "abstract"` while its notes say R18b read the full article; cited without "abstract", registry not edited.
- `vessels-round3.md`'s 2.43 mm, 3.0 % and 8.9 % do not reproduce from the code; the chapter quotes the model's 2.42 mm, 3.3 % and 9.4 %.

## 3. Fitting bones to CT scans

**Content.** CT; the three data sets (three living wrists, nine MULTIS arms, Hong's and Duangto's populations); relations and rules; mean and standard deviation with a worked example (the three wrists' variance −0.65, −1.17, −1.54 mm: mean −1.12, SD 0.45 mm; why the fit takes the spread of 121 wrists, 1.5 mm, `waris2023uv`); floors (judged); residuals in SD (the atlas variance +2.1 SD); the weighted misfit and weighted least squares; the unknowns; AIC = misfit + 2k (`akaike1974`); like-for-like rules: M1 to the styloid tip, the frame a styloid is read in (2.08 / 0.44 / 0 mm along the radius's shaft, the ulna, the forearm axis), the span within one bone rather than the projection.

**Worked example and lab:** two relations, one unknown, closed form: $o$ = 3.52 mm, misfit 6.58 → 0.00, AIC 6.58 → 2.00; with the span's SD at 4 mm, AIC keeps the atlas (1.97 < 2.00). The full fit extends 3.56 mm.

**Results:** joint round 15's candidate table (its relations, stated as such), joint round 16's (AIC 78.4 for the olecranon, the styloid rejected), the relations before and now (DRUJ +12.0 → −1.1 SD, ulnar head +7.6 → +2.8, variance +2.1 → −0.4, ulna − radius +0.1 → +0.0 at 17.25 mm, span −2.3 → +0.0, styloid −1.1, coronoid −0.9), the built bones measured here (ulna 254.8, radius 237.6, difference 17.2 mm), 15 of 17 carpal spaces in the CT windows, the reported relations (projection −2.04 SD, radial head against the coronoid +3.61 SD) and the disagreeing references.

**Joint round 17 merged during the lane:** the "leaves out" items on the olecranon's stop and the DRUJ's contact were rewritten: the extended beak meets bone at 4.65° beyond straight (jr17's sampling; jr16's coarser table agrees within 0.5°, asserted), now a contact; the DRUJ's 1.89 mm overlap is reported as of joint round 16's axis, with the contact and axis re-fit since.

**Note.** The built-bone M1 is measured with the area-weighted principal axis of each surface. It reads 17.2 mm against the fit's 17.25 mm (the fit samples the surface at 0.5 mm; vertex-only axes read 17.37).

## 4. Sources

| Id | Citation | DOI | Read |
|---|---|---|---|
| `waris2023uv` (new) | Waris E, Höglund T, Sippo R, Aspinen S (2023). Acta Radiologica 64(12):3009–3014 | 10.1177/02841851231204875 | abstract (PubMed 37774688) |
| `akaike1974` (new) | Akaike H (1974). IEEE Trans Automatic Control 19(6):716–723 | 10.1109/TAC.1974.1100705 | registry (Crossref; abstract withheld) |

Both in `reference/sources/book-new-chapters.toml`. `waris2023uv` was proposed by joint round 12 and used by the joint fit but never registered. The lab constants `weighted_fit.rs::SPAN` and `::DIFFERENCE` and the helper's four `vein_tube_law.rs` constants are in `models/arm/register/labs.toml`. Every other id cited was already registered; link texts say "abstract" or "record" where the registry's read level is below full.

## 5. Checks

All on the merged tree (`f7b81b71` merged).

- Chapter-number tests: `arm_nerves` 3/3, `joints_ct_fit` 3/3, `arm_vessels` 9/9, `labs` 7/7.
- Workspace tests (measure profile, `--no-fail-fast`): 1,422 passed, **32 failed**, 115 ignored. None is in this lane's files. They are the base's: chapter-number and worked-example tests waiting for the book pass (`biomech_labs`: `arm` 1, `arm_catchup` 3, `arm_part` 9, `interfaces_remesh` 1, `joints` 6) and known model disagreements (`atlas_forearm` 4: wrist strength 3, fibre range 1; `atlas_shoulder` 1; `grasp` 2; `hand_h2` 2; `hand_h2_grip` 1; `tissue_muscles` 1). No test reads the two edited **Next** lines.
- Clippy (`--workspace --all-targets -D warnings`): clean.
- `arm_builder --check`: passes.
- `python3 tools/book/sources.py check`: ok (2181 sources).
- `./book/build.sh`: built.
- Labcheck: 112 laboratories, 0 failed.

## 6. For the owner

- The nerve-bed lab follows the arm through every degree; in debug builds a control change takes 3–15 s, in the browser's release build well under that. Play's sweep is computed when Play first runs.
- `limits.md` (the living chapter of open work) does not yet list the nerves' and vessels' open items; this lane left it to the book pass (existing chapters were not to be edited).
