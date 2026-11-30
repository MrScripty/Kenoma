# Hand round H2s: one measured interossei lever for both hands, H2's phalanx loads traced, the ulnar block printed, the wrist windows restated

Lane H, round H2s, 2026-11-30. Base: `feature/accurate-arm-baseline` at `fdac2c9f` (R46a merged), fast-forwarded. Inputs read: `r46a-interossei-grip.md`, `hand-h2r.md`, `r45a-finger-flexor-lengths.md`, the roadmap and the lead's decisions on H2r and R46a (agent queue).

One research helper searched and read the literature on the interossei's levers and on the phalanx loads of a cylinder grip. Its downloads are in git-ignored `local/research-data/h2s-helper/`; none is committed, and nothing in it was run. Every new citation was checked against Crossref (DataCite for `neumann2019grip`).

**Labels.** *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, 45 W). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it.

**Terms.**
- **Lever**: a tendon's excursion per radian of joint turn (its moment arm).
- **H1**: the default lumped grasp (four fingers turn together at one knuckle). **H2**: the staged hand with its own finger joints.
- **Braced** / **held**: the wrist held by a splint / by the model's own muscles.
- **Squeeze**: what a dynamometer reads, the push along the line from the palm across the handle.
- **Ulnar block at the wrist**: local anaesthetic on the ulnar nerve at the wrist; it paralyses the interossei, lumbricals 3–4 and the hypothenar muscles and spares FDP, and numbs the ulnar fingers.

## Summary

