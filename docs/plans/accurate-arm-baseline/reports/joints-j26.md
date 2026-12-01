# Joint round J26: the capitellum against the flexion axis, and why Smithson's share rose

Written on 2026-12-01 by joint round J26, on branch `worktree-agent-a265ed04a012b11d8`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `2f1f765c` (J25 merged). `40257d5b` (ST5) was merged before the workspace run.

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `CARGO_INCREMENTAL=0`, `-j 4` and then `-j 2` (the coordinator's request of 2026-12-01: another repository's builds share the machine). Power was 45 W, under contention, so no wall times are compared. No helper was used.

**Labels.**
- **Measured**: a published measurement, or a reading made here on the MULTIS CT bones (`tools/research/j26/`), with its registry id.
- **Derived**: arithmetic here.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named. **"Off"** is J26's default, which is J25's model (the new toggle off); **"on"** is the default with `[seated.capitellum_flexion] on`; **"base"** is J24's model (`c251f617`), run here for the trace.

**Words.**
- **C**: the capitellum's centre.
- **Flexion axis**: the axis the elbow bends about. Four constructions are compared (section 1.1); **the model's construction** is the builder's own (the trochlea's polynomial profile and a ball for the capitellum centred on the axis, fitted together).
- **Trochlea's own axis**: the same polynomial solid of revolution fitted to the trochlea alone.
- **Offset**: C less its nearest point on an axis, in the plane square to it: **+ anterior** (the humerus's anterior made square to the axis) and **+ distal** (away from the shoulder).
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count.

## Summary

1. **Measured (task 1): against the model's own kind of flexion axis, the donors' C lies on it.** On the nine MULTIS donors (4 F / 5 M, 39–65 y, cadavers, straight, unloaded; `multis-simtk`), with the sexes weighted equally:
   - **Against the axis the model's construction fits on the donors:** C lies **+0.35 ± 0.15 mm anterior and +0.31 ± 0.12 mm distal** (0.47 ± 0.18 mm off). F +0.29 / +0.29, M +0.40 / +0.32. The two capitellum fits of one donor differ by as much (within-donor SD 0.31 mm front to back and 0.58 mm up and down; repeatability coefficients 0.85 and 1.61 mm), so the offset is not resolved from zero.
   - **Against the trochlea's own axis:** C lies +0.08 ± 1.03 mm anterior and **+2.20 ± 0.84 mm distal** (F +2.12, M +2.27). The capitellum's sagittal arcs are centred 1.5–3.5 mm off that axis in every donor, and a solid of revolution about it fits the capitellum two to five times worse than a ball (section 1.3). So this offset is real anatomy, but it is against an axis that is not the kinematic one.
   - **Which axis the elbow turns about.** On the donors, the model's construction lies **86.0 ± 3.2°** from the humeral shaft (the medial reading) and the trochlea's own axis 82.0 ± 3.9°. `bottlang2000` (full) measured the kinematic axis at **86.1 ± 2.5°**, and its average screw axis passes the trochlea's centre and "the center of the projection of the capitellum onto a parasagittal plane". `london1981`, `deland1987` and `ericson2003` say the same in their abstracts. So the axis through C is the kinematic one, as the model has it.
   - **J25's "1.9–4.3 mm off the flexion axis"** was against R24a's surface of revolution over both joints, a third construction, 5.8° from the trochlea's own axis. Against it C reads +1.97 / +2.59 mm.
   - **The literature.** No open study gives C against the flexion axis in millimetres (searched; section 1.5). The geometric axis through C and the trochlear groove's centre is the standard construction, and studies find it near the kinematic axis.
2. **The axes' distance, like for like (new check).** On the donors, the model's construction and R52a's forearm axis meet at **95.45 ± 1.95°** and pass **+0.03 ± 1.94 mm** apart (signed; |d| 1.35 ± 1.37 mm). `veeger1997`'s "about 4 mm" is one specimen's; donor 009 reads 4.0 mm.
   - **New test:** `real_elbow_seating::forearm_axis_against_the_flexion_axis_multis_j26`, band ±1 SD (judged). The default reads 97.3° (+0.95 SD) and +0.33 mm: a **pass**. The distance follows partly from J25's calibration of C against the forearm axis.
   - `veeger1997`'s test stays ignored and failing; only its ignore message is brought to J25's numbers.
3. **Built, staged, off (task 1).** `[seated.capitellum_flexion]` (`on = false`) centres the seated elbow's capitellum ball at the donors' mean offset from the axis (+0.35 / +0.31 mm), with its radius refitted to the same 85 surface points (10.09 mm, was 10.34; misfit 0.43 mm, was 0.41). With `on = false` the builder writes J25's `elbow-seated.json` byte for byte.
4. **Re-runs, off → on (task 2).** Every contact law bound as before unless stated. The offset makes nothing better that counts:
   - **Smithson T4h** 78.8 → **83.4 %** (44.8–70.8), **T6h 7 → 2 of 12**;
   - **Kahmann T4k** 66.9 → 59.3 %, invalid both (radial head 61 → 60 %, olecranon 54 → 59 %);
   - **Markolf** held 71.4 → 78.1 % (73–77, FAIL both), free 82.0 → 87.9 % (88.2–93, FAIL both), varus 23.2 → 32.9 % (invalid both);
   - **Roth**, slides free: intact 1.34 → 1.10 N·m/° (1.25–1.42), released 0.72 → 0.56 (0.38–0.66), invalid both;
   - **`kim2011`** 0.42 / 0.61 → 0.42 / 0.62 mm, FAIL; **`baeyens2006`** 0.42 mm both, FAIL; **`geyer2025`** +2.77 / −2.01 → +2.64 / −1.99 mm, change 4.78 → 4.63 mm, FAIL;
   - **`eckstein1993`** (T3o) 56.1–61.3 → 56.2–61.7 %, pass;
   - **axes** 97.3° / 0.3 mm → 97.2° / 0.1 mm; **carrying angle** −1.9 → −1.5°;
   - **C against the forearm axis** +0.33 / +0.68 mm both (the seat's calibration);
   - **two new failures on:** the olecranon's stop first carries at −0.4° (beyond −0.8°, `cdc-normal-rom`; −1.4° off), and `posterior_bundle_fan_against_r14l` finds no rest pose;
   - **the curl** (the atlas elbow, which the toggle does not reach): 26.0 % against the 0.25 bound, FAIL, as J25. Section 2.4 gives the seated elbow's curl.
   - **Recommendation (judged): leave the offset off; do not make it the default.** It is not resolved from zero by the method, it moves no measured check into its band, and it makes Smithson, Markolf and the olecranon worse. The ball stays on the axis, which the donors and `bottlang2000` support.
5. **Smithson's rise traced (task 2): the dish, not the cartilage or the rig's load line.**
   - **The J24 dish thrust sideways.** On J24's seat the radiocapitellar force stood **18–23° off the forearm axis** in all twelve postures (the dish lay 18.9° off the axis). Its sideways part, about 25–35 N of 100 N, went through the radio-ulnar joint into the ulna and onto the trochlea. On J25's seat the force stands **5–9° off**, and the ulnotrochlear force falls by about that part (straight, 45° supination: 27.5 → 7.9 N).
   - **So J24's 64.1 % pass was in part a fault pass** of the atlas placement J25 corrected (the head on its neck 4.3°, inside 4.2–9.8°). J25's 78.8 % is honest.
   - **Not the cartilage.** On J25's seat, the uniform thickness, the congruent notch, the small-strain law and the stiffening law all leave the share at 78.8–79.6 %.
   - **Not the membrane's refit.** J24's membrane paths on J25's seat give 78.3 %.
   - **Not the load line.** Moving the rig's line 4 mm either way changes the mean by under 0.5 point, because the rig holds varus-valgus. Loading along the forearm's long axis instead gives 80.8 % (69.6 % on J24).
   - **The ulnar areas** fall for the same reason: the ulna carries less.
   - **What is left (judged; leads, not fixes).** The model sends too little load from radius to ulna in the forearm. The membrane carries 6.9 % at neutral, straight (`pfaeffle2005`: 19 %), and the TFCC 4.2 % (6–18 %). No measurement supports a fix this round, so nothing was changed.
6. **The stiffening law on J26's default** (`ELBOW_VARIANT=stiffening:9`, the seated suites): T4h 79.6 %, T6h 4 of 12, and Eckstein's 1,280 N fraction 42.0–47.3 % (FAIL; 56.1–61.3 % on the default law), as J25's B. It stays off. The default is J25's model, so J25's comparison stands; the atlas curl on it (17.9 %) was not re-run.
7. **The mean-bones variant (task 3).** The default seat does not change, so its fits stand. It builds, and `collect_fits.py --check` passes (section 5).
8. **No owner question** on the neutral-fit rule. The offset, which is off, does not touch it.

## 1. The capitellum against the flexion axis (task 1)

### 1.1 Method

Script: `tools/research/j26/capitellum_flexion.py`. It runs in about 2 minutes:

```
.tools/seg-env/bin/python -I tools/research/j26/capitellum_flexion.py <root> [--write]
```

Its outputs are `out_tables.txt` and `out_capitellum_flexion.json`. `capitellum_shape.py` beside it tests the capitellum's shape (section 1.3). Inputs are R52a's: the committed own-mesh stage 1 surfaces (`models/imaging/multis-invitro/bones/`), stage 1's per-donor JSON (sex, age, the humerus's ISB frame), and the seated atlas. No scan is read.

| Part | Rule |
|---|---|
| C | R52a's two sphere fits: **window** (primary; the humerus facing the radial head, −20° to +110° from distal towards anterior) and **patch** (within 14 mm, no window) |
| **model** axis | the builder's construction (`elbow.rs` `trial`): a degree-6 polynomial radius along the axis for the trochlea (the outermost humerus points within 4 mm of the ulna, R24a's 1 mm × 4° cells), and a ball centred on the axis for the window's capitellum points, fitted together, trimmed twice at 1 mm |
| **troch** axis | the same polynomial on the trochlea alone, trimmed twice at 1 mm |
| **band** axis | R24a's banded surface of revolution on the same trochlea points (a second reading of the trochlea's axis) |
| **both** axis | R24a's banded surface of revolution on the humerus within 4 mm of both forearm bones (R52a's axis) |
| Offset | C less its foot on the axis: + anterior along the ISB X made square to the axis, + distal along the axis crossed with that |
| Axis to shaft | `bottlang2000`'s reading, as `real_elbow_seating.rs` `axis_to_humerus` takes it: the frontal plane, the medial side, against the distal humeral axis (ISB Y) |
| Axes' relation | against R52a's primary forearm axis (the radial head's wall centre to the ulnar head's centre): angle and signed least distance, + where the forearm axis passes in front |

