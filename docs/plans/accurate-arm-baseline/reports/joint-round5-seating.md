# Joint round 5: seating the elbow under valgus (R18h's follow-ups: the trochlea beyond its crests, the notch's tips, Solitro's rig as a closed chain, the radial head's travel, the seated curl)

Written on 2026-11-18 by one delegated implementation task (lane B), on branch `worktree-agent-a0eccc4cfca3f647a`. Base `feature/accurate-arm-baseline` at `f7f60017`, merged again at `1e289962` before hand-back. Specification: `r18h-elbow-followups.md` (R18h), and the owner's approval of 2026-11-18 of its six items. It follows `joint-round4-r17.md` (JR4) and `p20-real-elbow-139.md` (P20).

**Labels.** "Measured" numbers come from this round's runs. The logs are in this worktree's `tmp/runs/` and are not committed. **Derived** marks a value computed from sourced values plus a stated assumption. **Constructed** marks a shape no source gives. **(judgement)** marks a reading of the evidence. Machine load was 6–17 on 24 threads. Runs were made one at a time with `nice -n 10`.

## Summary

- **Built, all on by default** (the owner's rule: anatomy is not optional):
  1. **The trochlea beyond its crests.** The fitted profile now continues by a 2 mm curvature ramp, in both the atlas and the seated elbow (`Profile::ramp`, `HumeroulnarDefinition::profile_ramp`). Before, it continued as a cone, whose curvature jumps at the crest.
  2. **The notch's tips are capped.** The seated notch's built incongruity is now at most 0.3 mm towards the coronoid and olecranon tips, edges included (`NotchIncongruity::tip_cap`, `eckstein1993`). Before, it was up to 1.0 mm at the tips and 2.45 mm at the corners.
  3. **Seating: the large-strain cartilage law** (`bei2004`, equation 2), for the seated elbow's two joints. With the linear law, the olecranon tip sank through the whole cartilage (to 140 % of its thickness) before the ulna slid off. That was the 56° give-way.
  4. **The annular ring gets a damper**: 0.5 N·s/mm, the same as every other elbow ligament (`rahman2018mcl`). This brings the seated curl's stray with the play on from 0.71° to 0.18°.
  5. **Solitro's rig as a closed chain**, in `tests/real_elbow_round5.rs`.
  6. **T5 is now decided** unloaded and at 10 N per muscle. The 40 and 80 N runs are leads.
- **Acceptance results:**
  - **Solitro's rig, anterior bundle cut: FAIL.**
    - Closed chain, hinge height held: with the light hanging weight (1.5 kg) the joint gives way at 4.5 N·m. With the heavy one (5 kg) it holds, but the slope is **0.56 N·m/°**, against 1.26 (0.94–1.58) and R18h's series-corrected 1.6–1.8. It is 10.4° above intact at 5 N·m (band 4.9–10.1), and the posterior bundle carries 174 N (failure 158.9 N).
    - Hinge height free: no rig balances. With the weight on the joint, the humerus falls over the elbow. With the weight carried by the actuator, flexion has nothing to hold it.
  - **Intact slope: 1.47–1.50 N·m/°.** That is inside `solitro2021`'s 1.52 ± 0.51, but below R18h's series-corrected 2.0–2.4.
  - **T5 (`kim2011`): PASS.** The head travels 1.18 mm unloaded and 1.17 mm at 10 N. The leads at 40 and 80 N are 1.59 and 2.44 mm, against `galik2007`'s 2.1 mm.
  - **Geyer: still FAIL.** The offset changes by 2.86 mm (band 0.8–2.6).
  - **T4: still FAIL.** The mean radial share is 35.1 % (band 50–60).
  - **T1 at 90° under 100 N, T2 and T6: worse than JR4.** See section 4.
  - **The seated curl's stray:** 0.185° with the damped play, against 0.097° rigid. It was 0.669° in JR4.
  - **P20:** with the ramp, the lab's first search balances at every degree from 140° to 10° and back.

## 1. The trochlea beyond its crests (owner's item 1)

**What changed.** `biomech::joint::contact::Profile` has a new field, `ramp`.

- **Inside the fitted range** (|u| ≤ 1), nothing changes.
- **With `ramp` = 0,** the profile runs straight on, as before.
- **With `ramp` = l > 0,** the second derivative falls linearly from its end value r₂ to 0 over a distance x = l past the end:

  r = r₀ + r₁ x + r₂ (x²/2 − x³/(6l))

  After that the profile runs straight on with slope r₁ + r₂ l/2.

Radius, slope and second derivative are then continuous (C²). This is R18h's Lean statement 2. The unit test `a_curvature_ramp_continues_the_profile_smoothly_to_the_second_derivative` checks continuity at both ends, the derivatives by finite differences, and the linear fall.

**The length, 2 mm** (`elbow-spec.toml [fit] profile_ramp_mm`; R18h derives 1–2 mm). It is taken because it follows the atlas bone best. Bone radii past the ends (computed here: the profile less the 0.96 mm of trochlear cartilage, against R18h's atlas bins):

| Past the end | Straight (before) | l = 1 mm | l = 1.5 mm | **l = 2 mm** | Atlas median (max) |
|---|---|---|---|---|---|
| lateral +1 mm | 9.44 | 9.41 | 9.41 | **9.41** | 9.5 (10.2) |
| lateral +2 mm | 9.36 | 9.17 | 9.12 | **9.09** | 8.7 (10.4) |
| medial −1 to −3 mm | 12.66–12.77 | 12.66–12.69 | 12.65–12.67 | **12.63–12.66** | 12.3–12.6 (13.0–13.1) |

- **Laterally,** the ramp turns the surface down into the capitulotrochlear groove. The cone did not.
- **Medially,** the flange stays flat, as the atlas does for about 3 mm.

**Where it applies.** Both elbows: `elbow.json` and `elbow-seated.json`, written by `arm_builder`. It also applies to the cartilage layers' bone profile and to the joints lab's drawing.

**What it changed** (re-measured):

| Quantity | Before | After |
|---|---|---|
| Atlas elbow, anterior bundle cut, 2 N·m valgus at 30° / 60° / 90° / 120° | 29.23 / 13.46 / 8.54 / 4.29° | **29.31 / 13.47 / 8.53 / 4.29°** |
| Atlas elbow, intact varus at 60° | −3.68° | **−3.69°** |
| Atlas elbow, intact valgus, all angles; the atlas 2 kg curl's pinned numbers | | unchanged to the digits quoted |
| `real-elbow` lab, 2 kg, 140° → 10° → 140°, first search only (second try disabled for the check) | fails at 140 → 139° | **balances at every degree** |
| Seated elbow, Solitro's rig (section 3), ramp against straight, all else as now | | slopes within 0.02 N·m/°, angles within 0.4° |

- **The `biomech_labs` tests** (`joints.rs`) were changed to the new atlas values. They were failing on 29.23°.
- **P20's second try** (`RealElbowLab::settled`) is kept. It now never fires in that sweep. Remove it or keep it: the owner's choice.

## 2. Why the seated ulna left its seat under valgus (owner's items 2 and 1b)

### 2.1 What the logs show

The run is the joint-round-4 rig: the humerus fixed, flexion held at 90°, the anterior bundle cut, capsule and LCL on. The model is JR4's: linear cartilage, the uncapped notch, the straight continuation. A diagnostic test logged the ulna's slides and every patch point of the notch in contact.

| Moment | Valgus | Slides ant / prox / lat (mm) | Humero-ulnar | Radiocapitellar | Posterior bundle | Notch in contact |
|---|---|---|---|---|---|---|
| 0.5 N·m | +4.45° | +0.78 / −0.54 / +0.33 | 21 N | 15 N | 15 N | the olecranon tip's column only, rows 2–6 of 16 (medial half), 0.14 mm deep |
| 2.5 N·m | +7.56° | +1.47 / −1.36 / +0.15 | 99 N | 74 N | 74 N | the same edge, 0.63 mm |
| 4.5 N·m | +11.86° | +2.59 / −2.57 / −0.60 | 180 N | 128 N | 153 N (20 %) | the same edge, **1.37 mm (73 % of the 1.87 mm of combined cartilage)** |
| 5.0 N·m | **+56.08°** | −0.37 / −4.14 / **−14.0** | 422 N | **0** | 411 N | rows 8–12, **2.62 mm deep (140 % of the cartilage)** |

**The mechanism (judgement from the logs).**

- **The couple.** With the anterior bundle cut, the valgus moment is carried by two forces about 24 mm apart, both along the forearm. The radial head pushes on the capitellum laterally. The olecranon tip hooks behind the trochlea medially (the medial half of its last column).
- **The hook is shallow.** The model's notch wraps 191° of arc, so the tip lies only about 5° past the trochlea's equator. Its contact force is nearly square to the pull, and it takes the pull only by sinking in.
- **With the linear foundation, nothing stops it sinking.** Its pressure is S·d/h at any depth d. By 5 N·m the tip had gone through the cartilage into what would be bone. The posterior bundle, stretched 20–49 %, then pulled the olecranon 14 mm medially, off the trochlea, onto the straight continuation beyond the medial crest. That is the 56° "opening".
- **This confirms R18h's computed check.** A rigid notch blocks the turn about the radiocapitellar contact within 1°. The model's ulna could turn only because the notch passed into the trochlea.

**What keeps a real elbow seated (from the anatomy and research).**

- **Cartilage cannot be compressed through its thickness.** Bone lies under it. `bei2004` (read in full) gives the elastic foundation's large-strain form, p = −S ln(1 − d/h), for that reason. It rises without bound as d → h. `rahman2018mcl` uses the same form for the elbow.
- **The cartilage at the posterior trochlea is thin**, 0.13–0.16 mm (`misir2021`). The model's uniform 1.87 mm combined layer is softer there than the real joint, which bears bone-close.
- **The rig's chain.** In Solitro's rig the forearm's height and pitch were held (section 3).

### 2.2 What was changed

1. **The seated elbow's cartilage uses the large-strain law** (`elbow-spec.toml [seated] large_strain`, both joints).
   - The atlas elbow keeps the linear law. Its chapter numbers would change, so this is left to the owner.
   - The two laws differ by under 10 % below 18 % of the thickness.
2. **The notch's tip cap.** Beyond each contact sector's middle (55° and 150° of the arc), towards the tips, the gap is held at or below 0.3 mm, edges included (`eckstein1993`, read in full: "front and back < 0.3 mm everywhere" at 10 N). The gap is zero at the sectors' middles, so the cap has no step. Between the middles the shape is R15's.

### 2.3 The result, one change at a time (the open chain and the closed chain of section 3)

| Seated elbow | Open chain, intact slope | Open chain, cut: slope; at 5 N·m above intact; PB at 5 N·m | Closed chain (height held), light hanging, cut | Closed chain, heavy hanging, cut |
|---|---|---|---|---|
| JR4's (linear, uncapped, straight) | 1.16 | gives way at 5 N·m (54.6°; 411 N) | gives way (53.6°) | 0.49; 12.1°; 184 N |
| + ramp + cap, linear law | 1.41 | gives way at 4.5 N·m (44.5°) | gives way | gives way (56.2°) |
| + ramp, large strain, uncapped | 1.24 | 0.59; 10.8°; 169 N | gives way | 0.57; 10.9°; 173 N |
| **This round's default** (ramp + cap + large strain) | **1.49** | **0.54; 10.7°; 177 N** | **gives way at 4.5 N·m (45.0°)** | **0.56; 10.4°; 174 N** |
| same, straight instead of the ramp | 1.49 | 0.55; 10.6°; 176 N | gives way | 0.56; 10.3°; 173 N |
| same, radius rigid | – | 0.58; 10.4°; 180 N | gives way | 0.61; 9.7°; 169 N |
| same, stiffer capsule (`capsule_lead`) | – | 0.57; 10.3°; 169 N | gives way | 0.56; 10.3°; 173 N |
| same, extensor origin added | – | 0.54; 9.3°; 177 N | gives way | 0.55; 9.0°; 174 N |
| sensitivity only: half the cartilage thickness | 1.64 | 0.71; 8.5°; 157 N | 0.52; 10.7° | 0.71; 8.3° |

**Reading (judgement).**

- **The give-way of the open chain is gone.** With the large-strain law the olecranon tip cannot pass through the cartilage, and the cut joint holds to 5 N·m.
- **The cap brings the intact slope to 1.49 N·m/°**, against `solitro2021`'s 1.52.
- **The cut joint's slope stays near 0.55 N·m/°,** under half of what was measured. The opening is still mostly the olecranon tip's shallow hook sliding and sinking, with the ulna moving 2–3 mm along the forearm and distally. The posterior bundle is stretched to 19–24 %, past its derived 9.4 % failure strain.
- **No structure tried (capsule, extensor origin, rigid radius) lifts the slope by more than 0.05.**
- **Halving the cartilage** (as the measured thin posterior trochlea would suggest) lifts it to 0.71. The cartilage's local thickness is therefore a lead, not a fix.
- **The model's notch is too shallow a hook, or the joint has a restraint the model lacks (judgement).** The next steps are the notch's arc and tip geometry against measured values, and the cartilage's thickness map (`misir2021`). Neither is in this round.

## 3. Solitro's rig as a closed chain (owner's item 3)

`tests/real_elbow_round5.rs::solitro_rig_as_a_closed_chain` (ignored; about 2 s).

**The rig, as R18h read it from `solitro2021`'s Figure 1:**

- **The vertical.** It is the humerus's long axis: shoulder centre to elbow centre, made square to the flexion axis. Gravity acts along it.
- **The humerus.** Its joints are replaced. It turns about the vertical (the actuator; the valgus torque acts on this coordinate) and about a medio-lateral axis through a pivot 0.175 m above the elbow centre. R18h gives 0.15–0.20 m; the middle is taken.
  - When the hinge's height is free, the humerus also slides along the vertical.
  - Humerus and pot weigh R18h's derived bracket: 1.5 kg 0.05 m below the pivot, or 5 kg 0.15 m below it. This is a body force; the model's whole-limb humerus mass is set aside.
- **The stage.** It is a stiff spring element on the ulna (1e7 N/m, 1e4 N·m/rad). It holds the height of the forearm's potted point (the wrist centre) and the forearm axis's direction, that is, its pitch and its turn about the vertical. The forearm stays free to slide horizontally and to turn about its own axis.
- **Other settings.** Forearm rotation neutral and held (potted). Forearm weight on the stage (not modelled). Flexion free. Capsule and LCL on, no muscles. The seated default play is free.
- **Loading.** The test starts at the 90° open-chain rest, balances the rig, then applies 0.5–5 N·m in steps of 0.5. The slope is a least-squares fit over 0.5–5 N·m.

**Results** (this round's seated elbow):

| Rig | Intact slope | Anterior bundle cut: slope; at 5 N·m above intact 0.5 N·m; PB at 5 N·m | Verdict (cut) |
|---|---|---|---|
| Open chain, flexion held (JR4's rig, for comparison) | 1.49 | 0.54; 10.7°; 177 N | FAIL |
| Closed, height held, 1.5 kg at 0.05 m | 1.47 | gives way between 4.0 and 4.5 N·m (45.0°) | **FAIL** |
| Closed, height held, 5 kg at 0.15 m | 1.50 | 0.56; 10.4°; 174 N | **FAIL** (slope, angle, PB) |
| Closed, height free, 1.5 or 5 kg | – | the rig's rest has the humerus fallen over the elbow (−162° to −169° of flexion) | **FAIL**: no test |
| Closed, height free, weight carried by the actuator | no balance at rest | no balance at 0.5 N·m | **FAIL**: no test |

- **The bands:** `solitro2021` cut 1.26 ± 0.32 (0.94–1.58), intact 1.52 ± 0.51. R18h's series-corrected estimate is 1.6–1.8 cut and 2.0–2.4 intact; it is derived from `verbruggen2007` with assumed lengths, and the model's bones are rigid, so its slope is the joint's own. The angle at 5 N·m above intact 0.5 N·m: 4.9–10.1°. Posterior bundle below 158.9 N (`vantrigt2021`).
- **The joint's valgus coordinate and the actuator's turn agree within 0.04°.**

**What the closed chain shows.**

- **Height held.** As valgus is applied the humerus swings about its pivot: flexion changes by −10° at 4 N·m with the light weight. With the forearm's height and pitch held, the swing forces the joint to distract vertically by about L(1 − cos φ) (R18h section 5). The ulna moves 3.8 mm distally, and the posterior bundle is stretched to 19 % before the give-way. The heavier pendulum (0.13 N·m/°, derived by R18h) restrains the swing enough to hold.
- **Height free.** No rig balances (computed here). If the weight bears on the joint, the humerus becomes an inverted pendulum standing on the elbow and falls over. If the actuator carries the weight (load control at the fixture's weight), flexion has nothing to hold it, as in JR4's flexion-free rig.
- **Reading of the rig (judgement).** Solitro's specimens held 90°, so Solitro's axial channel very probably held position. That is R18h's first reading, and it is the reading asserted here.

## 4. Re-measured tests on the seated elbow (owner's items 4–6)

The default play is on throughout (item 5: the play stays on).

| Test | JR4 | **This round** |
|---|---|---|
| **T5 (`kim2011`, 1.17 ± 0.56 mm)**, deciding: unloaded / 10 N | 1.22 / 1.21 pass | **1.18 / 1.17 pass** |
| T5 leads, not failures: 40 / 80 N against `galik2007`'s 2.1 mm (tendon loads not read) | 1.76 / 2.64 (FAIL) | **1.59 / 2.44** (−0.51 / +0.34 mm from Galik) |
| Geyer: change from supination to pronation (0.8–2.6 mm) | 2.96 FAIL | **2.86 FAIL** |
| Geyer: offset in supination / neutral / pronation (+2.4 [1.5–3.2] / – / +0.7 [0.3–1.4]) | +0.52 / −0.43 / −2.43 | **+0.48 / −0.43 / −2.38 FAIL** |
| T4: mean radial share (50–60 %) | 37.6 % FAIL | **35.1 % FAIL** |
| T1: 100 N, at the seat / at 90° (≤ 20°) | 9.2° pass / 19.6° pass | **6.0° pass / 23.9° FAIL** |
| T1: unloaded | 30.4° FAIL | 30.4° FAIL (rim) |
| T2: bearing ≤ 20° at 100 N | neutral at 30° and 90°, +45° at 30° | **neutral at 30° only** (FAIL) |
| T2: area larger pronated than supinated | pass | pass (49 > 22; 41 > 26 mm²) |
| T3 over the outline: 10 N (5–20 %) / 1280 N (55–80 %) | 6.7–18.6 / 60.0–65.2 % pass | **4.2–14.8 / 57.3–62.8 % pass** |
| T3 whole patch, 1280 N (round 3's criterion) | 54.7 % FAIL | 52.6 % FAIL |
| T6: ulnotrochlear area 44–110 mm² | 2 of 12 over | **7 of 12 over** (141–176 mm² at 0° and +45° rotation, 30–90°) FAIL |
| Roth rig, anterior bundle released, slides free: secant (0.38–0.66) | | 0.46 pass (none); 0.31 FAIL (`pb_wrap`) |
| `real_elbow_seating.rs` (ignored included) | 7 pass, 2 fail | 7 pass, 2 fail (carrying angle, forearm axis; unchanged) |
| `real_elbow.rs` with `ELBOW_DEFINITION=seated` | 1 pass, 7 fail | 1 pass, 7 fail (the same seven) |

**T1, T2 and T6 got worse (judgement, not separated by runs).** The tip cap closes up to 2 mm of gap at the notch's corners, so more of the notch touches: the larger ulnotrochlear areas of T6. The large-strain law makes the deepest contacts stiffer. Both shift load between the notch and the radial head. Which change moves T1 at 90° from 19.6° to 23.9° was not run separately.

**T5's test changed** (the owner's decision of 2026-11-18; R18h section 4). Only the unloaded and 10 N runs decide, against `kim2011`. The 40 and 80 N runs are printed as leads beside `galik2007` (`real_elbow_round4.rs::t5_head_travel_with_the_muscles_acting`). The test now passes.

### 4.1 The seated 2 kg curl (owner's item 5)

| | JR4, play | JR4, rigid | This round, play without a damper | **This round, play with the ring's damper (default)** | This round, rigid |
|---|---|---|---|---|---|
| Largest stray from the wanted bend | 0.669° | 0.110° | 0.712° | **0.185°** | 0.097° |
| Steps / wall time | 3499 / 100 s | 2253 / 69 s | 3342 / 42 s | **2755 / 35 s** | 1719 / 20 s |
| Fibre work | 9.430 J | 9.259 J | 9.356 J | **9.369 J** | 9.199 J |
| Peak joint force (ulnar / radial) | 368 (323 / 69) N | 371 (266 / 132) N | 363 (270 / 110) N | **354 (253 / 120) N** | 370 (250 / 146) N |
| Holding force at the end | 263 N | 255 N | 249 N | **249 N** | 246 N |
| Largest slide / turn | 2.42 mm / 9.1° | 2.06 mm / 7.3° | 2.04 mm / 5.4° | **2.05 mm / 5.1°** | 1.88 mm / 4.0° |
| Deepest cartilage overlap | 67.9 % | 66.5 % | 61.3 % | **62.9 %** | 56.6 % |

**The cause of the stray.**

- **The play's ring was the only undamped spring in the elbow.** The radius, carrying the hand and the 2 kg weight (about 2.9 kg), could ring in its 25.8 N/mm ring at about 15 Hz (derived) while the tracking controller acts on flexion alone.
- **The fix.** The annular ligament now carries the parallel damper every other elbow ligament has: 0.5 N·s/mm (`rahman2018mcl`, read in full; `[ligament_law]`), on the head's speed square to the forearm's axis relative to the ulna. It acts only in motion, so no static result changes.
- **What remains.** The stray falls to 0.185°. It is still about twice the rigid radius's.

## 5. Values, sources and labels

- **Measured:**
  - `eckstein1993` (full): under 0.3 mm at the front and back of the notch, the tip cap.
  - `bei2004` (full): the large-strain foundation law.
  - `rahman2018mcl` (full): the 0.5 N·s/mm ligament damper.
  - `solitro2021` (full): the rig and the bands.
  - `kim2011` (abstract; proposed by R16/R17): T5.
  - `galik2007` (abstract): T5's lead.
- **Derived (R18h):** the 1–2 mm ramp; the 0.15–0.20 m pivot; the 1.5–5 kg at 0.05–0.15 m hanging weight; the series-corrected 1.6–2.4 N·m/°.
- **Chosen:** the ramp's 2 mm (the atlas comparison in section 1); the pivot's 0.175 m; the stage's stiffness; the rig's forearm weight left out.
- **Constructed:** the ramp's shape, the cap's region (beyond the sectors' middles), and the damper on both slide directions.
- **Register:** `elbow-spec.toml:fit.profile_ramp_mm` added. The `seated.incongruity.*` and `seated.radial_play.*` entries were extended. `sources.py check` passes.
- **No new sources.** Every id above is in the registry or proposed by R16–R18h.

## 6. Checks

- **`arm_builder`:** rebuilt three times.
  - `elbow.json` gains `profile_ramp` and a provenance entry.
  - `elbow-seated.json` gains the ramp, the tip cap, `large_strain = true` for both joints, the ring's damper and two provenance entries.
  - `elbow-seated-report.md`: one line.
  - Nothing else changes.
- **Unit tests:** pass. They cover the ramp (`contact.rs`), the tip cap (`elbow_incongruity.rs`) and the definitions (`real_elbow_round5.rs`).
- **Workspace** (release, `--no-fail-fast`, all crates but `kenoma_desktop`): 1,017 passed, 4 failed, all known (wrist strength, supraspinatus fibre range, the atlas 2 kg curl, `a_muscle_held_at_both_ends…`). The first run also failed the new ramp unit test on a too-tight tolerance; it was fixed and rerun.
- **clippy** (`biomech`, `biomech_arm`, `arm_builder`, `biomech_labs`, all targets): clean. **rustfmt**: run on the changed files.
- **`./book/build.sh`:** built. **`sources.py check`:** passes.
- **labcheck:** 100 laboratories, 0 failed.

## 7. For the owner

1. **The atlas elbow's cartilage law.** Adopt the large-strain law for the atlas elbow too? It is anatomically right, but it changes the chapter's numbers.
2. **The cut joint's slope stays at 0.55 N·m/°,** against 1.26 measured. The give-way is gone and the intact slope matches. The remaining compliance is the olecranon tip's shallow hook. Next: a research round on the notch's arc and tip geometry, and on the trochlea's cartilage thickness map (`misir2021`: 0.13–0.16 mm posteriorly), before any model change.
3. **The closed chain with the hinge's height free cannot be balanced.** Solitro's axial channel was very probably in position control. Assert only the height-held rig?
4. **T1 at 90°, T2 and T6 got worse** with the tip cap and the large-strain law: 7 of 12 ulnotrochlear areas over 110 mm².
5. **P20's second try in the lab** is no longer needed in the 1° sweep. Keep it or remove it?
