# Bone round 2 (lane B): measured forearm walls, the strain range and hand error beside every run, the forearm as a joined frame

Written on 2026-11-19 on branch `worktree-agent-a951ab703dcc43fb7`, base `feature/accurate-arm-baseline` at `9b941036`, merged with `ebff1968`. It follows `bone-round1-strain.md` (bone round 1 and its lane-B2 addendum) and `r18f-bone-tissue.md` (R18f), under the owner's approval of 2026-11-19 of five items.

**Labels.** "Computed here" is this round's arithmetic, in `tools/research/bone2/` (standard library, `python3 -I`) or in the Rust tests named. **(judgement)** marks a choice no source makes. Read depths as in R18f.

## Summary

1. **The forearm walls are measured** (item 2). On the whole-arm CT of nine MULTIS donors (4 F, 5 M, 39–65 y; CC BY 4.0), the model-equivalent cortical wall over 20–80 % of each bone is **ulna 2.94 ± 0.49 mm (2.20–3.67)** and **radius 2.92 ± 0.51 mm (2.07–3.76)** (computed here). R18f's judged 2.5 mm (1.5–3.5) is replaced: central = the donors' mean, soft and stiff = the thinnest and thickest donor. The measured profiles along the shaft are used too: the ulna thins distally from 3.25 to 2.51 mm, the radius is nearly uniform until it thins at 0.75 of its length. The humerus measures 3.86 ± 0.84 mm (2.46–5.07) 60–200 mm above its distal end; its 4.4 mm (`tingart2003`) is kept for the owner to decide (section 6).
2. **Effect.** In the committed 2 kg tissue curl the forearm's peak falls from −1098 to **−1044 µε** (central). The range narrows most at the soft end: **−1484 / −1044 / −819 µε** against R18f's −1804 / −1098 / −825. The hand error is **5.45 / 3.71 / 2.56 mm** (was 5.67 / 3.76 / 2.56).
3. **The range beside every run** (item 1) and **the hand error budget by default** (item 3). `bone_strain::BoneRange` analyses a run in the soft, central and stiff sets. The tissue curl (`tissue_lift.rs`) now prints its report in the run summary and writes it into the recording's header (`RecordingHeader::bone_error`: each set's peaks and the grip's displacement in every frame). The bone tests print the same for the committed recording and the line curl.
4. **The forearm's torsion as a joined frame** (item 4, built: `biomech::bone::frame`). Bone round 1 called the twist of two tubes in parallel an upper bound. **It is not.** Joined as the anatomy joins them (pivots at both radioulnar joints, the membrane, pronation held), the bones twist **1.5–2.3 times as much** per N·m as the parallel tubes, because the pivots stop them sharing the torque; whichever bone carries it to the elbow sets the twist. Only two bones rigidly joined at both ends are stiffer (0.71 times). The membrane and the DRUJ's stiffness hardly matter, as R18d found. The budget still uses the parallel tubes; the plan to use the frame is in section 4.3.
5. **R18f's script runs again** (item 5): it reads `arm.json` and the Holzbaur csv as they were in `68328eee`, through `git show`. 146 of 146 values match.

## 1. What changed in the code

| File | Change |
|---|---|
| `crates/biomech/src/bone/section.rs` | `Wall` gains `profile` (thickness along the diaphysis over its mean) and `Wall::uniform`. With `profile: None` every number is as before. |
| `crates/biomech/src/bone/frame.rs` (new) | the forearm as a finite-element frame of two beams joined by ties and springs; `parallel_tubes_twist`, `forearm_twist` |
| `crates/biomech/src/bone/mod.rs`, `beam.rs` | `pub mod frame`; the test's wall by `Wall::uniform` |
| `crates/biomech_arm/src/bone_strain.rs` | `BoneAssumptions`: `ulna_wall`, `radius_wall`, `forearm_profiles` in place of `forearm_wall`, the measured values, `range()`, `r18f()`; `ULNA_WALL_PROFILE`, `RADIUS_WALL_PROFILE`; `ArmState`, `states_from_samples`, `recording_states`; `RunPeaks` (moved from the test), `BoneRange` with `report()` and `record()`; `RecordedBoneBudget`; `BoneTexts::read` (the atlas files, sha256 checked; not on wasm32) |
| `crates/biomech_arm/src/tissue_recording.rs` | one optional header field, `bone_error` (absent and not written when `None`, so older files read and write as before) |
| `crates/biomech_arm/tests/tissue_lift.rs` | the hook: after the frames, the budget is printed and put in the header |
| `crates/biomech_arm/tests/bone_strain.rs` | the range for both curls; R18f's walls beside them; the header round trip; the constants against the CT summary; the frame |
| `crates/kenoma_desktop/tests/replay.rs` | `bone_error: None` in one header literal |
| `tools/research/r18f/r18f_bones.py`, `README.md` | inputs read from `68328eee` |
| `tools/research/bone2/` (new) | the CT measurement |

