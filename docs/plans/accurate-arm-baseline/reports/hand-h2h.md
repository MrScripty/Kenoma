# Hand round H2h: the thumb CMC's levers about its own axes, its measured restraint, like-for-like thumb tests, one study's tip pinch, a staged extensor network

Lane H, round H2h (resumed), 2026-11-28. Base: `feature/accurate-arm-baseline`, fast-forwarded, then the first part's two commits (`6a76f5a7`, `a2929a70`) merged, then R41a's merge (`e8f13472`), and at the end the base again (`67d9f764`). Inputs: the first part's status note and its helper's findings (kept in section 9), `hand-h2g.md`, `r41a-hand-sizes.md`, `book/src/arm/thumb.md` and `fingers.md`, the helper's downloads in the main checkout's git-ignored `local/research-data/h2h-helper/` (nothing of them is committed).

**Labels.** *Measured*: printed by this round's runs (measure profile, `--nocapture`). *Derived*: computed from sourced values plus a stated assumption. *Judgement*: no source gives it. **Timing:** the CPU limit was 45 W; no wall time is compared. No helper was used in the resumed part.

**The lead's decisions, and the coordinator's later ones.** The coordinator's message after R41a (sizes are not the cause; fix the levers first by a proper transform, never tune; T-M1 like for like; R41a's sizes; T-P3, T-P4 and T-P5; keep the restraint) came before the lead's decisions 1-5 were built, so the levers were done first.

## Summary

| Step | Outcome |
|---|---|
| 0. The baseline | **Confirmed** before any change: with no offset, pinches 0.27 / 0.47 / 0.00 kg and IP forces 0.6 / 16.8 / 4.2 / 1.4 N. `largest_with` compiled. The LP is now one general simplex (`optimum`) with `largest_with` laid on it in the old tableau's order, so its pivots are the same. |
| 1. The CMC levers about the model's axes (coordinator 1, 2) | **Built** (derived, `tools/research/h2h/h2h_cmc_levers.py`, iterated to a fixed point). Each muscle's moment about the CMC's centre is built from `smutz1998`'s two levers about his orthogonal axes and the model's own axial lever, and re-expressed about `crisco2015`'s offset axes, offsets included.<br>**T-M1 now projects the built levers back onto Smutz's axes: passes** (by construction to 0.01 mm).<br>**The outcome is worse, not better.** No-restraint pinches 0.00 / 0.00 / 0.00 kg; IP forces 0.0 / 0.0 / 0.0 / 0.0 N. About the model's flexion axis the adductor, FPL, EPL, EPB and APL now all extend the CMC. The muscles can give only +1.0 N·m of CMC flexion where the tip pinch at its norm asks +4.7 N·m. |
| 2. Sizes (coordinator 3) | APB 1.03, FPB 0.99 (0.56 / 0.44), OP 1.63, ADM 1.40, FDM 0.78 cm² (derived, R41a). AdP stays 4.00, its note corrected. With H2g's levers the sizes alone move the pinches 0.27 → 0.28 and 0.47 → 0.53 kg, inside R41a's bound. |
| 3. The CMC's passive restraint (decision 1) | **Built**: off, posed (a fixed offset) and free (± columns to the range ends' moments, a second phase of least compliance-weighted deflection, then the posture moved to where the laws carry the moments and the pads re-met).<br>**Posed**: infeasible in every pinch (the muscles cannot hold the posture's own passive moment).<br>**Free**: the CMC swings 39-60° in flexion from the posture (−3.0 to −4.6 of cooney1981's SD), and the pads no longer meet (20-45 mm apart). So these are not valid pinches.<br>**In vivo** (`valerio2024`, new test): `kalshoven2024`'s laws let the CMC turn 0.37-0.62 rad under the living thumbs' laxity loads, where they turned 0.10-0.24 rad (+2.5 to +10 SD). **Fails.** |
| 4. Per-coordinate capacity (decision 2) | Built for every pinch, the IP report and T-P3. **With either set of levers, the thumb MCP's sideways balance is short about 3×.** The tip pinch at its norm asks +3.02 N·m of MCP abduction; the muscles give at most +0.92 (H2g levers) or +1.01 N·m (H2h). With the H2h levers the CMC's flexion is also short, 4.7×. |
| 5. T-P3, T-P4, T-P5 (coordinator 4; decision 2) | **Added, all fail** (sections 5-6). T-P3: 10 of 10 cells need the CMC free and are 0.8-3.2 SD low. T-P4: area 5,403 N² (−1.97 SD). T-P5: 2,265 N² after the block (−1.89 SD), 41.9 per cent kept (paper 51.9). |
| 6. Tip pinch posture (decision 3) | **nataraj2015** for the index and the thumb's MCP and IP (13 men, pad to pad). Its CMC Euler angles are in its own frame, which the model does not have (`nataraj2013a`, not read), so the CMC still starts at `cooney1981`'s. BHaM not used (not downloaded). |
| 7. Extensor network (decision 4) | **Derived and staged, not wired** (`tools/research/h2h/h2h_network_law.py`). Varying only the extensor's division cannot reach `valerocuevas2007`'s ratio: at 12:1 it would need a negative fraction. So the law divides every input's slips at the measured ratio for the mix. **No measurement it was not built from exists** in the sources read. `lee2008-extensor` (inverse statics) is printed only. |
| 8. The 8.5 kg curl (decision 5) | **Still stops at t = 0.** 8 muscles at their ceiling (was 9): FDM is freed by its size. Little MCP short 0.042 N·m (was 0.079). What binds: FDS ring, FDS little (both parts), DI1, DI2, lumbricals 1, 2 and 4. |
| Default | **H1 stays the default.** No H1 number moved. No test was loosened. |

