# Hand stage H2b: finishing H2's departures from R22c's design

Lane H, round H2b, 2026-11-28. Base: `feature/accurate-arm-baseline` at `248d9ec8` (the H2 build, `hand-h2-build.md`), merged forward to `69e8ce15` before the checks. The design is R22c's (`r22c-hand-h2.md`). The lead's brief, in its order: angle-dependent moment arms at the pulleys; the minimal extensor network with lumbricals riding on FDP; a handle held by several phalanges with the grip law per contact; sheath friction in the dynamics; then rerun every measured test and make H2 the default if it meets them.

**Labels.**
- **Measured** numbers are printed by this round's runs (`cargo test -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`).
- **Computed here** numbers come from this round's arithmetic, stated where it is used.
- **Derived** means computed from sourced values plus a stated assumption.
- **Judgement** or **chosen** means no source gives the value.
- Registry ids are in `reference/sources/`. This round's new ids are at the end.

**Terms** (R22c's summary and `hand-h2-build.md` have more):
- **Cam:** here, a held pulley whose moment arm follows a measured curve of the joint angle.
- **Extensor network:** the tendon sheet on the back of the finger. The long extensor, the interossei and the lumbricals feed it; it ends in the central slip (on the middle phalanx) and the terminal tendon (on the distal phalanx).
- **Riding origin:** a lumbrical arises from the FDP tendon in the palm, so its origin moves with that tendon and its pull slackens it.
- **Linear programme (LP):** the largest force a set of muscles, each at most its capacity, can hold; how T-F2, the grip and the pinches are computed.

## Summary

| Brief item | Outcome |
|---|---|
| 1. Angle-dependent moment arms | **Done.** A held pulley can carry a cam (`biomech::path::Cam`). The finger flexors at the PIP and DIP and FPL at the thumb's MCP and IP follow `franko2011`'s Table 2 curves, fitted by Franko, not to the test. **0 of 98 samples outside 2 SD** (was 12 of 84). **Kursa's press passes**: FDP 1.98 N per N (−0.6 SD), FDS 1.57 (+0.1 SD). |
| 2. Extensor network; lumbricals on FDP | **Done, as a fixed-share network.** Central slip, lateral bands and terminal tendon on every finger, fed by the long extensors (`lee2008-extensor`'s shares), the palmar interossei and lumbricals whole, and the second to fourth dorsal interossei and ADM half (`valerocuevas1998`'s floating net). Lumbrical origins ride on their FDP slips. **Valero-Cuevas's fingertip forces still fail in four of five directions** (palmar +1.5 SD, medial −2.8, lateral −1.2, dorsal −1.6 SD; distal passes). Before this round they were 2–4 SD weak in all five. |
| 3. Several-phalanx handle; grip law per contact | **Built; the targets run; T-G1 fails.** `biomech_arm::hand::handle` has the H1 handle, phalanx contacts, a wrapped grip posture and `HandleContacts` (27 N/mm shared, μ 0.45 at each contact). **Grip 140 N against 402 (131) N, −2.0 SD**: the judged posture lets mainly the fingertips touch. The 8.5 kg curl's squeeze (155 N at S 1.67) is more than the wrapped fingers hold (116 N). The pinches are reported: the thumb cannot reach the index within its chosen ranges. H1's grasp is untouched. |
| 4. Tendon friction in the dynamics | **Already in the model since R18g** (`TendonFriction::in_motion`, `Model::with_sheath_friction`, off by default). R22c's coefficients reach the hand's pulleys. **Fixed a bug:** FDP's index slip had paratenon (0.1) on its pulleys. A fist now loses 15.6 % of FDP's DIP moment while shortening; R22c computed 15 %. |
| 5. Rerun the tests; make H2 the default? | **Not the default.** T-F2 and T-G1 fail, and the hand cannot yet hold the curl's squeeze. H1 stays the default and the 8.5 kg curl lab, the grasp tests and the grip law are unchanged: `arm.json` differs from the base only in its `hand` key. |
| Specific tension | **Kept at 58.7 N/cm².** The one hand-specific value found, adductor pollicis 56.9 (2.5) N/cm² in adults, is per anatomical CSA by ultrasound, read from a search abstract. That is not like for like with cadaver PCSA (section 6). |

## 1. Angle-dependent moment arms (R22c section 3.1)

### 1.1 What was built

- **`biomech::path::Cam`.** A cam rides on one held spool of a path. The spool's own moment arm is its radius r₀.
  - The cam adds Δr(θ) = r(θ) − r₀. Here r(θ) is the measured curve, clamped to its fitted range and held at its end values beyond it **(judgement: Franko's quadratics extrapolate badly, e.g. the index DIP curve would give 46 mm at 80°)**.
  - θ is the turn, about the spool's axis and in the parent's frame, of the path's point after the spool, measured from that point's direction at a joint angle of zero.
  - The path gains the length −∫Δr dθ. The tension pulls the point after the spool by T Δr ∇θ, and the spool's link by the opposite force at the same point.
  - So the moment arm stays exactly −∂L/∂q, the pull has no net force or moment, and the element is conservative. The test checks excursion against the path's own moment arm to 0.05 mm at every interior angle.
- **Definition.** `Surface::Cylinder` gains an optional `cam` (`CamDefinition`: the curve in metres, its range, the pulley's own arm and the zero direction). The builder writes it from a tendon's `curves` in `[hand]`.
- **Bone loads.** `biomech::bone::loads::path_point_forces` adds the cams' pulls (and the paths' parts, section 2), so bone loading agrees with `unit_tension_forces`.
- **Curves.**
  - `franko2011` Table 2 for FDP and FDS at the PIP and FDP at the DIP, per finger; FPL at the thumb's MCP and IP.
  - Re-read this round (PMC3124620): Table 2 holds "derivatives of the third-order fits" of excursion against angle. The other joints were secured in extension. 6 arms (4 F, mean age 80.6 y), mean ± SEM.
  - Five printed cells lost their x. The H2 round restored it as the linear term, and the restored curves average to Table 1 within 1 mm.
- **The MCP keeps `lee2015-finger`'s constants**, per R22c's default (the in vivo MRI of `martin2012` supports them against Franko's cadaver MCP curves).

### 1.2 A test replaced like for like

H2's T-M1 compared Table 1's mean with the model's moment arm at 0, 20, 40, 60 and 80°. Table 1 is not a moment arm at every angle. Franko: "the first-order slopes for the three tests ... were averaged", that is, the slope of a straight-line fit of excursion over the arc. A model that follows the Table 2 curves must miss the mean near straight, where the curves start 3–4 mm above it.

The replacement compares like with like:
- the model's first-order slope of excursion over each curve's fitted arc, by least squares at 25 angles;
- the digit's other joints straight, as Franko's were;
- within 2 SD of Table 1.

The per-angle test against Table 2 is unchanged and now passes. Neither test was loosened: each tolerance is Franko's 2 SD.

### 1.3 Results (measured)

| Tendon at joint | Model's first-order slope, mm | `franko2011` Table 1, mean (SD) |
|---|---|---|
| FDP index / middle / ring / little at PIP | 10.30 / 10.44 / 9.38 / 8.39 | 10.71 (0.83) / 11.81 (2.28) / 9.49 (1.35) / 8.61 (1.15) |
| FDS index / middle / ring / little at PIP | 8.65 / 8.30 / 8.14 / 6.28 | 9.07 (1.10) / 8.69 (1.08) / 8.48 (1.00) / 6.77 (1.22) |
| FDP index / middle / ring / little at DIP | 7.22 / 6.86 / 6.73 / 7.85 | 7.71 (1.91) / 7.77 (1.52) / 7.00 (2.42) / 8.69 (2.57) |
| FPL at thumb MCP / IP | 16.03 / 11.82 | 16.63 (5.02) / 11.74 (1.54) |

- **Table 2's curves:** 0 of 98 samples outside 2 SD (84 finger samples plus FPL's 14). H2 had 12 of 84 outside.
- **T-F1, Kursa's press:**
  - FDP **1.98** N per N (−0.6 SD of 2.4 (0.7)); FDS **1.57** (+0.1 SD of 1.5 (1.0)). **Passes.**
  - FDP:FDS is 1.26, a reported outcome (`kursa2005`'s ratio of means 1.60).
  - R22c's planar statics on Franko's curves predicted 1.85 and 1.50.
- **The lee2015 MCP checks and Smutz's CMC checks** pass unchanged.

## 2. The minimal extensor network and the riding lumbricals (R22c sections 4 and 5)

### 2.1 What was built

- **`biomech::path::PathPart`.** A path may carry further paths, each counted `share` times in its length and pull, plus an offset.
  - **A branch** starts at the path's last point, the node. A branch takes its share of the tension; the rest ends on the node's link.
  - **A riding origin** is a part with share −1: the carrier tendon's path from the origin to its insertion. It is counted relative to the reference pose: `ArmDefinition::with_hand` sets the offset so that the part adds no length there.
  - Virtual work holds exactly. The parts' own surfaces are frictionless (section 4).
- **The network** (`NetworkSpec` in `[hand]`; `network_parts` in the builder). A networked tendon ends in the hood, just past the knuckle on the proximal phalanx (the node). Two branches leave it:
  - the **central slip**, over the PIP's dorsal pulley (CT dorsal floor plus 1.2 mm, `qian2014`), to the middle phalanx;
  - the **lateral bands and terminal tendon**, past the PIP on its axis (no PIP moment, as in `valerocuevas1998`'s network), then over the DIP's dorsal pulley to the distal phalanx.

| Input | Central slip | Terminal tendon | Rest, on the proximal phalanx | Source |
|---|---|---|---|---|
| ED slips, EI, EDM | 0.1456 | 0.2416 | 0.613 | `lee2008-extensor` Table 3, summed over its nine postures: 15.46 and 25.66 N of 106.2 N applied (computed here). Terminal to both slips 0.624, against the paper's 0.63 (0.09). EI, EDM and the other fingers take the index EDC's shares **(judgement)**. |
| Palmar interossei, lumbricals | 0.7779 | 0.2701 | −0.048 | `valerocuevas1998`'s floating net: bands at its nominal 10° and 30° to the input give sin 30/sin 40 and sin 10/sin 40 by the node's balance (computed here). The angles are assumed in that paper; its adjusted angles were fitted to its forces and are not used. |
| Dorsal interossei 2–4, ADM | 0.3889 | 0.1350 | 0.476 | Half into the hood **(judgement)**: `eladoumikdachi2002a` finds more than one head in 75 % of dorsal interossei, and `valerocuevas2007` loads DI2 and DI3 into the middle finger's network. The split is unmeasured. |
| First dorsal interosseous | — | — | 1 | None into the hood (`valerocuevas1998` Table 2, `an1983`). |

- **The lumbricals.** Each origin is moved onto its FDP slip's line in the palm, at the same distance before the knuckle. The FDP slip's path from there to its insertion is counted once negatively (`wang2014-lumbrical`). The third and fourth lumbricals arise from two tendons; each takes the slip of the finger it inserts on **(judgement)**.
- **By construction** (test `the_extensor_network_and_the_riding_lumbrical_share_out_their_tendons`):
  - ED index: PIP −0.948 mm (0.1456 of the 6.51 mm slip pulley), DIP −1.093 mm (0.2416 of 4.52 mm).
  - Lumbrical 1: DIP −10.0 mm (0.2701 of −4.52, less FDP's 8.78); PIP −15.2 mm; **MCP −4.7 mm**. Its own 7.0 mm MCP flexion arm (`an1983`) is smaller than FDP's 11.5 mm, which the lumbrical's pull on FDP subtracts. The riding origin is the mechanism the brief asked for, and this is what it gives **(reported for checking: no measured lumbrical net MCP moment arm in vivo was read)**.

### 2.2 T-F2: Valero-Cuevas's index fingertip forces (measured)

The posture is MCP 45°, PIP 45°, DIP 10° (`valerocuevas1998`, 8 subjects, 27 (6) y).

| Direction | Measured, N (SD) | H2 build | H2b | SD off | Muscles that saturate (H2b) |
|---|---|---|---|---|---|
| Palmar | 27.9 (4.1) | 12.6 | **34.1** | +1.5 | FDP, FDS, PI1 40 of 44 N |
| Distal | 24.3 (8.3) | 7.8 | **18.7** | −0.7 ✓ | PI1 45, lumbrical 6 |
| Medial | 22.9 (7.8) | 0.7 | **0.9** | −2.8 | EI 30 of 30 N |
| Lateral | 14.7 (4.8) | 1.9 | **8.8** | −1.2 | DI1 90, ED 46 |
| Dorsal | 7.5 (1.5) | 1.0 | **5.0** | −1.6 | ED 46, EI 30 |

**Reading.**
- **The network did what R22c said it would.** The interossei and lumbricals now reach the IP joints, and palmar, distal and dorsal forces rise 3–5 times.
- **Palmar now overshoots.** The model's muscles are at 58.7 N/cm² on its own totals. Valero-Cuevas's nominal model (35 N/cm², An's PCSA) gave 17.3 N. His adjusted model doubled several PCSAs to reach 24.2 N.
- **Medial and lateral are limited by how the MCP's sideways turn is modelled, not by strength.**
  - The model's MCP turns sideways about an axis carried by the flexion (the floating axis). So at 45° of MCP flexion a sideways tip force has a lever of about 75 mm.
  - Valero-Cuevas's hinge order puts ab-adduction on the metacarpal, giving about 33 mm (computed here from his 50, 31 and 16 mm links). The joint takes the remaining torsion passively in both models.
  - Medial force also needs an MCP extensor that does not abduct. Only EI qualifies, and it saturates at 30 N. ED's +2.5 mm abduction arm (`lee2015-finger`, RMS 2.6 mm from An) works against medial force.
  - Valero-Cuevas writes that "little confidence is placed in the magnitude predictions" for lateral and medial forces: his subjects co-excite the interossei, which a pin-jointed maximum-force model cannot reproduce. He also notes the measured forces were produced below 76 % MVC.
- **The test is unchanged.** It still compares each direction within 1 SD, and four directions fail. Whether the lateral and medial comparisons should be replaced is a question for the owner (section 7), not something done here.

### 2.3 Tenodesis (T-T1, reported; `su2005` is abstract-only)

| From 60° of wrist flexion to 60° of extension | MCP | PIP | DIP |
|---|---|---|---|
| H2b | 39.0 → 72.7°, 0.28 °/° | 21.6 → 53.4°, 0.27 °/° | 12.8 → 21.8°, 0.08 °/° |
| H2 build | 54.5 → 71.3°, 0.14 °/° | −9.3 → 57.7°, 0.56 °/° | −6.8 → 23.3°, 0.25 °/° |
| `su2005` (abstract, 50 adults) | 27 → 63°, 0.30 °/° | 19 → 70°, 0.42 °/° | 12 → 31°, 0.16 °/° |

- The MCP slope now matches Su's.
- The PIP and DIP move half as much as Su's. A likely cause **(judgement, not traced)**: the interossei and lumbricals now resist IP flexion passively through the network. Knutson's slack-length calibration is also still not done.
- The qualitative test (the fingers curl as the wrist extends) passes. The comparison stays a report, because `su2005` is read as an abstract only.

## 3. The handle on the phalanges, grip and pinch (R22c section 7 steps 2 and 7; T-G1–T-G4, T-P1–T-P2)

### 3.1 What was built (`crates/biomech_arm/src/hand/handle.rs`)

- **`Handle`.** H1's handle: a cylinder 48 mm across, centred at `grip`, lying along the knuckles' axis (`mcfarland2023`'s dynamometer size).
  - Each phalanx's pad is the line through its joints, carried 6 mm volar (`handle_pad_m`, **chosen**; a search this round found no measured volar soft-tissue thickness per phalanx).
  - `contacts` gives each phalanx's point nearest the handle, the handle's outward normal there, and the gap.
- **`Handle::wrap`** closes a finger as grasp simulators do **(judgement; no measured posture for this handle was read)**:
  - the three flexion joints turn together, each in proportion to the range it has left, until a phalanx touches;
  - that joint and those before it stop;
  - the rest close one at a time from the knuckle.
- **`Handle::settled`** slides the handle 0–30 mm towards the knuckles. It takes the position where the most phalanges touch without the open fingers passing into it **(judgement)**. Result: **8 mm**.
- **`HandleContacts`**, a force element (`counted_by_controller`):
  - **Stiffness:** one spring per touching phalanx, along the handle's normal. Each takes an equal share of the whole hand's measured 27 N/mm (`dong2013`, palm and fingers in series), so the contacts together keep the measured value; six contacts give 4.50 N/mm each. This is how "27 N/mm per phalanx contact" was read: 27 N/mm at each of six contacts would make the hand six times stiffer than Dong measured.
  - **Friction:** μ 0.45 at each contact and at the palm's equal reaction: `2 μ Σ n`. H1's wrap factor (1.22, `welcome2004`) was a lumped stand-in for the summed contact forces, so it no longer applies.
  - **Grip law:** the safety margin S applies to the total, as R22c section 7 step 7 says: `contact_margin`, `needed_squeeze`.
  - **Checked:** the pull is the slope of the contacts' energy, to 1e-4.
  - **Not done:** no damping yet (statics only).
- **H1 is untouched.** The grip law's planner and controller steering (`GripPlan::steer`) still act on H1's one grasp coordinate. Moving them to H2's 16 finger coordinates is not done (section 5).

### 3.2 Grip (measured; `tests/hand_h2_grip.rs`)

**Posture.** In the settled, wrapped pose:

| Finger | MCP | PIP | DIP |
|---|---|---|---|
| Index | 64.0° | 72.3° | 60.7° |
| Middle | 65.2° | 72.4° | 63.6° |
| Ring | 61.4° | 70.0° | 59.9° |
| Little | 22.7° | 91.8° | 29.6° |

- Every distal phalanx touches, and so do the ring's and little finger's proximal phalanges.
- The middle phalanges stay 7–15 mm off the handle, because the synergy reaches the fingertips first.

**Protocol.** The LP holds each finger's MCP flexion, PIP and DIP with:
- all the finger muscles at their capacities (rigid tendon, full activation);
- the contact forces, which only push.

It finds the largest push along the squeeze, which is what a dynamometer reads. Like H1's test: elbow at 90°, wrist swept from 80° of extension to 60° of flexion. The knuckles' deviation is held **(judgement: the MCP collaterals' dorsal and middle parts are taut in flexion, `kataoka2011`, `minami1984`, abstracts; H1 has no deviation)**. The grip with deviation left to the muscles is printed as well.

| Target | Measured | H2b | Verdict |
|---|---|---|---|
| T-G1 maximal grip, best wrist (`odriscoll1992` via `mcfarland2023`) | 402.1 (131.4) N | **140 N** at 80° extension (−2.0 SD); 116 N straight; 118 N with deviation free | **FAIL** |
| Weaker with the wrist flexed 40° | about 27 % weaker (R22c) | 85 N, 39 % weaker | passes (weaker) |
| T-G2 finger shares, index/middle/ring/little (`talsania1998`; `amis1987`; abstracts) | 25/35/26/15; 30/30/22/18 % | 19/32/24/25 % | reported |
| T-G3 the distal phalanx carries most (`amis1987`, abstract) | qualitative | yes: distal 35–52 N, ring proximal 20 N | reported |
| T-G4 intrinsics blocked (`kozin1999`, abstract) | −49 % (median and ulnar), −38 % (ulnar) | 77 N, −45 % | reported |
| H1's grip, for comparison (`grasp.rs`, unchanged) | — | 377 N (−0.19 SD) | passes |

**Reading.**
- **The grip fails because of the posture, which is a judgement.** With mainly the fingertips on the handle, each finger's force is capped by FDP alone at the DIP (its 7–9 mm arm against a 15–20 mm lever).
- **Where the force must come from.** H1's 377 N comes from the whole flexor group's moment at one joint. A real power grip spreads it over every phalanx and the palm.
- **What would make the comparison like for like:** a measured cylinder-grip posture (joint angles on a 48 mm handle), or a posture search that maximises grip, as a subject closes on a dynamometer. The BHaM data set (R22c's access list) may have the first.
- **The intrinsics' share is near Kozin's** (−45 % against −49 %), although that is an abstract.

### 3.3 The grip law per contact and the curl's weight (measured)

- **The law's squeeze.** For the curl's 8.5 kg held still in its worst orientation the law asks S · W/(2μ) = 1.67 × 83.4/0.9 = **155 N** of the fingers' contacts (computed here; margin 1.67 by construction).
- **What the hand can hold.** The wrapped fingers hold at most **116 N** with the wrist straight. **FAIL** (`the_grip_law_shares_its_squeeze_among_the_phalanx_contacts`).
- **So H2's hand, as posed, cannot hold the curl's weight with the law's margin.** That alone keeps H1 the default.

### 3.4 Pinch (T-P1, T-P2; reported)

`massywestropp2023` gives no digit posture: a pinch gauge, held as its protocol says. The postures here are therefore judged:
- **Tip pinch:** the index at `valerocuevas1998`'s posture, and the thumb's pad moved onto the index's by least change.
- **Key pinch:** the index curled (MCP 30°, PIP 60°, DIP 30°), and the thumb's pad on the radial side of the middle phalanx.

| | Model | `massywestropp2023`, 18–25 y | Reached? |
|---|---|---|---|
| Tip pinch | 22.3 N (2.3 kg) | men 6.8 (2.1), women 4.8 (1.7) kg | no: the pads stay 27.7 mm apart |
| Key pinch | 0.4 N (0.05 kg) | men 9.8 (2.2), women 7.1 (1.6) kg | no: 26.5 mm from the target |

**Neither number is meaningful.** The thumb cannot bring its pad to the index within its ranges: the CMC at −32° FE and −21 to −24° AA, MCP −10° and +10°, IP −11 to −15°. The thumb's coordinates are zero where the atlas draws it, not at an anatomical neutral, and their ranges are **chosen** (H2 departure 8: `hume1990` and `mallon1991` access needed; Kalshoven's passive range halved around the atlas). Opposition needs more range than that. R22c's T-F3 (`valerocuevas2003`'s thumb-tip forces at "CMC 30°") cannot be posed for the same reason.

## 4. Sheath friction at the finger pulleys (R22c section 3.2)

- **The model already has friction in its dynamics.** R18g put it in: `TendonFriction::in_motion` gives `Model::evaluate` each unit's capstan factor from its sliding speed, off by default for the whole arm as for the wrist. The H2 build's departure 5 was therefore only about the hand's coefficients, which the builder writes on every finger pulley: synovial 0.03 (`moriya2010`, `amadio2013`) and paratenon 0.1.
- **A bug fixed.** The builder told flexors from extensors by "every moment arm non-negative". FDP's index slip has a negative sideways arm (−2.8 mm) and so got paratenon 0.1 on its pulleys. Flexors are now told by their flexion arms, and networked tendons take paratenon.
- **Test** (`sheath_friction_at_the_finger_pulleys_follows_the_capstan`). In a fist (MCP 85°, PIP 95°, DIP 80°), FDP's DIP moment arm:
  - shortening: **−15.6 %**;
  - lengthening: **+18.4 %** (Σ μθ 0.169).
  - R22c computed 15 % over the finger's 270° at μ 0.03. The two directions' factors are exact inverses.
- **Not done:** a path's parts (the network's bands, a lumbrical's carrier) are frictionless. The friction slice numbers the main path's wraps only.
- **Not proposed:** turning friction on by default. It is an arm-wide setting, and this round has no measured test that needs it.

## 5. Why H2 is still not the default, and what moves

Every validated part becomes default-on (the owner's rule). H2 is not yet validated:
- **T-F2** fails in four directions (section 2.2);
- **T-G1** fails at −2.0 SD (section 3.2);
- **the curl's squeeze** cannot be held (section 3.3);
- **the pinches** cannot be posed (section 3.4).

Switching would also drop the measured grip law, which still steers H1's one coordinate.

**What moved:** only staged H2 numbers, all above. `arm.json` differs from the base in its `hand` key alone (checked key by key). H1's grasp tests pass 9 of 9 with the base's numbers (grip 377 N), and the 8.5 kg curl lab and the grip law run on H1 as before.

**In order (judgement), to make H2 the default:**
1. A measured grip posture (or a posture that maximises grip), so that the middle phalanges and the palm carry their share. Then T-G1 and the curl's squeeze.
2. The thumb's anatomical zero and measured ranges (`hume1990`, `mallon1991`), and opposition. Then the pinches and T-F3.
3. The grip law's planner and controller on H2's coordinates, with damping in `HandleContacts`; then the curls, then removing H1.
4. The owner's decision on T-F2 (section 7, question 1).

## 6. Specific tension for the hand

- **Kept at 58.7 N/cm²**, the model's one rule (lead's decision).
- **One hand-specific measurement was found:** adductor pollicis specific force **56.9 (2.5) N/cm²** in adults (Eur J Appl Physiol 2015, doi 10.1007/s00421-015-3132-x; ulnar-nerve stimulation; CSA by ultrasound).
  - It was read only as a search abstract; the publisher page refused automated access.
  - **It is not like for like:** it is force per anatomical cross-section measured by ultrasound, not per cadaver PCSA, the basis of the model's 58.7.
  - Reported, not used, and not registered (its authors were not read). Its closeness to 58.7 is noted.

## 7. For the owner (real trade-offs only)

1. **T-F2's lateral and medial directions.**
   - `valerocuevas1998` itself places "little confidence" in a maximum-force model's lateral and medial forces: its subjects co-excite the interossei, and a pin joint takes the MCP's torsion.
   - The model's floating sideways axis gives a lever 2.3 times Valero-Cuevas's.
   - Should those two directions become a one-sided bound (the model at least the measured mean less 1 SD), with palmar, distal and dorsal kept within 1 SD? Medial and lateral fail even that today; palmar and dorsal fail as they stand.
2. **The grip posture.** Take a measured posture (the BHaM data set, if its licence allows), or let the posture maximise grip as a subject on a dynamometer does? The first is like for like; the second is a model choice.
3. **The thumb's ranges.** Should the thumb's coordinates be re-zeroed at an anatomical neutral, so that measured ranges and postures (Valero-Cuevas 2003's "CMC 30°", pinch) can be set? That changes the reference angles, not the geometry.

## 8. Checks

- **Workspace tests** (measure profile, after merging `69e8ce15`): **1,376 passed, 30 failed, 106 ignored.**
- **3 failures are this round's**, each a measured miss, none loosened:
  - `the_index_fingertips_largest_forces_lie_within_the_measured_spread` (T-F2);
  - `grip_on_the_phalanges_compared_with_measurements` (T-G1);
  - `the_grip_law_shares_its_squeeze_among_the_phalanx_contacts` (the curl's squeeze).
  - H2's other two failures are fixed: Franko's curves and Kursa's press.
- **27 are the base's known failures:** the H2 build's list of 30, less nerves round 1's three, which nerves round 2 fixed. None reads the hand (`with_hand` is called only by `hand_h2.rs` and `hand_h2_grip.rs`):
  - wrist strength ×3;
  - palmaris longus's and supraspinatus's fibre ranges;
  - the stature test;
  - `arm_part`'s eight chapter tests;
  - beside-the-bodies, held tendons, `the_laboratory_reproduces_the_chapter`;
  - the real elbow ×2;
  - the weight curl, grip strength and grasp chapter numbers;
  - bone bending, six freedoms, ligament bundles, joint balance ×2.
- **Clippy:** `-p biomech -p biomech_arm -p arm_builder --all-targets -D warnings`, clean.
- **`arm_builder --check`:** passes after the merge. `sources.py check`: 2,120 sources ok.
- **Book and labs:** `./book/build.sh` built (WASM and mdBook); labcheck: 109 laboratories, 0 failed. Proofs: not touched.

## Sources

New in `reference/sources/hand-h2.toml` (R22c's proposed ids, cited here):

| Id | Citation | Read | Used for |
|---|---|---|---|
| `minami1984` | Minami, An, Cooney, Linscheid, Chao 1984, J Orthop Res 1:361 | abstract | MCP collaterals taut in flexion (deviation held in the grip) |
| `kataoka2011` | Kataoka et al. 2011, MCP collaterals by micro-CT (thin citation) | abstract | as above |
| `talsania1998` | Talsania, Kozin 1998, J Hand Surg Br 23:162 | abstract | T-G2, reported |
| `amis1987` | Amis 1987, J Biomed Eng 9:313 | abstract | T-G2, T-G3, reported |

Registry ids used: `franko2011` (re-read in full this round), `kursa2005`, `valerocuevas1998` (read in full this round, from the laboratory's PDF), `valerocuevas2007`, `lee2008-extensor`, `eladoumikdachi2002a`, `wang2014-lumbrical`, `an1983`, `lee2015-finger`, `martin2012`, `qian2014`, `moriya2010`, `amadio2013`, `dong2013`, `welcome2004`, `odriscoll1992`, `mcfarland2023`, `kozin1999`, `massywestropp2023`, `su2005`, `knutson2000`, `hume1990`, `mallon1991`, `valerocuevas2003`.

Not registered (a lead): the adductor pollicis specific-force paper, doi 10.1007/s00421-015-3132-x (section 6).