The dynamics are untouched, so every run is unchanged bit for bit; only the post-processor's numbers move. No toggle was needed for the walls (a post-processor's input, replaced as the owner approved); R18f's sets stay available as `BoneAssumptions::r18f(set, wall)` to compare with.

## 2. The forearm and humerus walls on the MULTIS CT (item 2)

### 2.1 Data and method

- **Data.** MULTIS in vitro donors CMULTIS004-1 to 012-1 (`multis-simtk`, `schimmoeller2020`; CC BY 4.0): the right arm of each, fresh-frozen, in a neutral fixture; one whole-arm CT each, 0.31–0.56 mm pixels, 0.6 mm slices. Every 8th slice (4.8 mm apart) was fetched by HTTP range request, 700 MB in all, into the main checkout's git-ignored `local/research-data/bone2-ct/`. Each donor's age, sex, height and mass were read from its configuration file and are written beside every measured row (data policy: subject metadata kept for later personalisation).

| Donor | Sex | Age | Height (cm) | Mass (kg) | Ulna length (mm) | Radius length (mm) |
|---|---|---|---|---|---|---|
| 004 | F | 56 | 157.5 | 59.0 | 232.7 | 212.1 |
| 005 | M | 65 | 162.6 | 63.5 | 259.3 | 237.2 |
| 006 | M | 55 | 177.8 | 77.1 | 262.2 | 236.0 |
| 007 | F | 55 | 157.5 | 61.7 | 237.0 | 219.3 |
| 008 | F | 62 | 180.3 | 68.0 | 288.7 | 261.3 |
| 009 | M | 44 | 188.0 | 68.0 | 287.6 | 260.2 |
| 010 | F | 44 | 145.0 | 45.0 | 234.7 | 214.3 |
| 011 | M | 46 | 177.8 | 78.9 | 283.6 | 264.2 |
| 012 | M | 39 | 198.1 | 90.7 | 295.0 | 272.1 |

