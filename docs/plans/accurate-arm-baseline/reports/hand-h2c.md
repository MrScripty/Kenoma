# Hand round H2c: a measured grip posture, the thumb's anatomical zero, T-F2 like for like

Lane H, round H2c, 2026-11-28. Base: `feature/accurate-arm-baseline` at `c039c99c` (H2b merged), merged forward to `af85a62f` before the checks. Inputs: `hand-h2b.md`, `hand-h2-build.md`, `r22c-hand-h2.md`.

The lead's decisions, under the owner's rules:
1. T-F2 is not made a lower bound. Check that its comparison is like for like, and fix model causes with measured values.
2. The grip posture is measured, not judged. Then re-run T-G1 and the 8.5 kg curl.
3. Re-zero the thumb at a sourced anatomical neutral, set measured ranges, and pose and run the pinches.
4. If H2 then meets every measured test and runs the curl, make it the default.

**Labels.**
- **Measured:** numbers printed by this round's runs (`cargo test --profile measure -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`).
- **Computed here:** this round's arithmetic. The scripts are named where used.
- **Derived:** computed from sourced values plus a stated assumption.
- **Judgement:** no source gives the value.
- Registry ids are in `reference/sources/`. New ones are in `hand-h2c.toml` (table at the end).

One helper read the literature (told not to fork; it did not). Its findings were checked against the text wherever a number is used.

## Summary

| Decision | Outcome |
|---|---|
| 1. T-F2, like for like | **Two unlike conditions fixed:**<br>– the subjects' wrists were in **full extension** (`valerocuevas1998`, Methods); the model's was straight;<br>– the sideways moment arms at the index MCP were `lee2015-finger`'s **model-derived** values; now `an1983`'s **measured** ones, as `valerocuevas1998` lists them.<br>**Still fails in four of five directions:** palmar 37.5 N (+2.4 SD), distal 19.7 (−0.5, passes), medial 2.1 (−2.7), lateral 8.0 (−1.4), dorsal 4.1 (−2.2).<br>**Causes, computed (section 1):**<br>– medial and lateral: even with every index muscle on that side at full capacity and nothing else balanced, the model holds at most 8.5 and 9.0 N. A sideways fingertip force has a 75.7 mm lever about the knuckle's deviation axis;<br>– palmar: the long flexors' slips are 1.4–2.2 times Holzbaur's. With Holzbaur's slip forces palmar is 19.2 N (−2.1 SD). The totals belong to the forearm-share round.<br>No open measured source settles the MCP's deviation axis, the load-dependence of the extensor network's shares, or the interossei's in vivo strength. |
| 2. Measured grip posture | **Done.** `shimawaki2019` (CT, 10 men, CC BY), interpolated to the 48 mm handle. Fitted to the pads, every phalanx lies within 2.4 mm of the handle (RMS 1.5 mm). The contacts push within their friction cones (μ 0.45).<br>**T-G1 passes:** 325 N against 402.1 (131.4) N, −0.59 SD (was 140 N, −2.0 SD). 40° of wrist flexion is 28 % weaker (R22c: about 27 %).<br>**The curl's squeeze is within reach:** the law asks 155 N; the fingers hold 279 N with the wrist straight (was 116 N).<br>**The dynamic 8.5 kg curl was not run on H2:** the grip law's planner and controller still steer only H1's grasp coordinate (section 2.4). |
| 3. Thumb zero, ranges, pinches | **The zero is re-set:** the ISB's first-CMC neutral (`wu-isb-upper-limb-2005`): the metacarpal's frame aligned with the trapezium's. The long axes align to 0.00°, with 7.9° of axial turn left. It lies within `kalshoven2024`'s 0 N·m neutral.<br>**Fixed on the way:** the trapezium's frame and FE axis are now laid on the hand (CT second metacarpal) rather than on the atlas's first metacarpal. The atlas draws that metacarpal 17.6° from where the CT's would lie.<br>**Ranges:** MCP and IP from `barakat2013` (100 adults); CMC is `kalshoven2024`'s passive range halved about the neutral.<br>**Pinches posed from measured postures, and run as targets: all three fail.** The thumb's pad cannot reach the index's: it stays 29–41 mm off, and over a ±80° grid of CMC angles the nearest is 26 mm (section 3). |
| 4. Default | **H1 stays the default.** T-F2 and the pinches fail, and the curl has not run on H2. `arm.json` changes only in its `hand` key. The grasp, grip-law and curl numbers do not move (section 4). |

