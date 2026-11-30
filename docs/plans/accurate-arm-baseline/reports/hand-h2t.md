# Hand round H2t: the wrist's swing settled, the squeeze band replaced like for like, H2's grip by least activation, and a two-bar dynamometer handle

Lane H, round H2t, 2026-11-30. Base: `feature/accurate-arm-baseline` at `fbf6a959` (H2s merged), fast-forwarded. Inputs read: `hand-h2s.md` (in full), `hand-h2r.md`, `r46a-interossei-grip.md`, `r45a-finger-flexor-lengths.md`, and the lead's decisions on H2s (agent queue).

One research helper searched and read the literature on the squeeze band's basis and on the two-bar dynamometer. Its downloads are in git-ignored `local/research-data/h2t-helper/`; none is committed, and nothing in it was run. Two of its file names do not match their content: `cadaver_fdp_fds_grip_amjorthop.*` is `kaufmann2007jamar` and `dong2012handle.*` is `mcdowell2012handle`. This round re-read `kaufmann2007jamar`'s methods and Table and `neumann2019grip`'s Fig. 31 and protocol itself.

**Labels.** *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, 45 W). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it.

**Terms.**
- **H1**: the default lumped grasp (four fingers turn together at one knuckle). **H2**: the staged hand with its own finger joints.
- **Squeeze**: what a dynamometer reads, the push along the line from the palm across the handle.
- **Two-bar dynamometer**: a grip meter (Jamar, MIE) whose palm rests on one bar while the fingers close round another; the space between the bars holds nothing.
- **Activation horizon**: the time the controller gives each muscle's activation to reach what it asks (0.02 s here).
- **Σa²**: the sum of the muscles' squared activations, the model's rule for sharing a load among muscles.

## Summary

| Item | Outcome |
|---|---|
| 0. Controller regression | **Fixed in the controller.** Cause: the controller reckoned each muscle's force–velocity at the joints' own speed, so it cancelled the fibres' damping of the error, one activation horizon late. That acts as an inertia the controller does not see; on the light wrist-deviation joint (0.004 kg·m²) between the co-contracting finger flexors and wrist extensors it was about four times the joint's own (derived from the swing: 20 s⁻¹ / √5 ≈ 8.8 rad/s, the observed 1.4 Hz). Horizon 10 ms settled, 40 ms ran 20° off. New `Tracking::fibres_at_the_target_speed` (off by default) reckons the fibres at the target's speed, leaving their damping on the error. Used in the whole-arm task: **all four runs pass**; every joint ends within 0.02°. No settling check was loosened. |
| 1. Squeeze band | **Not like for like; replaced.** Top 3.9 = `kursa2005`'s index fingertip **pinch** (full: MCP 33–37°, PIP 49–54°, wrist 15° ext; 10 F, 5 M); bottom 1.5 = an assumption. No living FDS/FDP force has been measured in a power grip or per newton of grip. New like-for-like test, H1's tendon-to-dynamometer transmission against `kaufmann2007jamar` (11 cadaver arms, sex not reported; Jamar position 2, wrist 35° ext, 142 N per clamp): both 10.22 kgf vs 11.4 (1.2), **−0.98 SD, passes**; FDP alone 4.92 vs 5.9 (0.7) and FDS alone 5.30 vs 6.7 (1.0), **−1.40 SD each, fail**. The 4.24 N/N is printed against no target, decomposed: 2.79 N tendon per N of squeeze (cadavers 2.54, derived, no intrinsics) × 1.52 N squeeze per N of load (the grip law, a model rule). |
| 2. Σa² among H2's optima | **Built.** The LP's optimum is resolved by `share_load` on the optimum's face. Σa² falls 15.55 → 15.22 (strongest wrist); **the contact forces do not change**: at the greatest squeeze they are unique. New per-phalanx test against `neumann2019grip` Fig. 31 (38 M, 38 F, with SDs): **fails** — 7 of 12 phalanges beyond 1 SD; the index's middle phalanx carries more than its tip. **Friction:** every loaded contact sits on its friction cone's edge; friction gives 46–47 % of the cylinder grip; frictionless 204 N (−1.51 SD). T-G1 passes (337 N, −0.49 SD) and stays provisional. |
| 3. Two-bar handle | **Built for H2, as far as measured.** Span measured: Jamar position 2 47.6 mm (`wimer2009cyl`; 47 mm `mcdowell2012handle`; MIE 5.0 cm `mogk2003`). Bar cross-section and finger angles on a two-bar handle: **not measured** (data requests); judged: the cylinder posture (`shimawaki2019`, 10 men) and a round moving bar; only the pads on the moving bar's half press. H2: **301 N (−0.77 SD), passes**; at 30° flexion 13.7 % weaker vs `bhardwaj2011`'s 46.3 %: **fails**; 45° 24.6 % (`mogk2003` 43.6, held: printed); ulnar block 0 %; friction 20 % of the grip, frictionless 193 N. **H1 is unchanged**: its lever is square to the squeeze, so the span does not enter; its posture on a two-bar handle is not measured. |