### 1.2 Per donor

| Donor | Sex | Age | C window r (rms) | Against troch: ant / dist / distance | Against model: ant / dist | Against both (R52a's) | troch to shaft | model to shaft | Axes' distance (model) |
|---|---|---|---|---|---|---|---|---|---|
| 004 | F | 56 | 10.57 (0.24) | +0.23 / +0.93 / 0.96 | +0.13 / +0.13 | +1.72 / +1.38 | 85.4° | 87.1° | −0.81 |
| 005 | M | 65 | 11.00 (0.31) | +0.67 / +2.81 / 2.89 | +0.58 / +0.46 | +3.43 / +2.62 | 84.9° | 89.4° | +0.23 |
| 006 | M | 55 | 12.75 (0.33) | −0.34 / +3.06 / 3.08 | +0.37 / +0.35 | +2.18 / +3.27 | 78.2° | 83.7° | +0.79 |
| 007 | F | 55 | 9.53 (0.36) | +0.19 / +1.65 / 1.66 | +0.41 / +0.42 | +1.43 / +2.23 | 85.1° | 88.3° | −1.32 |
| 008 | F | 62 | 11.46 (0.28) | −1.03 / +2.99 / 3.16 | +0.26 / +0.22 | +1.81 / +3.73 | 83.5° | 89.2° | −0.13 |
| 009 | M | 44 | 13.48 (0.37) | −1.78 / +2.03 / 2.70 | +0.54 / +0.31 | +0.21 / +1.85 | 80.4° | 83.8° | +4.01 |
| 010 | F | 44 | 8.35 (0.29) | +0.98 / +2.91 / 3.07 | +0.36 / +0.39 | +2.70 / +2.65 | 75.2° | 80.9° | −2.77 |
| 011 | M | 46 | 11.45 (0.23) | +1.39 / +1.62 / 2.13 | +0.29 / +0.27 | +2.47 / +2.08 | 81.2° | 83.9° | −0.33 |
| 012 | M | 39 | 13.22 (0.35) | +0.39 / +1.83 / 1.87 | +0.25 / +0.23 | +1.84 / +3.58 | 84.2° | 87.0° | +1.87 |

- **The model's construction fits the donors' trochlea nearly as well** as the trochlea alone (rms 0.27–0.41 against 0.27–0.37 mm), while it turns the axis 4.4° (at most 6.4°) to pass through C.
- **Against the model's axis, C lies about equally anterior and distal in every donor.** That is the window's own bias: its points lie −20° to +110° about C, centred near 45° (judged).

### 1.3 Pooled (sexes equal) and repeatability

| Reading (C fit / axis) | Anterior (mm) | Distal (mm) | Distance (mm) |
|---|---|---|---|
| **window / model** | **+0.35 ± 0.15** (F +0.29, M +0.40) | **+0.31 ± 0.12** (F +0.29, M +0.32) | 0.47 ± 0.18 |
| patch / model | +0.50 ± 0.52 | +0.73 ± 0.73 | 1.00 ± 0.73 |
| **window / troch** | +0.08 ± 1.03 (F +0.09, M +0.07) | **+2.20 ± 0.84** (F +2.12, M +2.27) | 2.37 ± 0.86 |
| window / band | −0.33 ± 1.36 | +2.68 ± 0.99 | 2.95 ± 1.03 |
| window / both (R52a's axis) | +1.97 ± 0.92 | +2.59 ± 0.87 | 3.33 ± 0.96 |

| Pair (same donor) | Quantity | Mean difference | Within-donor SD | Repeatability coefficient |
|---|---|---|---|---|
| C: window − patch, model axis | anterior / distal | −0.16 / −0.47 | 0.31 / 0.58 | 0.85 / 1.61 |
| C: window − patch, troch axis | anterior / distal | −0.19 / −0.42 | 0.32 / 0.54 | 0.88 / 1.50 |
| axis: troch − band, window C | anterior / distal | +0.39 / −0.48 | 0.43 / 0.48 | 1.20 / 1.32 |

**The capitellum's shape about the trochlea's axis** (`capitellum_shape.py`).
- A ball fits the window's points with 0.23–0.37 mm rms. A solid of revolution about the trochlea's own axis fits them with 0.42–1.48 mm.
- The circles fitted in 2 mm sagittal bands lie 1.5–3.5 mm off that axis in the middle of the capitellum, in every donor.
- So the capitellum is not a solid of revolution about the trochlea's axis. The two articular surfaces are not coaxial; the line through C and the groove's centre is a different axis.

### 1.4 The axes against measurement

| Axis on the donors | To the humeral shaft (medial; `bottlang2000` 86.1 ± 2.5°) | To the forearm axis (`veeger1997` 94°, `nikooyan2011` 96.3°) | Least distance, signed (mm) | \|Least distance\| (mm) |
|---|---|---|---|---|
| **model** | **85.97 ± 3.24** (F 86.39, M 85.54) | **95.45 ± 1.95** (F 96.65, M 94.26) | **+0.03 ± 1.94** (F −1.26, M +1.31) | 1.35 ± 1.37 |
| troch | 82.03 ± 3.94 | 93.56 ± 2.33 | −0.52 ± 1.52 | 1.32 ± 0.89 |
| both | 83.63 ± 3.63 | 93.73 ± 2.64 | +1.20 ± 1.70 | 1.76 ± 1.06 |

**On the atlas,** by the same rules:
- the model's own axis lies 90.4° from the shaft (this rule; `real_elbow_seating` reads 92.0° against the shoulder-to-elbow line); the trochlea's own axis lies 86.3°;
- the atlas's window C lies −0.64 / −0.06 mm off the model's own axis, and its patch C +0.23 / +0.63 mm;
- against the trochlea's own axis it lies −1.38 / +2.27 mm (the donors: +0.08 / +2.20).

**Reading (judged).**
- **The model's construction is the kinematic axis.** It matches `bottlang2000` in angle and in where it passes, and it puts the donors' C on the axis within the fits' repeatability.
- **The atlas's distal humerus is tilted about 4.4° into varus** against the donors, by the same rule (90.4° against 86.0 ± 3.2°). That is the failing `flexion_axis_against_the_humeral_shaft_bottlang`, and a large part of the carrying angle.
- **Moving the atlas's ball 2.2 mm off its axis would not fix the tilt.** Taking the trochlea's own axis instead (86.3°) would pass Bottlang, but only because the atlas tilt and the axis choice cancel. On the donors that axis reads 82.0°. That would be a fault pass, so it was not built.

### 1.5 The literature

| Source | Read | What it says |
|---|---|---|
| `bottlang2000` (registered, full) | as registered | 7 cadavers: the average screw axis passes the trochlea's centre and the centre of the capitellum's sagittal projection; 86.1 ± 2.5° to the humeral axis |
| `london1981`, `deland1987`, `ericson2003` (registered) | abstracts | the axis runs through the centres of the trochlear sulcus's arc and the capitellum (London); the average axis approximates the centres of the capitellum and trochlea (Deland, 5 elbows); the mean axes lie close to that line in vivo (Ericson) |
| `desai2014` (registered) | as registered | 50 humeri, CT: the axis through the capitellum's and the groove's centres lies 1 ± 1° from the C line |
| `gan2024` (registered, full) | as registered | 15 cadavers (8 M, 7 F): the axis is the normal to a circle fitted to the trochlear groove; no capitellum centre against it |
| Mania et al. 2025, J Biomech 189:112842 (not registered: no number used) | abstract (Europe PMC) | three sphere-based axes, including capitellum to medial trochlea, against the notch's axis through flexion; incongruence in degrees, no millimetre offset |

**No open study gives C against the flexion axis in millimetres.** The full texts that might (`veeger1997`; Brownhill et al. 2006 on surgeons' choice of the axis, cited from memory and not confirmed) are listed in `data-requests.md` 1.J26, never sent.

### 1.6 What was built: `[seated.capitellum_flexion]`, staged

| Where | What |
|---|---|
| `elbow-spec.toml` | `source = "multis-simtk"`, `anterior_mm = 0.35`, `distal_mm = 0.31`, `sd_mm = [0.15, 0.12]`, `on = false`, with the note (subjects, sexes, method, the other axes, and why it is off) |
| `arm_builder` `elbow/seating.rs` | `capitellum_off_axis`: with `on`, the seated build takes a copy of the fitted humerus whose ball centre is moved by the offset in the plane square to the axis. Its radius is refitted to the same trimmed points; the joint's clearance stays the atlas fit's. The rest of the seat is built on it, the J25 re-seat included. Printed in `elbow-seated-report.md` and recorded in the provenance when on. |
| `arm_builder` `elbow.rs` | `Humeral` keeps its trimmed capitellum points and is `Clone`; the report's capitellum line says how far the ball is off the axis |
| Register | `elbow.toml`: `seated.capitellum_flexion.anterior_mm`, `.distal_mm`, `.sd_mm` |

**On the seat, with `on`** (`elbow-seated-report.md` of that build; DRUJ, olecranon and membrane fits re-run by their scripts for the run, then restored):
- the ulna moves 3.12 mm and turns 1.38° (was 3.06 mm, 0.95°);
- the notch's scatter is 0.71 mm (was 0.70);
- the forearm turns 4.84° from the notch's fit alone (was 5.25°), and the radial head moves 2.59 mm;
- the axes lie at 82.8° and 0.1 mm apart (was 82.7° and 0.3);
- the dish lies 3.3° off the forearm axis (was 3.2°); the reference gap is +0.31 mm (unchanged);
- the carrying angle by the builder's reading is −1.8° (was −1.9°);
- the DRUJ clearance is 2.27 mm (was 2.32).

## 2. Re-runs (task 2)

The suites `real_elbow` and rounds 3, 4, 5, 8, 9, 14, 17, 18 and 19, `real_elbow_seating` and `atlas_forearm` were each run with `--include-ignored`, off and on (logs not committed). Off reproduces J25's readings.

### 2.1 Verdict changes, off → on

| Test | Off | On |
|---|---|---|
| `real_elbow_round17::the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight` | pass (−1.4°) | **FAIL** (−0.4°) |
| `real_elbow_seating::posterior_bundle_fan_against_r14l` | pass | **FAIL** (no rest pose) |

Every other verdict is unchanged, including the ignored tests'.

### 2.2 Readings (the default forearm, −ln law)

| Reading (band) | Off (J25's model) | On |
|---|---|---|
| T4h `smithson2021`, mean share by film (44.8–70.8 %) | 78.8 % FAIL | 83.4 % FAIL |
| T6h, ulnar areas in 44–110 mm² | 7 of 12 | 2 of 12 |
| T2h (pronated area > supinated) | FAIL (0°, 30°) | FAIL (all four) |
| T4k `kahmann2023`, 60°, 1,000 N (39.0–75.4) | 66.9 %, invalid (radial head 61.3 %, olecranon 54.1 %) | 59.3 %, invalid (60.4 %, 58.5 %) |
| T4k, 100 N | 100 %, valid | 100 %, olecranon 27.0 % > 25 %, invalid |
| Markolf held / free / varus | 71.4 / 82.0 / 23.2 (invalid) | 78.1 / 87.9 / 32.9 (invalid) |
| Roth slides free, intact / released secant | 1.34 / 0.72, invalid | 1.10 / 0.56, invalid |
| Solitro (capsule and LCL on), intact / AOL-cut slope | 1.53 / 0.79, invalid | 1.36 / 0.69, invalid |
| T5m `kim2011`, 0 / 10 N (0.61–1.73) | 0.42 / 0.61 FAIL | 0.42 / 0.62 FAIL |
| T5 `baeyens2006` head travel (1.5–2.5) | 0.42 FAIL | 0.42 FAIL |
| T5 `geyer2025`, supination / pronation; change | +2.77 / −2.01; 4.78 FAIL | +2.64 / −1.99; 4.63 FAIL |
| T3o `eckstein1993`, 1,280 N over the outline (55–80 %) | 56.1–61.3 % pass | 56.2–61.7 % pass |
| C against the forearm axis (±1 SD of +0.33 / +0.68) | +0.33 / +0.68 (calibration) | +0.33 / +0.68 |
| Axes, angle / least distance (veeger: 94–96°, 2–6 mm) | 97.3° / 0.3 mm FAIL | 97.2° / 0.1 mm FAIL |
| **Axes, like for like (new; 95.45 ± 1.95°, +0.03 ± 1.94 mm)** | **97.3° / +0.33 mm, pass** | – |
| Carrying angle (5.2–18.0°) | −1.9° FAIL | −1.5° FAIL |
| Flexion axis to the humeral shaft (81.1–91.1°) | 92.0° FAIL | 92.0° FAIL |
| Lee's radiocapitellar gap at rest, 30° (≤ 0.55) | 0.47 mm pass | 0.42 mm pass |
| Olecranon's stop first carries (beyond −0.8°) | −1.4° pass | −0.4° FAIL |
| Relaxed rest (`wiegner1986` 73 ± 10) / stiffness | 51.3° / 0.705 FAIL | 52.0° / 0.685 FAIL |
| Curl, atlas elbow (bound 0.25) | 26.0 % FAIL | 26.0 % FAIL (not reached) |

**A correction to J25's quote.** J25 quoted Kahmann's default as 68.5 % with the radial head at 62.1 %. 68.5 % is the round-10 to round-12 forearms' reading. The default (round 17) reads 66.9 % by film (69.8 % by axial component), with the radial head at 61.3 % and the olecranon at 54.1 %. The verdict is unchanged (invalid).

### 2.3 Smithson's radial share and the ulnar areas: the trace

**Run.** `real_elbow_round9::t4h_load_line_traced_j26` (new, ignored, a diagnostic) prints, for the default forearm in Smithson's twelve postures:
- where the rig's load line passes C and the trochlear groove;
- the two contact forces and the radiocapitellar force's angle to the forearm axis;
- the shares with the line moved ±2 and 4 mm, and with the load along the forearm's long axis.

It was run on J24's model (base) and J25's (off). T4h was run with every forearm variant and `ELBOW_VARIANT` parts.

**The radiocapitellar force's direction** (100 N; radiocapitellar force at its angle to the forearm axis, and the ulnotrochlear force):

| Posture | Base | Off |
|---|---|---|
| 0°, 45° supination | 94.9 N at 18.4°; ulna 27.5 N | 95.9 N at 5.4°; ulna 7.9 N |
| 0°, neutral | 80.2 N at 18.5°; 34.9 N | 90.4 N at 6.4°; 13.8 N |
| 30°, 45° pronation | 93.1 N at 21.9°; 38.0 N | 90.4 N at 6.6°; 15.8 N |
| 60°, neutral | 74.0 N at 20.2°; 46.4 N | 78.0 N at 8.7°; 33.7 N |
| 90°, neutral | 73.1 N at 20.7°; 51.5 N | 73.6 N at 8.6°; 43.7 N |
| All twelve | 18.4–22.6° | 4.6–8.7° |

**What separates the causes** (T4h mean share by film, base → off):

| Changed | Base | Off | Reading |
|---|---|---|---|
| Nothing (the default) | 64.1 % | 78.8 % | the change to explain |
| Radius slides, no membrane | 67.2 % | 83.9 % | the rise is there without the membrane |
| Rigid forearm | 38.5 % | 19.2 % | falls instead: the rigid radius's rest gap opened (−1.58 → +0.31 mm), so the radius barely carries |
| Uniform cartilage / congruent notch / small strain | 64.1 / 65.1 / 64.1 % | 78.8 / 78.9 / 78.8 % | not the cartilage |
| Stiffening law (`stiffening:9`) | – | 79.6 % | not the law |
| No radial play (`rigid`) | 65.9 % | 83.9 % | the play is not it |
| J24's membrane paths on J25's seat | – | 78.3 % | not the membrane's refit |
| Rig's line moved 4 mm medially / 2 mm medially / 2 mm laterally | – | 79.2 / 79.0 / 78.7 % | not the load line (varus-valgus is held) |
| Load along the forearm's long axis (6.8° from the rotation axis) | 69.6 % | 80.8 % | the rise remains |

**Reading.**
- **(derived) The cause is the dish's tilt.** On J24's seat the force on the radial head stood about 20° off the forearm axis, so about a third of it (sin 20° ≈ 0.34) pushed the radius sideways. The radio-ulnar joint passed that to the ulna, which pressed on the trochlea. The re-seat aimed the dish within 3.2° of the axis (the head on its neck 4.3°, inside the measured 4.2–9.8°). The sideways thrust fell to about a tenth, and with it the ulnotrochlear force and area.
- **(judged) J24's 64.1 % was in part a fault pass** of the tilted dish that J25's measured seat removed. J25's 78.8 % and 7 of 12 are honest failures.
- **(judged) The membrane's transfer fell for the same reason** (15.5 → 6.9 % straight, neutral): the radius no longer pushes off the ulna sideways.
- **Of the three causes asked about:**
  - the re-seated dish (load sharing through it) is the cause;
  - the cartilage is not;
  - the rig's set-up is not like for like in one way (`smithson2021` does not say along which line the hand was loaded), but the share does not depend on that line here.
- **Fix: none.** No measurement supports changing the dish, the cartilage or the rig. The lead for a later round (judged) is the model's forearm transfer to the ulna: the membrane carries 6.9 % at neutral, straight, against `pfaeffle2005`'s 19 %, and the TFCC 4.2 % against 6–18 %.

### 2.4 The curl

- **The 2 kg real-elbow curl** (`real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up`) runs on the atlas elbow, which the seat does not reach. Its deepest overlap is **26.0 %** of the cartilage, against the law's 0.25 bound: **FAIL**, off and on, as J25.
- **On the seated elbow** (`ELBOW_DEFINITION`, a sensitivity): not completed (section 2.5).

### 2.5 The seated elbow's curl

The same test was started on the seated elbow (`ELBOW_DEFINITION=seated`, and the on-state `elbow-seated.json` by path). It was stopped after 80 minutes with no result, under the machine's contention and the coordinator's request to keep CPU use low. **Not read.** Since the default curl runs on the atlas elbow, the toggle cannot change its verdict.

### 2.6 The stiffening law

Run on J26's default with `ELBOW_VARIANT=stiffening:9` (the seated suites; the same law as `[contact.stiffening] on` for the seated elbow, J22):
- T4h 79.6 %, T6h **4 of 12** (7 on the default law);
- T3o 1,280 N **42.0–47.3 %** (55–80 %, FAIL; 56.1–61.3 % on the default law).

That matches J25's run B. The default is J25's model, so J25's comparison stands, including the atlas curl on the law (17.9 %), which was not re-run. **The law stays off.**

## 3. Tests changed, J25 → J26

| Test | Change |
|---|---|
| `real_elbow_seating::forearm_axis_against_the_flexion_axis_multis_j26` | **new**, measured like for like (MULTIS donors, sexes equal); passes on the default |
| `real_elbow_seating::forearm_axis_against_the_flexion_axis_veeger_nikooyan` | ignore message brought to J25's numbers (97.3°, 0.3 mm) and pointed at the new test; the bands are unchanged |
| `real_elbow_round9::t4h_load_line_traced_j26` | **new**, ignored diagnostic |
| `real_elbow_round9` helpers | `hand_loaded_by` (loads given); `HandReading::forces`; `contact_forces`; `load_line_offsets` |

No measured band was loosened. No model pin moved, so nothing was re-pinned.

## 4. Disagreements this round makes visible

| Quantity | Model | Measured | Reading |
|---|---|---|---|
| C against the flexion axis | 0 (on the axis by construction) | +0.35 ± 0.15 / +0.31 ± 0.12 mm against the same construction (9 MULTIS donors) | agrees within the fits' repeatability |
| Flexion axis to the humeral shaft | 92.0° (90.4° by the donors' rule) | 86.0 ± 3.2° (donors, same rule), 86.1 ± 2.5° (`bottlang2000`) | the atlas's distal humerus is tilted about 4.4° into varus; the carrying angle follows in part |
| Forearm and flexion axes | 97.3°, +0.33 mm | 95.45 ± 1.95°, +0.03 ± 1.94 mm (donors); about 4 mm (`veeger1997`, one specimen) | agrees like for like; Veeger's one specimen lies within the donors' spread |
| Smithson's share | 78.8 % | 57.8 ± 13.0 % | traced to the measured dish removing a sideways thrust; the forearm's transfer to the ulna is low |

## 5. Checks

- **Workspace** (`cargo test --profile measure --workspace --no-fail-fast`): **1,557 passed, 51 failed, 146 ignored**, after merging `40257d5b` (ST5), against J25's 1,555 / 51 / 144. One more pass is the new like-for-like axes check and one more ignored is the J26 trace; the other pass and ignored test arrive with ST5's merge (by elimination). The 51 failures are the same kinds J25 listed, failing for the same reasons: T4k (validity), the curl (26.0 %), LG1's `ligament_strains_…`, `valgus_stiffness_…` and `the_real_elbow_agrees_…`, `the_relaxed_elbow_rests_…`, `flexion_axis_against_the_humeral_shaft_bottlang`, and the hand, wrist, strength, tissue (including ST5's probe section) and GUI tests of other lanes. None is in code this round touched
- **clippy** (`biomech_arm`, `biomech_labs`, `arm_builder`, all targets, `-D warnings`): clean (run before the merge of `40257d5b`, which touches none of these crates' code this round changed)
- **The builder.** `arm_builder --check` and `arm_builder --volume --check`: both pass, before and after the merge. With the toggle off it writes J25's `elbow-seated.json` byte for byte; only `elbow-seated-report.md` gains its J26 line.
- **The variant.** `KENOMA_VARIANTS=mean-bones arm_builder --variants` and `collect_fits.py --check`: it builds; `collect_fits.py --check` passes (exit 0)
- `python3 tools/book/sources.py check`: 2,632 sources ok (no new sources)
- `./book/build.sh`: built, with its usual warnings (the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs were not touched. No tissue run: `tissue.json`, `arm.json` and `elbow.json` are unchanged.

## 6. Data requests (`data-requests.md` 1.J26, listed, never sent)

- `veeger1997` full text (1.J25's row stands): how many specimens the 4 mm describes.
- Brownhill et al. 2006, surgeons' accuracy in choosing the flexion axis (J Shoulder Elbow Surg; cited from memory, details to be confirmed): the geometric axis (the capitellum's sphere and the groove's circle) against the kinematic axis, in degrees and millimetres.
- A cadaver measurement of the share of hand load the interosseous membrane and TFCC carry at neutral rotation across flexion, by sex: the next lead for Smithson's share.

## Sources

No new registry entries.

| Id | Read | Used for |
|---|---|---|
| `multis-simtk`, `schimmoeller2020` | data, via own-mesh stage 1 | the measurement |
| `bottlang2000` | full, as registered | the kinematic axis's place and angle |
| `london1981`, `deland1987`, `ericson2003`, `desai2014`, `gan2024` | as registered | the axis through the capitellum's and trochlea's centres |
| `veeger1997`, `nikooyan2011`, `vanroy2005`, `smithson2021`, `pfaeffle2005`, `kahmann2023`, `markolf1998`, `roth2021`, `solitro2021`, `eckstein1993`, `geyer2025`, `baeyens2006`, `kim2011`, `cdc-normal-rom`, `wiegner1986` | as registered | the re-runs |
| Mania et al. 2025 (J Biomech 189:112842, doi 10.1016/j.jbiomech.2025.112842) | abstract | searched; no number used, so not registered |