## 1. The CMC's levers about the model's own axes

### 1.1 The transform (derived)

**Why.** `smutz1998`'s CMC moment arms were measured about an orthogonal, intersecting description: the flexion axis parallel to the MCP's, the abduction axis square to it and to the long axis (`valerocuevas2003`, R41a section 3.3). Through H2g the model laid each value as a pulley about the `crisco2015` axis of the same name. At the CMC's zero that axis lies 63° from Smutz's flexion axis.

**How** (`h2h_cmc_levers.py`, at the CMC's zero with the MCP and IP straight):
- Smutz's frame:
  - e_L, the model's axial-rotation axis;
  - e_F, the model's MCP flexion axis made square to e_L;
  - e_A = e_L × e_F;
  - c, the point of the long axis nearest the common perpendicular of Crisco's two axes **(judgement: the abstract gives no centre)**.
- The moment per newton about c: m = r_F e_F + r_A e_A + r_L e_L. Here r_F and r_A are Smutz's means, and r_L is the model's own axial lever, which is left as it is.
- The lever about a Crisco axis through p along u is u · (m + (c − p) × F). F is the tendon's line across the CMC:
  - the measured line (`mirakhorlo2016data`) for the thenar heads and FPL;
  - the path's own segment for EPL, EPB and APL. These move with their pulleys, so the build was iterated three times to a fixed point (0 differences at 0.05 mm).
- **The check of the algebra:** with Crisco's axis directions moved through c, the replica LP (R41a's) gives the same forces as Smutz's orthogonal axes with Smutz's numbers (108.4 / 1.1 / 1.8 / 8.6 N with the IP braced, both). The transform is exact for intersecting axes. Crisco's offsets (c is 9.7 mm from his flexion axis and 7.3 mm from his abduction axis) are what change the answer.

| Muscle | Smutz F / A | Model before (H2g) | **Model now, Crisco FE / AA** | No offsets | c −5 mm / +5 mm (FE) |
|---|---|---|---|---|---|
| FPL | +14.30 / +0.20 | same as Smutz | **−0.85 / −10.27** | +7.83 / −4.95 | −1.49 / −0.21 |
| EPL | −8.07 / −9.50 | | **−17.49 / −9.50** | −11.74 / −4.19 | −15.48 / −19.50 |
| EPB | −13.00 / +3.20 | | **−6.16 / +3.49** | | |
| APL | −7.17 / +10.50 | | **−3.57 / +3.82** | | |
| AdP oblique | +32.00 / −18.80 | | **−8.76 / −32.17** | +0.57 / −27.68 | −9.63 / −7.90 |
| AdP transverse | +32.00 / −18.80 | | **−7.96 / −29.50** | | |
| OP | +12.90 / +4.80 | | **+2.80 / −2.88** | +11.93 / +0.46 | |
| APB | +3.93 / +16.50 | | **+8.42 / +10.56** | +17.76 / +14.14 | |
| FPB superficial | +13.50 / +10.50 | | **+9.52 / +4.43** | | |
| FPB deep | +13.50 / +10.50 | | **+8.16 / +2.02** | | |