## 0. The controller regression

### 0.1 Diagnosis (measure profile, 45 W)

H2s left `atlas_shoulder`'s three held-kilogram runs failing "wrist_deviation is still moving". The rigid run's trace: wrist deviation swings ±0.4–0.5° with a period of about 0.7 s from 0.6 s to the end (2.0 s), decaying hardly at all; every other joint within 0.1°.

| Run (rigid tendons) | Wrist deviation: strayed / ended | Settles? |
|---|---|---|
| base (rate 20 s⁻¹, horizon 20 ms) | 0.53° / −0.03°, swinging | no |
| rate 30 s⁻¹ | 0.17° / 0.03° | yes |
| horizon 10 ms | 0.11° / 0.00° | yes |
| horizon 40 ms | 19.70° / 11.21° | no (runs away) |
| fibres at the target's speed, 20 ms | 0.11° / 0.02° | yes |
| fibres at the target's speed, 40 ms | 0.51° / 0.01° | yes |

The horizon dependence points at the planned-ahead lag. The controller asks for activations from the state predicted one horizon ahead, the error held. Each muscle's force there is reckoned at the predicted speed, which includes the error's present speed, so the controller asks for the activation that cancels the fibres' force–velocity damping of that error. It arrives a horizon later, when the error's speed has changed; the cancelled damping `b` then acts on `v(t) − v(t − T)` ≈ `T v̇`, an inertia `bT` the inverse dynamics does not include. With gains `K`, `D` designed for inertia `I`, the loop behaves as `K I/(I + bT)`: a slower, less damped mode. The swing's 8.8 rad/s against the tracking's 20 s⁻¹ gives `I/(I + bT)` ≈ 0.19, so `bT` ≈ 4 I (derived). Since H2s, FDS and FDP carry more of the grasp and the wrist's extensors more against them, so `b` on wrist deviation grew. (H2s checked that the base `arm.json` passes.)

### 0.2 The fix (`crates/biomech/src/task.rs`)

