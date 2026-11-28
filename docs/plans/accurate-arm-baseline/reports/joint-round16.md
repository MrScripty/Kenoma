# Joint round 16: the forearm's fitted parameters on the seated distal radio-ulnar joint, and the olecranon extended

Written on 2026-11-28 by one delegated implementation task (lane J), on branch `worktree-agent-a6fdab4a7a35f56b2`. The base was `feature/accurate-arm-baseline` at `bb53dbe1` (joint round 15 merged).

Merged during the round:
- R24a, on the lead's request of 2026-11-28;
- R24b and the round's other merges (nerves round 2, hand H2, R25a, R25b), on the lead's second request;
- hand H2b (`c039c99c`) before the final checks.

Sources:
- the lead's brief of 2026-11-27 (decisions 1–3);
- its two additions of 2026-11-28 (R24a's items, then R24b's, which supersede them and move the olecranon);
- `joint-round15.md` sections 7–9;
- `r24a-elbow-end-lengths.md` and `r24b-multis-elbow-wrist.md` section 6.

No helper agent was used.

**Labels.**
- **Measured** numbers come from this round's runs (logs not kept; quoted here).
- **Computed here** marks `tools/research/jr16/` (outputs committed as `out_*`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

"Base" means joint round 15's model as merged. Every elbow run used the seated default play (`RADIAL_PLAY=default`, now `RadialPlay::jr16`; the base runs used `r17`, the base's default).

## Summary

1. **What had been fitted on the atlas's open joint (section 1).** Only the proximal radio-ulnar ring net, fitted in joint round 13 to Biewener's rig.
   - On the seated joint it still reads 1.50 / 0.70 / 1.60 mm, so re-fitted by its own rule it is unchanged.
   - The play's head-centre offset was derived and its pose constructed. Roth's and Solitro's rigs use a rigid radius, so no play parameter reaches them.
2. **One weighted fit of every measured rig (section 4)** (`rig_fit.py`; 33 readings in measured SDs and one one-sided band).
   - **Adopted** (`RadialPlay::jr16`): the radial head's centre **1.12 mm** off the forearm axis (was 1.00; the measured range is 0.60–1.12) and straight lateral of it at **15° of supination** (was a constructed 0°; fitted, ± 18°).
   - The fit is flat: the old values lie within one unit of misfit.
   - On the final model:
     - **T4h 69.5 % (now passes)** and **T6h 10 of 12** (was 8);
     - T4k 59.9 %, T5m 1.22 mm, Markolf neutral 73.8 %;
     - **Roth's released secant stays 0.67 (FAIL by 0.01)**: no fitted parameter reaches it.
   - No measured band was loosened.
3. **The DRUJ (section 2).**
   - The model has no bone contact at the DRUJ, so the near-contact cannot impede its rotation.
   - The rigid turn about its fixed axis passes **up to 1.9 mm** into the ulnar head mid-arc. On the atlas's open joint it did so by 1.7 mm.
   - **As asked, the joint fit was re-run with a cartilage floor** of 0.38 mm (`miyamura2020`; derived).
     - The misfit rises by 10–13 units.
     - AIC then prefers a radius lengthening the builder cannot build.
     - 1.3 mm of overlap remains mid-arc.
   - **Not adopted.** The remedy is a DRUJ contact on the lax joint's slides; that is for the owner.