| Item | Outcome |
|---|---|
| 1. Interossei lever, one source | **Adopted (measured, pooled by PCSA).** `lee2015-finger`'s 6.6 mm, H1's lever, is a model value fitted to a curve its Fig. 1 mislabels: `deshpande2008`, `mirakhorlo2018`, `valerocuevas1998` and An's own excursions agree that it is `an1983`'s **lumbrical**. `an1983` (as `valerocuevas1998` lists An's data, MCP 45°): dorsal 2.00, palmar 4.00 mm, which H2 already used. H1's lump now takes them by H2's PCSAs: **6.6 → 2.57 mm**. H1's interossei: 96.9 → **38.7 N**, 27.4 → **13.1 %** of the braced neutral grip. |
| What moved | Braced loss at 30°: 19.4 → **23.2 %** (46.3; fails). Held loss at 45°: 22.9 → **28.9 %** (43.6; fails). Self-selected grip 382 → **323 N (−0.60 SD)**, strongest braced 411 → **353 N (−0.37 SD)**, held neutral 281 → **223 N (−0.96 SD)**: pass. **The squeeze test now fails: 3.62 → 4.24 N/N** (band 1.5–3.9; 4.21 at FDP:FDS 1.6). It passed on the mislabelled lever, so by the fault-pass rule it is an honest failure. H2 unchanged. |
| 2. H2's T-G1 (337 N) | **Traced; no research-supported fix; the pass stands, provisional.** The proximal pads touch the 48 mm handle on the palm's side (118–130° from the squeeze), as the measured posture on a flat palm implies, so a proximal push counts against the squeeze. H2's grip is limited at the PIP (FDS at capacity) with knuckle flexion to spare, so a knuckle-only flexor adds nothing. Summed over fingers, H2's phalanx shares (proximal / middle / distal 22 / 30 / 47 %) are near `neumann2019grip`'s (16 / 25 / 59 %, 38 M, 38 F); finger by finger they are not (index proximal 6 % of its finger against 25 %, middle 37 % against 14 %). T-G1 does not rest on the intrinsics' zero (they could only add). It does lean on friction at the cone's edge at every contact: frictionless, 204 N (−1.51 SD). |
| 3. Ulnar-block test | **Added on both hands, printed** (abstracts; window judged until read). At the self-selected wrist: H1 **13.6 % held, 12.0 % braced**; H2 **0 %**. Measured 38 % (`kozin1999`) and 26.9 % (`wachter2018ulnar`) with numbness included; motor floor about 6.0–13.5 points (derived). H1 now lies inside that band; H2 below it. |
| 4. `horii1993` window | **Restated like for like.** It measured the five prime wrist tendons. FDS and FDP are held to their own measured levers (`armstrong1978`/`rolecki1978`, passing) and printed in the window test; every other tendon keeps the 10 % window. No wrist muscle's window changed. Passes. |
| 5. Cam construction checks | **Restated, pass.** Both compare the lever with the cam's radius at the angle (`Arm::held_radius`, new; `MusclePath::cam_angle`). The series check takes the radius-borne cylinder's derived geometry. Model-internal. |
| 6. 30° gap | **Stated, not tuned.** The long flexors alone lose 26.7 % at 30° (46.3 measured). Remaining: the posture (the lump keeps its 61° closure at every wrist angle), the splint and protocol (`bhardwaj2011`'s splint cost 19–25 %, one attempt per posture in a fixed order, no SD; `didomizio2008` braced about 24 % at 30°, graph read, the model's 23 %), and the drive (FDS EMG −18 to −24 %, a lead). |

## 1. The interossei's MCP lever (item 1)

### 1.1 What the sources say (H2s helper; read depth in the table)

| Source | Muscle (index) | MCP angle | Lever, mm | n, sex | Method | Label |
|---|---|---|---|---|---|---|
| `valerocuevas1998` Table 1 (full) | dorsal (DI) / palmar (PI) / lumbrical | 45° (the task's; not printed) | **2.00 / 4.00 / 7.00**, none adjusted | "a single fresh cadaver", An's data | excursion, constant tension | measured, second-hand for `an1983` |
| `an1983` curve via `mirakhorlo2018` Fig. 3b (full) and `deshpande2008` Fig. 6a (full) | RI / UI / LU | 0, 30, 45, 60, 70, 80° | RI 4.5, 2.9, 2.0, 1.1, 0.4, −0.3; UI −0.2, 4.0, 4.7, 4.6, 4.1, 3.4; LU 6.9, 7.8, 7.6, 6.4, 5.2, 3.3 | 1 of 7 specimens (a woman, `deshpande2008`) | excursion, read from a figure | measured, second-hand |
| `deshpande2008` Table I | RI / UI / LU, excursion over 100° | — | 5.88 / 7.87 / 15.26 mm (mean levers 3.4 / 4.5 / 8.7) | `an1983` | excursion | measured, second-hand |
| `lee2015-finger` Table 2 (full) | "RI" / "UI" | mean 0–90° | 6.6 / 2.0 | model from `an1979` | partial velocity | **model, fitted to a mislabelled curve** |
| `mirakhorlo2018` model | DI / PI | 45° | 6.5 / 4.9 | one female cadaver's geometry | OpenSim | model |
| `infantolino2010` | FDI, abduction only | 20° range | 2.1 (0.5) | 8 hands, 5 M / 4 F | excursion | measured (not flexion) |
| `buford2005`, `koh2006b` | intrinsics' share of MCP flexion | 0° | 22 % (index interossei), 8–28 % (middle–small) | 11 each | excursion | measured (abstracts) |

**The mislabelling.** `lee2015-finger`'s Fig. 1 plots `an1983`'s three intrinsic curves ("measured, n = 7") as RI, UI and LU. Four reproductions agree with each other and against it: `deshpande2008` Fig. 6a, `mirakhorlo2018` Fig. 3b, `valerocuevas1998`'s numbers (which An supplied), and An's excursions (lumbrical > UI > RI). Lee's "RI" is An's lumbrical, Lee's "UI" An's RI and Lee's "LU" An's UI. Lee's 6.6 mm RI lever (VAF 95.9 %) was therefore fitted to the lumbrical. That is why the two hands disagreed by 3×, and why they even disagreed on which side is larger.

**Which is larger?** The palmar interosseous has the larger flexion lever above about 25° of MCP flexion; the dorsal only near full extension (measured, one specimen).

### 1.2 Adopted

- H2 already carries `an1983`'s 2.00 / 4.00 mm (unchanged).
- H1's lump takes the same values by H2's PCSAs (dorsal 6.60 cm², palmar 2.60 cm²): (6.60 × 2.0 + 2.60 × 4.0) / 9.20 = **2.565 mm**, written 2.57 (derived; register entry `pooled`). `models/arm/spec.toml` `[grasp] intrinsic.moment_arm_m` 0.0066 → 0.00257.
- **Sensitivity, not used:** at the lump's 61° closure `an1983`'s curve gives about 1.1 / 4.6 mm, 2.03 mm by PCSA. At 45° the curve's palmar value is 4.7, not 4.0. Both are read from a figure of one specimen.
- **Sex:** An's curve is one specimen (a woman); the other six specimens' sex is not reported, so the sexes cannot be weighted equally.

### 1.3 Every lever and test that moved (measure profile, 45 W)

| | Before (6.6 mm) | H2s (2.57 mm) | Measured | Verdict |
|---|---|---|---|---|
| H1 interossei, braced (`finger_flexors` (f)) | 96.9 N, 27.4 % at 0° | **38.7 N, 13.1 %** | — | printed |
| Braced grip −80 / 0 / 30 / 45° | 411.8 / 354.2 / 285.4 / 237.3 N | **353.6 / 295.9 / 227.1 / 179.1 N** | — | printed |
| `arm_catchup` braced loss at 30° (`bhardwaj2011`) | 19.4 % | **23.2 %** | 46.3 % | fails (window 10 points) |
| the same, self-selected 35° extension | 382 N (−0.16 SD) | **323 N (−0.60 SD)** | 402.1 (131.4) N | passes |
| `grasp` held loss at 45° (`mogk2003`) | 22.9 % | **28.9 %** (223 → 159 N) | 43.6 % | fails |
| the same, held neutral | 281 N (−0.39 SD) | **223 N (−0.96 SD)** | 321 (102) N | passes, near the edge |
| the same, strongest held | −45° | −45° | 15–50° extension | passes |
| `grasp::grip_strength_compared_with_measurements` | 411 N (+0.07 SD) | **353 N (−0.37 SD)** at −80° | 402.1 (131.4) N | passes |
| `grasp::a_held_weight_needs_a_squeeze_the_finger_flexors_make` | 3.62 N/N | **4.24 N/N** (FDS 25.2, FDP 58.0, interossei 12.1 N) | 1.5–3.9 | **fails** (honest; was a fault pass) |
| `grasp::the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio` | 3.58 | **4.21** | 1.5–3.9 | **fails** |
| `grasp::moment_arms_at_the_knuckles_are_the_measured_ones` | interossei 6.6 | **2.57** | `an1983` by PCSA | passes |
| Ulnar block (new, printed) | 28.3 % held | **13.6 % held, 12.0 % braced** | 26.9–38 % (upper), 6–13.5 (floor) | printed |
| H2's T-G1 and T-F2 | unchanged | unchanged | | |

**Re-pinned (model-own values, with comments):** `arm_catchup::grasp_reproduces_the_worked_example` (FDS 15.7 → 18.4, FDP 36.1 → 42.4, interossei 19.4 → 8.8 N, 2.64 → 3.10 N/N, strongest 354 → 295 N; at the margin 4.41 → 5.17 N/N) and `grip_strength_as_the_grasp_chapter_quotes_it` (411 → 353, 253 → 195 N). Section 6 lists the others the workspace run found.

## 2. H2's T-G1 and its unloaded proximal phalanges (item 2)

New ignored test `hand_h2_grip::diagnose_the_proximal_phalanges_in_the_grip`; the LP gained a choice of what it maximises (`largest_grip_by`, `Measure`).

### 2.1 Contact placement

At the measured grip posture on the fitted handle (wrist 0; −35° is the same posture):

| Finger | MCP / PIP / DIP | Proximal: gap, n·s | Middle: n·s | Distal: n·s |
|---|---|---|---|---|
| index | 45.9 / 61.8 / 38.3° | +0.92 mm, −0.624 | +0.132 | +0.746 |
| middle | 53.4 / 61.7 / 41.8° | −2.10 mm, −0.468 | +0.417 | +0.939 |
| ring | 47.8 / 63.5 / 34.3° | +2.50 mm, −0.585 | +0.367 | +0.838 |
| little | 42.1 / 47.2 / 38.6° | +0.10 mm, −0.646 | +0.013 | +0.640 |

n·s is the contact's outward normal along the squeeze. Every proximal pad lies on the palm's side of the handle (118–130° round from the squeeze). That is what the measured posture implies (derived): a flat palm meets the cylinder at 180°, and a phalanx turned 46° from the palm's plane meets it at about 134°; the middle phalanx at about 72° and the distal at about 34°. Every pad is within reach (gaps under 3 mm), so the placement is not a fault of the fit.

### 2.2 What limits the grip

| Measure maximised (wrist 0) | Optimum | Proximal / middle / distal of the normal force | Interossei | Ulnar block |
|---|---|---|---|---|
| Squeeze (T-G1's) | 294.9 N | 22.4 / 30.4 / 47.2 % | 0 N | 0 % |
| Squeeze, extensors off | 287.4 N | 30.0 / 25.5 / 44.5 % | 0 N | — |
| Split handle (pads on the far half only) | 309.7 N | 31.3 / 25.0 / 43.7 % | 138 N (degenerate) | 0 % |
| Summed normal force (a pressure mat) | 532.1 N | 45.6 / 19.2 / 35.2 % | 310 N | 7.4 % |

- A proximal push presses the handle away from the palm, so under the squeeze it costs grip; the LP loads a proximal phalanx only to absorb a knuckle's spare flexion (the middle finger's 73 N), or cancels that flexion with the extensors (194 N).
- The middle phalanges lie near the handle's top and add little; the grip comes from the distal phalanges, which need PIP and DIP flexion. FDS is at capacity at the PIP. With the IPs binding and the knuckles slack, a knuckle-only flexor adds nothing, whatever its lever.
- Only the pressure-mat measure, which counts the palm-side pushes as grip, uses the interossei, and it overloads the proximal phalanges (46 % against `neumann2019grip`'s 16 %). Neither alternative measure is what a dynamometer reads; neither was adopted.

### 2.3 Against measurement (printed in T-G1 since H2s)

`neumann2019grip` (full; 76 adults, 38 M and 38 F; capacitive mat; 47.75 mm cylinder), each phalanx's share of its finger's force with the MCP pad's share left out, distal / middle / proximal:

| Finger | H2 (squeeze, at −80°) | Measured |
|---|---|---|
| index | 47 / 46 / 6 % | 53 / 22 / 25 % |
| middle | 45 / 18 / 37 % | 58 / 28 / 14 % |
| ring | 48 / 31 / 21 % | 64 / 27 / 9 % |
| little | 100 / 0 / 0 % | 70 / 20 / 10 % |

Summed over the fingers the model is near the measurement (22 / 30 / 47 against 16 / 25 / 59 %); `kong2005grip`'s summed shares agree (finger phalanges only, 20 / 25 / 55 %, derived). Finger by finger it is not. The LP's loads are one optimal vertex, not a prediction of how a person shares a grip; a rule choosing among equal optima (least activation) is the open step. R46a's "the proximal phalanges carry almost nothing" holds for the index and little fingers, not for the sum.

### 2.4 Verdict on T-G1

- **No fault found in the anatomy or the test geometry that research supports changing.** The pad placement follows the measured posture; the squeeze is what a dynamometer reads.
- **T-G1 does not pass because of the intrinsics' zero:** removing it could only raise the grip.
- **It leans on friction.** A third of the grip is each contact pushing at the edge of its friction cone (μ 0.45, a composite); with contacts pushing along their normals only it would be 204 N (−1.51 SD, a fail). That is the model's assumption, not a measured contact pattern. The pass stays provisional (the lead's decision), now for these named reasons.
- H2's intrinsics stay at 0 %, below the ulnar block's motor floor. `buchholz2001`'s EMG (interossei "at extremely low levels" in a maximal cylinder grip) is consistent with a small share; the blocks set a floor above zero. Unresolved.

## 3. The ulnar-block test (item 3)

`grasp::the_grip_without_the_ulnar_intrinsics_against_the_nerve_blocks` (H1) and `hand_h2_grip::the_grip_without_the_ulnar_intrinsics_against_the_nerve_blocks` (H2): self-selected wrist (35° of extension, `odriscoll1992grip`); H1's ulnar set is the lump, H2's the seven interossei, lumbricals 3–4, ADM and FDM. Both print the loss beside `kozin1999` (38 %), `wachter2018ulnar` (26.9 %) and the median-corrected floor (6.0–13.5 points), and assert only that the loss is not negative. Printed: H1 13.6 % held (284.2 → 245.5 N), 12.0 % braced (323.4 → 284.7 N); H2 0.0 % (319.4 N either way). When a full text is read (data request 1.R46a) the window becomes the measured loss as the upper bound and the floor as the lower (judged). The abstract-only T-G4 print in T-G1 (both nerves, 49 %) is kept beside it.

## 4. The `horii1993` window (item 4)

`horii1993` measured the five prime wrist tendons (FCR, FCU, ECRL, ECRB, ECU). Applying its 10 % window to FDS and FDP compared them with muscles of another kind, and their own measurement (`armstrong1978`/`rolecki1978`, 14.9 mm toward the palm against 10.3 and 9.3 mm back) contradicts a constant lever. `atlas_forearm::tendons_held_by_the_retinacula_keep_their_wrist_moment_arms` now prints FDS (1.14), FDS radial (1.14) and FDP (1.18) and holds them to `finger_flexors::the_finger_flexors_wrist_levers_lie_within_the_four_hands` (passes); a comment explains it. ECRB 1.03, ECRL 1.04, FCR 1.02, ED 1.04, EI 1.02, EDM 1.05, EPL 1.01 and FPL 1.04 keep the same window and pass; palmaris longus still must bowstring (1.22). This is a like-for-like replacement: no wrist muscle's window changed. **For the lead:** ED, EI, EDM, EPL and FPL are not wrist muscles either and stay under the window; their own levers back and forth are not measured in the registry.

## 5. The cam construction checks (item 5)

- New `Arm::held_radius(muscle, coordinate, q)`: the held cylinder's radius, plus the cam's `extra_arm` at its angle in the pose times the turn of that angle per radian of the coordinate (central difference ±0.5°). New `MusclePath::cam_angle` exposes the cam's angle.
- `carpus_round3::beside_the_row_a_held_tendon_is_a_pulley_of_its_cylinders_radius`: the lever less what the cam adds beyond its straight radius stays within 4 % of the straight lever, and the lever never exceeds the cam's radius there. FDS: radius straight 12.38 mm, lever 12.23, largest 15.28. Passes.
- `arm_catchup::a_held_tendon_keeps_its_leverage_like_a_pulley_and_a_cut_one_bowstrings`: the same against the laboratory's radius curve. A cammed cylinder stays on the radius (H2r), not on the proximal row, so the hand turns about an instantaneous centre (1 − a)·R(aθ)·m from the radiocarpal centre (derived): its distance from the cylinder's axis, e·√(1 + (1 − a)² − 2(1 − a) cos aθ), replaces a·e in the bound; the change bound is (1 − a)·e·2|sin(aθ/2)| + a·e·2|sin(θ/2)|. The first restatement (a ratio against the radius, and the row's a·e) failed at −45° and −60° by 0.02–0.8 mm, because it described a row-borne cylinder; the derived radius-borne terms pass (change at ±45° 0.76 and 1.12 mm, allowed 1.55). Uncammed tendons are checked exactly as before.
- The held-tendons laboratory's third curve is now the radius at each angle (constant but for FDS); its readout "Radius of the curve it is held on" is the radius at the wrist's angle.

## 6. Tests and checks (measure profile, 45 W)

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, before the last two re-pins): 1,529 passed, 45 failed, 139 ignored. After re-pinning two model-own regression tests (below) and re-running their binaries: **1,531 passed, 43 failed, 139 ignored.**

Against H2r's 40 (34 against measurement, 2 construction checks, 3 base tissue, the desktop):
- **Now pass (3):** the held-tendons window (restated like for like, section 4) and the two cam construction checks (section 5).
- **New failures from this round's measured lever (5):**
  - against measurement, 2: `grasp::a_held_weight_needs_a_squeeze_the_finger_flexors_make` (4.24 N/N, band 1.5–3.9) and `grasp::the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio` (4.21). Both passed on the 6.6 mm lever, a fault pass.
  - model-own controller checks, 3: `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose`, `…_with_the_moving_girdle`, `…_with_stretching_tendons`: "wrist_deviation is still moving". With the interossei weaker at the knuckle, FDS and FDP, which cross and tilt the wrist, carry more of the grasp, and the wrist's tilt swings about ±0.4° through the hold (it strays 0.53° at most and ends within 0.03°). On the base `arm.json` all three pass (checked by swapping the base model in). Not loosened: the check is that the arm ends at rest. For the lead: a controller lane (the wrist's tilt is the lightest-damped joint here).
- **On the merged base, not this round's (1):** `soft_tissue_indentation::the_default_fat_matches_each_sites_measured_compliance` (ST2/ST3's T-F3, named failing in its report).
- So **43 = 36 against measurement** (H2r's 34, less the window, plus the two squeeze tests and ST3's T-F3) **+ 3 model-own controller checks + 3 base tissue tests** (`tissue_belly` ×2, `tissue_muscles`) **+ the desktop window check** (environmental).