- `Tracking::fibres_at_the_target_speed` (`with_fibres_at_the_target_speed()`): in `track_with` and `track_coordinates_with` the fibre speed is `−r · q̇_target` (the tracked coordinates' target speeds; untracked keep their own). Along the target and in a held pose the reckoning is unchanged; the fibres' damping of the error is left to act, as a muscle's intrinsic viscosity does.
- Off by default (every other run keeps its numbers); on in `atlas_shoulder::whole_arm_with`. Module notes explain it.
- New focused test `biomech/tests/task.rs::fibres_reckoned_at_the_target_speed_leave_their_damping_of_the_error` (arm26 elbow): on the target both reckonings agree; turning at 0.1 rad/s into flexion the flexors are asked less (BIClong 0.1572 → 0.1562). Passes.

### 0.3 Results and re-pins (model-own, comments in the test and the chapter)

| Run | Before | H2t |
|---|---|---|
| rigid: strayed / ended | 0.35° / 0.04° (failing "still moving") | **0.24° / 0.02°, passes** |
| rigid: work, damping, gain | 11.40, 0.87, 10.53 J | 11.40, 0.87, 10.53 J |
| rigid: deltoid front / ECRL / ECRB | 0.50 / 0.16 / 0.10 | 0.51 / 0.22 / 0.15 (H2s's lever; never reached the quote while failing) |
| stretchy: strayed / ended / work / gain / tendons | 0.42° / 0.01° / 11.87 / 11.00 / 0.39 J | **0.20° / 0.02° / 11.89 / 11.02 / 0.41 J, passes** |
| moving girdle | failing | **passes** |
| slack-length reckoning (model-own window) | wrist dev. ended 5.41°, strayed 22.16° | wrist dev. strayed **5.10°**, ended 0.17°; wrist **flexion** ends **1.96°** off (the largest); window moved to those two |

## 1. The squeeze band

### 1.1 What the band was (helper, `kursa2005` full text; R18e §7.2)

- **Top, 3.9 N/N** = FDP 2.4 (0.7) + FDS 1.5 (1.0) N per newton of **index fingertip force**: 15 patients (10 F, 5 M) at open carpal tunnel release, buckle transducers; MCP set to 45° but measured 33–37°, PIP 49–54°, DIP 18–24°; 96 % of the force normal to the load cell; wrist 15° extension; "high precision, isometric pinch". H2's T-F1 already tests it like for like.
- **Bottom, 1.5 N/N** = "load near the joints, a hook grip; assumption" (R18e).
- **The model's metric** = FDS + FDP per newton of a 2 kg load held by friction in a power grasp, with the grip law (S 1.67, μ 0.45, w 1.22). Not like for like with either end.

### 1.2 What exists (helper search)

| Source | What | n, sex | Use |
|---|---|---|---|
| `kaufmann2007jamar` (full) | Cadaver FDS/FDP pulled 142 N per clamp on a Jamar pos. 2, wrist 35° ext / 7° ulnar, intrinsics not pulled: 11.4 (1.2) kgf both, 5.9 (0.7) FDP, 6.7 (1.0) FDS; best over handle tilt (68°, 78°, 51°) | 11 arms, sex/age not reported | **adopted, like for like with the transmission** |
| `goislard2012` (full, thesis copy) | Model estimate from measured pressure maps on a 33 mm cylinder: FDS + FDP 1.20–2.19 N per N of each finger's force | 11 M | estimate; printed in the report only |
| `martinbrevet2017ibox` (full) | Power grasp of a 0.37 kg box: grip/weight ≈ 3.4–3.8 (derived), friction unknown | 24 (10 F) | not like for like with the grip law |
| `schuind1992`, `dennerlein1998`, `kursa2006`, `edsfeldt2015` | in-vivo tendon forces in pinch, tapping, unloaded motion or unloaded fists | 5–12 | none usable per newton of grip |
| `irwin2008tendon` | modelled tendon tension per N grip, "relative, not absolute" | 53 (25 M, 28 F) | not usable |
| `kinoshita1996b` | grip vs held load (0.5–2 kg cylinders) | 26 (11 F, 15 M) | abstract only; data request |

### 1.3 Replacement (`grasp.rs`)

- **New, asserted:** `the_flexor_tendons_pulled_on_a_jamar_handle_against_kaufmann2007jamar`. H1, interossei off, 142 N on FDS (both lines; equal 12.40 mm levers, so the split does not matter) and/or FDP (11.50 mm), reading = moment / squeeze lever (33.9 mm), as H1's grip test reads it. Each mode within 1 SD.

| Mode | H1 reads | Measured | z | Tendon per N read |
|---|---|---|---|---|
| both 142 N | 100.2 N = 10.22 kgf | 11.4 (1.2) kgf | −0.98 | 2.83 (cadavers 2.54, derived) |
| FDP alone | 4.92 kgf | 5.9 (0.7) | **−1.40** | 2.94 |
| FDS alone | 5.30 kgf | 6.7 (1.0) | **−1.40** | 2.73 |

**Fails** (on each alone). The cadavers' best tilt differs by mode (FDS's with the middle phalanx on the handle, FDP's with the tip); H1 has one knuckle lever. Decided before the numbers were seen: every mode asserted in H1.
- **`a_held_weight_needs_a_squeeze_the_finger_flexors_make`**: the 1.5–3.9 assertion removed (unlike), a comment explains; prints 4.24 N/N, 2.79 N per N of squeeze, 1.52 squeeze per N of load; the FDP:FDS pin (2.2–2.4, model-own) kept. Passes.
- **`the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio`**: the same band removed; the held-ratio check stays (sensitivity). Passes.
- **H2 side** (`the_flexor_tendons_pulled_on_a_jamar_handle_printed_beside_kaufmann2007jamar`, printed): in H2's fixed measured posture the flexors alone cannot balance the fingers on the moving bar, reading 0. A probe releasing one joint at a time: with the MCP balance left out both clamps read 13.6 kgf and FDS alone 7.0; FDP alone needs the PIP or DIP released (8.7 kgf DIP-free). The cadavers' fingers close to their own balance; H2's posture is fixed. Not like for like, so not asserted.

## 2. H2's equal grip optima (`hand_h2_grip.rs`)

### 2.1 The choice

`grip_by_least_activation`: after the LP's optimum `t*`, `biomech::control::share_load` (the controller's least-Σa² solver) on the same rows with the grip at `t*(1 − 1e-7)`. Muscle columns = moment arms × capacity (activation 0–1, rigid tendon, no passive force, as in the LP). Contact edges = their rows × 1e4 N (judged: a contact counts (f/1e4)², 10⁻²–10⁻³ of a muscle per N², so it only breaks ties; 3e3 and 1e4 give identical shares; 3e4 and above do not converge). Accepted if the shortfall is within 1e-5 of the grip (at 40° flexion it stops 5.6e-4 N short of 197 N, unconverged; judged tolerance). `largest_grip_by` now returns the chosen forces; the grip value is the LP's.

### 2.2 What it changes

| Wrist | Σa² (vertex → chosen) | Contacts | Friction's share of the grip | Contacts on the cone's edge |
|---|---|---|---|---|
| −80° (T-G1 strongest, 337 N) | 15.547 → 15.223 | **unchanged** | 47.1 % | 10 of 12 (2 unloaded) |
| −35° (self-selected, 319.4 N) | 15.624 → 15.367 | **unchanged** | 46.4 % | all loaded ones |

The phalanx loads are not an arbitrary vertex: at the greatest squeeze they are unique in this posture. Only the muscles' forces move.

### 2.3 Against `neumann2019grip` (new, `the_phalanx_loads_of_the_least_activation_grip_against_neumann2019grip`)

Fig. 31 (p. 59; 47.75 mm cylinder; 76 adults, 38 M, 38 F; dominant and non-dominant pooled; elbow 90°, semipronation, wrist free to extend) gives each region's share of the whole hand with SDs. Like for like: normal forces on the phalanges of a ~48 mm cylinder at maximal effort. Not like for like, left out: the MCP pads, thumb and palm (H2 has no such contacts). Compared as each phalanx's share of the twelve finger phalanges (the twelve sum to 53.3 % of the hand; each SD divided by the same sum, derived, ignoring the sum's spread). Window 1 SD (T-G1's), plus the measured finding that each finger's distal phalanx carries the most (§5.1.7.3.1). Decided before the numbers.

| Phalanx | H2 (%) | Measured (%) | z |
|---|---|---|---|
| index distal / middle / proximal | 12.2 / 13.5 / 0.6 | 15.4 (3.9) / 6.6 (3.2) / 7.3 (3.0) | −0.80 / **+2.18** / **−2.22** |
| middle | 21.3 / 9.1 / 17.4 | 19.9 (3.8) / 9.4 (3.2) / 4.9 (2.3) | +0.39 / −0.08 / **+5.58** |
| ring | 10.7 / 7.6 / 4.4 | 16.3 (3.0) / 6.9 (2.8) / 2.4 (1.7) | **−1.89** / +0.22 / **+1.16** |
| little | 3.1 / 0.0 / 0.0 | 7.7 (2.4) / 2.1 (1.5) / 1.1 (1.1) | **−1.90** / **−1.38** / −1.00 |
| finger totals | 26.4 / 47.9 / 22.6 / 3.1 | 29.3 / 34.1 / 25.7 / 10.9 (no SD) | printed |

**Fails**: 7 of 12 beyond 1 SD (little proximal at −1.00 is at the edge); the index's distal phalanx is not its most loaded. T-G1 (337 N, −0.49 SD) passes and stays provisional: it leans on friction at the cone's edge (frictionless 204 N, −1.51 SD), and its phalanx loads disagree with the mat.

## 3. The two-bar dynamometer handle

### 3.1 Measured dimensions and postures (helper)

| Quantity | Value | Source | n, sex | Label |
|---|---|---|---|---|
| Jamar span, position 2 | 47.6 mm at the middle of the grip | `wimer2009cyl` | 10 M | measured |
| | 47 mm (positions 1–3: 34, 47, 60 mm) | `mcdowell2012handle` | 6 M, 6 F | measured |
| | 1 7/8 in (positions 1 3/8–3 3/8 in, ½-in steps) | Jamar manual | — | maker |
| MIE span | 5.0 cm | `mogk2003` | — | measured (protocol) |
| Bar width, cross-section, curvature | not found ("curved at grip centre", second-hand) | — | — | **data request** |
| Finger angles on a two-bar handle | none found | — | — | **data request** |
| Nearest postures | `shimawaki2019` (cylinders, 10 M, CT; the model's); `goislard2012` 33 mm cylinder MCP 77.6, PIP 59.7, DIP 49.8° (11 M) | | men only | measured |
| Self-selected wrist on a Jamar | 35° extension, 7° ulnar; "sex did not affect wrist position" | `odriscoll1992grip` (abstract) | 20, both sexes | measured |

No women's finger posture exists for any of these, so the sexes cannot be weighted equally; the posture is the men's (recorded).

### 3.2 The build (`hand_h2_grip.rs`: `two_bar`, `Measure::TwoBar`)

- The handle at the Jamar's 47.6 mm, fitted to the measured posture's pads as the cylinder is.
- `Measure::TwoBar`: contacts on the palm's half are removed (the gap between the bars holds nothing); the reading is the moving-bar pads' push along the squeeze, within their friction cones.
- Judged: the moving bar's face round (the span's cylinder), the cylinder's posture.
- **H1:** unchanged. Its lever is the knuckle axis's distance from the squeeze line through the handle's far point, which does not depend on the span; no two-bar posture is measured to change its 61° closure or its PIP/DIP excursion.

### 3.3 Re-run on it (`the_grip_on_a_two_bar_dynamometer_against_the_jamar_studies`)

| Quantity | Cylinder (T-G1) | Two-bar | Measured | Verdict (two-bar) |
|---|---|---|---|---|
| strongest | 337 N at −80° | **301 N at −80° (−0.77 SD)** | 402.1 (131.4) N | passes |
| self-selected (−35°) | 319.4 N | 288.6 N | — | printed |
| neutral / 30° / 45° | 295 / 250 / — N | 266 / 229 / 200 N | — | |
| loss at 30° (braced) | 15 % | **13.7 %** | 46.3 % (`bhardwaj2011`, window 10 points) | **fails** |
| loss at 45° | — | 24.6 % | 43.6 % (`mogk2003`, held by the muscles) | printed (unlike) |
| ulnar block at −35° | 0.0 % | 0.0 % | 26.9–38 % (abstracts), floor 6–13.5 | printed |
| friction's share; frictionless grip | 46.4 %; 204 N | **20.0 %; 193 N** | — | printed |
| contacts | 12 (proximal on the palm side) | 8 on the moving bar: middle phalanges and tips | — | |

H1's braced (`arm_catchup`, 23.2 % at 30°) and held (`grasp`, 28.9 % at 45°) losses and its ulnar block (13.6 % held, 12.0 % braced) are unchanged by the span (above): still failing / printed as in H2s.

**Finding.** On the two-bar handle H2's grip rests far less on friction (20 % against 46 %), because the pads on the moving bar push nearly along the squeeze. Its flexed-wrist loss stays as short as the cylinder's.

## 4. Tests and checks (measure profile, 45 W)

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, 45 W): **1,537 passed, 42 failed, 139 ignored.**

