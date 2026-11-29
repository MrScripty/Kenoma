# Vessels round 3: the brachial veins at their measured calibre, and veins as compressible channels

Lane V3, 2026-11-28. Base `66e76ca0`, fast-forwarded to `feature/accurate-arm-baseline` at `30e637fb`. It carries
out the lead's two decisions on vessels round 2 (`reports/vessels-round2.md`, sections 5 and 7.1). One helper agent
searched the literature on venous tube laws and on arm-vein collapse, compliance and posture.

**Words used here.**
- *Transmural pressure*: the blood pressure inside a vein less the tissue pressure outside it.
- *Tube law*: a vein's lumen area as a function of its transmural pressure. Above zero the vein is round and
  distends; below zero it buckles and flattens (*collapse*).
- *Compressible channel*: a vein whose lumen follows the tube law, so that tissue pressing on it empties it,
  instead of a fixed tube.
- *Station*: a cross-section of a vessel every 5 mm along its centreline.
- *Recovered pressure*: the tissue solver's mean stress, `−tr σ / 3`, positive in compression, averaged from the
  lattice's cubes to its nodes (`biomech::tissue::stress`).

---

## Summary

1. **Brachial veins set to the measured calibre: 2.82 mm, from 5.35 mm.**
   - Both brachial venae comitantes are now set to the subject-weighted mean of the two full-text measurements:
     2.82 ± 0.80 mm (n = 69), at `shima1992`'s site 5 cm above the epicondylar line.
     - `shima1992`: 2.7 ± 0.75 mm in 59 cadaver sides; its Table 4 was read from the page image this round.
     - `decastrosantos2019`: 3.5 ± 0.77 mm in 10 patients.
   - Before, they were the atlas's 5.35 mm (median of stations) and the generated 3.0 mm.
   - The atlas vein keeps its own widening toward the axilla. On the epicondylar line it measures 2.25 mm, against
     `shima1992`'s 2.55 ± 0.9 mm there. That site is a check, not fitted, and it is within range.
   - `repair_bp3d_vessels.py --check` regenerates all 20 files byte for byte.
2. **A measured venous tube law** (`biomech::vessel::tube_law`).
   - **Distension.** No tube law has been fitted to a human arm vein. The one measured pressure–area curve of a
     single arm vein is `oue2017`'s brachial vein: two resting groups, 21 young adults. Its figures were read off
     reproducibly (`tools/research/vessels3/oue2017_tube_law.py`), pooled by subjects, and fitted with
     `A = A₀ + ΔA tanh(p/p_c) + c_s p` (rms 0.031 mm²).
   - **Collapse.** This branch is Shapiro's buckled tube (exponent −3/2). Its stiffness, K_p = 0.084 mmHg, is
     derived from an abstract (`thalhammer2007`).
   - **Validation: two checks pass.**
     - At the resting supine venous pressure the law gives a 2.73 mm lumen. That matches the brachial vein measured
       at the same site: 2.7 ± 0.75 mm (`shima1992`, independent of the fit).
     - Hanging the arm (+23 mmHg) distends a vein by 36.6 %. That lies between the 27.2 % and 41.8 % measured in
       the basilic and cephalic veins (`cappelletti2022`, full).
   - **One lead fails.** At 60–180 mmHg the law is stiffer than two chamber studies, which are abstracts: 3 % against
     14 ± 5 % (`kolegard2009`).
3. **Veins as compressible channels, coupled one way: built, but not the default.**
   - **What was built.** `biomech::vessel::channel` takes the venous pressure from posture and the blood column.
     `biomech_arm::veins` ties the six venae comitantes to the tissue bodies and reads the solver's pressure at
     each station. The toggle is `veins=channels|off`.
   - **Measured on the tissue elbow (8 mm lattice).** The recovered pressure at the veins spans −2,300 to
     +240 mmHg at rest and −7,900 to +390 mmHg with the flexors at 0.3. A resting interstitial or intramuscular
     pressure is a few mmHg. The solver's mean stress next to tendons and aponeuroses is therefore not a pressure
     a vein feels.
   - **Not the default.** The coupling does not meet the measurements, so it is staged and off. The test that
     reads it remains.
   - **The fix needs the volume.** The channel's walls must become surfaces of the volume's bodies, and their
     normal pressure must be read; that is designed in section 4, for after the forearm round F0.
   - **Arteries are unchanged.** Under the same pressures they stay open (R18b 4.3).