All values in mm. **T-M1** (`moment_arms_by_excursion_lie_within_the_measured_spread`) now inverts this from the built model and compares the result with Smutz within 2 SD, with his signs:
- the model's levers by excursion;
- its axes and the paths' lines, carried to the CMC's zero.

It passes. Every muscle comes back to Smutz's value within 0.01 mm. The thenar axial-lever test is unchanged and passes.

### 1.2 What it did (measured)

| | H2g levers (sizes of H2h) | **H2h levers** |
|---|---|---|
| Pinch, no restraint: tip / palmar / key | 0.28 / 0.53 / 0.00 kg | **0.00 / 0.00 / 0.00** |
| IP force, no restraint: F / E / Ab / Ad | 0.9 / 16.8 / 4.9 / 1.4 N | **0.0 / 0.0 / 0.0 / 0.0** |
| CMC flexion the muscles can give, tip pinch | +6.80 / −2.45 N·m | **+1.00 / −3.98** |
| MCP abduction they can give, tip pinch (asked +3.02) | +0.92 / −0.75 | +1.01 / −1.21 |
| T-P4 area (free CMC) | 5,469 N² | 5,403 N² |

**Reading** (derived; the judgement is marked):
- The transform is a proper change of axes, but its answer depends on where Smutz's axes met (c). Moving c by 5 mm moves some levers by 1-4 mm.
- With it, the thumb's base cannot flex about Crisco's axis. With the offsets left out, it can (no-offset column).
- **The geometry itself disagrees with anatomy.** The donor's measured lines, taken about the model's Crisco axes without any pulley, give every thenar muscle and FPL a negative flexion *and* abduction lever (APB −4.1 / −15.8 mm). APB is an abductor. That puts the question on where the model lays Crisco's axes relative to the muscles' lines, not only on Smutz's description.
- Crisco's flexion axis lies 63° from Smutz's flexion axis and about 37° from his abduction axis: closer to the abduction axis. That is the pattern of the quarter-turn error H2e corrected in the trapezial frame.
- **Not tuned, not reverted.** The like-for-like levers are committed as the lead decided. H2 is staged, so no default moves. The axes' placement is the next question (section 8).

## 2. The sizes (R41a, derived)

`spec.toml`: APB 1.03, FPB 0.99 shared 0.56 / 0.44, OP 1.63, ADM 1.40 and FDM 0.78 cm², each `jacobson1992`'s (or the series' subject-weighted mean) × 1.573. The adductor keeps 4.00 cm², and its note now says its cadaver series is unidentified (Jacobson's is 1.94; the series' mean × 1.573 is 4.03). Peak forces at 58.7 N/cm²: APB 60.5 N, OP 95.7 N, FDM 45.8 N (was 6.6).

## 3. The CMC's measured passive restraint (decision 1)

### 3.1 Built (`hand_h2_grip.rs`)
- `Restraint::Posed`: the laws' moments at the posture, an offset through `largest_with`.
- `Restraint::Free`, for each CMC coordinate:
  - the moment moves from its posed value by δ⁺ − δ⁻, within the laws' moments at the coordinate's range ends (about 1 N·m, where `kalshoven2024` measured the ranges);
  - phase 1 maximises the load;
  - phase 2 (`lp::optimum`), at 1 − 10⁻⁷ of that load, minimises Σ (δ⁺ + δ⁻) / k, with k the law's local stiffness.
- **Then the deflection:**
  - the CMC is moved to where its laws carry the moments found (`law_inverse`, by bisection);
  - the thumb's MCP and IP and the index re-meet the pads (`pads_to`);
  - this repeats until the CMC moves less than 0.05°, or 30 rounds.
