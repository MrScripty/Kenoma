# Hand round H2l: the flexors' pulleys at the knuckles, the CMC lever transform's centre, the variants' thumb seat

Lane H, round H2l, 2026-11-29. Base: `feature/accurate-arm-baseline` at `4098c58d` (H2k merged), fast-forwarded; the base had no newer commit at the end. Inputs: `hand-h2k.md`, `hand-h2j.md` and `hand-h2i.md`, read in full. One research helper read the pulley and thumb-lever literature (sections 1.3 and 2.1); nothing it downloaded is committed.

**Labels.** *Measured*: a source's number, or printed by this round's runs (`cargo test --profile measure`, the scripts named). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it. **Timing:** the CPU limit was 45 W throughout; no solver cost or wall time is compared.

**Terms.** A **held pulley** is the model's stand-in for a tendon sheath across a joint: a cylinder on the joint's axis, radius the measured moment arm, with one path point either side; the tendon is held on it, so its length falls by the radius per radian. **c** is the point where H2h's transform takes Smutz's CMC levers to act. **FE / AA**: Crisco's flexion–extension and abduction–adduction axes.

## Summary

| Task | Outcome |
|---|---|
| 1. FPL's MCP break | **Found and fixed by anatomy.** Not a turn-window fault. FPL's two points beside its thumb MCP pulley lay 4 mm either side of the joint (the generic `joint_lead_m`), and with a 16.6 mm pulley at 28.2° of flexion the joint carried the point after the joint level with the point before it: the held cord's unrolled length passed through zero. `wrap.rs` spreads any rise along the axis over that unrolled length, so the slope became infinite there, and the length jumped by twice the rise (0.40 mm, from the MCP's sideways offset and abduction): 0.80 mm. The points now lie where the sheath holds FPL: from the A1 pulley's proximal edge, 1.98 mm before the joint, to the oblique pulley's distal edge, 20.40 mm beyond it (`gnanasekaran2018landmarks`, `gnanasekaran2018morph`; derived, the crease taken as the joint's line, judged). H2k's H2 test passes. |
| 1. Every hand path | **The same fault at the finger knuckles, fixed the same way.** A new test (`every_hand_path_is_continuous_over_every_joint_it_crosses`, 1,492 sweeps) found 85 breaks on the base: FDS, FDP and, through FDP, the lumbricals jumped 0.4–4.2 mm at 71–84° of MCP flexion (and two at the index's and ring's deviation). The 12 finger flexors are now held to the A2 pulley's distal edge, 0.59 of the proximal phalanx (`iruretagoiena2024a2us`, 36 fingers; derived). **0 breaks.** |
| 2. The transform's centre | **No measured basis exists in accessible text** (helper, section 2.1): Smutz's full text and per-specimen values are closed; no study measures thumb levers about Crisco- or Hollister-type axes; `kaufman1999thumb` measured none. **Derived instead:** c is the midpoint of the common perpendicular of Crisco's two axes, the point nearest both measured axes, which lies between the trapezium (FE) and the metacarpal (AA), 4.8 mm from each. H2h had moved that point onto MC1's long axis (judged), which put it 9.6 mm from the FE axis once the ray was seated. The lead's example, the FE-axis point nearest each tendon's line, was computed and rejected (17–20 mm from the joint; adductor −48 mm of adduction). Levers re-derived to a fixed point (3 rounds); T-M1 inverts with the same c and passes. |
| 2. Thumb tests | Tip CMC flexion capacity **+2.12 → +4.14 N·m** (asked 4.89: 2.3 → 1.2× short). Pinches 0.63 / 1.17 / 0.77 → **0.47 / 0.48 / 0.71 kg** (all fail; the palmar's 1.17 needed the CMC 31° out of its posture, now 4.9°); without the CMC's restraint 0.48 / 1.01 / 0.75 → **0 / 0 / 0 kg**. T-P3 1 → 1 of 10; T-P4 −1.78 → **−1.70 SD**; T-P5 −1.84 → **−1.69 SD**; `valerio2024` unchanged (+3.3…+11.6 SD); T-F2 unchanged. None loosened, nothing tuned (the rule was chosen before any test ran). |
| 3. Variant seats | `thumb_seat.py --variants` carries the default's ray, at its placement relative to the trapezium, onto each variant's trapezium: `carpus_seating_jr20_thumb.json` (`carpus-ct-bias`) and `_jr15_thumb.json` (`pisiform-atlas-seat`). TM space on them −3.12 / −2.54 → **0.54 mm**; both variants build; the TM test and the three continuity tests pass on both. |
| 4. Book | `arm/thumb.md` (two new sections, the check table, the shortfall list, next, leaves-out, summary), `accuracy/disagreements.md` (H2k's and H2l's counts, the wrist's H2k numbers, the thumb's entries), `arm/limits.md`; `book-pass-numbers.md` "H2l". |
| Default | **H1 stays the default.** Only arm.json's `hand` key changed this round, so no H1 number moved. |

## 1. The flexors' pulleys at the knuckles

### 1.1 The cause (measured; a scratch diagnostic, not committed)

Stepping FPL over the thumb MCP at the reference posture, with each held wrap re-run on its own (`biomech::wrap::wrap`):

| MCP flexion | Path length (mm) | Lever (mm) | MCP wrap: surface part (mm) | its first straight piece (mm) |
|---|---|---|---|---|
| 26.00° | 279.443 | 12.46 | −15.98 | 8.37 |
| 27.50° | 279.175 | 6.38 | −30.77 | 15.62 |
| 28.00° | 279.140 | 1.45 | −96.20 | 48.32 |
| **28.25°** | **278.336** | **−0.36** | **−439.84** | **219.81** |
| 28.50° | 278.331 | 2.66 | −68.49 | 34.05 |
| 30.00° | 278.097 | 13.01 | −18.56 | 8.95 |

The cam (Franko's curve) and the window were smooth throughout (cam angle = joint angle to 0.03°; extra length −0.07 mm). The held wrap is the fault:

- `around_cylinder` lays the cord on the unrolled cylinder as one straight line from the first point to the second, so its rise along the axis is spread over the unrolled length F = (lead-in) + r·arc + (lead-out). For a held cord on the concave side the arc is negative and grows with flexion.
- With the points 4 mm either side at radius 17.63 mm about a 16.63 mm pulley, F = 8.19 − 16.63 q mm (q the flexion from zero, rad), which vanishes at q = 0.4925 rad = 28.2°: the two points have come level about the axis.
- With a rise dz between the points (here 0.40 mm, from the 0.10 mm sideways offset and the MCP's abduction at the reference), the length is sign(F)·√(F² + dz²): it jumps by 2|dz| as F changes sign, and the lever falls as F/√(F² + dz²). H2k's 0.56 mm on the old seat is the same with a smaller rise.

The same scan over every H2 path and hand coordinate found the finger flexors' knuckles breaking at 71–84° (FDS, FDP, lumbricals 1 and 2 through FDP; 85 breaks in all), where the knuckle's 10 / 6 mm leads let the points meet before the 90° range end. The IP, PIP and DIP points also meet inside their ranges, but with no sideways offset there the rise is zero and the length stays continuous (it goes on falling at the pulley's rate).

### 1.2 What was not done

`wrap.rs` was left unchanged. A held cord's length must stay the integral of the pull's moment, and for straight pulls at tangent points that forces the unrolled-line rule, which has the singularity (any non-singular rule tried broke the length–lever consistency: carrying the rise on the straight pieces left the length's rate the radius while the pull's moment is the radius times the tilt's cosine, and H1's extensor indicis then stepped 0.0007 mm past its 0.05 mm lever at wrist deviation −12.5°; scaling the surface part by that cosine broke the rise's own derivative: 15 breaks). The singularity only arises where a model's points pass each other, which is the anatomical fault, so it is fixed in the anatomy.

### 1.3 The anatomy (helper, checked where marked)

| Source | Read | Subjects, method | Used |
|---|---|---|---|
| `gnanasekaran2018landmarks` | abstract | 55 fresh-frozen thumbs, sex not reported; from the skin creases | A1's proximal edge 1.98 (1.61) mm proximal of the MCP crease; the oblique pulley's proximal edge 15.72 (3.22) mm distal of it |
| `gnanasekaran2018morph` | full (CC BY-NC) | the same 55 thumbs | the oblique pulley's width 4.68 (1.13) mm; A1 5.06 (0.87), Av 5.38 (1.22), A2 6.04 (1.41) mm |
| `kim2005thumbpulley` | full | 22 formalin-fixed hands | A1 on the volar plate and the phalanx's base; Av over most of the shaft's proximal half; the oblique beyond; IP flexion fell only with A1, Av and the oblique all cut (why one held pulley stands for the three) |
| `doyle1977thumb` | abstract | cadaver | the classic A1 / oblique / A2 description; A1 or the oblique alone changed little |
| `valerocuevas2003` (registered) | full | 7 subjects, 5 F and 2 M, palpation | the thumb's proximal phalanx 40.3 (6.2) mm |
| `iruretagoiena2024a2us` | full (CC BY) | 36 fingers of 9 hands, 5 fresh-frozen arms, 77 (74–80) y, sex not reported; calliper and ultrasound | A2's distal edge 16.2 (1.8) mm from the phalanx's head of 39.5 (5.5) mm: 0.59 of the phalanx from its base (derived, pooled means) |

No open source places the fingers' palmar aponeurosis or A1 pulley on the bone (Doyle 1988, Lin 1989, Manske and Lesker 1983, Hauger 2000 and Phillips and Mass 1996 are abstracts without positions), so the finger flexors' point before the knuckle keeps its judged 10 mm.

### 1.4 The build (`crates/arm_builder/src/hand.rs`, `models/arm/spec.toml`)

- `HandTendonSpec.held`: by joint, `HeldSpec { before_mm, after_share }`: the point before the joint (mm along the bone; the joint's lead when absent) and the point after it as a share of the next bone's joint-to-joint length. The crossing's leads take them; the provenance records both.
- **FPL:** `held = { mcp_flexion = { before_mm = 1.98, after_share = 0.506 } }`: 1.98 mm before the joint and 20.40 / 40.3 = 0.506 of the phalanx after it. The crease is taken as the joint's line (judged).
- **FDS (8 slips) and FDP (4 slips):** `held = { mcp_flexion = { after_share = 0.59 } }`.
- **Unchanged:** every moment arm (the pulley radius and cams); the IP, PIP and DIP points; the extensors (their hood is not a flexor sheath) and the intrinsics.
- With the new points F stays positive over each range: at the thumb's MCP it reaches zero only at about 78° (range 60°).

### 1.5 Checks

- `hand_h2k.rs`: the H2 thumb test now passes (FPL's largest step 0.058 mm per 0.25°); the new all-paths test (every H2 muscle over every wrist and digit coordinate it crosses, at the reference and with each other coordinate of the same digit at 95% of either range end: 1,492 sweeps) **fails on the base with 85 breaks and passes now**.
- Before the centre change (task 2), the thumb tests moved only slightly with the new holds: tip / palmar / key 0.63 / 1.17 / 0.77 → 0.64 / 1.56 / 0.72 kg (the palmar again only with the CMC 30.7° out of the posture); T-P3's opposition medial cell 16.9 → 13.3 N (−0.55 → −1.07 SD, so 0 of 10 within 1 SD); T-P4, T-P5, `valerio2024` and T-F2 unchanged to the digits printed.

## 2. The transform's centre

### 2.1 A measured basis: searched, not found (helper)

| Candidate | Read | What it gives |
|---|---|---|
| `smutz1998` | abstract; values second-hand through `valerocuevas2003` | 7 fresh-frozen hands (5 M, 2 F per `goehler2010`), excursion slopes; no accessible text says where its CMC axes cross or how its angles were measured; per-specimen values not found. Means at both pinch postures are in `valerocuevas2003` Table 1 (e.g. the adductor −18.8 (15.4) mm abduction at key pinch, −22.4 (13.9) at opposition) |
| `kaufman1999thumb` | abstract | EMG and isometric force in 5 subjects; no moment arms measured |
| `hollister1992`, `giurintano1995` (registered) | abstracts | Hollister's fixed, offset axes; a model, not lever measurements |
| `wu2009thumb`, `wohlman2013` (registered) | full (helper) | models with Hollister-type axes whose paths are fitted to Smutz; not measurements |
| Ou 1979 (PhD, LSU) | abstract (PDF 403) | measured CMC moment arms of 8 tendons in 6 cadaver forearms, tabulated: a data request |
| `omokawa2000`, `marzke1999`, `philips2024` | abstracts | excursions after ligament sectioning, chimpanzees, arthroplasty: not usable |

No study measures thumb moment arms about Crisco- or Hollister-type axes, or excursion against the CMC's angle about them, in accessible text. Data requests added (`data-requests.md` 1.H2l).

### 2.2 The derivation (`tools/research/h2h/h2h_cmc_levers.py`, `CENTRE = "joint"`)

- **The rule.** Smutz's levers are about an intersecting description: axes through one centre. The model's measured axes do not meet. The intersecting description that best fits them is centred where it is nearest both: the midpoint of their common perpendicular. `crisco2015` and `hollister1992` place FE in the trapezium and AA in the metacarpal, so that point lies at the joint between the bones, 4.8 mm from each axis (they are 9.7 mm apart).
- **The axial part.** With c off MC1's long axis (7.0 mm), m_c's axial component is the model's own axial lever less e_L · ((c − p_rot) × F), so the lever about the axial rotation's own axis is unchanged.
- **T-M1** (`hand_h2.rs`, `smutz_projection`) inverts with the same c; its three-axis solve already took any c.
- **Alternatives, computed and kept as options:** `--long-axis` (H2h's: the same point moved onto MC1's long axis, 9.6 mm from FE, 4.9 mm from AA) and `--per-tendon` (the lead's example: for each muscle the FE-axis point nearest its line of action). The per-tendon points lie 17–20 mm from the long axis and 17 mm from the AA axis, outside both bones, and give the adductor −42.6 / −48.2 mm of abduction lever about AA; with no mechanical reading for an excursion measurement, it was rejected.
- **The choice was made before any test ran** (the script's three tables were printed first; then the default was written, rebuilt and tested).

| Muscle | Smutz F / A | Long axis (H2k) | **Joint (H2l)** | Per-tendon (rejected) | Joint, c −5 / +5 mm along e_L (FE) |
|---|---|---|---|---|---|
| FPL | +14.30 / +0.20 | +3.08 / −8.95 | **+9.05 / −5.95** | +9.94 / −12.23 | +9.88 / +8.22 |
| EPL | −8.07 / −9.50 | −18.85 / −8.53 | **−12.35 / −5.53** | −12.25 / −12.50 | −10.85 / −13.84 |
| EPB | −13.00 / +3.20 | −8.47 / +4.73 | **−1.62 / +7.83** | −3.50 / +11.11 | +0.31 / −3.54 |
| APL | −7.17 / +10.50 | −4.13 / +6.00 | **+0.95 / +8.30** | +5.45 / +17.79 | −0.55 / +2.45 |
| AdP oblique | +32.00 / −18.80 | −2.94 / −31.81 | **+2.86 / −28.91** | +5.50 / −42.62 | +5.07 / +0.65 |
| AdP transverse | +32.00 / −18.80 | −1.81 / −30.44 | **+3.35 / −27.86** | +8.68 / −48.16 | +5.94 / +0.75 |
| OP | +12.90 / +4.80 | +8.82 / −3.86 | **+14.03 / −1.25** | +13.78 / −5.84 | +16.88 / +11.17 |
| APB | +3.93 / +16.50 | +12.16 / +9.98 | **+18.04 / +12.93** | +18.97 / +5.38 | +20.04 / +16.04 |
| FPB superficial | +13.50 / +10.50 | +13.65 / +3.29 | **+19.42 / +6.18** | +21.92 / −8.11 | +21.43 / +17.40 |
| FPB deep | +13.50 / +10.50 | +12.27 / +1.66 | **+18.44 / +4.75** | +20.27 / −7.54 | +20.06 / +16.81 |

mm, about the model's Crisco FE / AA axes at the CMC's zero, after the fixed point (EPL, EPB and APL follow their own pulleys: 5 → 2 → 0 differences). The per-tendon column is from the first round (EPL, EPB and APL there within 1 mm of their fixed point); the ±5 mm columns are the fixed point's.

**Reading.** The H2k fall (4.3–5.5 mm of flexion for every muscle) came from c's distance from the FE axis, and that distance came from the judged projection onto the long axis, not from the seat. With c at the joint, every flexion lever lies within 2.4 mm of H2j's (MC1 inside the trapezium, c 4.1 mm from FE): FPL +1.6, EPB +2.3, APL −1.0, the rest within 1 mm. This is not the fault H2k removed coming back: the seat stays, and the rule is stated on the measured axes alone. It is still derived on an assumption (that Smutz's centre lay at the joint); Smutz's full text would test it.

### 2.3 The thumb tests, before and after (measured, measure profile)

"H2k" is H2k's final model (its report); "H2l" is this round's final model.

| Test | Measured | H2k | **H2l** | Verdict |
|---|---|---|---|---|
| T-M1 (`moment_arms_by_excursion_lie_within_the_measured_spread`) | Smutz within 2 SD | passes | passes (consistency, to 0.01 mm) | pass |
| CMC axes, conjunct rotation, thenar pronation, Franko's curves | | pass | pass, unchanged | pass |
| Tip pinch, CMC free | 5.80 (2.16) kg | 0.63 kg (−2.40); CMC −16.4° | **0.47 kg (−2.47)**; CMC 0.0° from the posture | fail |
| Palmar pinch, CMC free | 7.50 (2.29) kg | 1.17 kg (−2.76), CMC −31.3° (−2.41 Cooney SD) | **0.48 kg (−3.06)**, CMC −4.9° (−0.37 Cooney SD) | fail |
| Key pinch, CMC free | 8.45 (2.35) kg | 0.77 kg (−3.27) | **0.71 kg (−3.29)**; CMC 0.0° | fail |
| Pinches, no restraint | | 0.48 / 1.01 / 0.75 kg | **0.00 / 0.00 / 0.00 kg** | reported |
| CMC flexion the muscles give: tip / palmar / key (asked) | | +2.12 / +2.09 / +2.19 (4.89 / 6.49 / 5.31) | **+4.14 / +4.05 / +4.39: 1.18 / 1.60 / 1.21× short** | printed |
| MCP abduction they give, tip (asked +2.91) | | +0.81 | **+0.68 (4.3× short)** | printed |
| T-P3 cells within 1 SD (`valerocuevas2003`) | 10 | 1 (opposition medial −0.55) | **1** (key distal 48.7 N, −0.58) | fail |
| T-P4 area (`li2004block`) | 20,628 (7,747) N² | 6,821 (−1.78) | **7,483 (−1.70)**; flexion 41.0, abduction 70.7, extension 63.0, adduction 22.4 N | fail |
| T-P5 after the median block | 10,700 (4,474) N² | 2,451 (−1.84), 35.9 % kept | **3,141 (−1.69), 42.0 %** (paper 51.9) | fail |
| `valerio2024` F / Ab / Ad / E | 0.10 / 0.20 / 0.12 / 0.24 rad | 0.427 / 0.501 / 0.702 / 0.501 | unchanged | fail |
| `li2003thumbmotor` IP report, CMC free: F / E / Ab / Ad | 104.8 / 26.0 / 59.9 / 48.4 N | 5.6 / 15.2 / 36.0 / 11.0 | **10.5 / 19.0 / 27.8 / 16.5** | reported |
| T-F2 (the index) | | palmar 37.7, medial 2.2, dorsal 4.1 N | unchanged | fail |
| Index abduction | 26.8 (14.1) N | 21.7 N | unchanged | pass |

**T-P3 by cell** (N, CMC free; SD distance): key dorsal 15.1 (+1.89), palmar 15.1 (−1.80), **distal 48.7 (−0.58)**, medial 9.7 (−1.48), lateral 11.7 (−1.61); opposition dorsal 15.6 (+1.51), palmar 16.8 (−1.14), distal 7.7 (−1.42), medial 11.4 (−1.35), lateral 8.7 (−1.30).

**Cooney** (`cooney1981`, the CMC's measured pinch postures): the free pinches now stay in the measured posture (0.0, −4.9 and 0.0° of CMC flexion from it, within 0.4 SD); in H2k the tip pinch yielded 1.26 and the palmar 2.41 SD.

**Reading.**
- The CMC's flexion is now nearly balanced (1.2× short in the tip pinch), but the pinches did not rise: what binds now is elsewhere. In the tip pinch the MCP's sideways balance is 4.3× short (the judged axis, H2j section 3), and the index's extensors are at their ceilings (32 of 32 N, 34 of 34 N), as before.
- Without the CMC's restraint the muscles hold no pinch posture at all (0 kg; 0.5–1.0 kg in H2k). Holding CMC flexion or MCP abduction alone restores 4.6 N in the tip pinch; holding any other coordinate does not. Which balance gives way has not been traced further this round.
- The palmar pinch's H2k value (1.17 kg) needed the CMC 31° out of its measured posture; now it holds the posture at 0.48 kg.
- None of these is a pass, and none was tuned toward.

## 3. The variants' thumb seat (`tools/research/h2k/thumb_seat.py --variants`)

- **Rule (derived):** the first metacarpal articulates with the trapezium alone, and the Brown fit is a relation to the trapezium, so a variant carries the default's ray at the default's placement relative to its own trapezium (`relative_rotation`, `relative_translation` of `carpus_seating_h2k.json`). The script refuses a variant whose trapezium is turned from the default's (neither is).
- **Files:** `carpus_seating_jr20_thumb.json` and `carpus_seating_jr15_thumb.json`, written beside the inputs (which stay as `write_seating.py` writes them); `variants.toml` points `carpus-ct-bias` and `pisiform-atlas-seat` at them. `--variants --check` matches; the default's `--check` still matches.

| Seat | TM space, ray with the capitate | **Seated** | Ray moved |
|---|---|---|---|
| default (`_h2k`) | −2.537 mm | 0.545 mm | 7.44 mm |
| `carpus-ct-bias` (`_jr20_thumb`) | −3.121 mm | **0.545 mm** | 6.85 mm |
| `pisiform-atlas-seat` (`_jr15_thumb`) | −2.537 mm | **0.545 mm** | 7.44 mm |

(jr20's trapezium sits 2.5 mm from the default's, not turned; jr15's is the default's.) `KENOMA_VARIANTS=carpus-ct-bias,pisiform-atlas-seat arm_builder --variants` builds both; on each, `joint_round20::the_first_metacarpal_sits_on_the_trapezium_as_in_the_brown_database` passes (0.54 mm, −0.11 SD) and the three `hand_h2k` continuity tests pass.

## 4. For the owner and the lead

1. **The CMC's centre is derived, not measured** (section 2). It is the rule H2h started from before it projected the point onto the long axis. It brings the CMC's flexion close to balanced without raising any pinch; the pinches are now held back by the thumb MCP's judged sideways axis and the index's extensors.
2. **The thumb's levers now rest on two unread texts:** Smutz's full text (where his axes met) and Hollister 1995 (the MCP's sideways axis). Both are data requests.
3. **Unrestrained, the thumb holds no pinch posture** (section 2.3): a new diagnosis target for the hand lane.
4. **FPL's points are crease-based.** The thumb pulleys' edges come from an abstract measured from the skin creases, with the crease taken as the joint's line (judged). The full text of `gnanasekaran2018landmarks` is a data request.
5. **The IP, PIP and DIP points still pass each other** inside their ranges (with no sideways offset the path stays continuous). Laying them at A2/A4 (thumb: A2) edges would follow the same rule; not done.

## 5. Checks

Measure profile only, 45 W.

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, the final model, base `4098c58d`): **1,501 passed, 32 failed, 126 ignored.**
- **The 32 are H2k's base 32, unchanged in cause:** `atlas_arm` ×3 (Frey-Law; Pinter ×2); `atlas_forearm` ×7 (Delp ×3, the passive flexion moment, Holzbaur's men, across studies, the FCR/PL fibre ranges); `atlas_shoulder` ×1 (supraspinatus); `carpus_round4` (ECU's rotation trend); `carpus_round5` (FCU at 20°); `carpus_round6` ×2; `flexor_sharing` ×4 (LS1); `grasp` (the squeeze); `hand_h2` (T-F2); `hand_h2_grip` ×5 (the pinches, T-P3, T-P4, T-P5, `valerio2024`); `joint_round20` ×2 (carpal spaces, DRUJ); `nerves` ×2; `biomech_labs::arm_catchup` (the bent-wrist grip); `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental).
- **Gone:** H2k's `hand_h2k::the_thumb_muscles_paths_are_continuous_over_the_thumbs_ranges` (FPL's MCP break, fixed).
- **New, passing:** `hand_h2k::every_hand_path_is_continuous_over_every_joint_it_crosses` (1,492 sweeps; fails on the base with 85 breaks).
- No chapter-number test moved (only arm.json's `hand` key changed), so nothing was re-pinned.

**Other checks:**
- `cargo clippy --profile measure -p arm_builder -p biomech_arm --all-targets -- -D warnings`: clean; rustfmt on the changed Rust files.
- `arm_builder --check`: passes. `--volume --check`: not run (only arm.json's `hand` key changed; the volume does not read the hand).
- Data: `h2h_cmc_levers.py --check`: 0 differences; `h2g_thenar_map.py --check`: exit 0; `thumb_seat.py --check` and `--variants --check`: match.
- `python3 tools/book/sources.py check`: 2,492 sources ok.
- `./book/build.sh`: built (the usual mdbook-katex version warning). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.

## Sources

**New** (`reference/sources/hand-h2l.toml`): `gnanasekaran2018morph`, `gnanasekaran2018landmarks`, `kim2005thumbpulley`, `iruretagoiena2024a2us`, `kaufman1999thumb`, `doyle1977thumb`. Citations checked against Crossref except `kim2005thumbpulley` (as the helper read it).

**Used, already registered:** `franko2011`, `smutz1998`, `valerocuevas2003`, `crisco2015`, `hollister1992`, `giurintano1995`, `wu2009thumb`, `wohlman2013`, `kalshoven2024`, `valerio2024`, `li2004block`, `li2003thumbmotor`, `cooney1981`, `massywestropp2023`, `akhbari2019`, `doyle1988`.

**Read by the helper, not registered (leads):** `coronel2025us` (thumb pulley thicknesses, ultrasound), `zhong2022a1thumb`, `zhong2023a1`, `so2026a1` (A1/A2 lengths in the fingers), `schubert2012thumb`, `bayat2002thumb`, `schmidt1999fpl`, `zissimos1994`, `esplin1996`, `goehler2010`, `omokawa2000`, `marzke1999`, `philips2024`, Ou 1979.