## 1. T-F2: Valero-Cuevas's fingertip forces

### 1.1 Is the comparison like for like? (`valerocuevas1998`, read in full by the helper; numbers checked)

| Condition | Paper | Model before | Model now |
|---|---|---|---|
| Finger posture | MCP 45°, PIP 45°, DIP 10°, ab/adduction neutral | same | same |
| Wrist | **full extension**, neutral deviation; forearm in a trough, the hand round a fixed dowel | the arm's reference pose (wrist −0.2°, deviation 2.5°) | at the end of the model's measured extension range, 79° (`moromizato2016`), undeviated |
| Direction frame | four directions square to the distal phalanx and one along it; lateral is the key pinch's (radial) | the distal phalanx's frame, medial towards the middle finger | unchanged (it matches) |
| Effort | three maximal voluntary trials per direction, random order, the largest kept; the force kept within 16° of the target | the largest force any muscle pattern holds, each muscle at most its capacity | unchanged. Valero-Cuevas computed his model the same way. |
| Subjects | 8, 27 (6) y; sex not stated | — | — |

- **Muscles used:** the paper records that medial and lateral forces "used all muscles including significant co-excitation of interossei", which a maximal-force model cannot reproduce. That is a statement about his model's limits, not about the measurement (lead's decision 1).
- **Only the wrist was unlike.** It is now fixed in the test.
- **His own models, for scale** (Table 3, palmar / distal / medial / lateral / dorsal, N):
  - nominal (35 N/cm², `an1979`'s PCSA): 17.3, 17.4, 15.0, 27.2, 4.1;
  - adjusted (five of seven PCSAs and six of 15 moment arms changed): 24.2, 38.9, 23.7, 32.1, 6.9.

### 1.2 Moment arms: measured over model

- **The source.** `valerocuevas1998`'s Table 1 lists `an1983`'s index moment arms. The text says they were "measured from a single fresh cadaver"; the register lists `an1983` as 7 specimens, and which is right is not settled here.
- **The intrinsics** already used them (DI 6.77, PI 4.08, lumbrical 3.84 mm).
- **The extrinsic tendons' sideways arms** were `lee2015-finger`'s. That paper derives them in its model from `an1979`'s attachments. The measured values now replace them (radial +):

| Tendon | Before (`lee2015-finger`, model) | Now (`an1983` via `valerocuevas1998`) |
|---|---|---|
| FDS index (both parts) | +2.2 mm | −1.45 mm (Table 2: "0.5 FDP (An et al., 1983)"; whether An measured the ratio is not stated) |
| FDP index | −2.8 | −2.90 |
| ED index | +2.5 | +1.19 |
| EI | 0 (none) | −0.30 |

**Effect:** medial 0.9 → 2.5 N with the wrist straight. Nothing else moved by more than 0.6 N.

### 1.3 Results (measured; wrist at 79° of extension)

| Direction | Measured | H2b (wrist straight) | H2c | SD off | Saturated muscles |
|---|---|---|---|---|---|
| Palmar | 27.9 (4.1) | 34.1 | **37.5** | +2.4 | FDP 95, FDS 95 of 95 N |
| Distal | 24.3 (8.3) | 18.7 | **19.7** | −0.5 ✓ | PI1 45, lumbrical 6 |
| Medial | 22.9 (7.8) | 0.9 | **2.1** | −2.7 | — (PI1 35, ED 41, EI 25) |
| Lateral | 14.7 (4.8) | 8.8 | **8.0** | −1.4 | DI1 90, ED 41 |
| Dorsal | 7.5 (1.5) | 5.0 | **4.1** | −2.2 | ED 41, EI 25 |

Extending the wrist shortens the extensors (ED's capacity 46 → 41 N) and keeps the flexors on their plateau. So the like-for-like wrist raises palmar and lowers dorsal: **both directions move further from the measurement.**

### 1.4 The causes in the model (computed here, in the test's posture)

**Medial and lateral are capped by sideways strength, not by the balance of the other joints.**
- A sideways fingertip force has a lever of **75.7 mm** about the knuckle's deviation axis.
- With every index muscle that deviates the knuckle at full capacity, and nothing else balanced, the summed moments are:
  - ulnar: 0.647 N·m, so medial force is at most **8.5 N**;
  - radial: 0.678 N·m, so lateral force is at most **9.0 N**.
- The measurements need 1.73 and 1.11 N·m.
- The 75.7 mm lever comes from the deviation axis being carried by the flexion: the ISB's floating axis, and the joint coordinate system of `wu-isb-upper-limb-2005`.
  - Valero-Cuevas put the axis on the metacarpal, which gives about 33 mm (H2b). With 33 mm the same bounds are 19.6 and 20.5 N.
  - No open measurement of where the finger MCP's ab/adduction axis lies, or how it moves with flexion, was found (Youm 1978, Brook 1995, Degeorges 2004/2005 and Ishii 2020 were checked: angles, models or the flexion axis only).
  - For the **thumb** MCP, `hollister1995` (abstract) finds the ab/adduction axis carried by the phalanx, as the model's finger axis is.
  - The axis was therefore not changed.
- **Passive restraint is a candidate cause, unmeasured.** The MCP's collateral ligaments are taut in flexion (`minami1984`, `kataoka2011`, abstracts), and Minami 1985 (abstract) makes them the primary restraint in ab/adduction. A taut ligament would carry part of a sideways load at 45° of flexion. The model's deviation stiffness inside ±20° is chosen, and no measured ab/adduction stiffness as a function of flexion was found.
- **PCSA.** The model's PI1 is `jacobson1992`'s 0.75 cm² at 58.7 N/cm² (44 N). Valero-Cuevas's nominal model used `an1979`'s 1.60 cm² at 35 N/cm² (56 N), and his adjusted model 4.32 cm². The interossei's in vivo strength was not found in open text.

**Palmar is over because the long flexors' slips are strong.**
- In this posture FDS's two index parts can hold 130 N and FDP's index slip 95 N.
- Holzbaur's per-compartment forces, which set the slips' shares, are 61.2 and 68.3 N.
- With the slips scaled to Holzbaur's, palmar is **19.2 N** (−2.1 SD).
- The model's FDS total, 501 N against Holzbaur's 227 N, is the forearm-share round's.

**The extensor network's shares.**
- `lee2008-extensor` (full) loaded EDC or EIP alone at 11.8 N. The terminal share of what reaches the hood stays at 0.63 (0.09) over nine postures, and the fraction reaching the hood falls with IP flexion.
- No open measurement of how the shares change with load was found. `valerocuevas2007` (two fingers) shows the ratio switching with the interossei-to-extensor ratio, but gives no shares to use.
- The fixed shares are kept.

**The test is unchanged** in tolerance: each direction within 1 SD. It fails.

## 2. The grip on a measured posture

### 2.1 The posture (`shimawaki2019`, full, CC BY)

**The source:**
- 10 Japanese men, 21–25 y, hand length 185.8 (8.1) mm;
- X-ray CT bone models while gripping polypropylene cylinders 10, 60 and 120 mm across, with all five digits and the palm;
- forearm banded, wrist neutral in a jig, grip force not reported;
- each flexion angle is between the base-to-head vectors of adjacent bones, zero with them in line, as the model's zero is.

**What was not found:**
- No open table on a 48 mm cylinder or a dynamometer.
- `lee2016jung` (2, 4, 6 and 8 cm) is closed; read as an abstract.
- `caumes2019` measured the index on a 48 mm handle but does not report the angles. Data request.
- The BHaM data set (Diaz 2026): the article is CC BY-NC-ND, the data licence is not stated, and its tasks give no cylinder diameter. Not used.

**Derived (the builder, `[hand.grip_posture]`):** linear in diameter between the 10 and 60 mm means, 0.76 of the way to 60 mm:

| Finger | MCP | PIP | DIP | H2b's judged wrap |
|---|---|---|---|---|
| Index | 45.9° | 61.8° | 38.3° | 64.0, 72.3, 60.7 |
| Middle | 53.4 | 61.7 | 41.8 | 65.2, 72.4, 63.6 |
| Ring | 47.8 | 63.5 | 34.3 | 61.4, 70.0, 59.9 |
| Little | 42.1 | 47.2 | 38.6 | 22.7, 91.8, 29.6 |

**Check (computed here, `curvature_check` arithmetic):** a curvature law, angle = a + b/(D/2 + 6 mm), through the 60 and 120 mm means gives each finger's summed flexion 1.5–5.4° less than the linear interpolation. The default is the mean; the SDs are kept in the spec for personalisation.

### 2.2 The handle placed on the pads (`Handle::fitted`)

- **The fit:** the handle's place across its axis and its axis's direction are fitted by least squares to the twelve phalanx pads' gaps.
  - A power grip holds the handle obliquely across the palm. With the axis fixed along the knuckles the best fit left gaps of −11 to +13 mm.
- **Result (measured):**
  - the handle sits 28.9 mm from the `grip` landmark, its axis turned 23.3° from the knuckles' line;
  - every gap is between −2.24 and +2.38 mm, RMS 1.46 mm;
  - a radius fitted freely gives 28 mm (RMS 1.26 mm), close to the handle's 24 mm.
- **So the model's finger geometry and the measured posture agree.** This replaces H2b's judged `wrap` and `settled`, which are removed.
- **Contacts:** a phalanx within 3 mm of the handle touches it. All twelve do.
  - **Judgement:** 3 mm is half the pad's 6 mm of soft tissue.
- **Test:** `the_measured_grip_posture_wraps_the_handle_with_every_phalanx`.

### 2.3 Grip strength (measured)

**Friction at the contacts.**
- Each contact now pushes within its friction cone, in the plane square to the handle's axis, with μ 0.45: the handle's, as in the grip law.
- H2b's contacts pushed only along their normals. A real phalanx on a handle also carries friction.
- Without friction the same posture holds 194 N (−1.59 SD).

| Target | Measured | H2c | Verdict |
|---|---|---|---|
| T-G1, maximal grip at the best wrist (`odriscoll1992` via `mcfarland2023`) | 402.1 (131.4) N | **325 N** at 80° of extension (−0.59 SD); 279 N straight | **passes** (H2b: 140 N, −2.0 SD) |
| Weaker with the wrist flexed 40° | about 27 % (R22c) | 236 N, 28 % weaker | passes |
| T-G2, finger shares, index / middle / ring / little (`talsania1998`; `amis1987`; abstracts) | 25/35/26/15 %; 30/30/22/18 % | 26/44/25/6 % | reported (middle high, little low) |
| T-G3, the distal phalanx carries most (`amis1987`, abstract) | qualitative | index middle 76 N, distal 47 N; middle 62/70/82 N; ring 9/46/38 N; little distal 15 N | reported (not everywhere) |
| T-G4, intrinsics blocked (`kozin1999`, abstract) | −49 % | 325 N, 0 % less | reported (an abstract; see below) |
| With the knuckles' deviation free | — | 264 N | reported |

**Reading:**
- In the maximal grip every long-flexor slip but FDS radial little is at or near capacity.
- The extensors (ED ring 83, EDM 40 N) balance the knuckles. So in this posture the intrinsics add nothing, and the measured posture lets the long flexors' full strength reach the handle.
- Kozin's −49 % (median and ulnar blocks) is an abstract; the round does not act on it. In the model the interossei and lumbricals have no role in this grip, which is worth a look once Kozin is read.

### 2.4 The grip law and the 8.5 kg curl

**The squeeze (measured):**
- The law asks S W/(2μ) = 1.67 × 83.4/0.9 = **155 N** for 8.5 kg held still in its worst orientation.
- The fingers in the measured posture hold **279 N** with the wrist straight.
- `the_grip_law_shares_its_squeeze_among_the_phalanx_contacts` **passes** (H2b: 116 N, fail).
- **Caveat:** the comparison sets a dynamometer reading (the push along the squeeze) against the law's sum of normal forces, as H2b did. With friction used to balance the joints, the part left to hold the load is somewhat less. The coupled problem is not solved here.

**The dynamic curl was not run on H2.**
- The grip law's planner and the controller's steering (`GripPlan::steer`) act on H1's one grasp coordinate.
- Moving them to H2's 16 finger coordinates, with damping in `HandleContacts`, is R22c's step 7 and is not built.
- The default switch would need it. It was not started, because T-F2 and the pinches keep H2 from being the default anyway.

## 3. The thumb

### 3.1 The anatomical zero

**The definition.** `wu-isb-upper-limb-2005` (full):
- first CMC: neutral when the metacarpal's segment frame and the trapezium's (Cooney's) are identical;
- MCP and IP: neutral when the two bones' frames are aligned. That is the model's zero already (bones in line).

**The trapezium's frame** is `halilaj2013`'s (+x volar, +y proximal, +z radial). Crisco's axes are laid in it. The CT script now writes it into the table (`tools/research/hand2/digit_joints.py`; `trapezium_*_axis`, `in_second`).

**Kalshoven's neutral agrees.** `kalshoven2024` (full, 10 cadavers) places its 0 N·m neutral 7.9 (12.9)° in FE and 0.2 (0.8)° in AA from that alignment. So the ISB zero lies within one SD of the posture at which the CMC's passive moment vanishes. The CMC's passive law already has its rest at the coordinate's zero, so it now rests there.

**A placement bug, fixed.**
- The H2 build laid both the trapezium-fixed items (the FE axis) and the metacarpal-fixed ones (the AA axis) in the first metacarpal's frame. That assumed the atlas draws the thumb on its trapezium as the CT hands lie.
- It does not. The atlas's first metacarpal is 30.9° from its second, against the CT mean of 13.4°, and 17.6° from where the CT's would lie on the atlas's second.
- The FE axis and the trapezium's frame are now laid on the hand, from the CT's second metacarpal (`in_second`); the AA axis stays on the first metacarpal.
- T-M2's CMC axes now read 63.8° apart and 8.1 mm at their closest (`crisco2015`: 56 (19)°, 9.2 (2.5) mm; was 54.1°, 10.7 mm): still passing.

**Result (build report):**
- 8.5° of flexion and 1.9° of abduction from the atlas's posture bring the metacarpal's long axis onto the trapezium's, to 0.00°.
- The turn left about it, between the metacarpal base's radial direction (its saddle's concave direction) and the trapezium's, is 7.9°. Two axes cannot remove it.
- The atlas's posture is therefore at CMC FE −8.5°, AA −1.9°.

### 3.2 Ranges

| Joint | Before | H2c | Source |
|---|---|---|---|
| CMC FE | ±32° about the atlas's posture (chosen centring) | ±31.95° about the ISB neutral | `kalshoven2024`'s 63.9° passive range at 1 N·m, halved (derived) |
| CMC AA | ±34° about the atlas's posture | ±33.65° about the ISB neutral | `kalshoven2024`'s 67.3°, halved (derived) |
| MCP flexion | −10 to 60° (chosen) | −8.1 to 60.0° | `barakat2013` (full; 100 adults, 62 F, 38 M, 26 (18–37) y, goniometer): flexion 60 (5.5), extension 8.1 (4.4) |
| IP | −15 to 80° (chosen) | −12 to 88° | `barakat2013`: 88 (2.3), 12 (9.2) |

- **The CMC's split is derived.** `kalshoven2024` gives each direction separately only in its supplement (NIHMS1993288-supplement-1.docx), which could not be downloaded. Until it is read, the split is a halving. `crisco2015`'s active ranges, 45 (15)° FE and 42 (10)° AA end to end, are a second candidate in the register.
- **Corroboration:** `jenkins1998` (abstract, 119 people) gives MCP 59° and IP 67°.
- **Not used:** `hume1990`'s full text (functional ranges) was not read.

### 3.3 The pinches, posed from measured postures (T-P1, T-P2; now asserted)

**The norm:** `massywestropp2023` (18–25 y), compared with the two sexes pooled, equal weights (derived: the mixture's mean and SD).

**The postures:**

| Pinch | Index (MCP, PIP, DIP) | Thumb (MCP, MCP abduction, IP) | Contact |
|---|---|---|---|
| Tip | `chao1989` tip pinch 48, 50, 25° (via `lee2015jung`) | `valerocuevas2003` opposition, tip to tip: 24, 6, 51° (7 adults) | pad on pad |
| Palmar (pad to pad) | `chao1989` pulp pinch 48, 50, 0° | `nataraj2015`: −6.3, −0.4, −3.4° (13 men) | pad on pad |
| Key | `chao1989` key pinch 20, 35, 20° | `valerocuevas2003` key pinch: 17, 0, 23° | pad on the radial side of the index's middle phalanx |

**The method:** the thumb's CMC starts at the neutral. All five thumb coordinates then move by least change, within their ranges, until the pad meets its target.
- **Why the CMC is found and not set:** `valerocuevas2003`'s CMC angles are clinical angles between bones' long axes (and its key pinch's sign is ambiguous between Figure 1 and Table 1), not the model's frame.

| Pinch | Pads apart after posing | Force | Norm (pooled) | Verdict |
|---|---|---|---|---|
| Tip | 29.4 mm | 1.9 N (0.19 kg) | 5.80 (2.16) kg | **FAIL** (not reached) |
| Palmar | 31.2 mm | 4.8 N (0.49 kg) | 7.50 (2.29) kg | **FAIL** (not reached) |
| Key | 41.1 mm | 0.3 N (0.03 kg) | 8.45 (2.35) kg | **FAIL** (not reached) |

**Why the thumb cannot reach (computed here, a scratch grid, deleted).**
- With the thumb at the measured opposition MCP and IP, the nearest its pad comes to the index's tip-pinch pad over CMC FE and AA from −80° to +80° is **26.4 mm** (at FE 20°, AA −30°).
- With the thumb straight it is 9.6 mm, at AA −50°, outside the measured range.
- So the target lies outside what the thumb's two CMC axes can reach, not just outside the ranges.
- **Likely cause (judgement, not traced):** opposition needs the metacarpal to pronate. `crisco2015` couples about 16° of internal rotation with flexion and `kalshoven2024` allows 49 (18.8)° of passive internal rotation, but the two-axis CMC turns the metacarpal only through its axes' skew. R22c's T-T4 (the conjunct rotation) is the test that would show it.
- **What would settle it:** a third, axial CMC freedom with `kalshoven2024`'s rotation range, or a check of the CMC's conjunct rotation against `crisco2015`. Either is a design change for the owner (section 5).

## 4. The default, and what moved

**H2 does not meet all its measured tests:**
- T-F2 fails in four directions;
- the pinches cannot be reached;
- the dynamic 8.5 kg curl has not run on H2.

So **H1 stays the default**.

**What moved:**
- `arm.json` changes only in its `hand` key: the grip posture, the thumb's reference angles and ranges, the CMC's FE axis, and the four sideways moment arms.
- No grasp, grip-law or curl number moves. `with_hand` is called only by `hand_h2.rs` and `hand_h2_grip.rs`.
- The H2 numbers that moved are all above.
- The CT table gains the trapezium's frame and the trapezium-fixed items in the second metacarpal's frame. Its earlier values are unchanged.

## 5. For the owner (real trade-offs)

1. **The finger MCP's ab/adduction axis.**
   - The model carries it with the flexion (ISB's floating axis; `hollister1995` finds the same for the thumb). That gives T-F2's sideways force a 76 mm lever, against about 33 mm with Valero-Cuevas's axis on the metacarpal.
   - No open measurement decides it for the fingers. Keep the ISB axis, which caps medial and lateral force at about 9 N with the measured moment arms, until a measurement is found?
   - Or should the taut collaterals' passive restraint in flexion be modelled first? Its stiffness is not measured in open text.
2. **The thumb's third freedom.** The pinches cannot be reached with a two-axis CMC. Add an axial CMC rotation (Kalshoven: 49° internal, 34° external at 1 N·m), or first test the two axes' conjunct rotation against Crisco's (T-T4)?
3. **The long flexors' totals** (FDS 501 N against Holzbaur's 227 N): they set T-F2's palmar overshoot. They belong to the forearm-share round; the owner may wish to order that round before H2 is made the default.

## 6. Checks

- **Workspace tests** (measure profile, `--no-fail-fast`, after merging `af85a62f`): **1,391 passed, 34 failed, 108 ignored.**
  - The base after tissue round 19 had 35 failures, H2b's three among them.
  - This round fixes two of H2b's and adds the pinch test: 35 − 2 + 1 = 34.
- **The 32 failures that are not this round's** read no hand. `with_hand` is called only by `hand_h2.rs` and `hand_h2_grip.rs`, and `arm.json` differs from the base in `hand` alone (checked key by key). They are:
  - wrist strength ×3;
  - palmaris longus's and supraspinatus's fibre ranges;
  - the stature test;
  - `arm_part`'s chapter tests;
  - beside-the-bodies and held tendons;
  - `the_laboratory_reproduces_the_chapter` (`interfaces_remesh`: 2,324 triangles against 2,344);
  - the real elbow ×3;
  - the weight curl, grip strength and grasp chapter numbers;
  - bone bending, six freedoms, ligament bundles, joint balance ×2;
  - tissue round 19's share-rule failures: `grasp.rs` ×2 and `atlas_shoulder.rs` ×2, the whole arm with a held kilogram.
- **This round's failures, each a measured miss, none loosened:**
  - `the_index_fingertips_largest_forces_lie_within_the_measured_spread` (T-F2), still failing;
  - `pinch_between_the_thumb_and_the_index_against_the_norms` (T-P1, T-P2). It was a report-only test that passed before; it now asserts the norms, as the brief asks.
- **Fixed:** `grip_on_the_phalanges_compared_with_measurements` (T-G1) and `the_grip_law_shares_its_squeeze_among_the_phalanx_contacts`.
- **Other checks:**
  - `cargo clippy -p biomech_arm -p arm_builder --all-targets -D warnings`: clean;
  - `arm_builder --check`: passes after regenerating on the merge;
  - `python3 tools/book/sources.py check`: 2,139 sources ok;
  - `digit_joints.py`: matches its table;
  - `./book/build.sh`: built (WASM and mdBook); labcheck: 109 laboratories, 0 failed;
  - proofs: not touched.

## Sources

New in `reference/sources/hand-h2c.toml`:

| Id | Citation | Read | Used for |
|---|---|---|---|
| `shimawaki2019` | Shimawaki et al. 2019, Appl Bionics Biomech 2019:2839648 (PMC6339738, CC BY) | full | the grip posture |
| `caumes2019` | Caumes et al. 2019, Sci Rep 9:19357 (CC BY) | full | lead: 48 mm handle, angles not reported (data request) |
| `lee2016jung` | Lee & Jung 2016, Ergonomics 59:890 | abstract | lead: 4 and 6 cm cylinders |
| `lee2015jung` | Lee & Jung 2015, Saf Health Work 6:9 (PMC4372184) | full | chao1989's index pinch postures, second-hand |
| `chao1989` | Chao, An, Cooney, Linscheid 1989, *Biomechanics of the Hand* | not read | the postures, through lee2015jung |
| `barakat2013` | Barakat et al. 2013, Hand 8:179 (PMC3653006) | full | thumb MCP and IP ranges |
| `jenkins1998` | Jenkins et al. 1998, J Hand Surg Br 23:796 | abstract | corroboration |
| `halilaj2014` | Halilaj et al. 2014, Clin Orthop Relat Res 472:1114 (PMC3940759) | full | the trapezial-frame neutral, supported |
| `nataraj2015` | Nataraj, Audu, Li 2015, J Biomech 48:672 (PMC4330130) | full | the palmar pinch's thumb posture |

**Registry ids used:** `valerocuevas1998`, `an1983`, `an1979`, `lee2015-finger`, `lee2008-extensor`, `valerocuevas2007`, `jacobson1992`, `holzbaur2005`, `moromizato2016`, `minami1984`, `kataoka2011`, `hollister1995`, `wu-isb-upper-limb-2005`, `halilaj2013`, `crisco2015`, `kalshoven2024`, `valerocuevas2003`, `massywestropp2023`, `odriscoll1992`, `mcfarland2023`, `talsania1998`, `amis1987`, `kozin1999`, `dong2013`, `andreassen2026data`.

**Leads not registered:**
- Ishii 2020 (Clin Biomech 80:105188), Degeorges 2004 and 2005, Minami 1985, Latz 2019: abstracts on MCP kinematics and restraint;
- the BHaM data set (Diaz 2026, Sci Data 13:646; data licence not stated).