- `kalshoven2024`'s registry entry is corrected:
  - volume 168 and the title;
  - nothing measured above 1 N·m; K is the slope between 0.5 and 1 N·m, linear from about 0.3 N·m;
  - the axial rotation locked in the multidirectional tests.

### 3.2 The deflections (measured; H2h levers)

| Pinch | Free pinch | CMC flexion / abduction / rotation from the posture | In cooney1981's SD | From the joint's rest (Kalshoven's range at 1 N·m) | The pads after deflection |
|---|---|---|---|---|---|
| Tip | 0.53 kg | −39.0 / +1.3 / +21.8° | −3.00 / +0.13 / +2.42 | −7.1 (±31.9), +4.0 (±33.7), +34.8 (−34.2 to 49.0) | 21.2 mm apart |
| Palmar | 2.16 kg | −60.1 / +29.5 / +8.6° | −4.63 / +2.95 / +0.95 | −28.2, +28.4, +25.2 | 20.4 mm apart |
| Key | 0.93 kg | −53.9 / 0.0 / 0.0° | −4.14 / 0 / 0 | −28.1, +1.9, +14.9 | 45.2 mm apart |

With the CMC's moment fixed at the posture's ("posed"), no pinch is feasible: the muscles cannot even hold the joint where it is put. **Reading:**
- The free pinches swing the CMC by 3-5 of Cooney's SDs, almost to the ends of Kalshoven's ranges. The least-change search cannot then bring the pads back together.
- **They are not pinches,** and the test counts them as misses.
- The restraint stays in the model (anatomy), but it is not the fix, as R41a bounded.

### 3.3 The in-vivo check (`valerio2024`; new test `the_cmc_yields_under_valerio2024s_laxity_loads_as_measured`)

**The setup:**
- The mean laxity loads are applied at the metacarpal's head (the MCP's centre), along the way the head moves as the CMC flexes or abducts.
- The CMC starts from its zero.
- Only the three passive laws hold it.

| Test | Load | Model's turn | Living thumbs | SD |
|---|---|---|---|---|
| Flexion | 5.2 N | 0.373 rad | 0.10 (0.03) | +9.1 |
| Abduction | 7.8 N | 0.429 | 0.20 (0.09) | +2.5 |
| Adduction | 10.9 N | 0.622 | 0.12 (0.05) | +10.0 |
| Extension | 8.0 N | 0.440 | 0.24 (0.06) | +3.3 |

**Fails.** `kalshoven2024`'s cadaver laws, flat at 0.0115 N·m/° inside ±26°, are 2-6 times more compliant than the living, relaxed thumb.

**Caveats:**
- The living thumb has resting muscle tone and an intact capsule.
- Valerio's angles are Euler components in Cheze's sequence, while the model's is the whole turn; the components alone are similar (flexion +15.9° = 0.28 rad against 0.10).
- The neutral posture is a judgement.

The like-for-like question for the laws' inner region is raised in section 8.

## 4. The tip pinch's posture (decision 3)

**Used:** `nataraj2015`'s pad-to-pad pinch (13 men):
- index MCP 38°, MCP deviation −20°, PIP 25°, DIP 15°;
- thumb MCP −6.3°, MCP abduction −0.4°, IP −3.4°.

`posed_pinch` now takes the index's deviation.

**Not used:**
- Nataraj's CMC (52 (7), 15 (8), 102 (13)°) is in its own segment frames, with Euler angles from an aligned neutral (`nataraj2013a`, not read). The model does not have that frame, so the CMC still starts at `cooney1981`'s tip pinch, and the least-change search does the rest.
- BHaM's single-study tip pinch: not downloaded (the owner's call).

**No-restraint tip pinch:** with Nataraj's posture and H2g's levers, 0.28 kg (H2g's three-study posture gave 0.27 kg). With the H2h levers it is 0.00.

## 5. T-P3: the thumb tip's force in five directions (`valerocuevas2003` Table 3)

**New test:** `the_thumb_tips_force_in_five_directions_against_valerocuevas2003`.

**The setup:**
- **Posture:** Table 1's, as the model's coordinates; the axial rotation at zero; the wrist 45° extended (judgement).
- **Load:**
  - a point load at the pulp's centre (judgement: the beads' places are not given);
  - exactly along each direction, which is stricter than the paper's 16° and so a lower bound;
  - the directions in the distal phalanx's frame (lateral away from the index).
