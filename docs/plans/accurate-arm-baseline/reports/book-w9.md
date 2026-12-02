# Book lane W9: the book brought up to every round since W8

Written on 2 December 2026 by the book-writing lane W9, from `feature/accurate-arm-baseline` at `c694118b` (soft-tissue round ST9 merged; `18d753c8`, a merge with no content, merged before the checks). No helper was used. Every number written comes from a merged report, a committed build report (`models/arm/elbow-seated-report.md`) or a test's source, and is listed with its source in `book-pass-numbers.md`, section "W9". Nothing was re-measured, and no model code or test was changed.

The brief named J25–J28, H2u–H2w, T22–T24, ST5–ST9, OM5–OM10, C1–C2, GPU2–GPU4, R53a, R54a and D1. Every round since W8 (`reports/book-w8.md`, 29 November) had left items, so the pass covers them all: H2m–H2w, LG1, NV4, OM3–OM10, S1, T21–T24, ST2–ST9, R46a–R54a, E1–E4, Q2, J21–J28, D1, C1–C2 and GPU1–GPU4. Each round's section of `book-pass-numbers.md` now ends with a "Book pass W9" line saying what was done, or why nothing was needed.

## 1. What changed, chapter by chapter

| Chapter | Change |
|---|---|
| `accuracy/disagreements.md` | Count bullets for every round since H2v, and the present count: **1,605 passed, 83 failed, 158 ignored** (own-mesh stage 10; 1,607 by addition after ST9), sorted by this lane into 79 against measurement (wrist 10, CT 2, elbow 22, shoulder 28, hand 13, soft tissue 2, nerves 2), three tissue self-checks and the curl. New entries: the shoulder's measured sites (the Delft origins, Ackland aggregate and one by one, the moving girdle's fibre band), the capsule's range (five tests), LG1's anterior bundle (three tests), the olecranon's reach; the triceps's Murray pass marked a fault pass; the seated-elbow rigs folded onto J25/J27's readings with Geyer's offset (J24); the held long head failing again since T22; the staged hand's curl (it starts since H2w); the variants' own failures; ignored count 158; summary rewritten. |
| `arm/limits.md` | Dates; the Shoulder joint, Hand, Fat and Skin rows; items 4 (rigs), 5 (LG1's ligaments), 6 (grip 23 % / 29 %, Di Domizio met), 9 (rest 51.3°, curl 26.0 % and 438 N); a new paragraph on the elbow's bones against measured axes (Bottlang, the ulna, the forearm axis, the olecranon); new groups 10 (the shoulder's measured sites) and 11 (the capsule's range): "Eleven groups"; the relaxed elbow, the passive-curve flags (H2w), the tissue curl (T24); the capsule's factor flagged in the calibrations table; the imaging section; the summary. |
| `accuracy/evidence.md` | Three like-for-like cases (the squeeze band, two splinted studies kept apart, Ackland's moving girdle); the shoulder's measured attachments under "Research beats the atlas"; four more fault passes made honest (LG1's bundle, two axes read without their side, Ackland's signs, the triceps on a short olecranon); a new section "When the method itself is wrong" (every LP answer checked; a numerical stop read as physiology; a solver on another branch); summary. |
| `joints/surfaces.md` | The seated elbow's fourth difference (J23's dish), "Where the seated forearm sits" (J25) and "The capitellum on the flexion axis" (J26). |
| `joints/forearm-rotation.md` | The clearance 2.32 mm (1.04 + 1.28; J25) in the derivation, the leaves-out and the summary; the mean bones' distal point (OM4a). |
| `joints/passive-elbow.md` | The stop on J25's seat (1.4°, bone 2.19°, cartilage +1.23°); the rest 51.3° and stiffness 0.705 in the table, a J25 paragraph, the check table and the summary; the tissue's curve since T21; the triceps's lever since E4; E4's 438 N beside M1's 407 N. |
| `joints/real-elbow.md` | Bottlang's medial angle (OM4a) in J27's bullet; the fits are atlas-specific (OM3); the seated stop, the relaxed elbow and "fails in one rig" brought to the present. |
| `arm/carpus.md`, `arm/bone-shapes.md` | Atlas-specific fits (OM3); a stage 4a paragraph in bone-shapes (the re-fits, the 22 sorted, the joint fit's Doornberg choice). |
| `arm/shoulder-girdle.md` | The earlier capsule paragraphs point to C1's and C2's sections; D1's stiffness beyond the fitted point; C2's converged values; the moving girdle's strength, wrong signs and fibre band on OM9/OM10's model; OM10's finding that the moving-girdle Ackland test is unlike; summary. |
| `arm/skin-and-fat.md` | Section 9's sleeve numbers after ST9 (617 cm², 4,224 wedges, 272 cm³); ST8's paragraph pointed on; section 10 and the summary on ST9's settled layers. |
| `solving/two-runs.md` | New section "A second worked example: the graphics card" (GPU1–GPU3's spreads; GPU4's stalled updates); summary. |
| `solving/linear-systems.md` | GPU2's subsection says the fibre laws and contact have since moved to the card. |
| `solving/trust.md` | New section "Faults caught before they became readings" (ST6–ST9: the crossing read everywhere, a held plane, the Gauss–Newton stiffness, a one-way tie, a free probe, the guard two faceted surfaces cannot meet); summary. |
| `solving/line-and-tissue.md`, `solving/damping.md` | The controller balances the forearm's turn (T22); the probe's ramp as a use of the Prony series (ST5). |
| `tissue/attachment.md`, `tissue/muscle-3d.md`, `tissue/elements.md`, `tissue/fibres.md` | The tenth body in the audit (T24); the held long head 0.848 (T22); S1's per-aggregate pulls; the aggregate's one volume rule; the transverse SWE check (ST5). |
| `muscle/force-length.md`, `muscle/ligaments.md`, `muscle/retinacula.md`, `muscle/moment-arms.md`, `muscle/whole-arm-1d.md` | Flags for bodies (T22) and the staged thumb (H2w); 42.7 N/mm (LG1); wrist bending 19.8 N·m like for like; the teaching cylinder against E4's surfaces; OM10's fixed-blade sentence and OM9's 7.6 mm labelled. |
| `arm/fingers.md`, `arm/thumb.md`, `arm/grasp.md` | T-G1 337 N and both friction readings; the base's stop in measured angles (H2q); the curl's tendon forces labelled dated. |
| `interfaces/membranes.md`, `interfaces/interface-laws.md` | The skin's relaxed energy; the membranous layer as the bounded shear's second home. |
| Glossary | 35 new terms: arm.md 26 (braced and held wrist, carrying angle, collapse motion, compliance, cross-fibre shear modulus, dual certificate, Euler angles, fan, gathered posture, glenohumeral angle, joint coordinate system, layer body, membranous layer, posture solved under load, pulp pinch, retrocondylar groove, roof station, splinted, split handle, superficial share, three-jaw chuck, transverse ratio, two-bar dynamometer, ulnar nerve block, variant, wedge), accuracy.md 3 (abstract-only input, fault pass, model-own pin), joints.md 2 (derived stiffness, rest gap), solving.md 2 (back end, Gauss–Newton stiffness), interfaces.md 2 (fibre-reinforced membrane, relaxed energy); *aggregate* and *clearance* updated. |
| `book-pass-numbers.md` | A "Book pass W9" line at the end of each of 56 sections since W8; a section "W9" with every new number and its source. |

## 2. Claims the tests or reports contradicted (the chapter was fixed)

Each was a chapter stating something a later round's test or report no longer gives. The test won in each case.

1. `joints/passive-elbow.md`: "Only the line muscles. The 3-D tissue's fibres keep the published curve." Since tissue round 21 the bodies take Persad's curve.
2. `joints/passive-elbow.md` and `joints/real-elbow.md`: the stop "first carries force at 3.6°", the rest 49.9° to 51.4°, stiffness 0.564 to 0.580; `real_elbow_round17` and `real_elbow_round19` print 1.4°, 51.3° and 0.705 since J25. Real-elbow also still said "All three checks pass" (57.3°) and "The seated elbow fails in one rig" (75.3 %).
3. `joints/forearm-rotation.md` and the glossary: clearance 2.23 mm; 2.32 mm since J25.
4. `arm/limits.md`: item 6's braced grip "6 % at 30°" (the test prints 23 % since H2s); items 4, 5 and 9 on older rig, ligament and curl numbers; the tissue curl "re-recorded on 28 November ... −23.1 N·m" (T24: −14.7 N·m); "Nine groups"; the summary's "filler, bursae, fat and skin are not built"; the summary's extensor carpi radialis brevis near the straight arm, which passes since E2.
5. `accuracy/disagreements.md`: the count "50 failed" (83 now); the seated-elbow rigs on joint rounds 17–18's readings (75.3 %, 0.68, "10 of 12"); "the two tests of this kind ... now pass" (the held long head fails since T22); the staged curl "stops at the start" (it starts since H2w); "Mihata's elbow and wrist series" fail (the elbow's passes since NV4).
6. `arm/shoulder-girdle.md`: the moving girdle's 0.52 / 1.05, 0.85 / 1.08 and 0.68 / 1.12, "three moment arms have the wrong sign" and the summary's 1.07 / 0.68 / 1.12 contradicted its own *Strength* paragraph and OM9/OM10 (0.57 / 1.08, 1.10, 0.75 / 1.15; five wrong signs); "supraspinatus's fibres stay within their working range" left out that the moving girdle's fibre band fails since OM9.
7. `muscle/retinacula.md`: wrist bending "15.7 N·m against 12.2 (3.7)"; the like-for-like test prints 19.8 N·m against Delp's mean curve, 11.1 (3.66).
8. `arm/fingers.md`: T-G1 "344 N"; the test prints 337 N since H2r.
9. `tissue/attachment.md`: "The test passes" for the held long head; it fails at 0.848 since T22.
10. `arm/limits.md`, hand row: a sentence truncated mid-word ("since no source places Smutz's |"), completed.
11. `muscle/moment-arms.md`: the triceps "constant once the tendon lies on the cylinder" describes the teaching laboratory, not the arm since E4; said so.

## 3. Not done, or not verified

- **The 2 kg curl's tendon forces in `arm/grasp.md`** are H2r's; H2s changed the interossei's lever and no report prints the curl's new values. Labelled dated in the chapter. The curl test (`grasp`, `the_arm_curls_two_kilograms_held_by_friction`) prints them.
- **The deltoid's 7.6 mm** (`muscle/whole-arm-1d.md`) was read on the atlas's sites; labelled, not re-read.
- **passive-elbow's surveys** (other postures, who pulls) are passive round M1's; labelled. `passive_muscles_survey` would re-print them.
- **The stress file's size** in `arm/whole-arm-3d.md` waits for a stress file of the new recording.
- **Markolf's held alignment** in the rig list is J25's 71.4 %; J27's table does not print it.
- **The optional figures** of J27 and J28 were not made.
- **Re-base** (NV4's glossary candidate) is used in no chapter and was not added.
- **The count sorted by region** (79 / 3 / 1) is this lane's sorting of ST9's list of failures by name and OM10's 18 new tests; no report prints it in that form.

## 4. Pins

No pin was moved. The chapters that chapter-number tests read (`arm/anatomy.md`, `arm/scaling.md`, `arm/nerves.md`, `arm/vessels.md`, `joints/fitting-to-ct.md`) were not edited.

## 5. Proposed laboratory (not built)

None needed by this pass. A small lab for `solving/trust.md`'s guard example (two faceted rings sliding, the chord bulge $s(h-s)/2R$ against a guard $\delta$) would let a reader find the half-millimetre limit; it needs WebAssembly.

## 6. Checks

- `python3 tools/book/sources.py check`: 2,658 sources ok.
- `./book/build.sh` (this worktree's own `target/`, cargo `-j 2`, `nice -n 10`): built, with its usual warnings (mdbook-katex's version note, the unclosed `<run>` tag in the generated `appendix/sources.md`, the search index's size). No KaTeX error in any page; the new anchors and the `doornberg2006` link resolve.
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Workspace and `biomech_labs` tests: not run (a writing lane; no code, test or quote-tested chapter changed).