4. **R24a and R24b in the joint fit, and the olecranon extended (section 3).**
   - `joint_fit.py` now has:
     - ulna − radius at its measured SD (3.17 mm);
     - the styloid relation along the ulna's own axis (2.55 ± 1.86 against the atlas's 0.44);
     - **a free olecranon unknown** against the olecranon-to-coronoid span (27.46 ± 1.52 against 23.93);
     - Doornberg's relation by R24b's rule;
     - the elbow-end relations, reported.
   - **Chosen by AIC** (78.4): the ulna shortened **3.91 mm**, its head seated **2.34 mm** radially and **0.81 mm** volarly, the carpus re-seated, and the **olecranon's tip extended 3.56 mm**. Ulna − radius now reads **17.25 mm (0.0 SD; was −1.1)** and the span 27.50 mm. AIC rejects the styloid change.
   - **Built.** The arm builder extends the olecranon's beak only (`ulna_length.rs`). The notch, the seating and the forearm axis stay as fitted (0.03°).
   - **Re-checked.**
     - The beak now meets the humerus at about 4° of hyperextension (5° before), clear of the model's −0.8° extension limit.
     - The triceps heads' moment arms stay inside Murray's range (21.8 / 21.2 / 18.5 mm against 18–28).
     - The model has no olecranon–fossa contact: extension is stopped by the joint's range.
     - The rigs are as in item 2. The curl's quotes are re-pinned.

## 1. What was fitted on the open joint (decision 1; audit)

| Parameter | Where | How it was set | Rig it reaches | This round |
|---|---|---|---|---|
| Ring net, anterior / posterior / lateral (25.6 / 24.0 / 55.6 N/mm) | `forearm_paths::RING_NET_PIVOT` | **fitted** (joint round 13) to `biewener2019`'s three secants in the model's rig, pivoting at the atlas ulnar head | Biewener (play `r16`, head off the capitellum) | re-fitted by its rule: unchanged (1.50 / 0.70 / 1.60 mm) |
| Head centre offset (1.00 mm) | `[seated.radial_play]`, `RadialPlay::r17` | derived (R17): `baeyens2006` 1.96 ± 0.24 mm over `matsuki2010`'s 157°; `kim2011` 1.17 mm gives 0.60 | T5m, T4h/T6h, T4k, Markolf | **fitted: 1.12** (top of 0.60–1.12) |
| Where the centre lies lateral (0°) | as above | **constructed** (R17: no source) | as above | **fitted: −15° ± 18°** |
| Oval head's long axis (33.46°) | as above | measured mean (`deschrijver2019`, 27 adults, ± 13.91°) | as above | kept (a default is the measured mean) |
| DRUJ laxity (4.38 / 5.68 / 5.62; 17.7 N/mm) | `druj_laxity::DRUJ_MEASURED` | measured means (`orbay2021`, `lamas2023`) | T4h, T4k | kept |

- **Roth and Solitro** build the elbow with a rigid radius (`Setup::seated`). The released secant reads 0.67 whatever the play.
- What moved it from 0.64 to 0.67 in joint round 15 (measured here):
  - the forearm's axial paths: 0.62 with `FOREARM_PATHS=off`, 0.67 with any of them on;
  - not the 1° shift of the reference pronation: the rig at −86.02° reads 3.33 N·m against 3.35;
  - not the seat height: ± 0.2 mm, no change.
- **(judgement)** It is a consequence of the turned axis through the axial spring's seat. Re-fitting a fitted parameter would not reach it. The band (`roth2021`'s two groups' means) is like for like, so it stays.

## 2. The distal radio-ulnar joint through rotation (decision 2; computed here)

**Method.**
- `druj_rotation.py` turns the atlas radius on the ulna about the seated elbow's forearm axis, through `forearm_pronation`'s whole range. That range is −85° to +76.9° (`cdc-normal-rom`); the reference pose is −78.36°.
- At each pose it measures the bone-to-bone space by carpus round 1's closest-surface gap. A negative space is the depth of the deepest vertex inside the other bone; it is checked on surface points split twice.
- `--path` adds the model's own path (`real_elbow_round14 druj_path_through_rotation`, `out_druj_path.txt`). The lax DRUJ's slides stay under 0.10 mm, so the path is the rigid turn.