**After merging the base** (`e347b540`: own-mesh stage 4a, R47a, R48a): stage 4a turned `real_elbow_seating::flexion_axis_against_the_humeral_shaft_bottlang` from ignored to failing (its own decision), so the merged count is **1,531 passed, 44 failed, 138 ignored (37 against measurement)**. The merge touched no file this round changed but the ledger and book-pass list (both sides kept); `arm_builder --check` re-run after it: passes.

**Re-pinned (the model's own values, comments in the tests and chapters):**
- `arm_catchup::grasp_reproduces_the_worked_example`, `grip_strength_as_the_grasp_chapter_quotes_it` (section 1.3);
- `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` (grasped): 10.899 J, 896 and 2202 steps, overlap 24.1 %, peak 412 N (ulna 389, radius 38), 21.0 times, heat 0.005 J, 10.189 J, 16.2 mJ;
- `atlas_shoulder::tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target`: ends 5.41° off (0.24 before) and strays 22.16° (10.67), near the wrist's range towards the thumb (24°). This is the same cause as the three failures above; the window was re-centred, as every round has, because it pins the reckoning error's size, not a measurement.

**Other checks:**
- `cargo clippy --profile measure -p biomech -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean. rustfmt: this round's files clean (other lanes' `tissue/multigrid/mixed.rs` differs on the base, not touched).
- `arm_builder --check`: passes. `--volume --check` not run: the volume does not read the grasp's interossei.
- `python3 tools/book/sources.py check`: 2,559 sources ok (2,578 after the merge).
- `./book/build.sh`: built (the usual mdbook-katex version warning). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.
- **Timing:** 45 W throughout; no solver cost or wall time is compared.
- `target/`: the measure profile only.

## 7. For the owner and the lead

1. **The squeeze test now fails (4.24 N/N against 1.5–3.9).** Its pass rested on a lever that was the lumbrical's. Kept failing by the fault-pass rule. Is the band's bottom (an assumption) or its top (`kursa2005`, an abstract, a fingertip press) worth a research lane, now that a measured lever moves it?
2. **H2's phalanx loads finger by finger contradict `neumann2019grip`** (38 M, 38 F, full). Should the next hand round choose among the LP's equal optima by least squared activation, and then test the per-finger shares against Neumann?
3. **T-G1 leans on friction** (204 N without it). Is a like-for-like dynamometer handle (two bars, as `bhardwaj2011` and `odriscoll1992grip` used) worth building in place of the 48 mm cylinder?
4. Library requests (listed, not sent): section 8.

## 8. Sources and requests

**New** (`reference/sources/hand-h2s.toml`): `deshpande2008`, `mirakhorlo2018`, `neumann2019grip`.

**Updated:** `lee2015-finger` (the mislabelled figure), `an1983` (specimens, method, the values both hands use).

**Used, already registered:** `valerocuevas1998`, `kong2005grip`, `buchholz2001`, `goislard2012`, `kozin1999`, `wachter2018ulnar`, `wachter2018median`, `odriscoll1992grip`, `bhardwaj2011`, `mogk2003`, `didomizio2008`, `armstrong1978`, `rolecki1978`, `horii1993`, `infantolino2010`, `buford2005`, `koh2006b`, `kursa2005`.

**Found, not registered (leads):** Francis-Pester et al. 2021 (10.1016/j.jbiomech.2020.110180; finger tendon excursions, 9 specimens; abstract); Fowler et al. 2001 (10.1016/S0021-9290(01)00021-5; MRI levers, 1 subject); Qiu and Kamper 2017 (10.1016/j.jbiomech.2017.10.004); Mühldorfer-Fodor et al. 2017 (10.1016/j.jht.2016.10.009; 152 subjects, the same pressure mat; closed).

**Data requests** (`data-requests.md`, 1.H2s; listed, not sent): `an1983` in full (still the primary, now the sole source of both hands' lever); Mühldorfer-Fodor 2017 in full.