- **Balance:** only the thumb's six coordinates.
- **The test:** on the CMC free; no restraint and the restraint posed are printed.

| Posture | Dorsal | Palmar | Distal | Medial | Lateral |
|---|---|---|---|---|---|
| Key, measured | 11.0 (2.2) | 51.9 (20.4) | 65.0 (27.9) | 21.3 (7.8) | 19.5 (4.8) |
| Key, model (free) | 4.0 (−3.19) | 6.0 (−2.25) | 8.9 (−2.01) | 12.4 (−1.14) | 5.7 (−2.88) |
| Opposition, measured | 11.5 (2.7) | 47.8 (27.2) | 56.0 (34.1) | 20.7 (6.9) | 36.6 (21.5) |
| Opposition, model (free) | 8.5 (−1.12) | 4.6 (−1.59) | 29.6 (−0.77) | 0.8 (−2.88) | 6.0 (−1.42) |

All forces in N; the model's SD distance in brackets. Without the restraint, and with it posed, every cell is 0.0 N. With H2g's levers, posed: key dorsal 13.3 N, key distal 16.9 N; free: key distal 42.3 N (−0.81 SD), key dorsal 15.0 N (+1.82 SD). **Fails in 9 of 10 cells** (opposition distal passes, −0.77 SD).

## 6. T-P4 and T-P5: `li2004block`

**New tests:** `the_thumbs_force_envelope_at_its_proximal_phalanx_against_li2004` and `the_median_block_takes_its_measured_share_of_the_thumbs_force`.

**The protocol:**
- the IP braced (its row dropped);
- the ring at the midpoint of the MCP's and IP's centres;
- MCP 15°, the CMC at zero (judgement), the wrist 20° extended;
- 72 directions square to the phalanx: flexion as the MCP moves the ring, abduction as the CMC moves it;
- the CMC free.

**Results (H2h levers):**

| | Model | li2004block | Verdict |
|---|---|---|---|
| T-P4 area | 5,403 N² (−1.97 SD) | 20,628 (7,747) N² | fails |
| T-P4 by direction: flexion / abduction / extension / adduction | 62.0 / 38.0 / 32.1 / 11.8 N | quadrants in a figure only | printed |
| T-P5 area after the block | 2,265 N² (−1.89 SD) | 10,700 (4,474) N² | fails |
| T-P5 share of the area kept | 41.9 per cent | 51.9 | printed |
| T-P5 fall by direction: flexion / abduction / extension / adduction | 45.3 / 53.6 / −0.8 / −152.6 per cent | 33.5 / 41.2 / 21.2 / 17.3 | printed |

The negative falls are directions the CMC's deflection serves differently once the median muscles are off. With H2g's levers: T-P4 5,469 N², T-P5 3,070 N², 56.1 per cent kept.

The li2003 IP report keeps its judged posture and now prints the posed and free values and the capacities. Free, H2h levers: flexion 2.6, extension 16.8, abduction 31.8 and adduction 3.7 N, against 104.8 / 26.0 / 59.9 / 48.4 N.

## 7. A load-dependent extensor network (decision 4): derived, staged

`tools/research/h2h/h2h_network_law.py` builds it from `valerocuevas2007`'s digitised sweep (one specimen; buckle transducers; the midpoints of 1.86-2.02 ... 2.09-2.29).

| DI : EE | 12:1 | 9:1 | 6:1 | 2:1 | 1:1 | 0.3:1 |
|---|---|---|---|---|---|---|
| Measured central : terminal | 1.86-2.02 | 1.75-1.99 | 1.72-1.82 | 1.79-2.05 | 1.90-2.00 | 2.09-2.29 |
| The model's fixed shares | 2.59 | 2.50 | 2.36 | 1.80 | 1.42 | 0.93 |
| Varying only the extensor's division: its central fraction | −0.68 | −0.45 | −0.20 | +0.43 | +0.55 | +0.66 |

