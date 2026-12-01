# Hand round H2u: the fingers' posture under load on a handle

Lane H, round H2u, 2026-12-01. Base: `feature/accurate-arm-baseline` at `fc703ff8` (J25 merged), fast-forwarded. Inputs read: `hand-h2t.md` and `hand-h2s.md` in full, the hand sections of `execution-ledger.md` and `data-requests.md`, the roadmap's hand rows. No helper: the brief forbade sub-agents, so this round searched and read the literature itself. Nothing downloaded is committed; the one paper read in full (an arXiv accepted version) stayed in `/tmp`.

**Labels.** *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, 45 W, the machine shared with another repository's builds). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it.

**Terms.**
- **H1**: the default lumped grasp (four fingers turn together at one knuckle, closed 61°). **H2**: the staged hand with its own finger joints.
- **Squeeze**: what a dynamometer reads, the push along the line from the palm across the handle.
- **Two-bar dynamometer**: a grip meter (Jamar, MIE) whose palm rests on one bar while the fingers close round another; the space between holds nothing.
- **Braced** / **held**: the wrist held by a splint (the LP balances only the finger joints) / by the model's own muscles (the wrist's flexion and tilt balanced too).
- **Posture solved under load**: this round's option, below.
- **LP**: the linear programme that finds the largest grip the muscles can hold.

## Summary