Against H2s's merged 44 (37 against measurement, 3 controller checks, 3 base tissue, the desktop):
- **Now pass (3 + 2 retired assertions):** the three held-kilogram runs (section 0). The two squeeze tests no longer assert the unlike band (section 1.3); they pass on their model-own pins.
- **New, against measurement (3):** `grasp::the_flexor_tendons_pulled_on_a_jamar_handle_against_kaufmann2007jamar` (each tendon alone −1.40 SD), `hand_h2_grip::the_phalanx_loads_of_the_least_activation_grip_against_neumann2019grip` (7 of 12 beyond 1 SD), `hand_h2_grip::the_grip_on_a_two_bar_dynamometer_against_the_jamar_studies` (13.7 % at 30° against 46.3 %).
- So **42 = 38 against measurement + 3 base tissue tests (`tissue_belly` ×2, `tissue_muscles`) + the desktop window check** (environmental). No other test changed outcome.

The 38 by place: wrist muscles 10 (`atlas_forearm` ×6, `carpus_round4`, `carpus_round5`, `carpus_round6` ×2); wrist bones 2 (`joint_round20`); elbow 11 (`atlas_arm` ×3, `flexor_sharing` ×4, `joints` ×2, `real_elbow` ligaments, `real_elbow_seating` Bottlang); shoulder 1; hand 11 (`arm_catchup` braced, `grasp` held and Kaufmann, `hand_h2` T-F2, `hand_h2_grip` ×7: five thumb tests, Neumann, two-bar); soft tissue 1 (`soft_tissue_indentation`, ST3's T-F3); nerves 2.

**Re-pinned (model-own, with comments):** `atlas_shoulder` held-kilogram quotes (rigid: 0.24°, 0.02°, deltoid front 0.51, ECRL 0.22, ECRB 0.15; stretchy: 0.20°, 0.02°, 11.89, 11.02, 0.41 J) and the slack-length reckoning's window (wrist deviation strayed 5.10°, wrist flexion ended 1.96°).

**Other checks:**
- `cargo clippy --profile measure -p biomech -p biomech_arm --all-targets -- -D warnings`: clean (one `needless_range_loop` fixed). rustfmt: this round's files clean.
- `arm_builder --check`: passes. `--volume --check` not run: no model value changed.
- `python3 tools/book/sources.py check`: 2,583 sources ok.
- `./book/build.sh`: built (the usual warnings: a large search index, and an unclosed `<run>` tag from another lane's registry entry, `arm-connective-tissue.toml`). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.
- **Timing:** 45 W throughout; no solver cost or wall time is compared.
- `target/`: the measure profile only.


## 5. For the owner and the lead

1. **The controller option is off by default.** Turned on everywhere it would change every controlled run's numbers (curls, labs, the tissue elbow: other lanes' files). Make it the default in a controller lane, re-pinning model-own quotes?
2. **The squeeze band is gone; H1's tendon transmission fails on each tendon alone (−1.40 SD).** A measured target for the held-weight metric needs grip-vs-load in a power grasp (`kinoshita1996b`, data request) and in-vivo tendon force in grip (none exists).
3. **H2's phalanx loads are forced by the greatest-squeeze criterion, not chosen.** The disagreement with Neumann is then a question of posture or of what people maximise. Is a lane on finger posture under load (the posture adapting to the handle) worth it?
4. **The two-bar handle's bars and postures are not measured.** Measuring a Jamar handle (bars) is cheap; finger angles on it, by sex, would need a study.

## 6. Sources and requests

**New** (`reference/sources/hand-h2t.toml`): `kaufmann2007jamar`, `wimer2009cyl`, `mcdowell2012handle`, `martinbrevet2017ibox`, `edsfeldt2015`.

**Used, already registered:** `kursa2005`, `neumann2019grip`, `shimawaki2019`, `odriscoll1992grip`, `bhardwaj2011`, `mogk2003`, `kozin1999`, `wachter2018ulnar`, `goislard2012`, `schuind1992`, `dennerlein1998`, `kinoshita1996b`, `talsania1998`, `amis1987`, `mcfarland2023`.

**Found, not registered (leads):** `irwin2008tendon` (10.1080/00140130701526408), `kursa2006` (10.1002/jor.20110), `dennerlein1999` (10.1002/jor.1100170205), `macdermid2004` (10.1197/j.jht.2004.04.006), `fransson1991` (10.1080/00140139108964832), the Jamar owner's manual.

**Data requests** (`data-requests.md`, 1.H2t; listed, not sent): `schuind1992`, `kinoshita1996b`, Chao 1976, Lee & Rim 1991, `amis1987` and `talsania1998` full texts, Bechtol 1954 or a Jamar drawing, the MIE specification, a new measurement of finger angles on a Jamar by sex, Houghton 2023.