- **The first try fails.** Keeping the interossei's floating-net division (2.88) and varying only the extensor's cannot give the measured 1.9 at high interosseous load: the fraction would have to be negative.
- **The law built:**
  - every input keeps its slip total (the extensor 0.3872, `lee2008-extensor`; each interosseus 0.5239, `valerocuevas1998`);
  - the network divides the slips at the measured ratio for the mix, interpolated in log mix and held at the ends (judgement: only the outputs were measured).
  - It reproduces the sweep by construction, which is not a test.
- **With the extensor loaded alone:** central : terminal 2.19, terminal share 0.31. `lee2008-extensor` (inverse statics; printed only) gives 0.60 and 0.63.
- **No measurement it was not built from** was found among the sources read. Leads: Sarrafian 1970 (strains), Garcia-Elias 1991, and `valerocuevas2007`'s second specimen.
- **So it stays staged.** It is tabulated, not wired into the LPs (T-F2 unchanged).

## 8. The curl, the default, and what is next

**The 8.5 kg curl on H2** (`hand_h2_curl`, ignored test, measured) still stops at t = 0: FDS ring's activation is not finite.

**At their ceiling:** FDS ring, FDS little, FDS radial little, DI1, DI2, lumbricals 1, 2 and 4. That is 8 muscles; FDM is no longer among them.

| Shortfall at the start (N·m) | H2g | **H2h** |
|---|---|---|
| Little MCP | +0.079 | **+0.042** |
| Little PIP | +0.082 | +0.087 |
| Little DIP | −0.181 | −0.152 |
| Middle PIP | −0.134 | −0.134 |
| Middle MCP | +0.099 | +0.099 |

What binds is still the little and ring fingers' FDS slips (R26a and R26b's lane).

**H1 stays the default.** H2 fails T-F2 (unchanged: palmar +2.7, medial −2.7, dorsal −2.3 SD), the pinches, T-P3, T-P4, T-P5, the valerio check and the curl.

**Next** (ranked):
1. **Where the model lays Crisco's CMC axes relative to the muscles' lines.** The donor's lines about the model's axes give APB −15.8 mm of abduction. Crisco's flexion axis lies 37° from Smutz's abduction axis.
   - Check the placement against `crisco2015`'s own trapezial and metacarpal coordinates, and against `halilaj2013`, before any lever is touched again.
   - Then decide whether Smutz's description intersects at c. This is a real question.
2. **The thumb MCP's sideways balance**, short about 3× with either set of levers:
   - the pinch's line passes about 53 mm from the MCP's abduction axis per newton;
   - the MCP's sideways axis is chosen square to the flexion axis (judgement, `thumb.md`);
   - its measured place is the lead.
3. **The CMC laws' inner region** against `valerio2024`, like for like (a living, relaxed thumb).
4. **`nataraj2013a`'s frames**, to map `nataraj2015`'s CMC.
5. **An independent measurement of the hood's slips' tensions**, for the network.

## 9. The first part's status note, and its helper's findings (kept)

**Before any build:**
- the first part (stopped early) fast-forwarded to `b9cf45c2`;
- it read the standards and `hand-h2g.md`, `hand-h2f.md` and `r28a-hand-gaps.md`;
- it wrote `largest_with` (uncompiled);
- it designed decisions 1, 2 and 4 as built above.

**Its helper's findings** (not re-checked unless marked) are summarised here:
- **`kalshoven2024`:** re-checked this round (section 3.1).
- **`valerio2024`:** read in full this round (section 3.3).
- **Thumb MCP:** McKeon 2013 (62 cadavers, 20 (8.1)° of valgus under 8.8 N) and Cervantes 2018 (4.7 N·mm/°; its abstract was confirmed this round).
- **No other measured CMC moment–angle data.**
- **`li2003thumbmotor`** stays a data request.
- **Li 2004 is `li2004block`** (R41a).
- **`valerocuevas2003` Table 3:** T-P3 (section 5).
- **Wang 2016:** model-derived thumb torques (CMC FE 5.59 N·m), printed as an order of magnitude only.
- **`halilaj2014`:** not usable for the tip pinch.
- **`nataraj2015`:** used (section 4). The helper's "Nataraj and Li 2013" is registered as `nataraj2013b` (its frames paper as `nataraj2013a`). The download `li2013plosone` is `li2013pinch`: 14 subjects, force directions, no posture.
- **BHaM:** CC BY 4.0 (`bham2025data`, R41a).
- **USC MRI:** no tip pinch.
- **`valerocuevas2007`'s sweep:** section 7.