4. **No hook in the solver.** Nothing in `crates/biomech/src/tissue/` was changed, and nothing in `crates/arm_volume`.

---

## 1. The brachial veins' calibre

### 1.1 Which measurements were read in full

| Source | Read | Subjects | Method | Brachial vein |
|---|---|---|---|---|
| `shima1992` | full (Japanese, machine-read text; **Table 4 and Table 1 read from the page images this round**) | 52 cadavers, 43 M 9 F, 19–95 y (mean 62.3); 31 bodies, 59 sides measured | Embalmed (10 % formalin through the femoral artery, then 70 % alcohol). A 2–3 mm ring cut, opened between slides, inner circumference under a stereo microscope, diameter = circumference / π | Right / left, mm: **2.7 ± 0.8 / 2.7 ± 0.7** at 5 cm above the epicondylar line (site A′); 2.6 ± 0.9 / 2.5 ± 0.9 on it (C′); 2.5 ± 0.9 / 2.5 ± 0.8 at 1 cm above the radial–ulnar division (H) |
| `decastrosantos2019` | full | 10 living haemodialysis patients, 6 M 4 F, 8–74 y (mean 37.5) | Preoperative colour duplex mapping. Posture, tourniquet and level **not reported**. The row is labelled "recipient vein". Patients chosen for brachial vein transposition | **3.5 ± 0.77** |
| `kadiwar2021` | abstract (preprint) | 63 healthy volunteers | portable ultrasound | median 2.8 (cross-check only) |
| `przybycien2025` | abstract | — | — | (the deep brachial artery's length; full text unavailable, as briefed) |

Vessels round 2 quoted `shima1992`'s 2.5 ± 0.8 mm. That value is site H, in the cubital fossa below the elbow. The
brachial vein proper is sites A′ and C′, now read from Table 4.

### 1.2 The value and how it is set

- **The value.** It is the subject-weighted mean of the measured distribution: (59 × 2.7 + 10 × 3.5) / 69 =
  **2.82 mm**. The pooled SD is 0.80 mm, including the spread between the two studies.
- **Spreads.** `shima1992` does not print how the 59 sides split between right and left. Its two sides' SDs are
  therefore pooled with equal weight, giving 0.75 mm.
- **Pooling a cadaver and a living measurement (judgement).** They are pooled as one quantity, the round lumen:
  - a cadaver circumference over π is the lumen of the round vein at its own perimeter;
  - a living vein at its supine pressure is round, and section 2's law gives it 2.73 mm there.
- **Where it is set.** At site A′, 5 cm above the epicondylar line, measured along z, since the atlas arm hangs
  extended.
- **Medial vein (the atlas's).** Every station's diameter is scaled by 2.82 / 4.79 = 0.589, before the vein is
  rebuilt beside its artery. One scale keeps the atlas's widening toward the axilla (judgement). `shima1992`'s
  three distal sites also widen proximally.
- **Lateral vein (generated).** It is 2.82 mm all along. Vessels round 2 made it 3.0 mm, the plain mean of the two
  studies.
- **Code.** `tools/meshes/repair_bp3d_vessels.py`, `BRACHIAL_VEIN` and `size_first_vein`. It is recorded in each
  file's steps and in `manifest.json` (`size_correction`, with the studies and their n).

| Comparison (`manifest.json`) | Model | Measured | Verdict |
|---|---|---|---|
| Medial brachial vein 5 cm above the epicondylar line | 2.82 mm (median of stations 3.04, range 1.99–3.62) | 2.82 ± 0.80 (pooled); 2.7 ± 0.75 cadaver; 3.5 ± 0.77 patients | set |
| The same on the epicondylar line | 2.25 mm | 2.55 ± 0.9 (`shima1992`) | within (a check) |
| Lateral brachial vein (generated) | 2.82 mm | 2.82 mm | set |
| Volume of the medial vein | 1.63 cm³ (was 5.22) | — | — |

### 1.3 What else changed in the vessel files

- **Overlaps.** The vein junctions are all kept: the build stops if one is lost. Along their courses the veins
  still clear their arteries:
  - the medial vein's smallest gap is −0.023 mm (was −0.06), with 0.04 % of its vertices inside;
  - the lateral vein's is +0.04 mm.
- **Overlaps at the junctions** changed, at the elbow (z 1019–1046) and at the axilla (z 1226–1237), where the
  thinner veins meet the others. For example, the medial vein's share inside the basilic vein fell from 8.68 % to
  2.91 %. The full list is in `manifest.json` (`overlaps`).
- **The radial and ulnar veins** moved by rounding only (volumes in the fourth decimal). The brachial vein is one
  of the veins they join, and its tube is thinner.
- **`centrelines.json`** keeps its schema and keys. The two brachial veins' stations changed. **The arm volume
  must be rebuilt on it after F0**: `cargo run -p arm_volume -- --check` will differ. This lane does not touch
  `crates/arm_volume`.

## 2. The tube law

### 2.1 What is measured (helper search; read depth as found)

| Quantity | Value | Subjects | Source (read) |
|---|---|---|---|
| Brachial vein area against cuff pressure, 10–58 mmHg | Fig. 2A CON 5.69 → 10.32 mm²; Fig. 3A Rest 5.65 → 7.36 mm² (read off, table below) | 8 men 21.4 ± 1.1 y semi-recumbent; 13 adults (3 M 10 F) 21.5 ± 0.5 y supine; B-mode 5–6 cm above the elbow, cuff deflated at 1 mmHg/s; means ± SE | `oue2017` (full, CC BY 4.0) |
| Cuff pressure as intravenous pressure | intravenous = −0.3 + 0.95 × cuff (r 0.99) | 11 | `halliwill1999` (abstract) |
| Superficial veins, supine, arm on table → hanging off it (+23 ± 2 mmHg column above the elbow) | basilic 16.9 → 21.5 mm² (+27.2 %); cephalic 5.5 → 7.8 mm² (+41.8 %); spreads only in supplementary tables | 30 (13 M 17 F), 39 ± 9 y, above the elbow | `cappelletti2022` (full; posture confirmed this round: supine, shoulder on the table) |
| Brachial vein diameter, 60 → about 140 mmHg (chamber) | +14 ± 5 % | 8, seated | `kolegard2009` (abstract) |
| Brachial vein diameter, 30 → 180 mmHg | +23 % | 8 | `kolegard2011` (abstract) |
| Forearm vein compressed by the probe | compression pressure = venous pressure: r 0.95 (healthy); bias −0.1 ± 3.5 cmH₂O against CVP (50 ICU patients) | — | `thalhammer2007` (abstract) |
| Antecubital venous pressure, arm at heart level | 11.3 ± 1.9 mmHg supine; 4.55 ± 1.3 at 70° head-up tilt | 6 | `shoemaker1999` (abstract) |
| Shapiro's law, `P/K = α^{n₁} − α^{−3/2}` | form and exponent −3/2 | — | `lotti2024`, `toro2022` (full; conventions, not vein measurements) |
| A law through collapse fitted to living human leg veins; one fitted to dog jugulars | parameters not obtained | — | `bassez2001`, `drzewiecki1997` (abstract; data requests) |
| A deep arm vein's area during contraction | **not found** | — | — |

**Read off `oue2017` (mm²; `reference/measurements/k_oue2017_brachial_vein_pressure_area.csv`).**
- **How.** The axes are calibrated on their tick marks. Each marker's centre is taken from its edge, 3–4 px to the
  side of its error bar.
- **Resolution.** One pixel is 0.11 mm², against an SE of about 1 mm².
- **Reproducible.** `--check` reproduces the CSV from the figures, whose sha256 sums are pinned.

| mmHg | 10 | 14 | 18 | 22 | 26 | 30 | 34 | 38 | 42 | 46 | 50 | 54 | 58 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CON (8) | 5.69 | 6.71 | 7.50 | 8.40 | 8.97 | 9.31 | 9.65 | 9.76 | 9.87 | 10.10 | 10.21 | 10.32 | 10.32 |
| Rest (13) | 5.65 | 6.00 | 6.34 | 6.57 | 6.79 | 6.91 | 7.02 | 7.14 | 7.14 | 7.25 | 7.25 | 7.36 | 7.36 |
| Pooled (21) | 5.67 | 6.27 | 6.78 | 7.27 | 7.62 | 7.82 | 8.02 | 8.14 | 8.18 | 8.34 | 8.38 | 8.49 | 8.49 |

### 2.2 The law

```text
p ≥ 0:  A(p) = A₀ + ΔA tanh(p / p_c) + c_s p        A₀ 3.6092 mm², ΔA 4.5331 mm², p_c 21.552 mmHg, c_s 0.00677 mm²/mmHg
p < 0:  A(p) = A(0) (1 − p / K_p)^{−2/3}             K_p = 3.5 cmH₂O / (0.1^{−3/2} − 1) = 0.0841 mmHg
used as A(p) / A(p_ref), p_ref = 11.3 mmHg (resting supine venous pressure, shoemaker1999)
```

- **Why this form.** Shapiro's power law `p ∝ α^{n₁}` was fitted first, with A₀ free or fixed at `shima1992`'s
  lumen. It does not follow the curve: rms 0.3–0.5 mm², exponent 2.7–3.8. Its A₀ is not identifiable from cuff
  data that start at 10 mmHg.
- **What the data show.** The measured compliance stays at about 0.23 mm²/mmHg up to 22 mmHg and then falls to
  0.04. The saturating form follows that knee (rms 0.031). The linear tail is the stiff wall left once it has
  taken up the load.
- **Collapse.** Below zero the vein buckles. K_p is set so that the lumen is at 10 % of its zero-pressure area
  3.5 cmH₂O below zero, the one-SD agreement in `thalhammer2007`.
  - "Fully compressed" read as 10 % is a judgement.
  - The value rests on an abstract, so it is on the gap list.
  - It makes a vein give way almost as soon as the outside pressure exceeds the inside, as veins do.
- **Applied to every deep vein** as a ratio to the vein's own reference area (judgement). Only the brachial vein's
  law is measured.

### 2.3 Validation

| Check | Model | Measured | Result |
|---|---|---|---|
| The living brachial vein at the resting supine pressure, 11.3 mmHg: the same site's lumen (independent of the fit) | 2.73 mm (5.87 mm²) | 2.7 ± 0.75 mm (`shima1992`, full, 59 sides, cadaver circumference); 2.82 ± 0.80 pooled | **pass** |
| The same at the upright pressure, 4.55 mmHg | 2.42 mm (corrected, see the note below) | as above | **pass** |
| Arm hanging, supine (+23 mmHg), area rise (transfer to the superficial veins; no deep-vein posture study found) | +36.6 % | basilic +27.2 %, cephalic +41.8 % (`cappelletti2022`, full) | **pass** (between the two) |
| Collapse within 3.5 cmH₂O of zero transmural pressure | by construction | `thalhammer2007` (abstract) | not a validation |
| Diameter 60 → 140 mmHg | +3.3 % (corrected) | +14 ± 5 % (`kolegard2009`, abstract) | **fails** (a lead) |
| Diameter 30 → 180 mmHg | +9.4 % (corrected) | +23 % (`kolegard2011`, abstract) | **fails** (a lead) |

**Correction (book pass, 2026-11-28).** The table first gave 2.43 mm, +3.0 % and +8.9 %. They do not reproduce from the committed law (`biomech::vessel::tube_law`): computed from it, as `crates/biomech_labs/tests/arm_vessels.rs` does for the chapter `book/src/arm/vessels.md`, they are 2.42 mm, +3.3 % and +9.4 %. The verdicts are unchanged (pass; the two high-pressure leads still fail).

- **The high-pressure failures** are against abstracts, in a pressure chamber, outside the fitted range (10–58 mmHg).
  The law's tail is the linear compliance of 46–58 mmHg. The full curves are a data request.
- **Do they matter?** Arm venous pressures stay below about 50 mmHg (hanging arm 27.6 mmHg at the elbow, 42 at the
  wrist, section 3). So the failure is outside the range the arm uses.
- **Tests.** `biomech::vessel::tube_law::tests`: the fit (rms < 0.035 mm², every point within 0.1), continuity,
  monotonicity, the inverse, the collapse, and the two validations. `channel::tests`: posture fills and outside
  pressure empties, and the push-back. 21 vessel tests pass.

## 3. Veins as compressible channels in the arm

### 3.1 What was built

- **`biomech::vessel::channel`.** `VenousPressure` gives the pressure at heart level, supine 11.3 or upright
  4.55 mmHg (`shoemaker1999`, abstract). The blood column adds 0.77 mmHg/cm. `Channel` holds the stations, and
  `ChannelState` the areas, volume and transmural pressures.
  - `holding_pressure` gives the pressure a squeezed vein pushes back with. It is the two-way coupling's load:
    always the venous pressure plus less than 5 mmHg.
  - `hanging_elbow_depth` is 0.299 m below the heart (`cappelletti2022`'s 23 mmHg column, derived).
- **`biomech_arm::veins`.** It holds the six venae comitantes from `centrelines.json` in the world frame: the
  brachial pair at 2.82 mm, radial 1.30 mm (`leclerc2026`), and the ulnar pair. Heart level is taken at the
  humeral head's centre, as `cappelletti2022` takes the shoulder (judgement).
  - `VeinBinding::new(veins, arm)` ties each station, in the atlas pose, to one of three readings, in this order:
    1. inside a body's lattice cube that is at least half tissue;
    2. against the surface points of any body within the vein's radius + 0.5 mm sheath + 2 mm (judgement);
    3. free, reading the interstitial 0 mmHg (`wiig1983`, abstract).
  - `read` and `states` take a solved state's stress (recorded with its lattice). The stations move with the
    tissue they read.
- **Toggle.** `veins=channels|off`, with **`off` the default**. `tests/common/solver.rs` reads it (`veins()`), and
  the solver's path parser ignores the key. A run is the same with or without it: the coupling only reads.
- **Measurement.** `tests/veins.rs` (ignored): static states of the tissue elbow (as `tests/tissue_stress.rs`),
  printing every vein's volume, its narrowed stations, and the outside, transmural and wall contact pressures.

### 3.2 Measured (atlas surfaces, 8 mm lattice, elbow at 12°, upright)

Of the 266 stations, 68 lie inside a body, 59 against a body's wall and 139 free. The forearm veins lie mostly
below the bodies the elbow model has (only brachioradialis, pronator teres and ECRL reach the forearm).

Free of tissue (interstitial pressure only), the hanging arm fills the veins:
- the brachial pair to 1.14 and 1.16 of their supine volume (transmural 11–27 mmHg);
- the forearm pairs to 1.35–1.37 (27–43 mmHg).

With the tissue read:

| Vein | Flexors 0.02: outside pressure (mmHg), volume ratio | Flexors 0.30 |
|---|---|---|
| brachial, medial | −226 to +141 (mean −41); 1.13, 15 % of stations under half area | −563 to +391 (mean −102); 1.19, 17 % |
| brachial, lateral | −2,304 to +90 (mean −204); 1.41, 9 % | −7,890 to +319 (mean −635); 1.91, 11 % |
| radial, medial | −2,723 to 0 (mean −355); 1.77 | −4,944 to 0 (mean −499); 1.88 |
| radial, lateral | −2,952 to 0 (mean −539); 2.05 | −5,272 to 0 (mean −784); 2.34 |
| ulnar, lateral | −1,056 to 0 (mean −46); 1.46 | −4,353 to 0 (mean −172); 1.69 |
| ulnar, medial | −125 to 0 (mean −5); 1.37 | −127 to 0 (mean −5); 1.37 |

The solver's normal contact pressure at the wall stations was printed beside it for comparison. It is zero for
every vein but the medial radial vein. There it is a mean of 537 mmHg at rest and 779 mmHg at 0.30, with peaks of
10,194 and 14,791 mmHg (1.4 and 2.0 MPa), where a body presses on bone next to the vein. Neither reading is a
living arm's pressure on its veins.

The runs were made with `veins=channels` as the default of that build, at `tests/veins.rs`'s
`VEIN_ACTIVATIONS=0.02,0.3`. The first run (without the contact column) gave the same numbers and was stopped
during its 0.6 state. Rest took 517 s and 0.30 took 1,614 s.

**Why this fails.**
- **What the measurements give.** At rest a muscle's interstitial pressure is a few mmHg (R18b 3.3: skin 0 to
  −3 mmHg). The biceps' intramuscular pressure is 30–42 mmHg at 10–20 % MVC (`vedsted2006`, abstract). So a vein
  is squeezed by tens of mmHg in contraction, not by hundreds of mmHg of suction at rest.
- **What the solver gives.** Its recovered pressure next to the veins reaches hundreds to thousands of mmHg of
  tension at rest. It is the near-incompressible penalty pressure of the 8 mm lattice:
  - where tendons and aponeuroses pull (the radial veins run under the tendons of brachioradialis and pronator
    teres);
  - in cubes cut by the surface (the checkerboard `tests/tissue_stress.rs` measures).
- **Why it gives that.** At a free surface it is not the normal pressure on a channel's wall. Stations "inside" a
  body are there only because the atlas draws muscle over the vessels; the volume path carves those out.
- **What follows.** The veins read from it distend by up to 2.3 times, which no posture or contraction produces.
  The coupling is not validated, so it stays off. Anatomy that is not yet validated is staged, not dropped: the law
  and the channel are in the default build, and their tests run.

## 4. Design for after F0: the channel in the volume, and a two-way coupling

The veins can only feel the right pressure once their channel exists in the tissue model. These are the changes
for the volume and the solver, in order. None is made here.

1. **Volume (`crates/arm_volume`, after F0).**
   - Label the deep veins' tubes, radius plus sheath from `centrelines.json`, as their own label, `vein_channel`,
     split from `neurovascular_bundles`. This is what tissue round 18's displacement rule already carves.
   - Write each channel's wall faces into `tissue-volume.json`: the faces of muscle bodies that border a channel
     voxel, each with its vein and station (nearest centreline point).
   - Rebuild the volume on the round-3 `centrelines.json` (the brachial pair is thinner, so the displaced muscle
     shrinks).
2. **One-way read on the volume path (biomech_arm only).**
   - Read each station's outside pressure as the mean normal traction on its wall faces. That is the contact
     pressure where the walls touch, which is how a closed channel is felt.
   - Read it from the bodies' own wall, not from the mean stress of the cubes near it.
   - Validate:
     - against the resting interstitial pressure (0 ± a few mmHg);
     - against the intramuscular pressure rising with activation (`vedsted2006`, `sejersted1984`), for the
       brachial pair under biceps and brachialis;
     - qualitatively, against flow stopping in contracting muscle (`sadamoto1983`).
   - Then make `veins=channels` the default.
3. **Two-way (a small solver hook, for the solver lane).**
   - Each channel's wall faces enclose a cavity whose area per station the solver can sum from the faces.
   - The cavity carries the pressure `holding_pressure(law, p_venous, A/A_ref)` as a follower load, with energy
     `−∫ p dV`. That is at most the venous pressure plus a few mmHg, which makes the channel a soft, nearly
     constant-pressure inclusion, not a void.
   - The hook would be one more load term beside gravity in the coupled system's assembly. It would sit in
     `crates/biomech/src/tissue/coupled.rs`, which P20 owns. It is not added here.
   - The load is small (a few kPa against tens of kPa of contraction), so it waits until the one-way read is
     validated.
4. **Arteries.** No change. Pressurised at 93 mmHg mean, they stay open under these tissue pressures (R18b 4.3);
   the rod plan of vessels round 2 stands.

## 5. Checks

Merged with `feature/accurate-arm-baseline` at `248d9ec8` before the checks. There were no conflicts.

- **`python3 -I tools/meshes/repair_bp3d_vessels.py --check`**: all 20 files match. Run twice, before and after
  the merge (about 110 s each).
- **`python3 -I tools/research/vessels3/oue2017_tube_law.py --check`**: the CSV matches.
- **`cargo test -p biomech --lib vessel`**: 21 of 21 pass. **`-p biomech_arm --lib veins`**: 3 of 3 pass.
- **`tests/veins.rs`** (ignored measurement): run twice, numbers in section 3.2.
- **Workspace tests** (release, after the merge): 1,370 passed and **33 failed**. The brief expected about 28.
  The failures by binary are:
  - `arm_part` 9 (the chapters' worked examples);
  - `joints` 6 (the real elbow and joint levers);
  - `arm_catchup` 5 (wrist strength and fibre lengths);
  - `atlas_forearm` 4;
  - `hand_h2` 3;
  - `nerves` 3 (nerves round 1's three recorded failures);
  - `arm`, `atlas_shoulder` and `interfaces_remesh` 1 each.

  None of these binaries reads a vessel file or calls `biomech::vessel` or `biomech_arm::veins`. The only test
  helper this round changed is `tests/common/solver.rs`, which now ignores the `veins` key; no failing test names
  that key. The five more than expected come from the lanes merged since the brief's count: `248d9ec8` brought in
  the hand stage H2 and R25a.
- **After a second merge** (`69e8ce15`, nerves round 2): the `nerves` binary passes 13 of 13 and the
  `biomech_arm` library 61 of 61, so 30 of the 33 failures are expected to remain. The full workspace was not
  re-run.
- **`cargo clippy --workspace --all-targets`**: no warnings. One type-complexity warning in `veins.rs` was fixed.
- **`cargo fmt`**: the new files are formatted. `crates/biomech_arm/src/lib.rs` has a module-order difference
  from the base (`druj_laxity`), not this lane's.
- **`arm_builder --check`**: passes.
- **`python3 tools/book/sources.py check`**: 2,093 sources ok (after the merge).
- **`./book/build.sh`**: built.
- **`node tools/labcheck/labcheck.mjs`**: 109 laboratories, 0 failed.
- **Not run:**
  - `arm_volume -- --check`: it will differ by design until the volume is rebuilt on the new `centrelines.json`
    (F0's crate);
  - `arm_builder --volume --check`: the volume is not touched;
  - `proofs/check.sh`: no proofs touched.

## 6. Book sentences

No chapter describes the veins yet. Items for R18b's proposed section "Veins and collapse" are in
`book-pass-numbers.md`, "From vessels round 3".

## 7. Questions

None that need the owner. The lead decides two things:
- whether the K_p from an abstract is acceptable until `bassez2001` or `drzewiecki1997` is obtained;
- the order of section 4's volume work after F0.

## Sources

New this round, in `reference/sources/vessels.toml`:

| Id | Read | Licence | Used for |
|---|---|---|---|
| `oue2017` | full | CC BY 4.0 | the distension branch (input; figures read off) |
| `halliwill1999` | abstract | publisher | cuff pressure as venous pressure (the basis of `oue2017`) |
| `thalhammer2007` | abstract | publisher | the collapse stiffness K_p (abstract-only input; gap list) |
| `lotti2024` | full | CC BY-NC-ND 4.0 | Shapiro's form, exponent −3/2 |
| `toro2022` | full | CC BY 4.0 | the venous exponent convention |
| `kolegard2009` | abstract | publisher | high-pressure distension (a lead; fails) |
| `bassez2001` | abstract | publisher | a measured human law through collapse (data request) |
| `drzewiecki1997` | abstract | publisher | a fitted law through collapse (data request) |

Re-read or updated:
- `shima1992`: Tables 1 and 4 from the page images;
- `decastrosantos2019`: the full patient metadata.

Also used: `cappelletti2022` (posture confirmed), `shoemaker1999`, `wiig1983`, `kadiwar2021`, `leclerc2026`,
`vedsted2006`, `sejersted1984`, `sadamoto1983`.

**Subject record.** `reference/measurements/subjects/vessels-round3.toml` (`oue2017`).

**Register.** `models/arm/register/code.toml`:
- the brachial vein's calibre;
- the law's distension and collapse;
- the reference and upright pressures;
- the binding's reach, inside rule and interstitial pressure.

`gaps.toml` rank 22: the tube law and venous pressures.

**Data requests** (`data-requests.md`, listed, not sent):
- `bassez2001` (high);
- `drzewiecki1997`, Shapiro 1977 and Wesly 1975;
- `thalhammer2007` and `shoemaker1999` in full;
- `kolegard2009` and `kolegard2011` in full;
- the Oue group's numbers;
- a new ultrasound study of the deep arm veins during contraction and through collapse;
- `halliwill1999` (added to its existing row).

**Gap list (abstract-only inputs).** `thalhammer2007` (K_p) and `shoemaker1999` (11.3 and 4.55 mmHg).
