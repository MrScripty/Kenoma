# Joint round 11: the radius's distal restraints, the forearm's spacing on CT, and like-for-like rigs

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a522a5ff6d57191c7`. The base was `feature/accurate-arm-baseline` at `787ed9e4` (joint round 10 merged). It follows `joint-round10.md` (the source), `joint-round9.md`, `r21d-radial-share.md`, `r18d-wrist-druj.md` and `r14l-elbow-ligaments.md`.

**Labels.**
- **Measured** numbers come from this round's runs. The logs are in this worktree's `tmp/runs/` and are not committed.
- **Computed here** marks `tools/research/jr11/` (printed results in `tools/research/jr11/out/`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

One helper agent did the literature research (sections 1, 4 and 5). Its new sources are in the table at the end. Every round 3 run used `RADIAL_PLAY=r17`, the seated default; every run had the notch at its fitted width.

## Summary

1. **The radius's distal restraints are built** as a new option, `ForearmPaths::restraints`, and a candidate default, `ForearmPaths::RESTRAINED` (= `MEASURED` + restraints; `FOREARM_PATHS=restrained` or `+restraints`).
   - Tension-only rods at `noda2009`'s attachment centres for the three fibres that run the other way from the central band: the proximal oblique cord, the dorsal oblique accessory cord and the distal oblique bundle.
   - An annular capture: a rod on the rotation axis that resists the radial head being pulled out of its ring towards the hand.
   - Stiffnesses come from `carrillo2020` (full) and `pfaeffle1996`, weighted by each structure's prevalence. The annular capture is derived, because no adult test exists. Section 1.
   - With every option off, nothing changes. With `MEASURED`, nothing changes either: the restraints are a separate switch.
2. **Solitro's rig potted the radius and the ulna as one unit** (`solitro2021`, full, re-read by the helper). Like for like, the radius's axial slide is held in every Solitro rig (rounds 3, 4 and 5; `FOREARM_POTTED=free` gives the old reading). With the paths on, Solitro then reads the same as the default: intact 1.79 N·m/°, anterior band cut 0.99 (both pass). The collapse in joint round 10 came from a rig the model had mounted unlike the specimens.
3. **The restraints on their own, with the slide left free**, raise Solitro's intact slope from 0.79 to 1.03 (band 1.01–2.03, pass). The cut slope rises from 0.11 to 0.65 (0.94–1.58, FAIL). They move Roth's rig with the slides free into its band (secant 1.38; the default reads 1.50, FAIL).
4. **The MULTIS CT does not support re-placing the atlas forearm** (section 2). Across the central band (29–64 % of the ulna), the three donors' interosseous gaps are 0.87, 1.20 and 1.47 times the atlas's at the matching rotation. Their centroid spacing brackets the atlas's. Like the atlas, the donors are 4.5–11 mm apart over 50–64 %. The "15–16 mm implied" in joint round 10 came from a derivation (`jang2021`'s margin lengths at `skahen1997`'s 21°) that the CT does not bear out.
   - A new lead from the Andreassen 2026 CT: the atlas's ulnar variance is +4.3 mm (the ulna's head reaches past the radius), against −0.9 mm (−0.5 to −1.5) in three healthy wrists. That is the bones' lengths, not their placement.
5. **The seat in supination stays at neutral** (section 4). Both studies agree that the radius rides towards the elbow in pronation. They disagree about full supination.
6. **Each rig's starting state is set from its own methods where they say** (section 5). Kahmann and Solitro potted both bones, so their slide is held. Roth fixed the forearm, which the model already did. Markolf and Shepard set varus with a 2 mm gap, which the model already did. Smithson does not say, so the rig is left at the unloaded rest.
7. **Not made the default.** With `RESTRAINED`, three like-for-like tests still fail and one fails that did not before (section 3.4):
   - **T4h:** 73.3 % against 44.8–70.8. The default fails worse, at 30.0 %.
   - **Markolf, free alignment:** 73.0 % against 88–93. Printed only; the default reads 51.1 %.
   - **Markolf, neutral:** 77.6 % against 75 ± 2. Printed only.
   - **New failure, Biewener's 40 N head travel:** anterior 1.24 mm against 1.5 ± 0.15. This is a build check of R16's ring spring. The restraint rods now share that load, so the ring spring double-counts them if Biewener's stripped specimens kept these fibres.

## 1. The radius's distal restraints (task item 1)

### 1.1 What the research says

| Structure | Fibre sense | Footprints (% of bone length from distal) | Stiffness | Prevalence | Source (read) |
|---|---|---|---|---|---|
| Central band | radius proximal → ulna distal: resists **proximal** radius travel; **slackens** when the radius goes distal (IOM force 51 % → 0 % over 6 mm of radial shortening) | radius 53–64, ulna 29–44 | 43.5 ± 18.6 N/mm (n 5) | constant | `noda2009` (abstract), `carrillo2020` (full), `shepard2001jbjs` (abstract) |
| Proximal oblique cord (Weitbrecht's) | ulna proximal → radius distal: resists **distal** travel; tautens under distal traction of the radius (by hand) | ulna 80, radius 79 | **no test**; 34 mm long, 9 / 7 / 4 mm wide | 52.6 % (`tubbs2007`); 0 of 5 (`carrillo2020`) | `noda2009`, `tubbs2007` (abstracts) |
| Dorsal oblique accessory cord | as the cord; −18.7 ± 3.8° to the radius | ulna 64, radius 62 (61.3 ± 5.2 / 63.1 ± 2.7) | 77.2 ± 48.9 N/mm (n 4; 30–154) | 4 of 5 | `carrillo2020` (full), `noda2009` |
| Distal oblique bundle | as the cord; −22.9 to −32.8° | ulna 15, radius 10 | 23.6 N/mm (n 1) | 4/10 (`kitamura2011`), 21/46 (`seu2025`), 1/5 (`carrillo2020`) | as named |
| Posterior "ascending" fibres generally | limit distal translation (sectioning in 30 formalin forearms, no forces) | – | – | – | `poitevin2008` (conference abstract) |
| Annular ligament | holds the head in its ring | ring 279° (`traverso2026`), height 9.5 mm (`barnes2018`) | **no adult test**. A 3-year-old's whole elbow let the ligament slip at 20–31 N after 2.6–4.6 mm, about 6 N/mm secant | – | `meadows2024` (full, 2 elbows of one donor) |
| TFCC in axial tension | – | – | **no test** (moduli 5–9 MPa in `yamazaki2020tfcc`) | – | R18d |

**Whole-forearm distal stiffness:** none was found.
- `kam2010` (abstract; 8 fresh-frozen arms) cycled 13 N of distraction to 130 N of compression. The intact radio-ulnar travel was 0.7 ± 0.8 mm, but the distraction side is not reported apart.

### 1.2 What was built

**Code.**
- `crates/biomech_arm/src/forearm_paths.rs`: `ForearmPaths::restraints`, `RESTRAINTS`, `ANNULAR_CAPTURE_STIFFNESS`, `ForearmPaths::RESTRAINED`.
- `crates/biomech_arm/src/real_elbow.rs`: `forearm_elements` builds the rods. `RealElbow::restraints` and `ElbowState::restraints` expose them.
- The footprints are in `models/arm/elbow-forearm-paths.json` under `restraints`, written by `tools/research/jr11/forearm_restraints.py`.

**Geometry** (computed here; each end is the surface point nearest the other bone's shaft line, jr9's rule):

| Rod | Length (reference pose) | Angle to the forearm axis | Ulnar end above the radial end | Stiffness along the rod (prevalence-weighted) |
|---|---|---|---|---|
| `oblique_cord` | 21.4 mm (`tubbs2007`: 34) | 23.5° | 19.7 mm | 46.2 N/mm (**derived**: 13.1 N/mm per mm width × 6.7 mm × 0.526) |
| `dorsal_oblique_accessory_cord` | 17.2 mm | 22.6° (`carrillo2020` 18.7°) | 15.8 mm | 61.8 N/mm (77.2 × 4/5) |
| `distal_oblique_bundle` | 19.7 mm | 34.7° (22.9–32.8°) | 16.2 mm | 10.1 N/mm (23.6 × 26/61) |
| `annular_capture` | 20 mm, on the rotation axis | 0° | – | 30.7 N/mm (**derived**, below) |

**Rules.**
- **Prevalence weighting (constructed).** Where a structure exists in only some forearms, the default is the population mean: its stiffness times its prevalence (the owner's rule).
- **Toe (from `carrillo2020`).** The rods' toe runs to 1 % strain, because Carrillo's linear region starts at 1–1.3 %.
- **Zero-load length (constructed).** Each oblique rod is just taut where it is longest over ±60° of rotation, with the radius at its seat.
  - On the atlas lines, these rods change length 6–15 % over that arc. `shiode2024` measured 3–5 % in vivo.
  - With the rods taut at neutral, pronation stretched them and pulled the radius 0.84 mm towards the elbow at rest. T4k then read 82.2 % (FAIL).
  - They are restraints against distal travel, not rotation stops.
- **The annular capture (derived).** It has no rotation effect, because both its ends lie on the axis.
  - It uses a ring of hoop stiffness EA pressed out by a head tapering at α: k = 2π EA tan²α / r × (279/360).
  - Inputs: E = 55 MPa (the middle of R16's derived 34–77 MPa); A = 9.5 mm × 1 mm, where the thickness is **assumed** (the quadrate ligament's 1 mm, `tubbs2006`); r = 11 mm; α = 20°, **assumed** (the head's bevel into the neck).
  - Result: 30.7 N/mm, with a 0.5 mm toe (constructed). The child's 6 N/mm is a lower bound.
- **The radio-ulnar spring (11.75 N/mm) is kept two-sided.** Its compression side is `shepard2001jor`'s cut-membrane datum. Its tension side stands for the TFCC and the DRUJ ligaments in tension, for which no data exist.
- Restraints need the slide (`SeatNeedsSlide`).

**Subject metadata** (for later personalisation):
- `carrillo2020`: 5 fresh-frozen, 3 M 2 F, 65 ± 10 y (50–76), Caucasian; the pull ran along the fibres after 25 cycles to 1 % strain, at 30 mm/min.
- `pfaeffle1996`: 18 fresh-frozen, 45–70 y, both sexes.
- `tubbs2007`: cadaver sides, the count not in the abstract.
- `noda2009`: 30 embalmed forearms of 15 cadavers.
- `kitamura2011`: 10 fresh-frozen.
- `seu2025`: 46 embalmed Korean.
- `meadows2024`: one 3-year-old male, 2 elbows.

**Rods through rotation** (90° flexion, radius at its seat; `membrane_length_through_rotation_against_shiode`, measured): from 60° supination to 60° pronation the cord goes 21.5 → 24.7 mm, the accessory cord 17.6 → 20.2 mm and the bundle 20.1 → 21.4 mm. All are slack until 60° pronation.

## 2. The forearm's spacing on CT (task item 2)

`ct_forearm.py` (computed here) reads MULTIS in vitro CT for donors 005–007 (`multis-simtk`, CC BY 4.0; unloaded cadaver arms on the table, rotation as scanned).
- **Data.** Every 6th axial slice over the forearm (3.6 mm apart) was fetched into the main checkout's git-ignored `local/research-data/multis-ct-jr11/`.
- **Segmentation.** Bone is thresholded at 300 HU. The scanner's two fixture rods are found by chaining constant-area blobs.
- **Tracking.** The ulna is followed from jr6's elbow labels.
- **Gap.** The least outline-to-outline gap is taken square to the ulna's shaft axis, at % of the ulna's length from distal.

`ct_atlas_compare.py` measures the atlas the same way at each rotation. It matches each donor by a rotation proxy: the turn of the ulna-to-radius direction from 20 % to 70 %. The proxy's size is used but not its sign, because the donors' side and the scanner's handedness are not recorded. Donor 005's wide distal gaps fit supination, not pronation.

**Donors.**

| Donor | Ulna length | Proxy turn | Matched atlas rotation | Band gap, donor / atlas, mean (range) |
|---|---|---|---|---|
| 005 | 245.7 mm | 34.9° | −60° | 1.20 (1.05–1.51) |
| 006 | 245.0 mm | 10.4° | −15° | 1.47 (1.24–1.78) |
| 007 | 235.4 mm | 8.7° | −15° | 0.87 (0.75–0.96) |
| Atlas | 254.7 mm | – | – | – |

**Least gap by level, mm** (donor beside the matched atlas pose):

| Level (% of the ulna from distal) | 30 | 40 | 50 | 60 | 70 |
|---|---|---|---|---|---|
| 005 / atlas −60° | 16.5 / 14.7 | 12.1 / 11.5 | 7.8 / 7.1 | 7.4 / 4.9 | 7.3 / 7.0 |
| 006 / atlas −15° | 18.1 / 13.4 | 15.5 / 11.7 | 11.4 / 7.8 | 10.7 / 6.0 | 8.5 / 7.6 |
| 007 / atlas −15° | 12.8 / 13.4 | 10.5 / 11.7 | 6.4 / 7.8 | 4.5 / 6.0 | 7.1 / 7.6 |

**Centroid spacing** at 40 % / 60 %:

| Source | 40 % | 60 % |
|---|---|---|
| 005 | 27.6 | 23.0 mm |
| 006 | 35.9 | 29.8 mm |
| 007 | 25.0 | 21.0 mm |
| Atlas | 26.7–27.3 | 23.2–25.3 mm |

**Reading (judgement).**
- The atlas's spacing at the band lies inside the three donors'. Their mean, normalised to bone length, is about 1.24 times the atlas's, with a spread (0.94–1.53) that includes 1.
- Every donor, like the atlas, narrows to 4.5–11 mm over 50–64 %. The atlas is not abnormally narrow. Re-placing the bones is **not supported**, so it was not done.
- Distally (5–15 %), the atlas reads narrower than the donors. This is the start of the levels: the ulnar styloid is under the 15 mm² blob filter on CT, so the donors' 0 % is the ulnar dome. It is not a spacing difference.
- The membrane rods' 21° stands on `skahen1997` alone. The "narrow atlas" explanation of the 6–9° lines is withdrawn.

**Peak distance from the literature.** `schnapp2019` (abstract; 9 fresh cadavers): 15.6 mm in supination, 12.5 mm in pronation, at 52–58 % of the ulna. The end it is measured from is not stated. The donors' peaks are 12.8–18.6 mm, nearer 20–30 % from distal.

**The distal relation** (`druj_relation.py`, computed here):

| Source | Ulnar variance (ulnar dome against the radius's notch rim, + ulna distal) | DRUJ least bone gap | Gap at 10 / 20 / 30 mm proximal |
|---|---|---|---|
| Andreassen 2026, participant 1 (F 39) | −0.51 mm | 0.28 mm | 0.4 / 8.5 / – mm |
| Andreassen 2026, participant 2 (M 38) | −0.71 mm | 0.12 mm | 0.3 / 7.5 / 10.8 mm |
| Andreassen 2026, participant 3 (F 29) | −1.46 mm | 0.25 mm | 0.3 / 6.6 / 11.0 mm |
| Atlas (seated) | **+4.26 mm** | 1.26 mm | 1.3 / 5.5 / 9.7 mm |

The atlas's ulna reaches about 5 mm further past its radius than in these wrists.
- That is bone length: the radius is seated on the capitellum at the elbow, so moving it would unseat the head.
- It bears on the wrist split (ulnar share +9.4 points per mm of ulnar lengthening, R18d), but the model's split is prescribed, not geometric.
- The definition of ulnar variance is constructed, so treat this as a **lead**.

**The MULTIS radiocapitellar gap lead** (joint round 10, recorded as asked): the cadavers' radiocapitellar bone gap is 1.1–2.7 mm larger than their ulnotrochlear gap. That agrees with the Markolf-family rigs, where a varus-aligned forearm hangs with the head 1–2 mm off the capitellum (section 5). It is the cadaver's starting state, not the in-vivo seat.

## 3. Re-runs (task item 5)

### 3.1 Round 9 suite (hand-loaded and potted rigs)

| Test | Default | `MEASURED` | `RESTRAINED` |
|---|---|---|---|
| T4k 60° pron., 1,000 N (39.0–75.4) | 44.6 % pass | 50.2 % pass | **50.2 % pass** (the test now judges it too) |
| T4h mean (44.8–70.8); T6h; T2h | 30.0 % FAIL; 5; pass | 73.4 % FAIL; 7; pass | **73.3 % FAIL**; 7; pass |
| Markolf varus / neutral / free (7–27 / 73–77 / 88–93) | 0.0 / 6.2 / 51.1 % | 22.9 / 77.6 / 73.0 % | 22.9 / 77.6 / 73.0 % |
| Shepard intact / cut (89 / 25 N) | – | 95 / 33 N | (slide and membrane only, as before) |
| Seat at rest, 60° pron. (radius on its slide) | – | −0.014 mm | −0.013 mm |

The hand-loaded rigs compress the forearm, so the distal restraints stay slack and the readings equal `MEASURED`.

### 3.2 Round 3 (ulna-loaded rigs, T1, T4, T6 and the valgus rigs)

| Test | Default | `MEASURED`, slide free in Solitro | `MEASURED`, Solitro potted | `RESTRAINED`, slide free | `RESTRAINED`, Solitro potted |
|---|---|---|---|---|---|
| Solitro intact slope (1.01–2.03) | 1.79 pass | 0.79 FAIL | **1.79 pass** | 1.03 pass | **1.79 pass** |
| Solitro anterior band cut (0.94–1.58) | 0.99 pass | 0.11 FAIL | **0.99 pass** | 0.65 FAIL | **0.99 pass** |
| Roth intact, slides free: secant (1.25–1.42), torque at 5° | 1.50 FAIL, 7.50 N·m | 1.32 pass, 6.60 | same | 1.38 pass, 6.91 | same |
| Roth AB released, slides free: secant (0.38–0.66) | 0.58 pass | 0.64 pass | same | 0.65 pass | same |
| T1 at 11.9°, 100 N (≤ 20°) | 6.9° pass | 19.6° pass | same | 18.3° pass | same |
| T1 at 90°, 100 N | 23.6° FAIL | 28.1° FAIL | same | FAIL | same |
| T4 mean (statics 30.5–55.6) | 36.5 % pass | 13.5 % FAIL | same | 21.8 % FAIL | same |
| Biewener 40 N anterior / lateral / posterior (1.5 / 0.7 / 1.6 ± 0.15) | 1.50 / 0.69 / 1.50 pass | 1.42 / 0.65 / 1.50 pass | same | **1.24 FAIL** / 0.65 / 1.50 | same |

- The pb_wrap and "capsule + LCL off" Solitro variants fail on the default as before (no balance, 0.05 N·m/°), and they read the same under every forearm variant once potted.
- T4 and T6 load the ulna. Once the radius slides they no longer describe a forearm (round 9's reading). Their like-for-like copies are in T4h.

### 3.3 Rounds 4, 5 and 8

| Suite (verdicts pass / FAIL) | Default | `MEASURED`, slide free | `MEASURED`, potted | `RESTRAINED`, slide free | `RESTRAINED`, potted |
|---|---|---|---|---|---|
| Round 4 (T3, T5m, Solitro open chain) | 15 / 16 | 12 / 17 | 14 / 16 | 15 / 17 | 15 / 16 |
| Round 5 (Solitro closed chain) | 5 / 14 | 2 / 14 | 5 / 14 | 5 / 14 | 5 / 14 |
| Round 8 (structural) | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 |

- With the restraints and the potting, round 4 differs from the default only in T5m's head travel: one Kim and Baeyens verdict swaps.
- Round 5 reads the same as the default.

**Time** (release, 4 threads, a loaded machine): round 3 suite 1.40 s default, 1.15 s restrained; round 9 1.84 s with six variants.

### 3.4 What fails with `RESTRAINED`, exactly

1. **T4h** 73.3 % against 44.8–70.8 (the default 30.0 %).
   - Its 12 cells run 58–94 %. The highest is at full extension in neutral rotation (93.5 %), and the share falls with flexion, which Smithson did not find.
   - Smithson's methods do not say how the forearm was held.
   - Joint round 10 found that a head starting 1–2 mm low would pass T4h but fail T4k and Markolf. That is a rig choice not supported by Smithson's methods, so it was not made.
2. **Markolf's free alignment** 73.0 % against 88–93 %, and **neutral** 77.6 % against 75 ± 2. Both are printed only.
3. **Biewener's anterior head travel** 1.24 mm against 1.5 ± 0.15 (new).
   - The test checks the build of R16's ring spring, which was derived from Biewener's secants. The added rods carry part of that load.
   - Whether Biewener's specimens, "stripped to the proximal radio-ulnar joint", kept the oblique cord is not stated.
4. **The ulna-loaded T4 and T6** fail, as they did in round 10. They are not like for like.

## 4. The seat in supination (task item 3)

Kept at neutral. The studies:

| Study | Subjects | Method | Elbow | Reference | Pronation | Supination |
|---|---|---|---|---|---|---|
| `fu2009` (full; PMC2730984) | 5 healthy, in vivo | CT models plus two orthogonal fluoroscopes | 0, 45, 90° | the radius in the neutral CT | +0.82 ± 0.59 mm at mid-pronation (0°); +0.65 ± 0.80 (45°); +0.97 ± 0.35 (90°) | −1.10 ± 0.35 mm at mid-supination; −0.24 ± 0.34 at full: **distal of neutral** |
| `shiode2024` (full, CC BY) | 20 limbs of 10 healthy men, 36.9 y | biplane fluoroscopy, active rotation | about 90° | the rotation axis, origin at the radial head's centre | most proximal at full pronation | most distal at 56–62 % of the arc from pronation; full supination 0.85–0.99 mm proximal of that point, so **near or proximal of neutral** |
| Ulnar variance (`jung2001`, 120 volunteers; `tomaino2000`; second-hand) | in vivo | radiographs | – | the ulna's head against the radius at the wrist | variance rises (radius proximal) | radius relatively distal; one 3-D CT study of 15 wrists dissents (12 of 15 fell in pronation) |

All agree that the radius is proximal in pronation. Only the sign at full supination differs. The pronation slope (0.021 mm/°) stays; supination stays at 0.

## 5. Each cadaver rig's starting state (task item 4)

| Rig | Mounting, from its methods | Radial head at the start | In the model |
|---|---|---|---|
| `kahmann2023` (T4k) | both bones cut 7 cm distal and potted together, fixed in six freedoms | not stated | slide held from the unloaded rest (as before) |
| `solitro2021` (full; 12 fresh-frozen, 71.8 ± 19.8 y, 11 M 1 F) | cut 15 cm either side of the olecranon; humerus and forearm potted, **radius and ulna as one unit**; capsule and lateral complex removed; forearm stage free in the horizontal plane and about the forearm axis | not stated | **new:** slide held from the unloaded rest (`common::forearm_variant::potted`, rounds 3, 4, 5) |
| `roth2021` | forearm fully supinated and fixed | not stated | slide held, as before |
| `smithson2021` (full) | humerus cut at 15 cm and potted, hand intact, 100 N by MTS; how radius and ulna were held not stated; wrist extended 90° | not described | slide free, unloaded rest (unchanged) |
| `markolf1998`, `markolf2000`, `shepard2001jbjs`/`jor` (abstracts) | load cells in the proximal radius and distal ulna; load through the metacarpals | "varus" means a gap (1.97–2.0 mm; 1.1 mm of travel to contact); "valgus" means contact | varus case set to a 2 mm gap; free case valgus-free (unchanged) |
| `asik2022` (full) | K-wires through metacarpals 2–3 into a circular fixator; a pin in the radius sets rotation | load cell placed "without changing the height of the radius"; capitellar cartilage shaved 1 mm | not modelled |

## 6. Checks

- **New and changed tests.**
  - `forearm_paths` unit test: the restraints read, run from the proximal ulna to the distal radius, and the annular capture is 30.7 N/mm.
  - `real_elbow_round9.rs`: a sixth variant, `restrained (round 11)`, judged in T4k. The Shiode length test prints the restraints.
  - `real_elbow_round3/4/5.rs`: Solitro's radius potted. `forearm_variant.rs`: `restraints`, `restrained`, `potted`.
- **Round 9 suite:** 7 pass and 1 fails (`t4h_hand_loaded…`, on the default's 30.0 %, as before).
- **Workspace** (measure profile, without `kenoma_desktop`): 1,150 passed and 12 failed, the same twelve as joint round 10 (the cleanup's eight; the four shoulder and chapter-table tests). No elbow or forearm test fails except the ignored T4h, on the default.
- **Clippy:** clean (workspace, all targets, `-D warnings`). **`./book/build.sh`:** built. **Labcheck:** 109 laboratories, 0 failed.

## 7. For the owner

1. **The default.** `RESTRAINED` passes T4k, Solitro (potted, like for like), Roth and T1 at 11.9°. It fails T4h by 2.5 points, Markolf's free alignment and Biewener's anterior travel. Make it the default with T4h as a known failure (the default fails T4h worse), or wait for a source for Smithson's forearm mounting?
2. **Biewener's test.** Keep it as a build check of R16's spring with the restraints off, or re-derive the ring spring net of the restraints?
3. **The atlas's ulnar variance** (+4.3 mm against −0.9 mm in Andreassen's three wrists) is a lead for the wrist's load split once the wrist carries force geometrically.
4. **Access needed:** `yamazaki2024` (J Biomech 172:112204; force–strain curves and fibre lengths of the membrane's bands), `christensen1968`'s tables, and any adult annular-ligament pull-through test.

## Sources

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| Registered | `kahmann2023`, `smithson2021`, `markolf1998`, `markolf2000`, `shepard2001jbjs`, `shepard2001jor`, `pfaeffle2005`, `carrillo2020`, `shiode2024`, `multis-simtk`, `andreassen2026data`, `solitro2021`, `roth2021`, `biewener2019`, `asik2022`, `yamazaki2020tfcc` | as registered | – | as registry |
| `noda2009` (registered) | Noda K, Goto A, Murase T, Sugamoto K, Yoshikawa H, Moritomo H (2009). J Hand Surg Am 34:415–422 | 10.1016/j.jhsa.2008.10.025 | closed | abstract |
| `tubbs2007` (registered; check it is this paper) | Tubbs RS et al. (2007). The oblique cord of the forearm in man. Clin Anat 20:411–415 | 10.1002/ca.20346 | closed | abstract |
| `poitevin2008` | Poitevin L (2008). Orthop Procs 90-B(SUPP II):283 | 10.1302/0301-620X.90BSUPP_II.0900283b | closed | abstract |
| `meadows2024` | Meadows M, Vuong B, Storaci H, Tam K, Shea K (2024). J Pediatr Soc North Am 7:100036 | 10.1016/j.jposna.2024.100036; PMC12088284 | CC BY-NC-ND | full |
| `kam2010` | Kam CC et al. (2010). J Hand Surg Am 35:1626–1632 | 10.1016/j.jhsa.2010.07.020 | closed | abstract |
| `pfaeffle1996` | Pfaeffle HJ et al. (1996). Tensile properties of the interosseous membrane of the human forearm. J Orthop Res 14:842–845 | 10.1002/jor.1100140525 | closed | abstract |
| `stabile2004`, `stabile2005` | Stabile KJ et al. J Orthop Res 22:607–612; J Hand Surg Am 30:312–318 | 10.1016/j.orthres.2003.05.002; 10.1016/j.jhsa.2004.11.018 | closed | abstract |
| `kholinne2021` | Kholinne E et al. (2021). J Hand Surg Eur 46:184–187 | 10.1177/1753193420939497 | closed | abstract |
| `yamazaki2024` | Yamazaki T et al. (2024). J Biomech 172:112204 | 10.1016/j.jbiomech.2024.112204 | closed | abstract |
| `bozkurt2005` | Bozkurt M et al. (2005). Am J Sports Med 33:114–118 | 10.1177/0363546504266070 | closed | abstract |
| `tubbs2006` | Tubbs RS et al. (2006). The quadrate ligament. Folia Morphol 65:225–227 | – | closed | abstract |
| `kitamura2011` | Kitamura T et al. (2011). J Hand Surg Am 36:1626–1630 | 10.1016/j.jhsa.2011.07.016 | closed | abstract |
| `seu2025` | Seu et al. (2025). Diagnostics 15:2728 | 10.3390/diagnostics15212728 | CC BY | abstract |
| `schnapp2019` | Schnapp L et al. (2019). J Hand Surg Asian Pac 24:289–296 | 10.1142/s242483551950036x | closed | abstract |
| `adams1993` | Adams BD, Holley KA (1993). J Hand Surg Am 18:919 | 10.1016/0363-5023(93)90066-c | closed | abstract |
| `fu2009`, `jung2001`, `tomaino2000`, `christensen1968`, `skahen1997`, `jang2021` | as in `joint-round10.md` | – | – | as there |