## 10. Checks

**Hand tests** (measure profile, after merging the base at `67d9f764` and rebuilding):

| File | Passed | Failed |
|---|---|---|
| `hand_h2` | 11, including T-M1 projected | 1: T-F2 (unchanged numbers) |
| `hand_h2_grip` | 6 | 5: the pinches, T-P3, T-P4, T-P5, `valerio2024`. All are measured misses, none loosened |
| `hand_h2_curl` (ignored) | — | fails at t = 0 |

After the final merge of the base (`1d60e5f7`: the publish-prep lane's move of Andreassen's meshes out of git; no model or Rust change of the hand), `hand_h2` and `hand_h2_grip` were re-run: the same numbers.

**Workspace tests** (`cargo test --workspace --profile measure --no-fail-fast`, on `0ba51524` merged with the base at `67d9f764`): **1,464 passed, 28 failed, 122 ignored.**
- **This round adds 4 failures,** all measured misses, none loosened:
  - T-P3, `the_thumb_tips_force_in_five_directions_against_valerocuevas2003`;
  - T-P4, `the_thumbs_force_envelope_at_its_proximal_phalanx_against_li2004`;
  - T-P5, `the_median_block_takes_its_measured_share_of_the_thumbs_force`;
  - `the_cmc_yields_under_valerio2024s_laxity_loads_as_measured`.
- **Two continue from H2g:** the pinches (now 0.00 kg with no restraint) and T-F2 (unchanged numbers).
- **The other 22 are not this round's.** arm.json differs from the base only in its `hand` key, and the LP helper is used only by `hand_h2` and `hand_h2_grip`. They are:
  - wrist strength ×3, fibre lengths ×2, ECU's deviation arm;
  - `grasp.rs`'s held-weight squeeze (H1);
  - the real elbow ×2, the tissue muscle held at both ends, the weight curl and the 2 kg friction curl;
  - the relaxed elbow's stiffness and the ulnar strain;
  - the `biomech_labs` chapter tests: fit to person ×3, joint levers ×2, beside the bodies, the strips, the chapter's fit quote.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p arm_builder --all-targets -- -D warnings`: clean (after naming two compound types).
- rustfmt on the changed Rust files.
- `arm_builder --check`: ok (exit 0) after the final merge. Before it, a stale arm.json (0.01 mm in APL's pulley from the last write of the fixed-point loop) was found and rebuilt.
- `arm_builder --volume --check`: not run. The H2 muscles are not in the volume.
- `python3 -I tools/research/h2h/h2h_cmc_levers.py --check models/arm/spec.toml`: 0 differences.
- `python3 tools/book/sources.py check`: 2,433 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs: not touched.

**Build:** the measure profile only. **Commits:** `50fb778e`, `cadb589c`, `547e0394`, `0ba51524`, `cc970914`, the data requests, and two merges. The first part's `6a76f5a7` and `a2929a70` are merged.

## Sources

**New in `reference/sources/hand-h2h.toml`:** `valerio2024`, `nataraj2013a`, `nataraj2013b`, `li2013pinch`, `wang2016exo`, `mckeon2013`, `cervantes2018`, `shrivastava2003`.

**Corrected:** `kalshoven2024` (title, volume 168, protocol).

**Already registered and used:**
- `li2004block`, `bham2025data` (R41a);
- `smutz1998`, `crisco2015`, `valerocuevas2003`, `valerocuevas2007`, `valerocuevas1998`, `lee2008-extensor`;
- `mirakhorlo2016data`, `mirakhorlo2016`, `jacobson1992`;
- `nataraj2015`, `cooney1981`, `chao1989`, `massywestropp2023`, `li2003thumbmotor`, `halilaj2013`, `park2020pipextension`.