- **Method** (`tools/research/bone2/README.md` and `walls.py`).
  - Bones are segmented at 300 HU and followed slice by slice. Their ends were picked by eye on slice strips (`strip.py`), to about ±2.4 mm; the automatic ends fail where bones touch at the joints. The humerus is potted proximally in this set, so it is placed by distance from its distal end.
  - Each bone's tilt against the slices (2–20°) is fitted on its shaft and corrected.
  - Along 72 rays from each section's centre the wall is the full width at half maximum of the cortical peak. The model uses the **model-equivalent wall** `t_eq`: the thickness that gives the measured cortical area on the measured outline by the model's own rule `A_c = P t − π t²`. The rays' own mean (`wall_mm`) reads 0.3–0.5 mm thicker, because rays cross a non-round wall obliquely.
  - **Self-test** (`selftest.py`, synthetic elliptical tubes at the CT's pixel sizes, tilted to 15°, blurred 0.6–1.2 mm): `t_eq` recovers 3.0 and 4.0 mm walls within 0.03 mm and a 2.0 mm wall within 0.11 mm. A 1.5 mm wall reads 1.61 mm, so a thin wall is read a little thick. The scanner's own blur is not stated (judgement: 0.6–1.2 mm).
- **Reproducible.** `run.sh` re-fetches and re-measures; with the same data its two csv files come out byte for byte the same (checked).

### 2.2 Results (computed here; `multis_walls_summary.csv`)

| Position (fraction of length from the proximal end) | Ulna `t_eq`, mm | Radius `t_eq`, mm |
|---|---|---|
| 0.2–0.3 | 3.25 ± 0.70 (2.07–4.10) | 2.91 ± 0.52 (1.96–3.69) |
| 0.3–0.4 | 3.16 ± 0.62 | 2.93 ± 0.53 |
| 0.4–0.5 | 3.00 ± 0.56 | 2.93 ± 0.52 |
| 0.5–0.6 | 2.88 ± 0.48 | 3.07 ± 0.60 |
| 0.6–0.7 | 2.81 ± 0.45 | 3.04 ± 0.56 |
| 0.7–0.8 | 2.51 ± 0.38 (1.89–2.90) | 2.62 ± 0.44 (2.05–3.29) |
| **0.2–0.8 (the model's diaphysis)** | **2.94 ± 0.49 (2.20–3.67)** | **2.92 ± 0.51 (2.07–3.76)** |
| Cortical share, 0.2–0.8 | 0.73 ± 0.07 | 0.75 ± 0.07 |

| Humerus, distance from its distal end | `t_eq`, mm | Cortical share |
|---|---|---|
| 40–80 mm | 3.41 ± 0.49 | 0.61 |
| 80–120 mm | 3.95 ± 0.80 | 0.65 |
| 120–160 mm | 4.01 ± 0.94 | 0.63 |
| 160–200 mm | 3.67 ± 0.98 | 0.58 |
| 200–240 mm | 3.26 ± 0.80 | 0.51 |
| 240–280 mm (7 donors) | 2.99 ± 0.58 | 0.44 |
| **60–200 mm** | **3.86 ± 0.84 (2.46–5.07)** | 0.63 |

**Reading.**

- **Against R18f's judgement.** The measured forearm walls (2.9 mm) lie inside R18f's 1.5–3.5 mm and above its 2.5 mm. The measured spread (2.1–3.8 mm, thinnest to thickest donor) is narrower at the thin end.
- **Thicker in larger people.** The thickest walls are in the tallest donors (011 and 012, 178 and 198 cm). The thinnest is the shortest but one (004, 157 cm; 56 y). The data are kept per donor for later personalisation (not built, per the data policy).
- **The humerus.** It thins towards the shoulder, as `drew2019` reports (thinning proximally, a plateau over the distal half). Its mid-shaft 3.86 mm lies within `tingart2003`'s 4.4 ± 1.0 mm. Tingart measured the proximal diaphysis on radiographs, and only its abstract was read.
- **The atlas forearm is slender.** At mid-length the donors' outlines enclose 144 mm² (ulna) and 135 mm² (radius), against the atlas's 112 and 113 mm² (R18f): the atlas is 22 % and 17 % smaller in section. Its lengths (255 and 238 mm) are near the donors' means (265 and 242 mm). This supports R18f's suspicion (section 4.3) and is a first imaging check of the bones.
- **The measured wall on the atlas outline.** With 2.94 mm, the atlas ulna's cortex takes 0.82 of its mid-shaft section, against the donors' 0.78 at the same place. The outline is smaller, so the same wall fills more of it. The hollow factor `1 − s⁴` differs by about 1 % between the two.
- **Limits.** Nine donors, 39–65 y, fresh-frozen cadavers, CT only (no pQCT or histology to check against). The atlas man was 22. Walls thin with age, so the donors' walls may be thinner than his (judgement). The ends are picked by eye. FWHM reads walls under about 1.5 mm a little thick (self-test).

### 2.3 What the model now uses

`BoneAssumptions` (central / soft / stiff): ulna 2.94 / 2.20 / 3.67 mm, radius 2.92 / 2.07 / 3.76 mm, each with its measured profile (`ULNA_WALL_PROFILE`, `RADIUS_WALL_PROFILE`: each tenth's mean over the six tenths' mean, at the tenth's middle; flat beyond 0.25 and 0.75; the tapers to the 1 mm end shell start from the profile's value). The test `the_forearm_walls_are_the_measured_ones` reads the summary csv and checks every constant against it.

## 3. The strain range and hand error beside every run (items 1 and 3)

### 3.1 What is printed and recorded

`BoneRange::of_run(arm, files, states)` runs every state in the three sets. `report()` gives the run summary's lines: each peak's soft / central / stiff values, the central one's time and its share of the 2000 µε in vivo ceiling, the hand error's peak and its value at the end, and the rotations and the forearm's twist. `record()` gives the header's `bone_error`: the method in two sentences, the frame times, and for each set the peaks with their times and the grip's displacement vector in every frame.

In the tissue curl (`measure_the_tissue_elbow_curling_a_two_kilogram_weight`), the hook runs after the frames are gathered. It uses the run's own line model (`line_model(load)`, every joint but the elbow held) and maps each body's recorded pull onto its line muscle (`recording_states`), as bone round 1 did. The run's other line muscles beside the bodies are not in the recording, so their relief of the forearm is missing from the budget (as in bone round 1).

### 3.2 The numbers (the committed recording and the line curl; computed here)

| Run, soft / central / stiff | Humerus peak (µε) | Forearm peak (µε) | Hand error, peak (mm) | Hand error at the end (mm) |
|---|---|---|---|---|
| Tissue curl, measured walls | −733 / −513 / −395 | −1484 / −1044 / −819 (ulna, 0.60 s) | 5.45 / 3.71 / 2.56 | 3.13 / 2.41 / 1.01 |
| Tissue curl, R18f's walls | −733 / −513 / −395 | −1804 / −1098 / −825 | 5.67 / 3.76 / 2.56 | — |
| Line curl, measured walls | −637 / −449 / +347 | −1048 / −737 / −579 (ulna, 0.61 s) | 5.18 / 4.33 / 2.77 | 4.91 / 3.95 / 2.42 |
| Line curl, R18f's walls | −637 / −449 / +347 | −1275 / −775 / −582 | 5.68 / 4.40 / 2.78 | — |

- **The humerus is unchanged** (its wall is not). The tissue curl reaches 26 % (humerus) and 52 % (forearm) of the in vivo ceiling with central values, 74 % at the soft end (was 90 %).
- **The range is now a measured one** for the forearm walls: its soft end moves most, because the thinnest donor's wall (2.1–2.2 mm) is thicker than R18f's 1.5 mm.
- **The hand is 2.6–5.5 mm** from where rigid bones put it at its worst in the tissue curl (3.7 central), 2.8–5.2 mm in the line curl (4.3 central).
- The 2 kg weight alone at 90° (the bone-bending lab's worked example) is in section 5's list of chapter numbers.

**The hook in a real run.** The 2 kg tissue curl was run once with the hook, to `TISSUE_RECORDING_OUT`; the committed recording was left as it is.

- The run: MET, 110.2°, 2,098 s single-threaded on a loaded machine.
- Its summary printed the first row of the table above.
- Its recording's frames are byte-identical to the committed recording's. Its header differs only by `bone_error`: three sets, each with the grip's displacement in all 35 frames.

## 4. The forearm's torsion as a joined frame (item 4)

### 4.1 The model (`biomech::bone::frame`)

- **The frame.** Each forearm bone is a row of Euler–Bernoulli beam elements, one between each pair of its stations (61 stations). Each element has the stations' cortical area, bending second moments (full 2×2, so unsymmetric sections bend as they should) and torsion constant (Bredt or polar, as the set says), in the segment's frame.
- **The joints** are springs or ties between points of the two bones:
  - **Ulna:** clamped at its proximal node (the humero-ulnar joint).
  - **Radial head:** held in place (the annular ligament and the capitulum), free to turn.
  - **DRUJ:** a spring of 18–24 N/mm square to the axis between the ulnar head and the radius (`lamas2023` Table 1, via R18d).
  - **The membrane's central band:** two rods along their own lines, 34–44 N/mm for the whole band, split between them, at `shiode2024`'s attachments (R18d section 2.1). Its toe region is represented as slack (no stiffness).
  - **Pronation held** either at the radius's distal end against the ulna (pronator quadratus) or at its proximal end (supinator, biceps, pronator teres).
- **The load.** A torque of 1 N·m about the segment's axis on the radius's distal end (the hand rides on the radius). The twist there is compared with the post-processor's parallel tubes `∫ dz / (G Σ J)`.
- **Ties** are stiff penalty springs, scaled separately for translations and rotations.
- **Tests:**
  - one element against the cantilever's tip deflection, slope and twist (1e-12);
  - two bars clamped at one end and joined by a rigid plate at the other against `2GJ/L + 24 EI a²/L³` (0.1 %);
  - `the_forearm_twists_as_a_joined_frame` on the atlas forearm.

### 4.2 Results (computed here, `the_forearm_twists_as_a_joined_frame`; degrees per N·m at the wrist)

| Set | Parallel tubes (the post-processor) | Rigid ends (the stiffest frame) | Anatomical, held distally; DRUJ 21 N/mm, IOM 39 N/mm | The same, IOM slack | Anatomical, held proximally |
|---|---|---|---|---|---|
| soft | 1.545 | 1.180 (0.76×) | 3.570 (2.31×) | 3.578 | 2.272 (1.47×) |
| central | 1.308 | 0.934 (0.71×) | 3.046 (2.33×) | 3.051 | 2.014 (1.54×) |
| stiff | 0.428 | 0.350 (0.82×) | 1.096 (2.56×) | 1.096 | 0.648 (1.51×) |

DRUJ at 18, 21 and 24 N/mm gives the same twist to four digits (held distally).

**Reading.**

- **Stiffness.** As torsional stiffness, the central forearm is 0.76 N·m/° as parallel tubes, 1.07 as a rigidly joined frame, 0.50 joined anatomically and held proximally, and 0.33 held distally.
- **Why the anatomical frame is softer.** The radius turns on pivots at both ends. A torque about the forearm's axis cannot be split between the two shafts as two tubes in parallel would split it: it goes down whichever bone leads from the hold to the elbow.
  - Held distally, the pronator quadratus hands it to the ulna at the wrist, and the ulna twists alone. The ulna is the thinner bone distally, hence more than twice the tubes' twist.
  - Held proximally, the radius twists alone, but the DRUJ and the radial head let the two bones act as a frame (sideways forces at the two pivots), which helps.
- **The membrane does not resist twist.** It changes the twist by under 0.2 %, as R18d concluded: it is a load path, not a rotation restraint (`shiode2024`, `binabdrazak2020` via R10a).
- **Bone round 1's label was wrong.** The parallel tubes' twist is not an upper bound: anatomically joined, the forearm twists 1.5–2.3 times as much. Bone round 1 estimated the twist part of the hand error at a little under 1 mm, so it would be about 1.5–2.3 mm. That is an estimate: the curl's torque is spread along the forearm, not applied at the wrist alone.

### 4.3 Plan: using the frame in the budget (not built)

1. **The real torque path first.** Where the pronation is held decides the answer within a factor of 1.5. In the model the hold is a held joint. Once pronation is free and the pronators and supinator pull as line muscles, their forces are the hold: they are already applied where they attach (`muscle_point_loads`), so the frame needs no assumption about the hold.
2. **Distributed torque.** Apply each station's increment of the section torque (`StationStrain::torque`) to the frame's nodes of the bone it acts on. Take the forearm's twist distribution from the frame in place of `T / (G Σ J)`, and add the frame's bending moments to each bone's strain.
3. **Toggle.** `BoneAssumptions::forearm_torsion: Tubes | Frame(Joining)`, with the tubes as today's default until the frame is checked against data. A candidate check is forearm torsional stiffness from cadaver tests with the pronation held. None was read this round.
4. **Cost.** One dense solve of about 700 unknowns per set per segment, factorised once. Each state is then a back-substitution: well under a millisecond.

## 5. Book sentences that would change (`book-pass-numbers.md`)

Listed there under "From bone round 2". In short: `arm/bone-bending.md` line 33 (the forearm wall is measured: 2.94 and 2.92 mm, 2.1–3.8), the worked example's forearm numbers and the soft and stiff sets (line 55), the tissue curl's 1098 µε and 2.6–5.7 mm (line 66), and the "forearm as a frame" bullet (line 85: not an upper bound). The lab test `bone_bending_reproduces_the_worked_example` (`crates/biomech_labs/tests/arm_catchup.rs`) quotes the chapter's numbers and fails until the book pass updates both.

## 6. For the owner

1. **The humerus's wall.** Keep `tingart2003`'s 4.4 ± 1.0 mm (abstract; proximal diaphysis, radiographs, 19 cadaver humeri), or use the CT's 3.86 ± 0.84 mm (2.46–5.07, nine donors) with its profile by distance from the distal end? The measured value would raise the humerus's strain by about 5 % (computed here from the hollow factor).
2. **Where pronation is held** for the frame (distally, proximally, or by the pronator muscles once pronation is free), and whether to build the frame into the budget as section 4.3 plans.
3. **A thin-wall correction.** FWHM reads walls under 1.5 mm about 0.1 mm thick. No forearm wall measured here is that thin at 20–80 % of the length (thinnest donor mean 2.07 mm), so no correction was applied.
4. **The lab test** `bone_bending_reproduces_the_worked_example` fails until the book pass updates the chapter (section 5).

## 7. Checks

See the execution-ledger entry of 2026-11-19 (bone round 2) for the test, clippy, WASM, labcheck and tissue-run results.

## New sources

None. Used: `multis-simtk`, `schimmoeller2020` (the CT and its demographics; CC BY 4.0), `tingart2003`, `drew2019`, `lamas2023`, `carrillo2020`, `shiode2024`, `binabdrazak2020`, `morgan-bone-2018`, `burr1996`, `foldhazy2005`, `bodyparts3d-2009` (registered). The joined-frame mechanics are the standard Euler–Bernoulli beam element (textbook; the tests check it against closed forms).
