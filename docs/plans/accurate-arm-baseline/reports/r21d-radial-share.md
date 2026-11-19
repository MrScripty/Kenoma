# R21d: is the elbow's radial share (T4) a like-for-like comparison?

Research round R21, topic d, 2026-11-19. Base `feature/accurate-arm-baseline` at `d8021c61`. No model value, test, registry or book file was changed. Every "computed here" number comes from `tools/research/r21/r21d_radial_share.py` (46 of 46 match; see that folder's README).

Labels as in R18–R20: **derived** is computed from sourced values plus a stated assumption; **(judgement)** is an opinion; read depth is given per source, and abstract-only numbers are leads, not inputs.

## Summary

**The question.** Joint rounds 3–8 never brought the model's radial share of the elbow's force above about 36–41 % in the mean, against T4's 50–60 %. The radial share is the fraction of the force crossing the elbow that passes through the radial head and the capitellum rather than through the ulna's notch and the trochlea. The low share underlies the T1, T2 and T6 failures. This report checks whether T4 compares like with like.

**Answer: no.** T4's test differs from all of its sources in three ways. Under its own conditions, statics caps the share near the bottom of the band.

1. **Varus–valgus is free in the test, and statics then sets the share.**
   - Varus–valgus is the sideways tilt of the forearm on the humerus. When that turn is free and the ligaments are slack, the two joint forces must balance the load's moment about it.
   - So the radial share is fixed by where the load's line crosses the joint, relative to the two contacts. That is the lever rule.
   - T4's load line runs along the forearm axis through the trochlea's axis point, `humeroulnar.axis_point` (`real_elbow_round3.rs::axial_loads`).
   - In the seated elbow that line lies **14.9 mm medial of the capitellum's centre**, 12.2 mm medial of the forearm's rotation axis, and 0.6 mm from the fitted lateral edge of the notch (computed here).
   - The radiocapitellar force passes through the capitellum's centre, because the capitellum is a sphere. The ulnar force meets the trochlear axis somewhere along the notch.
   - Even with all the ulnar force at the notch's medial end, the share is at most **55.6 %**. With the ulnar force mid-notch it is **30.5 %** (computed here).
   - The model's means of 34.6–40.4 % put the ulnar force 7.9–10.1 mm medial of the load line, inside the notch. That is plain statics, not a fault of the contact.
   - The 50–60 % mean band therefore sits at or above what the test can reach. **Six rounds of geometry were tuning against a statics bound (judgement).**
2. **The sources did not leave varus–valgus free.**
   - `kahmann2023` (full) potted both forearm bones together and fixed them in all six freedoms.
   - `asik2022` (full) pinned the hand into a circular fixator through the metacarpals.
   - `smithson2021` (full) does not say how the forearm was held.
   - `markolf1998`, `shepard2001jbjs` and `markolf2000` (abstracts) *set* the alignment, and the share moved from **7 % (varus) to 88–93 % (valgus)** with it.
   - R15's statement that the cadaver tests left valgus free is not supported by the methods read here.
3. **The load enters the forearm differently.**
   - In every hand-loaded study, most of the load enters the radius at the wrist (`pfaeffle2005`, abstract: 94 ± 3 % in the distal radius).
   - The interosseous membrane then moves about 19 % of it across to the ulna (computed here, from the same abstract's 75 % at the proximal radius).
   - In the model the load is put on the ulna. The radius is fixed to the ulna along the forearm axis: no option gives it an axial slide.
   - Only `kahmann2023`, with the two bones potted together, matches that.

**Measured shares across conditions** (section 3).
- Hand-loaded, membrane intact: 57.8 % (SE 4.6, so SD 13.0 computed here; `smithson2021`); 51 % in supination (`birkbeck1997`, abstract); 75 % at neutral alignment (`pfaeffle2005`, abstract).
- Load cell in the joint: 38–75 % depending on flexion, peaking at 30° and falling to 39–40 % at 120° (`asik2022`).
- Bones potted together: 57.2 ± 18.2 % at 1,000 N (`kahmann2023`); 55–66.5 % at 50–400 N in full pronation (`hackl2017`, second-hand).
- **Rotation:** small or absent. Pronation is 4.8 points above supination in `asik2022`; there is no significant effect in `smithson2021` or `hwang2018`.
- **Muscle-loaded:** no measured share. `morrey1988` (abstract, 3 specimens) found that the radial head's force falls with flexion and is larger in pronation. Its varus–valgus pivot lies on the brachialis's line through the lateral trochlea, close to T4's load line.

**The right target.**
- For T4 as built, no measured value exists. The statics bound says the share cannot exceed 55.6 % without ligament moment. A band of **30.5–55.6 %**, the lever rule's shares with the ulnar resultant in the medial half of the notch, would be the honest acceptance range for that condition **(derived)**. The model's means already sit in it.
- For a comparison with measurement, the model should copy **Kahmann's rig**: radius and ulna locked together (as the model already is), all six freedoms held, the humerus pushed along its shaft at 0° and 60° of pronation, up to 1,000 N. The target is 57.2 % for the cohort, with **39–75 % (±1 SD) for one specimen** such as the atlas man.
  - The model's mean is 0.9–1.2 SD below Kahmann's mean and 1.3–1.8 SD below Smithson's (computed here).
  - A single elbow is not a cohort mean. T4's 50–60 % mean band asks the atlas man to be an average elbow **(judgement)**.
- A hand-loaded copy of `smithson2021` or `asik2022` needs load paths the model lacks: the radius's axial slide on the ulna, the interosseous membrane, the wrist's radiocarpal and ulnocarpal (TFCC) split, the radial head's seat height, and the rig's alignment (section 5).

**Recommendation.** Stop geometry work aimed at T4's mean.
1. Re-label T4 as the statics check it is, with the derived 30.5–55.6 % band.
2. Add T4k, a copy of Kahmann's rig, read out the way the pressure film reads force.
3. Re-judge T1, T2 and T6 under T4k.
4. Build the membrane, the radius's axial slide and the wrist's load entry before any hand-loaded share is used as a target.

**Open questions for the owner.**
- Should T4's mean band be withdrawn, given the statics bound?
- Should T4k (Kahmann) become the radial-share acceptance test?
- Should the forearm get its axial load paths (radius slide, membrane, TFCC) next, ahead of more notch geometry?

## 1. The test and its sources

**The test** (`crates/biomech_arm/tests/real_elbow_round3.rs`, `t4_radial_share_with_free_alignment_and_t6_ulnar_area`; rerun in rounds 4–8 on each new seated elbow, and edited in rounds 6–7 only for T6's area readout):
- **Elbow:** the seated elbow (`models/arm/elbow-seated.json`), rigid or with the radial head's play, with or without the notch's incongruity.
- **Posture:** 0, 30, 60 and 90° of flexion. Rotation is −45, 0 and +45° from neutral, positive towards pronation.
- **Load:** 100 N, plus 1,000 N at 0°.
  - It is applied to the **ulna**, 200 mm distal of the trochlea's axis point, along the elbow's axial-turn axis (`joints[5]`, equal to the seated forearm axis to 1e-6°, computed here).
  - The force follows the ulna as it turns.
- **No muscles.**
- **Free:** the three elbow slides, the varus–valgus turn and the radius's play slides (`axial_free(…, true)`). Flexion and rotation are held.
- **Readout:** the component along the forearm axis of each joint's contact force on its surface, radial over the sum (`radial_share`).
- **Band:** 39–75 % per condition and 50–60 % in the mean. The test's comment cites `smithson2021`, `kahmann2023` and `asik2022` for the bands, and `markolf1998`, `shepard2001jbjs` and `smithson2021` for the free alignment.
- **Rounds:** JR3 40.4 % (rigid, incongruent); JR4 37.6 %; JR5 35.1 %; JR7 34.6 %; JR8 36.4 % (`joint-round3-radial-head.md` to `joint-round8.md`).

**The sources' methods** (as read):

| Source | Read | Specimens | Posture | How loaded | Forearm restraint | Membrane, TFCC, capsule | How the share was measured |
|---|---|---|---|---|---|---|---|
| `smithson2021` | full (PMC) | 8 fresh-frozen limbs (4 M, 4 F; 53 ± 15 y) | 0/30/60/90°; 45° supination, neutral, 45° pronation; wrist extended 90° | 100 N for 30 s (MTS); the route from actuator to hand is not described | not stated; humerus cut 15 cm above the joint and potted | hand kept; skin, fat and muscle removed to the wrist; small anterior arthrotomy for the sensors | Tekscan 4041 film in both joints; "mean forces … as a percentage of the total force recorded for both joints" |
| `kahmann2023` | full (author manuscript) | 8 elbows from 4 donors (1 F, 3 M; 78 y, 62–89) | full extension, 60° pronation | humerus pushed axially at 0.6 mm/min, 10 N → 1,000 N in 100 N steps | **both forearm bones cut 7 cm distal of the joint and potted together; the distal ends fixed in all six freedoms** | anterior capsule cut across for the sensor; muscles moved aside | Tekscan 5040 film covering both joints; share of the force "via the radial column" |
| `asik2022` | full (CC BY-NC; numbers only) | 6 fresh-frozen elbows (3 M, 3 F; 78 y, 66–80) | 0–120°; supination, neutral, pronation | 100 N (Shimadzu) through Kirschner wires in the 2nd and 3rd metacarpals | **hand fixed to a circular fixator**; a pin in the radius sets rotation | annular ligament and capsule cut and repaired; collaterals kept | strain-gauge load cell in the radiocapitellar joint; force in N of the 100 N applied |
| `markolf1998` | abstract | 10 fresh-frozen forearms | 60° supination to 60° pronation | 134 N through the metacarpals | alignment **set** to valgus or varus | intact | load cells in the distal ulna and proximal radius |
| `shepard2001jbjs`, `markolf2000` | abstract | 20 forearms; number not given | 90° (Shepard) | 133.5 N at the wrist | alignment set | intact; membrane sectioned in `shepard2001jor` | as Markolf |
| `hwang2018` | abstract | 10 limbs | cyclic rotation | 160 N axial | not stated in the abstract | intact | force transducer in the joint; no shares printed |
| `halls1964` | not read | 7 (second-hand, `kahmann2023`) | — | 150 N to the hand | — | — | 57 % through the radius (second-hand) |
| `hackl2017` | abstract (shares second-hand, `kahmann2023`) | 14 fresh-frozen | full pronation, 0–400 N | axial | — | — | 55.0 ± 15.1 to 66.5 ± 16.1 % on the radius (second-hand) |

## 2. The model's test, by statics (computed here)

**Frame.** The plane square to the load, with lateral the direction of the trochlear axis in it (the axis is 84.9° from the load).

| Point (seated elbow) | Lateral of T4's load line, mm |
|---|---|
| Capitellum centre (on the trochlear axis) | **+14.9** |
| Radial head dish's sphere centre | +10.9 |
| Forearm rotation axis | +12.2 |
| Notch: medial end / fitted lateral end / widened lateral end (JR8) | −18.7 / +0.6 / +5.6 |
| Notch middle | −6.5 |
| Wrist centre (`arm.json` hand joint, carried by the seating), 248.8 mm distal | +31.4 |

**Lever rule.** Take the forearm free to turn in varus–valgus with no ligament moment, and resultants at u (ulnar, on the trochlear axis) and r = 14.9 mm (radial). With the load line at x, the radial share is (x − u)/(r − u).

| Case | Radial share |
|---|---|
| Ulnar force at the notch's medial end (the most the test allows) | **55.6 %** |
| Ulnar force mid-notch | 30.5 % |
| Load line through the wrist centre, ulnar force mid-notch | 177 %: the ulna would have to pull, so a free forearm swings into valgus until the medial ligament holds it (Markolf's valgus case) |

- **Where the model's ulnar force sits**, from its printed means: JR3 40.4 % → −10.1 mm; JR7 34.6 % → −7.9 mm; JR8 36.4 % → −8.5 mm. All lie inside the notch.
- **The best cell.** JR3's 60.9 % (0°, +45°, 100 N) implies −23.2 mm, beyond the notch's end. That cell must carry ligament or capsule moment. The lever rule is a bound when the collaterals are slack, which JR3 reports (0.0–1.0° of valgus turn).
- **What would give 50–60 %** with the ulnar force mid-notch: a load line 4.2–6.3 mm lateral of T4's, near the notch's lateral edge.
- **Why lateral notch widening lowered the share (JR7: 34.6 → 32.9 %).** It lets the ulnar resultant move closer to the load line, as the lever rule predicts.
- **Assumptions.** Both resultants are taken along the load (the contact normals tilt little at 0°; not checked at 90°), and the ligaments carry no moment. Rerunning the model would give the true resultants. No cargo build was run here (brief).

**What else differs from the sources.**
- **Readout.** Pressure film gives the sum of normal force magnitudes in each joint. The model takes the axial component of each joint's resultant.
  - Where the notch's pressure is bicentric (coronoid and olecranon facets), the film's ulnar sum exceeds the axial component, so a film-like readout would *lower* the model's share.
  - The size is unknown without a run **(judgement)**.
- **Rotation.** In the model the load line is fixed to the ulna, so rotation moves only the radial head. In a hand-loaded rig the hand's load line turns with the radius.

## 3. Measured radial shares across conditions

| Condition | Share through the radius (elbow) | n, subjects | Source, read |
|---|---|---|---|
| Hand-loaded, 100 N, 0–90°, three rotations, Tekscan | 57.8 % (SE 4.6; SD 13.0 computed here); no significant flexion or rotation effect | 8 (4 M, 4 F; 53 ± 15 y) | `smithson2021`, full |
| Hand pinned in a fixator, 100 N, load cell | 0°: 55.3; 30°: 70.7; 60°: 64.1; 90°: 46.8; 120°: 39.4 % (means over rotations, computed here); 0–90° mean 59.2 %; pronation 4.8 points above supination | 6 (3 M, 3 F; 78 y); annular ligament cut and repaired | `asik2022`, full |
| Bones potted together, all freedoms fixed, extension, 60° pronation, 1,000 N | 57.2 ± 18.2 % (SD); FE 51.7 ± 15.7 % | 8 elbows / 4 donors (78 y) | `kahmann2023`, full |
| Full pronation, 50–400 N | 55.0 ± 15.1 to 66.5 ± 16.1 % | 14 | `hackl2017`, via `kahmann2023` (second-hand) |
| Hand-loaded, 150 N | 57 % | 7 | `halls1964`, via `kahmann2023` (second-hand) |
| Wrist-loaded, valgus alignment, neutral | 88.2 % (100 − proximal ulna 11.8); `markolf2000` 93 %; `shepard2001jbjs` 88.9 % (computed here) | 10; 20 | abstracts |
| Wrist-loaded, varus alignment (2 mm radiocapitellar gap) | 7.0 % (`markolf1998`); 20.9 % (`shepard2001jbjs`); 27 % (`markolf2000`) (computed here) | 10; 20 | abstracts |
| Wrist-loaded, neutral alignment, 136 N | 75 ± 2 % at the proximal radius (94 ± 3 % distal) | 12 | `pfaeffle2005`, abstract |
| Wrist-loaded, supination | 51 % proximal radius (68 % distal); equal proximal and distal once the membrane is cut | not in abstract | `birkbeck1997`, abstract |
| Intact and partial head resection, 100 N, full supination | 48.9–53.8 % over states | 10 | `france2024`, abstract |
| Simulated active motion (muscle-loaded) | no shares; force largest at 0–30°, falling with flexion, larger in pronation | 3 | `morrey1988`, abstract |
| Musculoskeletal model, pick-and-place | peaks of 800 N (radial) and 1,600 N (ulnar); 33 % as a ratio of peaks (computed here; the peaks need not coincide) | model | `chadwick2000`, abstract (lead) |

**Reading the table (judgement).**
- With the forearm held at its natural alignment, the cohort means cluster at 51–66 %.
- Single specimens spread from about 20 % to 90 %.
- Alignment alone spans 7–93 %.
- Flexion lowers the share beyond 30–60° in the two rigs that report it (`asik2022`, `morrey1988`). `smithson2021` finds no effect.
- No study measured the share with muscles pulling and the forearm free.

## 4. Verdict on T4, and the right targets

| Test | Like for like? | Target |
|---|---|---|
| T4 as built (ulna-loaded, line through the trochlear axis point, varus–valgus free, no muscles) | **No.** No source used this condition | Statics: ≤ 55.6 % without ligament moment. **Derived band 30.5–55.6 %**: the lever rule with the ulnar resultant in the medial half of the notch (mid-notch to its medial end) |
| **T4k**: copy of `kahmann2023` (radius and ulna locked, as the model is; all six freedoms held at the rest pose except the approach along the humerus; 0°, 60° pronation; 100–1,000 N; film-like and axial readouts) | **Yes**, the one rig the model can copy today | 57.2 % cohort; **39–75 % for one specimen** (±1 SD). Also printed: Kahmann's 395 mm² contact area at 1,000 N |
| T4h: copy of `smithson2021` or `asik2022` (hand-loaded) | **Not yet**: needs section 5's load paths | 57.8 % (SD 13.0), or Asik's flexion curve |
| T4m: muscle-loaded curl share | no measurement | print only, beside `morrey1988`'s trends |

**T1, T2 and T6** (bearing angle and ulnar contact area) should be re-judged under T4k. Their failures were attributed to the low share. Under the test's own statics, the low share is expected **(judgement)**.

## 5. Load paths a model needs to reproduce a hand-loaded share

1. **The radius's axial freedom on the ulna.**
   - A slide along the forearm axis at the two radioulnar joints. Today `RealElbow` gives the radius only its turn and two slides square to the axis (`radial_play`, `radius_free`).
   - Without it the membrane cannot carry load, and the share depends only on the line of action.
   - Measured: 1.1 mm of proximal travel before the head meets the capitellum in varus (`markolf2000`). The gap closes at 89 N intact, 71 N after partial and 25 N after total membrane section (`shepard2001jor`).
2. **The interosseous membrane's central band** as tension-only rods, using R18d's derived law: a toe to about 1 mm, then 34–44 N/mm, with an ultimate load of about 188 N (`carrillo2020`, `pfaeffle1996`).
   - It moves load from the radius distally to the ulna proximally: about 19 % at neutral alignment (`pfaeffle2005`), and 51–54 % in varus.
   - It *lowers* the share from its value at the wrist, as R18d noted.
3. **The wrist's load entry.**
   - The hand body passes its load into the radius through the radiocarpal joint and into the ulna through the TFCC (the triangular fibrocartilage complex, the cartilage disc and ligaments between the ulna's head and the carpus).
   - The TFCC carries about 18 % (R18d; `palmer1984`, not read).
   - The wrist centre lies 31.4 mm lateral of T4's line (computed here), so hand loading by itself moves the line of action laterally.
4. **The radial head's seat height** against the trochlear seat (the elbow's analogue of ulnar variance).
   - Markolf's 2 mm radial shortening steps moved load from the radial head to the distal ulna.
   - `hackl2017`'s 2.5 mm shortening cut radiocapitellar pressure up to 250 N.
   - A varus gap of about 2 mm leaves the head unloaded until 89 N.
   - The seated elbow's dish clearance (0.41 mm) and radius slide set this today.
5. **Alignment and its restraint.** The rig's varus–valgus condition (held, set or free), and the collateral ligaments that take moment when the line falls outside the contacts.
6. **A film-like readout**: the scalar sum of normal force per joint, beside the axial component.

## Proposed CSV rows

For `reference/measurements/i_elbow_joint_space_and_load_share.csv` (same columns):

```csv
elbow (radiocapitellar vs ulnotrochlear),"radial-column share of axial elbow force, forearm bones potted together, all six freedoms fixed",57.2,%,SD 18.2,0.572,SD 0.182,1,0,8,"8 cadaveric arms from 4 donors (1 F, 3 M; 78 y, 62-89)","humerus loaded axially 10-1000 N at 0.6 mm/min, full extension, 60 deg pronation; radius and ulna cut 7 cm distal and potted together; Tekscan 5040 in both joints",Results,kahmann2023,full,"FE 51.7 +/- 15.7 %; contact area 395.4 mm2 at 1000 N; contact incomplete below about 400 N"
elbow (radiocapitellar),"radiocapitellar force of 100 N, native head, means over supination, neutral and pronation: 0; 30; 60; 90; 120 deg",55.3; 70.7; 64.1; 46.8; 39.4,N of 100 N,,0.553; 0.707; 0.641; 0.468; 0.394,,1,0; 30; 60; 90; 120,6,"6 fresh-frozen elbows (3 M, 3 F; 78 y, 66-80)","100 N via K-wires in metacarpals 2-3 to a circular fixator; strain-gauge load cell in the radiocapitellar joint; annular ligament and capsule cut and repaired",Table 1 (group 1),asik2022,full,"means over rotations computed in tools/research/r21/r21d_radial_share.py; pronation 4.8 points above supination on average; licence CC BY-NC: numbers only"
elbow (radiocapitellar vs ulnotrochlear),"radial share of axial load, full pronation, 50-400 N",55.0-66.5,%,SD 15.1-16.1,0.550-0.665,,1,,14,14 fresh-frozen specimens,"axial load 0-400 N; digital pressure mapping in both joints",kahmann2023 Discussion (second-hand),hackl2017,second-hand,"lead: values as quoted by kahmann2023; hackl2017 abstract read, numbers not in it"
```

## Proposed book sections

| Title | Principle | Prerequisites in the book |
|---|---|---|
| Where the load line crosses the joint | Two contacts on one free body: their shares are set by moments about the free turn, not by stiffness. The lever rule, and why freeing varus–valgus fixes the radial share | static equilibrium; contact forces through a sphere's centre |
| How a cadaver rig defines what is measured | Held, set and free alignment; load entry at the hand against the humerus; film force against force components | the elbow's contact chapter |

## Proposed labs

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| Radial share by the lever rule | drags the load line across a 2-D coronal elbow (capitellum point, notch segment, optional collateral spring) | share against line position; the 55.6 % cap; Markolf's 7–93 % span from alignment alone | 2-D, trivial |
| Forearm load paths | sets the membrane stiffness, the radius's seat gap and the wrist split in a 1-D chain of springs | proximal-radius share against load; the varus gap closing at about 89 N | 1-D, trivial |

## Proposed Lean statements

- **Provable:**
  - For a rigid body with two compressive reactions on a line and a moment-free turn, the share of reaction 2 is (x − u)/(r − u), and lies in [0, 1] if and only if u ≤ x ≤ r.
  - Hence the share is at most (x − u_min)/(r − u_min).
  - For gapped parallel springs (R15's statement), the share is piecewise linear in load.
- **Must be tested, not proved:** whether the model's contact resultants lie where the lever rule implies (a printout of each joint's resultant position along the trochlear axis), and every comparison with a rig.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `smithson2021` (registered) | Smithson K, Smith J, Hogue W, Mannen E, Ahmadi S (2021). Biomechanics of axial load transmission across the native human elbow. Shoulder Elbow 13(6):671–676 | 10.1177/1758573220961025; PMC8600677 | no open licence printed | full (methods re-read here) |
| `kahmann2023` (registered) | Kahmann SL, Sas A, Große Hokamp N, van Lenthe GH, Müller LP, Wegmann K (2023). A combined experimental and finite element analysis of the human elbow under loads of daily living. J Biomech 111766 | 10.1016/j.jbiomech.2023.111766; Lirias author manuscript | not printed | full (methods re-read here) |
| `asik2022` (registered) | Aşık MO et al. (2022). Acta Orthop Traumatol Turc 56(1):58–63 | 10.5152/j.aott.2021.20410; PMC12462855 | CC BY-NC 4.0 | full (methods and Table 1 re-read) |
| `markolf1998` (registered) | Markolf KL, Lamey D, Yang S, Meals R, Hotchkiss R (1998). Radioulnar load-sharing in the forearm. J Bone Joint Surg Am 80:879–888 | 10.2106/00004623-199806000-00012 | closed | abstract |
| `markolf2000`, `shepard2001jbjs`, `shepard2001jor` (registered) | as registered | as registered | closed | abstract |
| `birkbeck1997` (registered) | Birkbeck DP et al. (1997). J Hand Surg Am 22:975–980 | 10.1016/s0363-5023(97)80035-4 | closed | abstract |
| `pfaeffle2005` (registered) | as registered | as registered | closed | abstract |
| `morrey1988` (registered) | Morrey BF, An KN, Stormont TJ (1988). Force transmission through the radial head. J Bone Joint Surg Am 70:250–256 | 10.2106/00004623-198870020-00014 | closed | abstract (read here) |
| `hwang2018`, `france2024`, `chadwick2000` (registered) | as registered | as registered | closed | abstract |
| `hackl2017` (new) | Hackl M, Wegmann K, Kahmann SL, Heinze N, Staat M, Neiss WF, Scaal M, Müller LP (2017). Radial shortening osteotomy reduces radiocapitellar contact pressures while preserving valgus stability of the elbow. Knee Surg Sports Traumatol Arthrosc 25:2280–2288 | 10.1007/s00167-017-4468-z | closed | abstract; shares second-hand |
| `halls1964` (new) | Halls AA, Travill A (1964). Transmission of pressures across the elbow joint. Anat Rec 150:243–247 | 10.1002/ar.1091500305 | closed | not read; second-hand |
| Model files | `models/arm/elbow-seated.json`, `models/arm/arm.json`; `crates/biomech_arm/tests/real_elbow_round3.rs`; `crates/biomech_arm/src/real_elbow.rs` | committed | project | read |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Smithson et al. 2021, Figure 2 and the rig description | 10.1177/1758573220961025 | per-condition shares, and how the actuator met the hand and whether varus–valgus was free; ask the authors | authors (Ahmadi, Univ. of Oklahoma) |
| Markolf et al. 1998 (full) | 10.2106/00004623-199806000-00012 | how alignment was set and the shares by rotation and flexion: the alignment sweep that would validate T4's statics | library |
| Halls & Travill 1964 | 10.1002/ar.1091500305 | the classical 57 % and its method | library |
| Hackl et al. 2017 (full) | 10.1007/s00167-017-4468-z | shares by load in full pronation, and rig fixation | library |
| Morrey, An & Stormont 1988 (full) | 10.2106/00004623-198870020-00014 | the only muscle-loaded radial-head forces: magnitude with flexion and rotation | library |
| Palmer & Werner 1984 | 10.1097/00003086-198407000-00005 | the wrist's 82/18 radiocarpal–ulnocarpal split | library |