| Rotation (°) | Atlas ulna (open joint) | Shortened only | **As built in joint round 15** | Seated with a 0.38 mm floor |
|---|---|---|---|---|
| −85 (full supination) | +1.36 | +2.48 | +0.12 | +0.43 |
| −78.36 (reference) | +1.23 | +2.31 | **−0.12** | +0.25 |
| −60 | +0.91 | +1.47 | −0.84 | −0.23 |
| −30 | −0.38 | +0.02 | −1.75 | −1.08 |
| 0 | −1.69 | −0.92 | **−1.88** | −1.32 |
| +30 | −1.03 | −0.89 | −0.67 | −0.24 |
| +60 | −0.53 | +0.04 | +1.42 | +1.66 |
| +76.9 (full pronation) | −1.65 | −1.05 | +0.99 | +1.06 |
| Least | −1.71 | −1.05 | **−1.89** | −1.32 |

Values are the DRUJ space in mm (`out_druj_rotation*.txt`). This round's re-fit moves the seat by under 0.1 mm (section 3).

**Reading.**
- **Not impeded in the model.** Nothing makes contact at the DRUJ (`DrujSpring` is a stiffness only). The range is the joint's limits.
- **Geometrically, the turn passes through bone.**
  - The forearm axis runs 1.9 mm dorsal of the ulnar head's centroid (`matsuki2010`), and the head's surface lies at varying distances from it. So a rigid turn of the sigmoid notch cuts into the head by up to that much.
  - The open atlas joint did the same.
  - Living forearms also translate the radius on the head; the model has the slides for that, but no contact to drive them.
- **The CT wrists' pose does not explain the open joint** (`ct_posture.py`). The head's place on the radius moves at most 0.6 mm through the arc, against the 3.8 mm that joint round 15 seated.

