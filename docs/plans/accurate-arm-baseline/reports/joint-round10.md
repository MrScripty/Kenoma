# Joint round 10: the forearm's paths from measured anatomy

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a5d86cb923cea6612`. The base was `feature/accurate-arm-baseline` at `87a9aab0` (joint round 9 merged). The latest base (`ee5edd33`) was merged before the checks. It follows `joint-round9.md` (the source), `r21d-radial-share.md`, `r18d-wrist-druj.md` and `r18f-bone-tissue.md`.

**Labels.**
- **Measured** numbers come from this round's runs. The logs are in this worktree's `tmp/runs/` and are not committed.
- **Computed here** marks `tools/research/jr10/`.
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

One helper agent did the literature research (section 1). Its sources are in the table at the end. Every run used the seated default, the notch at its fitted width.

## Summary

1. **T4k (Kahmann's potted rig) is the radial-share acceptance test.** It is no longer ignored; it takes about a second in an optimised build. It judges the default and joint round 10's measured paths (`ForearmPaths::MEASURED`), and both pass:
   - default **44.6 %**;
   - measured paths **50.2 %** (band 39.0–75.4 %), with T1's bearing 17.2° (≤ 20°).

   T4 (round 3) is labelled the statics check of an ulna-loaded rig.
2. **Research** (helper, section 1):
   - **The membrane's footprints.** The 64/53 % (radius) and 44/29 % (ulna) attachments are `noda2009`'s footprint end-points, so the two rods are the central band's margins. No source puts the ulnar insertion further distal.
   - **Why the rods ran at 6–9°.** The atlas forearm's crests stand only 4–11 mm apart at the band (computed here). About 15–16 mm is implied by `jang2021`'s margin lengths at `skahen1997`'s 21°.
   - **The seat.** In vivo the radiocapitellar cartilage is apposed at rest. The radius rides about 0.021 mm per degree towards the elbow in pronation (`fu2009`, `shiode2024`).
   - **The wrist split.** The like-for-like value for a hand-loaded forearm with the head seated is **6 % to the ulna (2.8–7.1)** (`pfaeffle2005`, `markolf1998`, `shepard2001jbjs`). The 15–18 % of `palmer1984` and `ekenstam1984` comes from wrists loaded through their tendons.
3. **The paths are rebuilt from that anatomy** (section 2):
   - the rods at 21° on Noda's levels;
   - the radio-ulnar spring and the prescribed split from the hand-loaded 94 %;
   - a seat that rises with pronation. The seat is a new option, `seat_rotation`, built as an energy-consistent couple.
4. **With the paths on, the hand-loaded and potted tests move towards the measurements, but the valgus rigs break** (section 3).
   - **T4k passes:** 29.0 % with round 9's paths, now 50.2 %.
   - **T4h fails:** 73.4 % against 44.8–70.8 %.
   - **Markolf's cases:** varus passes (22.9 %). Neutral is 77.6 % against 75 ± 2 (just over). Free alignment is 73.0 % against 88–93 (FAIL).
   - **Shepard's gap:** closes at 95 N, against 89 N measured.
   - **The seated suites:**
     - `solitro2021`'s valgus slope with the anterior band of the medial collateral cut collapses from 0.99 to 0.11 N·m/° (0.94–1.58);
     - the intact slope from 1.79 to 0.79 (1.52 ± 0.51).

     Nothing holds the radius against moving distally except the 11.75 N/mm spring, so the radial head no longer buttresses valgus.
5. **Not made the default.** Exactly what fails is listed in section 3.4. The missing anatomy is a distal restraint of the radius: the annular ligament's capture of the head, the oblique cord and the distal oblique bundle.
6. **Item 5, the trochlear helix on MULTIS CT, is measured.** No consistent helix shows at this resolution:
   - the groove floor: +0.02, +2.39, +0.54 mm per 100°;
   - the notch ridge: −1.07, +0.66, +0.17 mm per 100°;
   - the scatter is 0.3–1.0 mm rms.

   The model's trochlea has none.

## 1. Research (task item 2)

### 1.1 The membrane's central band

**Footprints.**
- `shiode2024` (full) takes its attachments from earlier reports. The numbers are `noda2009`'s (abstract; 30 embalmed forearms):
  - the radial origin's distal and proximal ends lie at 53 and 64 % of the radius's length from the styloid tip;
  - the ulnar insertion's lie at 29 and 44 % from the ulnar head.
- SDs as quoted by `jang2021` (full): 53 ± 4 / 64 ± 5 %; 29 ± 4 / 44 ± 5 %.
- **They are end-points, not centres.** Pairing proximal with proximal and distal with distal gives the band's two margins, which is what joint round 9's two rods are.
- `jang2021` agrees with the levels:
  - 14 fresh-frozen cadavers;
  - the proximal margin 2.9 ± 1.1 mm proximal of the radial crest's apex (about 63 %);
  - 14.7 ± 6.5 mm distal of the ulnar crest's apex (about 46 %).
- `skahen1997` (second-hand) sits slightly more proximal. No source puts the ulnar insertion further distal.

**Fibre angle** (each against its own axis):

| Source | n | Angle | Axis | Read |
|---|---|---|---|---|
| `skahen1997` | 20 | 21° | the ulna's long axis | abstract |
| `farr2015` | 8 | 22° (native) | between the bones; not stated | abstract |
| `jang2021` | 33 volunteers | crest lines 14.0 ± 1.3° (radius), 1.4 ± 0.65° (ulna) | the rotation axis | full (crest lines, not fibres) |

**Size** (`jang2021`, end-supination):
- footprints 27.6 ± 4.3 mm (radius) and 32.8 ± 6.6 mm (ulna);
- width 18.5 ± 3.5 mm;
- margin lengths 41.7 ± 6.4 and 45.0 ± 5.5 mm, the same in every rotation.

At 21° those lengths imply about 15–16 mm between the crests **(derived)**.

**The atlas forearm** (`interosseous_space.py`, computed here). This is the least distance between the radius's and the ulna's surfaces, by level, as % of the ulna from distal:

| Pose | 30 % | 40 % | 50 % | 60 % | 70 % |
|---|---|---|---|---|---|
| Reference (77° supination) | 13.9 | 10.8 | 6.5 | 4.0 | 6.7 mm |
| Neutral | 12.7 | 11.4 | 7.7 | 6.1 | 7.1 mm |
| 60° pronation | 7.4 | 8.1 | 5.5 | 4.9 | 2.1 mm |

At the band (about 30–60 %) the atlas's crests stand 4–11 mm apart, against about 15–16 mm. **The rods' shallow angle is the atlas's narrow forearm, not the footprints.** Measured interosseous distances in mm by rotation were not found in open text (`christensen1968` and Abe 2018 are closed).

**The membrane's share of a hand load** (abstracts):
- with the head seated: 19 % at neutral alignment (`pfaeffle2005`); 9 % (`markolf1998`) and 4.4 % (`shepard2001jor`) in valgus;
- with the head off the capitellum: 51–54 % in varus.

### 1.2 The radial head's seat

**Against the ulna** (abstracts):
- `vanriet2007` (8 fresh arms): the head's articular surface is level with the lesser sigmoid notch's proximal edge, mean −0.02 mm (−1.24 to +0.97).
- `doornberg2006` (17 CTs): the head is 0.9 mm proximal of the coronoid's lateral edge (−2.7 to +0.4).
- `frank2009`, via `athwal2010tech` (full): 2 mm of over-lengthening already opens the lateral ulnohumeral joint by 0.9 mm.

**Against the capitellum.**
- In vivo, unloaded, the cartilage is apposed:
  - `omori2016`, abstract: CT, contact largest in pronation;
  - `bian2021`, abstract: contact in both rotations, and axial load adds 9–11 % of area;
  - `kohyama2024`, full: traction widens the joint, so at rest it is closed.
- Cadavers can show a gap: 1.97 mm in varus (`shepard2001jbjs`); 1.1 mm of travel before contact (`markolf2000`).
- The model at neutral rest: least cartilage gap +0.34 mm, beside `lee2016mra`'s 0.23 ± 0.32 mm (in vivo, registered). **The seat height in neutral stays at the seating's (0).**

**On MULTIS CT** (`ct_seat.py`, computed here; donors 005–007, unloaded cadaver arms, rotation as scanned):

| Donor | Radiocapitellar bone gap (least / nearest 25 mm²) | Ulnotrochlear (least / 25 mm²) | Difference (25 mm²) | Head top above the radial notch's edge |
|---|---|---|---|---|
| 005 | 1.80 / 2.15 mm | 0.33 / 1.01 | +1.14 mm | −0.45 mm |
| 006 | 2.76 / 3.08 | 0.48 / 1.30 | +1.78 | +1.70 |
| 007 | 3.00 / 3.31 | 0.32 / 0.63 | +2.69 | −1.30 |
| Model, neutral rest (least gap + combined cartilage) | 2.19 | 1.95 | +0.24 | – |

**Reading (judgement):**
- The cadavers' radial heads stand 1.1–2.7 mm further off the capitellum than their ulnas stand off the trochlea, against 0.24 mm in the model.
- Not adopted, for three reasons:
  1. The thresholded bone (400–450 HU) is inflated by up to a voxel; the ulnotrochlear least gaps of 0.3–0.5 mm are thinner than any cartilage.
  2. An arm lying on the table can sag into varus, which opens the lateral joint (Shepard's condition).
  3. The head's height on the ulna scatters from −1.3 to +1.7 mm.
- It agrees with the cadaver gaps above, not with the in-vivo apposition. It is a lead for the cadaver rigs' starting state, not the anatomy.

**With rotation** (in vivo; "proximal" means towards the elbow):
- `fu2009` (full; 5 people, elbow at 0°): mid-pronation +0.82 ± 0.59 mm; mid-supination −1.10 ± 0.35 mm; full supination −0.24 ± 0.34 mm.
- `shiode2024` (full; 20 forearms): a range of 1.8 ± 0.8 mm, most proximal at full pronation, most distal at 56–62 % of the arc from full pronation (near neutral). Full supination is 0.85–0.99 mm proximal of the most distal point.
- **Pronation (derived):** 0.021 mm per degree, the mean of 0.82 mm over about 40° and about 1.75 mm over about 80°. That is 1.26 mm at 60°.
- **Supination:** the two studies disagree in sign, so the seat is kept at neutral.
- Grip adds 1.3–2.0 mm (`friedman1993`, `jung2001`). This is a muscle effect and is not part of a seat.

### 1.3 The wrist's split, like for like

| Rig | Ulnar share | Sources |
|---|---|---|
| Hand-loaded, 134–136 N, head seated, neutral rotation | **2.8 %, 6 %, 7.1 %** | `markolf1998`, `pfaeffle2005`, `shepard2001jbjs` (abstracts) |
| Tendon-loaded wrist, neutral | 15–18 % | `palmer1984` (second-hand), `ekenstam1984` (full; 19 % at 50° pronation, 37 % at 75°), `hara1992` (abstract) |
| Active tendon simulator | 10–16 % | `mcgregor2017` (full) |

The model's rigs load the hand along the forearm's axis with the head seated, so the like-for-like value is **6 % (2.8–7.1)**.
- **Used:** 94 % entering the radius (`pfaeffle2005`). It gives the radio-ulnar spring 0.94 × 25 N / 2 mm = **11.75 N/mm** (was 0.82 × …, 10.25) and the prescribed split's 6 % (was 18 %).
- **The emergent split with the paths:** 7.6 % (Markolf's neutral case) and 0.8–9.4 % in T4h. It is lowest in pronation, where the seat preloads the radial head.

## 2. What was built (task item 3)

| Change | Where | What | Labels |
|---|---|---|---|
| Rods at 21° | `models/arm/elbow-forearm-paths.json`, `tools/research/jr10/forearm_paths.py` | Each rod keeps its radial end on the radius's crest at Noda's level and its ulnar end at Noda's level. The ulnar end moves along the crest-to-crest line until the rod makes 21° with the seated forearm axis. Proximal: 35.0 mm along the axis, 3.8 → 13.4 mm across, 37.5 mm long. Distal: 49.2 mm, 8.1 → 18.9 mm, 52.7 mm. The ulnar ends lie about 10 mm inside the atlas ulna, standing for the measured width. Only the rod's line acts on a rigid bone | `skahen1997`; constructed placement; research beats the atlas |
| Spring and split | `forearm_paths.rs`: `WRIST_RADIAL_FRACTION` 0.94; `RESIDUAL_STIFFNESS` 11.75 N/mm; `WRIST_ULNAR_FRACTION` 0.06 | as section 1.3 | derived |
| Seat with rotation | `ForearmPaths::seat_rotation` (m per rad, supination and pronation sides); `SeatRotation`; `AxialState::{rest, moment_on_radius}` | The spring's rest is `seat + slope · angle`. Its energy then depends on the angle, so the spring puts the couple k·stretch·slope about the rotation joint's axis on the radius, and its opposite on the ulna. A central-difference test checks it against the energy | `SEAT_PRONATION_SLOPE` derived (section 1.2) |
| Measured paths | `ForearmPaths::MEASURED`: slide, membrane, seat 0, pronation slope, supination 0; `FOREARM_PATHS=measured` | The candidate default | – |
| Tests | `real_elbow_round9.rs`: T4k not ignored, judging the default and `MEASURED`; a "measured (round 10)" variant in every rig; `seat_at_rest_against_multis_ct`; `FOREARM_PATHS` adds a sixth variant. `real_elbow_round4/5/8.rs` read `FOREARM_PATHS`. `forearm_variant.rs` gains `pron:MM`, `sup:MM`, `off`, `measured` | – | – |

**Bit-exactness.** With `ForearmPaths::OFF` nothing is added, as in round 9: `forearm_elements` returns early, and `seat_rotation` counts in `any()`. The default numbers measured here equal round 9's: T4k 44.6 %, T4h 30.0 % (T6h 5 of 12), Markolf 0.0 / 6.2 / 51.1 %, and T4's mean on the default play, 36.5 %. Only the prescribed-split variant moves, because its split is now 6 %.

## 3. Re-runs with the paths on (task item 4)

### 3.1 Each change alone and together (round 9 suite)

| Variant | T4k 60° pron., 1,000 N (39.0–75.4) | T4h mean (44.8–70.8) | T6h | Markolf varus (7–27) / neutral (73–77) / free (88–93) | Membrane, TFCC at neutral (19; 6) | Shepard intact / cut (89 / 25 N) |
|---|---|---|---|---|---|---|
| Default (rigid) | **44.6 % pass** | 30.0 % FAIL | 5 | 0.0 / 6.2 / 51.1 % | – | – |
| Round 9 paths (slide + membrane) | 29.0 % FAIL | 71.5 % FAIL | 9 | 21.4 / 76.2 / 72.5 % | 10.5, 6.4 % | 109 / 29 N |
| + rods at 21° | 29.0 % FAIL | 72.6 % FAIL | 8 | 23.5 / 78.1 / 73.3 % | 8.0, 6.8 % | **91** / 29 N |
| + spring at 94 % | 29.8 % FAIL | 72.1 % FAIL | 8 | 22.9 / 77.6 / 73.0 % | 7.8, 7.6 % | 95 / 33 N |
| **+ seat rising in pronation = `MEASURED`** | **50.2 % pass** (T1 17.2° pass; areas 92 + 292 = 384 mm², 395) | **73.4 % FAIL** | 7 | **22.9 pass** / 77.6 FAIL / 73.0 FAIL | 7.8, 7.6 % | 95 / 33 N |
| Pronation rise 0.65 / 1.8 mm at 60° (21° rods, 82 % spring) | 38.7 / 56.1 % | 73.2 / 74.3 % | 7 | as above | – | – |

**Reading (judgement):**
- **The angle does not explain the membrane's low share.**
  - A rod at θ to the axis takes a slide δ as a stretch δ cos θ, so its axial stiffness is k cos²θ: 0.99 of k at 6°, 0.87 at 21°.
  - The steeper rods carry less: 8.0 % against 10.5 %.
  - They do bring Shepard's gap test in: 91–95 N against 89 N (was 109).
  - The membrane's share is set by how far the radius rides up before its head bears. Once seated, that is a fraction of a millimetre, inside the band's 1 mm toe.
  - Pfaeffle's 19 % is not reached. Markolf's 9 % and Shepard's 4.4 % (valgus, head seated) are.
- **The seat's rise in pronation is what passes T4k.** In the potted rig the radius is held where it rests unloaded:
  - with the measured rise it rests 0.14 mm up instead of 0.42 mm down;
  - the share follows by 16 points per mm, as in round 9.
- **T4h's mean is over by 2.6 points.**
  - Its 12 cells run 58–94 %, highest at full extension in neutral rotation (93.5 %).
  - Smithson found no effect of flexion. The model falls by 22 points from 0° to 90° in neutral.

### 3.2 Round 3 (ulna-loaded rigs, T1, T2, T4, T6, the valgus rigs)

| Test (rigid / default play) | Off | `measured` |
|---|---|---|
| T1 at 11.9°, 100 N (≤ 20°) | 12.1° pass | 24.4° FAIL |
| T1 at 90°, 100 N | 22.6° FAIL | 28.2° FAIL |
| T2: area larger in pronation (30°, 90°) | pass (39 / 37 mm²) | pass (17 / 13 mm²) |
| T4 mean (statics 30.5–55.6) | 41.4 % pass | 13.7 % FAIL |
| T6 (of 12) | 9 | 1 |
| Roth, intact, slides free (6.2–7.1 N·m at 5°) | 6.70 pass | 6.18 FAIL (just under) |
| Solitro, intact slope (1.52 ± 0.51) | 1.79 pass | **0.79 FAIL** |
| Solitro, anterior band cut (0.94–1.58) | 0.99 pass | **0.11 FAIL** |

T1, T4 and T6 load the ulna. With the slide on, the radius is pushed only by its contact, so it rides down and unloads. Their condition no longer describes a forearm (round 9's reading). T2 and T6 are judged like for like in T4h.

### 3.3 Rounds 4, 5 and 8

| Suite | Off: verdicts passed | `measured` | What moves |
|---|---|---|---|
| Round 4 (T3 over the outline, T5m head travel with muscles, Solitro open chain) | 19 | 14 | T5m default: head travel supination to pronation 1.19 → 1.46 mm unloaded (1.2–2.0 now passes). Radiocapitellar force with the muscles rises (80 N, neutral: 36 → 246 N): the biceps now pulls the radius onto the capitellum. Solitro open chain: 5 → 0 |
| Round 5 (Solitro closed chain) | 8 | 2 | Anterior band cut: 41–54° of valgus at 5 N·m (4.9–10.1); posterior band 321–466 N (< 159) |
| Round 8 (structural) | 2 of 2 tests | 2 of 2 | – |

### 3.4 What fails with the paths on, exactly

1. **Valgus stability** (Solitro rounds 3, 4, 5; Roth slides-free just under).
   - With the slide, the radial head is held towards the capitellum only by the 11.75 N/mm spring.
   - The real radius cannot pull away distally that easily. Its head sits in the annular ligament, which narrows around the neck. The proximal oblique cord and the distal oblique bundle run against the central band.
   - None is modelled, and no stiffness for distal translation of the radius was found.
2. **T4h's mean:** 73.4 % against 44.8–70.8 %.
3. **Markolf:** neutral 77.6 % against 75 ± 2; free alignment 73.0 % against 88–93 (abstract means, printed).
4. **The ulna-loaded rigs:** T1 at 11.9°, T4, T6. Not like for like once the radius slides. Their like-for-like copies are T4h's T2h/T6h (7 of 12).

**Time.** The suites, release, 4 threads, a loaded machine:

| Suite | Off | `measured` |
|---|---|---|
| Round 9 (now with five variants) | 1.46 s | 1.83 s |
| Round 3 | 1.88 s | 2.35 s |
| Round 4 | 1.62 s | 1.90 s |
| Round 5 | 2.87 s | 3.29 s |

## 4. The trochlear helix (task item 5)

`helix.py` reads joint round 7's ray maps, regenerated with `ct_notch_map.py`. For each degree about the fitted trochlear axis, it fits a parabola across the sections where the ulna faces the humerus within 4 mm, and takes the groove's floor (the humerus) and the notch's guiding ridge (the ulna) at the vertex. Over 85–180° of arc per donor:

| Donor | Floor, mm per 100° towards lateral (rms) | Ridge (rms) |
|---|---|---|
| 005 | +0.02 (1.04) | −1.07 (1.01) |
| 006 | +2.39 (0.34; only 85° of arc) | +0.66 (0.37) |
| 007 | +0.54 (0.97) | +0.17 (0.74) |

There is no consistent helix above about 1 mm per 100°, with the scatter as large as the trend **(judgement)**. The model's trochlea (a constant profile centre) has none. No change.

## 5. Checks

- **New and changed tests:**
  - `real_elbow_round9.rs`: T4k is not ignored and judges two variants; the fast test checks the seat couple by central differences; new `seat_at_rest_against_multis_ct`.
  - `forearm_paths` unit test: 11.75 N/mm.
- **Round 9 suite:** 7 pass and 1 fails, `t4h_hand_loaded…`, on the default's 30.0 % as in round 9.
- **Workspace** (measure profile, without `kenoma_desktop`, after merging `ee5edd33`): 1,151 passed and 12 failed.
  - The cleanup's eight.
  - Four in the shoulder and the chapter tables, which the forearm's default does not reach: `joint_levers_steps…`, `fit_to_person_steps…`, `girdle_shoulder_strength…`, `shoulder_strength_compared_with_each_man…`. They were not re-run on the base to confirm.
- **Clippy:** clean (workspace, all targets, `-D warnings`).
- **`./book/build.sh`:** built.
- **Labcheck:** 109 laboratories, 0 failed.

## 6. For the owner

1. **T4k is the acceptance test** and passes on both the default and the measured paths. Should T4h (hand-loaded) also become an acceptance test, once its rig's restraint is known (Smithson's methods do not say)?
2. **The paths as default are blocked by valgus stability.** The next step is the radius's distal restraints:
   - the annular ligament's capture of the head (geometry from R16);
   - the oblique cord;
   - the distal oblique bundle (`shiode2024` attachments: ulna 15 %, radius 9.9 %).

   The request is a source for the forearm's stiffness to a distal pull on the radius.
3. **The atlas forearm is narrow**: crests 4–11 mm apart at the band against about 15–16 mm implied. The rods now stand for the measured width. Should the forearm's bones be re-placed (a larger change: DRUJ, PRUJ, muscle paths)?
4. **The seat in supination** is kept at neutral because `fu2009` and `shiode2024` disagree in sign.
5. **The cadavers' radiocapitellar gap** on CT (1.1–2.7 mm more than the ulnotrochlear) is a lead for the cadaver rigs' starting state. With the head 1–2 mm low, T4h would pass (62.2 % at −2 mm) but T4k and Markolf's neutral would fail. Starting state per rig, or one anatomy?

## Sources

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| Registered | `kahmann2023`, `smithson2021`, `markolf1998`, `markolf2000`, `shepard2001jbjs`, `shepard2001jor`, `pfaeffle2005`, `palmer1984`, `werner1986`, `carrillo2020`, `shiode2024`, `teule2026`, `lee2016mra`, `multis-simtk`, `schimmoeller2020`, `bodyparts3d-2009` | as registered | – | as registry |
| `noda2009` (new) | Noda K, Goto A, Murase T, et al. (2009). Interosseous membrane of the forearm: an anatomical study of ligament attachment locations. J Hand Surg Am 34:415–422 | 10.1016/j.jhsa.2008.10.025 | closed | abstract; SDs second-hand (`jang2021`) |
| `jang2021` (new) | Jang et al. (2021). The central band of the interosseous membrane: anatomy relative to the interosseous crests (cadaver and radiographic study) | see helper's notes; open access | open | full |
| `skahen1997` (new) | Skahen JR, Palmer AK, Werner FW, Fortino MD (1997). The interosseous membrane of the forearm: anatomy and function. J Hand Surg Am 22:981–985 | 10.1016/S0363-5023(97)80036-6 | closed | abstract |
| `farr2015` (new) | Farr LD et al. (2015). Biomechanics of the interosseous membrane reconstruction (graft angle). J Hand Surg Am | not resolved | closed | abstract |
| `hotchkiss1989` (new) | Hotchkiss RN, An KN, Sowa DT, Basta S, Weiland AJ (1989). An anatomic and mechanical study of the interosseous membrane of the forearm. J Hand Surg Am 14:256–261 | 10.1016/0363-5023(89)90017-7 | closed | abstract |
| `mcginley2004` (new) | McGinley JC et al. (2004). Interosseous membrane thickness (cadaver) | not resolved | closed | abstract |
| `christensen1968` (new) | Christensen JB, Adams JP, Cho KO, Miller L (1968). A study of the interosseous distance between the radius and ulna during rotation of the forearm. Anat Rec 160:261–271 | 10.1002/ar.1091600212 | closed | abstract |
| `gutowski2017` (new) | Gutowski CJ, Darvish K, Ilyas AM, Jones CM (2017). Interosseous ligament and transverse forearm stability. J Hand Surg Am | 10.1016/j.jhsa.2016.11.013 | closed | abstract |
| `marcotte2007` (new) | Marcotte AL, Osterman AL (2007). Longitudinal radioulnar dissociation. Hand Clin 23:195–208 | 10.1016/j.hcl.2007.01.006 (unverified) | closed | second-hand (`jang2021`) |
| `doornberg2006` (new) | Doornberg JN, Linzel DS, Zurakowski D, Ring D (2006). Reference points for radial head prosthesis size. J Hand Surg Am 31:53–57 | 10.1016/j.jhsa.2005.06.012 | closed | abstract |
| `vanriet2007` (new) | van Riet RP, van Glabbeek F, de Weerdt W, Oemar J, Bortier H (2007). Validation of the lesser sigmoid notch of the ulna as a reference point for accurate placement of a prosthesis for the head of the radius. J Bone Joint Surg Br 89:413–416 | 10.1302/0301-620x.89b3.18099 | closed | abstract |
| `athwal2010tech` (new) / `frank2009` | Athwal GS, Frank SG, Grewal R, Faber KJ, Johnson J, King GJW (2010). Determination of correct implant size in radial head arthroplasty to avoid overlengthening. Surgical technique. JBJS Am 92 Suppl 1 Pt 2:250–257 (original Frank et al. JBJS Am 2009;91:1738–46) | third-party copy | © JBJS | full |
| `omori2016` (new) | Omori S et al. (2016). In vivo three-dimensional elbow biomechanics during forearm rotation (CT). | not resolved | closed | abstract |
| `bian2021` (new) | Bian H, Kim H, Kholinne E, et al. (2021). The contact area of the radiocapitellar joint under pronation and supination with axial load. J Shoulder Elbow Surg | 10.1016/j.jse.2020.08.042 | closed | abstract |
| `kohyama2024` (new) | Kohyama S, Ikeda K, Okamoto Y, et al. (2024). Optimization of traction MRI to improve visibility of the elbow cartilage. Diagnostics 14:630 | 10.3390/diagnostics14060630 | CC BY 4.0 | full (values in a figure) |
| `fu2009` (new) | Fu E, Li G, Souer JS, et al. (2009). Elbow position affects distal radioulnar joint kinematics. J Hand Surg Am 34:1261–1268 | 10.1016/j.jhsa.2009.04.025; PMC2730984 | NIH author manuscript | full |
| `jung2001` (new) | Jung JM, Baek GH, Kim JH, Lee YH, Chung MS (2001). Changes in ulnar variance in relation to forearm rotation and grip. JBJS Br 83:1029–1033 | 10.1302/0301-620x.83b7.11062 | closed | abstract |
| `friedman1993` (new) | Friedman SL, Palmer AK, Short WH, et al. (1993). The change in ulnar variance with grip. J Hand Surg Am 18:713–716 | 10.1016/0363-5023(93)90325-w | closed | abstract |
| `yeh2001`, `epner1982`, `tomaino2000` (new) | ulnar variance with rotation and grip (J Hand Surg Am 26:1042; 7:298; 25:352) | 10.1053/jhsu.2001.26657; 10.1016/s0363-5023(82)80183-4; 10.1053/jhsu.2000.jhsu25a0352 | closed | abstract |
| `ekenstam1984` (new) | af Ekenstam FW, Palmer AK, Glisson RR (1984). The load on the radius and ulna in different positions of the wrist and forearm. Acta Orthop Scand 55:363–365 | actaorthop.org archive | free archive, licence not printed | full |
| `hara1992` (new) | Hara T, Horii E, An KN, et al. (1992). Force distribution across wrist joint. J Hand Surg Am 17:339–347 | 10.1016/0363-5023(92)90417-n | closed | abstract |
| `werner1992` (new) | Werner FW, Palmer AK, Fortino MD, Short WH (1992). Force transmission through the distal ulna. J Hand Surg Am 17:423–428 | 10.1016/0363-5023(92)90342-m | closed | abstract |
| `shaaban2006` (new) | Shaaban H, Giakas G, Bolton M, et al. (2006). The load-bearing characteristics of the forearm. J Hand Surg Br 31:274–279 | 10.1016/j.jhsb.2005.12.009 | closed | abstract |
| `mcgregor2017` (new) | McGregor ME (2017). A biomechanical investigation of load sharing at the distal forearm. MESc thesis, Western University | https://ir.lib.uwo.ca/etd/4944 | © author, open access | full (key sections) |
| `harley2015` (as R18d) | Harley BJ et al. (2015) | not resolved | closed | abstract |

**Access needed:**
- `noda2009` and `skahen1997` in full: the angle's spread and the band's width.
- `christensen1968` and Abe 2018 (10.2106/jbjs.17.00934): interosseous distance by rotation.
- `markolf1998` in full: shares at ±60°.
- `omori2016` in full: the head's proximal travel in mm.
- `kohyama2024` Fig. 5, to digitise.
- A source for the forearm's stiffness to a distal pull on the radius (section 6.2).