| Item | Outcome |
|---|---|
| 1. Research | **No measured finger angles on a two-bar handle, and none against wrist flexion in a power grip, were found in a readable form.** `caumes2019` (8 M, 8 F) measured the index's in four wrist postures and three handles and did not report them; `lee1991rim` (4 subjects, maximal grip on five cylinders) is closed; `gulke2010` (11 F, 37 M) is not maximal. The nearest: `goislard2023forcelength` (full; 9 M, 9 F, maximal pinch and press in four wrist postures): the index's joints moved under 10–15°, PIP and DIP not significantly. Measured maximal-grip posture: `goislard2012` (11 M, 33 mm). The model's own: `shimawaki2019` (10 M, CT, 48 mm interpolated; force not reported). No women's grip posture exists, so the sexes cannot be weighted equally. Data requests 1.H2u. |
| 2. Build | **Posture under load, staged off** (`[hand.grip_posture] under_load = false`). Each finger's PIP then DIP closes from the open end of its measured range (`bk2024`) until its pad touches the handle; the knuckle goes where the LP's grip is largest. LPs inside the search are checked against their balances (the small simplex fails on some). |
| 3. Tests | Two-bar (Jamar, braced): 30° loss **13.4 → 18.8 %** against 46.3: **fails** either way; strongest 299 → 409 N (both pass). Cylinder: 337 → 340 N, unchanged in effect. **New held-wrist test** against `mogk2003` (MIE 5.0 cm): measured posture 30.9 % at 45° **fails**; solved 37.7 % **passes** (43.6 ± 10). Neumann per phalanx: 7 → 8 of 12 beyond 1 SD (every tip now the most loaded): **fails** either way. Friction's share on two bars **20 → 44 %**. **New angle test** (solved vs `shimawaki2019` on the 48 mm cylinder): 3 of 12 joints beyond 1 SD, **fails**. Kaufmann's cadaver pull: 0 kgf → 14.8 (+2.9 SD), FDP 8.0 (+3.0), FDS 6.1 (−0.7); printed. |
| 4. The flexed-wrist gap | Passive muscle forces and finger joint passive moments: under 0.5 points. The solved posture barely moves with the wrist (≤ 5.5°). Holding the wrist by muscles adds about 11 points at 30° (solved: 30 %, near `caumes2019`'s 33 % at 28°, held). What remains against `bhardwaj2011` (splinted): the splint and the protocol, and the drive. |
| 5. Recommendation | **Keep the measured posture as the default.** The solved posture's strength rests on friction at the cone's edge, its angles fail the one like-for-like posture test, its phalanx loads are no better, and it over-reads the cadaver pull. Re-test it when `caumes2019`'s angles or a Jamar posture study arrive. |

## 1. Research: finger angles in a maximal grip

### 1.1 What was searched

Web and PubMed searches (2026-12-01) for MCP, PIP and DIP angles during maximal grip on a Jamar, a two-bar handle or a cylinder, at neutral and flexed wrist, and for how the angles change as the wrist flexes. Citations checked against Crossref.

### 1.2 What exists

| Source | What | n, sex | Read | Use |
|---|---|---|---|---|
| `shimawaki2019` | CT bone angles gripping 10, 60, 120 mm cylinders, wrist neutral (jig); interpolated to 48 mm: index 46/62/38, middle 53/62/42, ring 48/64/34, little 42/47/39° (MCP/PIP/DIP), SDs 7–15° | 10 M | full (registered) | the model's posture; the new angle test's target (derived means and SDs) |
| `goislard2012` | Maximal grip, 33 mm cylinder held freely, wrist 34.3 (10.0)° ext; markers: mean over the four fingers MCP 77.6 (3.4), PIP 59.7 (12.8), DIP 49.8 (3.7)°; little PIP 41.6 (10.0), DIP 52.9 (7.4)° | 11 M | full (registered; thesis copy) | printed: another size and method (skin markers vs CT bones: at 33 mm `shimawaki2019` interpolates to an index MCP of 54°, 24° less) |
| `goislard2023forcelength` | Maximal pinch and four-finger press in four wrist postures (−67.8 to +37.8° measured); index instructed to 30° at each joint: MCP 7.8–29.1°, posture effect only in press; PIP 20.7–38.4°, DIP 25.8–41.6°, no posture effect; "finger joint angles remained stable", variations < 15° | 9 M, 9 F | **full** (arXiv accepted version; registry entry upgraded from `registry`) | printed beside the solved posture's change with wrist flexion; not a grip |
| `caumes2019` | Maximal four-finger grip, 28/38/48 mm, four wrist postures; index angles measured, **not reported** (supplement not read); forces normalised | 8 M, 8 F | full (registered) | data request (authors) |
| `lee1991rim` | Maximal grip on five cylinders; MCP and PIP rise as the cylinder narrows, DIP constant; phalanx force centres | 4, sex not in abstract | abstract | data request (library; already 1.H2t) |
| `gulke2010` | Sensor glove, five cylinders, not maximal: PIP 43, MCP 28, DIP 26° on average | 11 F, 37 M | abstract | lead only |
| `popp2023wrist` | Maximal pinch at 11 wrist angles; a robot holding the wrist raised it 20 % at every angle | 15 | abstract (registered) | bears on braced vs held |
| `kaufmann2007jamar` (re-read) | Cadaver FDS/FDP pull on a Jamar; FDP best with the handle on the distal phalanx, FDS on the middle | 11 arms, sex not reported | full (registered) | the cadavers' fingers close to their balance |

Found, not registered: Wu et al. 2009 (NIOSH; Lee and Rim's angles used as model inputs, not reprinted); Al Maskari et al. 2026 (grip by wrist position, no finger angles).

**Sex.** Every finger-posture source in a grip is men only (`shimawaki2019`, `goislard2012`) or does not report sex (`lee1991rim`). The only mixed-sex data (`goislard2023forcelength`, `caumes2019`) are a pinch and press, or unreported. The model's posture stays the men's; recorded.

## 2. The build

### 2.1 Geometry (`biomech_arm::hand::handle`)

- `Handle::closed_joint(arm, q, coordinate, body, far_half)`: closes a finger joint from the open end of its measured range in 1° steps until the body's pad touches the handle, then bisects (60 steps). `None` if the pad touches already fully open, never touches in range, or meets a two-bar handle's edge more than `CLOSED_TOLERANCE` (0.01 mm, judged) deep. With `far_half` only the moving bar's half counts.
- `Handle::close_finger(arm, q, finger, mcp, far_half)`: the knuckle at `mcp` (undeviated), then the PIP and DIP closed in turn: the finger wrapped round the handle with its middle and distal pads on it; `None` if a range cannot reach or the proximal pad presses in.
- Joint ranges: the model's, `bk2024`'s mean active ranges of 390 hands (measured).

### 2.2 The toggle

`GripPosture::under_load` (definition; `[hand.grip_posture] under_load`, default false, not written to `arm.json` while false) and `GripPosture::solved_in(arm)`. `arm.json` is unchanged. Staged: the strength tests read it to choose which posture they assert, and print the other beside it.

### 2.3 The search (`hand_h2_grip.rs`)

- `solve_posture`: each finger's one free angle is its knuckle, from the open end of its range to where its proximal pad touches the handle (on a two-bar handle, the moving bar's half). The knuckle goes where the value (the LP's reading) is greatest: the posture is chosen by the LP's own criterion, the largest squeeze, which is what a subject squeezing as hard as possible seeks. The fingers share no muscle, so with the wrist braced the LP separates by finger and the four are searched together (2° grid, then golden section to 0.01°, judged); with a shared limit (the held wrist, the cadaver clamps) one finger at a time, twice round.
- Contacts of a solved posture count within 0.1 mm (`SOLVED_REACH`, judged), not the measured posture's 3 mm: the closed pads lie on the handle to rounding.
- **The small simplex fails on some of these LPs** (it returns forces that break a joint's balance by up to 0.04 N·m). A search that keeps the largest reading would keep such an answer, so every LP in the searches is checked (`solves`: each row within 1e-6 of its largest term, every bound within 1e-6), retried with its rows scaled to 1, and skipped if neither answer holds (`verified_largest`). In the Kaufmann pull 98 of about 1,700 were skipped; in the flexed-wrist diagnosis (all six LP forms, both postures) 243. Counts are printed.
- `CHOICE_TOLERANCE` (the least-activation choice's accepted shortfall) 1e-5 → 1e-4 of the grip (judged; a solved frictionless posture missed by 2.2e-3 of 218 N). No printed number moved.

### 2.4 What else the LP can add (diagnosis, `grip_with`)

`Extras`: each muscle at least its passive fibre force (rigid tendon; the model's own force–length law; the LP's lower bound is otherwise 0); the finger joints' passive moments (`hand.passive`: `shi2020`, `dionysian2005`); the wrist held by its muscles (its flexion and deviation balanced by every muscle crossing it, the handle adding nothing there because the dynamometer is held in the hand).

## 3. Results (measure profile, 45 W)

### 3.1 Postures

| Handle, wrist | Measured posture (MCP/PIP/DIP) | Solved under load |
|---|---|---|
| any | index 46/62/38, middle 53/62/42, ring 48/64/34, little 42/47/39 | |
| two-bar 0° | | index 43/69/19, middle 54/55/64, ring 56/43/71, little 40/50/24 |
| two-bar 45° | | index 43/69/19, middle 53/59/59, ring 55/46/67, little 40/50/25 |
| cylinder 0° (and −35°) | | index 43/69/19, middle 50/68/41, ring 52/57/49, little 42/43/37 |

The solved fingers hardly open as the wrist flexes: at most 5.5° at any joint from 0 to 45° (two-bar). `goislard2023forcelength`'s instructed index moved under 10–15° in pinch and press (not like for like).

**New test `the_posture_solved_under_load_against_the_measured_grip_posture`** (48 mm cylinder, wrist neutral, against `shimawaki2019` interpolated, derived SDs; window 1 SD, decided before the run): index DIP 19.2° vs 38.3 (10.6), −1.80; ring PIP 56.8 vs 63.5 (6.6), −1.01; ring DIP 49.1 vs 34.3 (9.4), +1.56; the other nine within 1 SD. **Fails** (3 of 12). Like for like but for the grip force, which `shimawaki2019` did not report.

### 3.2 Grip tests, toggle off (asserted) and on (printed; asserted with the toggle on in a local variant run)

| Test | Measured posture | Solved under load | Measured |
|---|---|---|---|
| Cylinder T-G1 strongest | 337 N at −80° (−0.49 SD) | 340 N at −80° (−0.47 SD) | 402.1 (131.4) N |
| Cylinder at 40° flexion | 227 N, 33 % less | 226 N, 34 % less | |
| Cylinder friction's share; frictionless | 47.3 %; 204 N | 47.5 %; 207 N | |
| Two-bar strongest | **299 N** at −80° (−0.78 SD; H2t 301) | 409 N at −80° (+0.06 SD) | 402.1 (131.4) N |
| Two-bar neutral / 30° / 45° | 268 / 232 / 202 N | 354 / 287 / 235 N | |
| Two-bar loss at 30° (braced) | **13.4 %** (H2t 13.7) | **18.8 %** | 46.3 % (`bhardwaj2011`): **fails** both |
| Two-bar loss at 45° (braced) | 24.5 % | 33.6 % | (43.6 held, below) |
| Two-bar at −35°: grip; friction; frictionless | 289 N; 20.3 %; 193 N | 385 N; 43.5 %; 218 N | |
| **Held wrist, MIE 50 mm (new)**: neutral | 249 N (−0.70 SD) | 305 N (−0.15 SD) | 321 (102) N |
| Held loss at 45° | **30.9 %: fails** | **37.7 %: passes** | 43.6 % (`mogk2003`, ±10) |
| Neumann per phalanx | 7 of 12 beyond 1 SD; index tip not its largest | 8 of 12 beyond 1 SD; every tip the largest | **fails** both |
| Ulnar block at −35° (cylinder) | 0.0 % | 0.0 % | 26.9–38 % (abstracts) |
| Kaufmann pull, both / FDP / FDS (kgf) | 0 / 0 / 0 | 14.84 (+2.86) / 7.96 (+2.95) / 6.05 (−0.65) | 11.4 (1.2) / 5.9 (0.7) / 6.7 (1.0) |

H1 (the default lump) is unchanged: braced 23.2 % at 30°, held 28.9 % at 45°, both failing as before.

Neumann, solved posture, z per phalanx (distal/middle/proximal): index +0.91/+0.62/−2.44; middle −1.20/+0.63/+3.70; ring −1.37/+1.08/+3.05; little −2.03/−1.38/−1.00.

### 3.3 The flexed wrist's gap (`diagnose_the_flexed_wrists_loss`, two-bar 47.6 mm)

| LP | Measured posture: 0° / 30° (loss) / 45° (loss) | Solved: 0° / 30° (loss) / 45° (loss) |
|---|---|---|
| as it is | 268 / 232 (13.4 %) / 202 (24.5 %) | 354 / 287 (18.8 %) / 235 (33.6 %) |
| + muscles' passive forces | 268 / 232 (13.4 %) / 202 (24.5 %) | 353 / 287 (18.8 %) / 234 (33.7 %) |
| + joints' passive moments | 263 / 227 (13.6 %) / 198 (24.7 %) | 351 / 285 (18.9 %) / 232 (33.8 %) |
| + both | 263 / 227 (13.6 %) / 198 (24.7 %) | 351 / 284 (19.0 %) / 232 (33.9 %) |
| wrist held | 256 / 196 (23.6 %) / no verified answer | 314 / 220 (30.0 %) / 195 (37.9 %) |
| wrist held + both passive | 252 / 192 (23.6 %) / 176 (30.1 %) | 312 / 218 (30.2 %) / 193 (38.1 %) |

Force–length: the middle finger's FDP slip can pull 0.73 / 0.47 / 0.28 of its peak at 0 / 30 / 45° (solved posture), its FDS slip 0.88 / 0.78 / 0.69.

**What still explains the gap** to `bhardwaj2011`'s splinted 46.3 % at 30°:
- not the posture (+5 points; the fingers barely open), not the passive tissues (< 0.5 point);
- holding the wrist by muscles adds about 11 points (solved 30 % at 30°, near `caumes2019`'s about 33 % at 28°, wrist held), but Bhardwaj splinted it;
- the splint and protocol (its splint cost 19–25 %, one attempt per posture in a fixed order, no SD; `didomizio2008` lost about 24 % braced at 30°, graph-read) and the drive (FDS EMG −18 to −24 % with the wrist flexed, a lead; `popp2023wrist`: holding the wrist externally raised a pinch 20 %): neither is modelled.

## 4. Recommendation

**Keep the measured posture as the default; keep the solved posture staged.**
- Its main gain on two bars is friction: every loaded pad at the cone's edge, friction 44 % of the reading (20 % measured posture); μ 0.45 is a composite.
- Its angles fail the one like-for-like posture test (3 of 12 joints beyond 1 SD); its phalanx loads are no closer to `neumann2019grip` (8 of 12 against 7), though each tip now carries the most.
- It over-reads the cadaver pull (+2.9 SD both, +3.0 FDP): choosing each knuckle for the largest reading gives the cadaver hand a freedom its fingers did not have.
- For it: the held-wrist test passes only with it (37.7 % against 43.6), and it is the only H2 posture that balances under the flexors alone.
- Re-test it when `caumes2019`'s index angles or a Jamar posture study (data requests 1.H2u) give a two-bar or flexed-wrist target.

## 5. Tests and checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, 45 W, `-j 2`, 4 test threads; on this round's branch before merging ST5): **1,555 passed, 53 failed, 146 ignored.** Against J25's 1,555 / 51 / 144: the two new tests below fail and the two new diagnoses are ignored; every other test has the same verdict, by name. The 53:
- against measurement 49: wrist muscles 10 (`atlas_forearm` ×6, `carpus_round4`, `carpus_round5`, `carpus_round6` ×2); wrist bones 2 (`joint_round20`); elbow 19 (`atlas_arm` ×4, `atlas_forearm` Ettema ×4, `flexor_sharing` ×4, `real_elbow` ligaments, `real_elbow_round9` T4k, `real_elbow_seating` Bottlang, `real_elbow_round19` relaxed rest, `arm_part` Murray, `joints` ×2); shoulder 1; hand 13 (`grasp` held and Kaufmann, `arm_catchup` braced, `hand_h2` T-F2, `hand_h2_grip` ×9: five thumb tests, Neumann, two-bar, and this round's two); soft tissue 2 (`soft_tissue_probe`, the fat pads in `tissue_thin_bodies`); nerves 2;
- the base's tissue tests 2 (`tissue_belly`), the real elbow's curl, and the desktop window check (environmental).

**`biomech_labs`:** 330 passed, 4 failed (`arm_catchup` braced grip, `arm_part` Murray, `joints` ×2: the base's), 5 ignored.

**After merging `feature/accurate-arm-baseline` (ST5, `ca046b4b`):** no conflict; ST5 touched no hand file. `hand_h2_grip` re-run on the merge: the same 8 passed, 9 failed, 6 ignored. The whole count was not run again (by addition, ST5's own report gives its tests' verdicts).

**New tests (against measurement):**
- `hand_h2_grip::the_grip_with_the_wrist_held_on_an_mie_handle_against_mogk2003`: fails (measured posture 30.9 %; solved passes).
- `hand_h2_grip::the_posture_solved_under_load_against_the_measured_grip_posture`: fails (3 of 12 joints).

**New ignored diagnoses:** `diagnose_the_flexed_wrists_loss`, `survey_the_posture_solved_under_load`.

**Changed, not loosened:** T-G1, the two-bar test, Neumann and the ulnar-block test assert in the arm's own posture (`Posture::of`, the measured one) exactly as before and print the other; the H2 Kaufmann print adds the solved posture. No window moved. No model-own value was re-pinned.

**Other checks:**
- `arm_builder --check` and `--volume --check`: pass (`arm.json` unchanged).
- `cargo clippy --profile measure -p biomech_arm -p arm_builder -p biomech_labs --all-targets -- -D warnings`: clean. rustfmt: this round's files clean.
- `python3 tools/book/sources.py check`: 2,634 sources ok (after the merge).
- `./book/build.sh`: built (the usual warnings: mdbook-katex's version, a large search index, an unclosed `<run>` tag in `appendix/sources.md` from another lane's entry). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- `arm_builder --check` and `--volume --check` re-run after the merge: pass.
- Proofs: not touched.
- **Timing:** 45 W, the machine shared (cargo `-j 2`); no wall times compared. Solver cost by counts: a braced posture search is about 60 LPs (grid) + 30 (golden); a held one about 560.

## 6. For the owner and the lead

1. **The bent-wrist target.** Braced (`bhardwaj2011`, splinted, 46.3 % at 30°) the model loses 13–19 %; held (`mogk2003`, 43.6 % at 45°) the solved H2 passes. `didomizio2008` (braced, about 24 % at 30°) and `caumes2019` (held, about 33 % at 28°) sit nearer the model. Should Bhardwaj's splinted 46.3 % stay the braced target, or be judged with Di Domizio's alongside it until a randomised splinted/unsplinted study exists?
2. The small simplex in the hand tests fails on some LPs (balances broken by up to 0.04 N·m). This round checks every search answer; the fixed-posture tests do not. A robust LP (bounded-variable simplex with a Harris ratio test, or an interior-point method) would remove the doubt; it is a test-harness change touching every hand LP.

## 7. Sources and requests

**New** (`reference/sources/hand-h2u.toml`): `lee1991rim`, `gulke2010`.
**Upgraded:** `goislard2023forcelength` read in full (was `registry`).
**Used, already registered:** `shimawaki2019`, `goislard2012`, `caumes2019`, `kaufmann2007jamar`, `bhardwaj2011`, `mogk2003`, `neumann2019grip`, `popp2023wrist`, `didomizio2008`, `bk2024`, `shi2020`, `dionysian2005`, `wimer2009cyl`.
**Data requests** (`data-requests.md` 1.H2u; listed, not sent): `caumes2019`'s index angles (authors), `lee1991rim` and `gulke2010` full texts, `goislard2023forcelength`'s Fig. 2 values, a Jamar finger-posture study by wrist angle and sex, a randomised splinted/unsplinted grip study with EMG.