**The floor, as the brief asked** (`joint_fit.py --floor 0.38`, with R24a's relations).
- **Source.** The sigmoid notch's cartilage is 0.64 ± 0.13 mm (`miyamura2020`, abstract, 17 cadaver wrists). The ulnar head's layer was not found measured (`ross2017`'s abstract gives no values).
- **Value (derived).** One layer at its mean − 2 SD, 0.38 mm: a lower bound.
- **How it is applied.** As a hinge residual on the nearer of the line model's and the seated elbow's spaces, stiffened in stages, from joint round 15's fit and from zero (`--both-starts`). A first run with only the stiff hinge stalled in local minima (`out_joint_fit_floor_first.txt`).

| Candidate (R24a's relations) | No floor (misfit; AIC) | Floor 0.38 mm (misfit; AIC) |
|---|---|---|
| Shorten + seat + carpus | **27.1; 81.1** (c 3.87, dr 2.31, dv 0.84) | 40.6; 94.6 (c 4.63, dr 2.22, dv 0.44) |
| + the styloid's change | 27.0; 83.0 | 36.9; 92.9 |
| Lengthen the radius + seat + carpus | – | **37.7; 91.7** (L 4.24, dr 1.95, dv 2.05) |

(`out_joint_fit_r24a.txt`, `out_joint_fit_floor.txt`.)

**(judgement)** The floor is not adopted:
1. The near-contact does not impede the model's rotation.
2. A floor at one pose leaves 1.3 mm of overlap mid-arc.
3. It costs 10–13 units against the CT relations, and it moves AIC's choice to an unbuildable radius lengthening.

That is a decision for the owner (section 7).

## 3. R24a and R24b in the joint fit; the olecranon extended (the lead's additions; computed here)

**Relations added to `tools/research/jr15/joint_fit.py`** (R24b section 6 supersedes R24a where they differ):

1. **Ulna − radius** (17.2, **3.17**): `hong2021`'s per-donor SD, which MULTIS's own 18.05 ± 3.17 (n 9) confirms.
2. **The styloid unknown `s`** (constructed rule).
   - **Rule.** The styloid's points (more than 3–4 mm off the head's centroid line, within its distal 8 mm) move distally along the ulna's own principal axis.
   - **Relation.** The tip beyond the dome along that axis, **2.55 ± 1.86** (MULTIS n 9), against the atlas's **0.44**.
   - **Effect per mm** of `s`: projection +0.79, ulna M1 +0.88, variance +0.81.
   - R24a's 2.08 ± 0.82 read the CT along the radius's shaft, where the atlas also reads 2.08. Its "atlas 0.00" was read along the forearm axis (`styloid_axes.py`: 2.08 / 0.44 / 0.00 / 1.22 mm along the radius's shaft, the ulna's axis, the forearm axis and the radius frame). So it compared unlike frames.
3. **The olecranon unknown `o`** (free).
   - **Relation.** The olecranon tip to the coronoid tip along the ulna's axis, **27.46 ± 1.52** (MULTIS n 9).
   - **Model value.** 23.93 + o, the atlas by R24b's rule (`../r24b/out_elbow_wrist_ct.json`).
   - It also adds `o` to the ulna's M1 and to the difference.
4. **`head_coronoid`** (0.57 ± 0.74, unchanged): read by R24b's Doornberg rule on the atlas, −0.08 mm.
   - This script's own plate rule gives −1.06 and joint round 13's rule −0.25; R24b found its rule closest to Doornberg's text.
5. **Reported, not weighed:**
   - the olecranon's projection, 29.78 ± 1.65 (atlas 22.86, now 26.42: −2.0 SD);
   - MULTIS's coronoid relations, −2.32 ± 0.94 by the head-top rule (atlas +1.07) and −2.42 ± 1.12 by the rim plane (atlas −0.08);
   - the radial styloid, 7.23 ± 1.60 (atlas 8.08);
   - the notch arc, 189.6 ± 8.7° (atlas 187.3°).

**Fitted** (`--start ../jr16/in_jr15_fit.json --only 6,10,12,13 --write`, `out_joint_fit_r24b.txt`):

| Candidate | Misfit | Unknowns | AIC |
|---|---|---|---|
| Joint round 15's fit, these relations | 30.5 | – | – |
| Shorten + seat + carpus | 29.7 | 27 | 83.7 |
| + styloid | 26.7 | 28 | 82.7 |
| **+ olecranon** | **22.4** | 28 | **78.4** |
| + styloid + olecranon | 21.1 | 29 | 79.1 |

**Chosen:**
- c **3.911 mm**, dr **2.337**, dv **0.811** (joint round 15: 3.86, 2.31, 0.91);
- **o 3.563 mm**;
- the carpus re-seated: 15 of 17 spaces inside the CT windows, against 13 (`out_write_seating.txt`). The DRUJ space reads 0.02 mm and the hand sits 4.77 mm from the atlas.

**The chosen fit's relations:**
- ulna − radius **17.25 mm (+0.0 SD)**; span 27.50 mm (+0.0); ulna M1 254.7 mm (−0.2);
- styloid 0.44 (−1.1 SD; `s` rejected);
- variance −1.70 mm (−0.4); DRUJ space −1.1 SD; ulnar head's radial place +2.8 SD;
- Doornberg −0.9 SD.

The olecranon's projection improves from −4.2 to −2.0 SD. The rest is the radial head's place against the coronoid (+3.6 SD against MULTIS), which no unknown here moves.

**Built** (`crates/arm_builder/src/ulna_length.rs`, `forearm_paths::OLECRANON_EXTENSION`, the seating file's `ulna.olecranon_mm`).
- **Rule (constructed).** A point within `OLECRANON_REACH` (8 mm) of the tip along the ulna's line, and more than 15–16 mm from the elbow's axis through the trochlea's and capitellum's centres, moves proximally by the extension times its two ramps.
  - The tip lies 16.3 mm from the axis and moves in full.
  - The notch's surface, its olecranon lip included, lies 10–14 mm from it and does not move.
- **Two first rules were rejected** after the builder showed them moving the notch's lip:
  - a ramp along the line alone (8 mm);
  - 12 mm at 13–15 mm from the axis.
  - Each turned the seating 0.75° and moved the forearm axis. The rigs changed with it: Roth 0.74, T4h 75 % at the old play, and four rigs without balance.
  - With the beak-only rule the seated forearm axis moves 0.03° and the rigs read as before (section 4).
- **The 8 mm reach** also keeps the medial collateral ligament's posterior bundle, inserting about 18 mm from the tip, where it was. With a 12 mm reach its strain under varus reached 101 % of failure (`ligament_strains_follow_the_published_pattern_and_stay_below_failure`). With 8 mm it reads 97 %, as before.
- **The muscles that insert on the olecranon** (the triceps heads, anconeus) keep their surfaces as drawn. Carried with the bone, the beak deformed the triceps' surface near its insertion, and its enclosed volume parted from the drawn one by 0.06 % (`the_tissue_definition_belongs_to_the_arm`, which holds the tissue body and the line muscle to one volume). Their line insertions are found on the extended bone.
- **The `olecranon_tip` landmark** stays where the atlas draws it, because it defines the ulna's line and the elbow's frames. The capsule's posterior attachment, "7.4 mm from the tip", is therefore placed from the drawn tip.
- **The ligament solids' pull tolerance** (`ligament_solids.rs`) is now 5e-7 N. The anterior bundle's Newton solve stalled at 1.44e-7 N after 200 or 600 iterations, a rounding floor against forces of order 1 N.
- **The builder holds the ulna to the fit.** It refuses an ulna whose extension differs from the seating file's, as it does for the shortening and the seat. `write_seating.py` stops if the fit reshapes the styloid, for which the builder has no rule.

**Re-checked.**
- **The extension stop** (`olecranon_stop.py`).
  - **How.** The seated ulna is turned on the hinge from 12° into hyperextension. The script reads the least space between the olecranon's proximal 8 mm and the humerus's distal 60 mm.
  - **As drawn**, bone meets bone at about −5.1°. **Extended**, at about −4.3°; at the model's extension limit (−0.8°) the space is about 0.9 mm.
  - **No measured contact angle was found to compare.** **(judgement)** A bony stop a few degrees beyond 0° fits normal elbows reaching 0° to slight hyperextension.
  - The model has no olecranon–fossa contact element: extension stops at `elbow_flexion`'s range.
- **The triceps' leverage** (`elbow_moment_arms_compared_with_murray_2002`, against `murray2002`'s ten arms). The long, lateral and medial heads peak at 21.8, 21.2 and 18.5 mm, all within the measured 18–28 mm (pass). Their path wraps a cylinder at the elbow, so the beak changes them by under 0.4 mm.
- **The curl** (`real_elbow`), quotes re-pinned:
  - fibre work 8.637 → 8.644 and 8.723 → 8.730 J; 2018 → 2004 steps on the real elbow (881 on the hinged arm);
  - largest slide 1.16 → 1.17 mm, tip or twist 2.4 → 2.3°; holding 263 → 264 N (13.4 → 13.5 times the weight);
  - energy gained 8.014 → 8.020 J; cartilage 28.0 → 28.3 mJ.
- **The moment arms against the hinged arm** keep their known list of differences; none is new.

## 4. The weighted fit of the rigs (decision 1; computed here, `rig_fit.py`)

**Readings and their measured spreads** (`RESIDUALS` in the script):

| Reading | Measured mean (SD) | Source |
|---|---|---|
| T4h mean film share | 57.8 % (13.0) | `smithson2021` |
| T6h ulnotrochlear film area, 12 conditions | 77 (33) mm² | `smithson2021` |
| T4k, 60° pronation, 1,000 N | 57.2 % (18.2) | `kahmann2023` |
| Markolf varus / neutral / free | 18.3 (10.3) / 75 (2) / 90.0 (2.6) % | three studies' means and their SD (constructed) / `pfaeffle2005` / as varus |
| Roth intact / released secant, slides free | 1.335 (0.12) / 0.52 (0.20) N·m/° | `roth2021`'s two groups (constructed) |
| Roth intact / released slope | 2.225 (0.74) / 1.075 (0.52) | `roth2021`, pooled |
| Solitro intact slope, AOL slope, neutral zone; secant ≤ 0.41 | 1.52 (0.51), 1.26 (0.32), 3.69 (1.65) | `solitro2021` |
| Biewener anterior / lateral / posterior | 1.5 (1.08) / 0.7 (1.28) / 1.6 (1.57) mm | `biewener2019` |
| T5m head travel, 0 N and 10 N | 1.17 (0.56) mm | `kim2011` |

**Evaluations.**
- Each evaluation (about 5 s) runs the rigs as their tests do, through new switches in `tests/common/`: `ELBOW_VARIANT` `offset:` / `lateral-at:` / `long-axis:`, and `FOREARM_PATHS` `ring-net:` / `druj-across:`.
- **Grid** (`out_rig_grid.txt`, the final model): the offset 0.60–1.12 mm by the lateral pose −60° to +60°. The least misfit is at offset 1.12 (the bound) and −15° (54.97), level with −30°.
- **Fine scan at 1.12** (`out_rig_scan.txt`): 54.5–55.5 from −35° to −10°, flat to the film's ± 0.3 noise.
- The model before the olecranon, with the joint round 15 seat, read the same to 0.6 units. A quadratic through its coarse grid had its least at −8° (± 18° for one unit), and its fine scan at −19°.
- **Adopted** (judgement on those numbers): offset 1.12 mm, the pose −15°.
- **The ring net was held at its own rig's values.** A five-parameter fit with the ring free (`out_rig_fit5.txt`) wanted an anterior ring of 26.5 N/mm. That exceeds the whole joint's 25.8, which a ring net of the fibres cannot.

| Reading | Base (offset 1.00, 0°) | **Final model (1.12, −15°; olecranon extended)** | Band as the test holds it |
|---|---|---|---|
| T4h mean | 71.4 % FAIL | **69.5 % pass** | 44.8–70.8 |
| T6h | 8 of 12 | **10 of 12** (fail: 0° and 30° flexion at 45° pronation) | 44–110 mm² each |
| T2h | pass | pass | larger in pronation |
| T4k | 52.7 % | 59.9 % | 39.0–75.4 |
| Markolf varus / neutral / free | 23.7 / 74.9 / 73.0 % | 20.1 / **73.8** / 72.9 % | 7–27 / 73–77 / 88–93 |
| Roth released secant | 0.67 FAIL | 0.67 FAIL (rigid radius) | 0.38–0.66 |
| Roth intact secant | 1.37 | 1.36 | 1.25–1.42 |
| Solitro (capsule on) | 1.80, 0.99, 1.68°, 0.44 | the same | 1.01–2.03, 0.94–1.58, 2.04–5.34, ≤ 0.41 |
| Biewener | 1.50 / 0.70 / 1.60 | the same | ± 0.15 |
| T5m, 0 N / 10 N | 1.18 / 0.66 mm | **1.22 / 0.79 mm** | `kim2011` 0.61–1.73 (deciding) |
| Weighted misfit | 55.75 | **54.97** | – |

**Which parameters moved, and are they in range?**
- **Head centre offset:** 1.00 → 1.12 mm. It sits at the top of its derived range, 0.60 (`kim2011`'s 1.17 mm) to 1.12 (`baeyens2006`'s 1.96 + 0.24 mm). The fit presses on that bound. **(judgement)** Going past it would leave every measured travel.
- **The lateral pose:** 0° → −15°. It had no measured value; it is now fitted, ± 18°.
- **Ring net, long axis, DRUJ laxity, membrane, restraints, seat height:** unchanged (fitted-and-still-on-target, or measured means and derived values).
- **Wrist side** (section 3): c 3.86 → 3.91 mm, dr 2.31 → 2.34, dv 0.91 → 0.81. The olecranon 0 → 3.56 mm, inside the measured span (27.50 against 27.46 ± 1.52).
- **Bands:** none was loosened. T5m's "R17 target 1.2–2.0" was only printed (since joint round 5, `kim2011` decides). It runs from `kim2011`'s static mean to `baeyens2006`'s active one, so it is not a measured band, and the print now says so.

**The suites** (rounds 3, 4, 5, 8, 9, 14, seating and `real_elbow`, `--include-ignored`, the end-of-flexion strain survey skipped) fail in the same functions as the base:
- round 3's six;
- round 4's one;
- round 5's one;
- round 9's `t4h_hand_loaded_share_with_t2_and_t6_rejudged`, now only on T6h's two cases;
- seating's two.

The curl's quotes are re-pinned (section 3).

## 5. Reproducibility

- **The joint fit.**
  - `.tools/opensim-env/bin/python3 -I tools/research/jr15/joint_fit.py --start tools/research/jr16/in_jr15_fit.json --only 6,10,12,13 --write` (about 80 minutes on this round's loaded machine).
  - It writes `tools/research/jr15/out_joint_fit.json`. `write_seating.py` then writes `carpus_seating_jr15.json` (`--check`: matches).
  - The constants `ULNAR_VARIANCE_CORRECTION`, `ULNAR_HEAD_SEAT` and `OLECRANON_EXTENSION` hold the same values, and the builder refuses any other.
  - Joint round 15's text output (`out_joint_fit.txt`) is kept as its record. This round's runs are in `tools/research/jr16/out_joint_fit_*`.
- **The rigs.** `python3 -I tools/research/jr16/rig_fit.py grid`, and `once offset=1.12,lateral_at=A`, after building `real_elbow_round3`, `4` and `9` in the `measure` profile.
- **The DRUJ and the extension stop.** `druj_rotation.py [--ulna atlas|short] [--seat C,DR,DV] [--path …]` and `olecranon_stop.py [--extension MM …]` (standard library, a few minutes each).
- **The styloid's axes.** `styloid_axes.py` (numpy).
- **The model.** `cargo run -p arm_builder -- --check`.

## 6. Checks

### 6.1 Workspace and tools

**Workspace.** Measure profile, after merging `c039c99c` (hand H2b): **1,386 passed, 33 failed, 108 ignored.**
- **Fixed since.** Two of the 33 were quotes of this round's model, re-pinned afterwards and re-run alone (pass):
  - the real elbow's curl (section 3);
  - the whole arm moving a held kilogram (fibre work 8.92 → 8.93 J, front deltoid 0.38 → 0.39, stray 0.37 → 0.36°; with stretching tendons, tendons 0.24 → 0.23 J).
- **Re-pinned earlier**, then also passing:
  - the hand's move in `carpus` (4.98 → 4.77 mm);
  - the joined frame's ulna peak in `bone_strain` (1.14 µε against a 1 µε window, now 1.2).
- **Expected failing: 31.**
  - **30 fail on the base**, hand H2b's list, unchanged in function:
    - wrist strength ×3; palmaris longus's and supraspinatus's fibre ranges; the stature test;
    - `arm_part`'s eight chapter tests; beside-the-bodies, held tendons, `the_laboratory_reproduces_the_chapter`;
    - the real elbow ×2; the weight curl, grip strength and grasp chapter numbers;
    - bone bending, six freedoms, ligament bundles, joint balance ×2;
    - H2b's three hand targets.
  - **1 is a chapter number this round moves**, for the book pass. `the_tendons_and_forces_the_anatomy_chapter_singles_out` expects the medial triceps's tendon at 25.0 mm; it reads 23.7 mm, because its insertion now lies on the extended beak.
  - **No measured comparison newly fails.** `the_tissue_definition_belongs_to_the_arm` failed while the triceps' surface was carried with the beak, and passes now (section 3).
- **Chapter numbers that this round also moves** (in tests that already fail):
  - six freedoms, elbow to wrist 253.8 mm;
  - joint balance, the cut joint at 30° 29.55° (29.57).

**Tools.**
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `rustfmt --check` on this round's changed files: clean. The base's `elbow/seating.rs` and `main.rs` (line 462 on) differ, as before, and were not reformatted.
- `cargo run -p arm_builder -- --check`: passes (after the H2b merge and regeneration).
- `write_seating.py --check`: matches.
- `python3 tools/book/sources.py check`: 2,130 sources ok.
- `./book/build.sh`: built (WASM and mdBook). `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- Proofs: not touched.
- **The elbow and forearm suites** (`--include-ignored`) fail in the same functions as the base, the curl re-pinned since.

**After the last merge** (`2dd045a1`: the forearm share round, tissue round 19, hand H2c and the path-force fix; `models/arm/` regenerated by the builder):
- `arm_builder --check` passes.
- The elbow and forearm suites fail in the same functions; the rigs read as in section 4 to the printed digit.
- **Re-pinned quotes of the merged model** (re-run, pass):
  - the curl: fibre work 8.582 and 8.676 J, 889 and 2146 steps, peak 476 N, holding 262 N, cartilage 26.9 mJ;
  - the whole arm: stray 0.41°, fibre work 8.87 J; with stretching tendons 9.32 J;
  - the joined frame's ulna peak 1.72 µε (window 2 µε).
- **A new failure, not loosened.** `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (`tissue_muscles`): the long triceps' tissue body pulls 1.008 of its line muscle, against the test's 0.85–1.
  - It passed on this round's model before the merge, and the merged tissue round 19 changed the triceps' body. **(judgement)** The two together are the cause: the line muscle's insertion now lies on the extended beak.
  - It is listed for the lead.
- **The full workspace was not re-run after this merge** (the run above is from the merge before it).

## 7. For the owner

1. **The radius's path through the DRUJ.**
   - On the model's fixed axis, the radius passes up to 1.9 mm into the ulnar head mid-arc. The atlas's open joint did the same.
   - Should the DRUJ get cartilage contact, so that the lax joint's slides carry the radius round the head?
2. **The floor in the wrist fit.** A 0.38 mm floor costs 10–13 units, and AIC then prefers lengthening the radius. Should the CT's sub-cartilage spaces be read as segmentation artefacts? The DRUJ reads 0.12–0.28 mm and some carpal joints 0.07–0.20 mm.
3. **The radial head against the coronoid.** The atlas reads +3.6 SD against MULTIS's head-top rule and +2.1 SD against its rim plane, but −0.9 SD against Doornberg. Doornberg's full text decides the rule. A radius-placement unknown would then follow.
4. **Roth's released secant (0.67 against 0.38–0.66).** It runs on a rigid radius and depends on the forearm's axial paths. No fitted parameter reaches it.
5. **An olecranon–fossa contact.** The bony stop now lies about 3.5° beyond the model's extension limit. Should extension be limited by contact rather than by the joint's range?

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered | `biewener2019`, `baeyens2006`, `kim2011`, `matsuki2010`, `deschrijver2019`, `smithson2021`, `kahmann2023`, `markolf1998`, `shepard2001jbjs`, `markolf2000`, `pfaeffle2005`, `roth2021`, `solitro2021`, `orbay2021`, `lamas2023`, `miyamura2020`, `hong2021`, `andreassen2026data`, `doornberg2006`, `vanriet2007`, `multis-simtk`, `murray2002`, `cdc-normal-rom` | as registry |
| `ross2017` (not registered; a lead) | Ross M, Wiemann M, Peters SE, Benson R, Couzens GB (2017). The influence of cartilage thickness at the sigmoid notch on inclination at the distal radioulnar joint. Bone Joint J 99-B(3):369–375. doi:10.1302/0301-620X.99B3.38051. MRI, 100 wrists of 98 people (43 y, 16–67; 53 % men) | abstract page; no thickness values on it |
