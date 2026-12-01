# Hand round H2w: the thumb's extrapolated strengths; the curl past its start; the workspace's untraced pass

Lane H, round H2w, 2026-12-01. Base: `feature/accurate-arm-baseline` at `3b6b5f0a` (H2v, J27 and ST6 merged), fast-forwarded. Inputs read: `hand-h2v.md` and `hand-h2u.md` in full; the thumb rounds' reports where they bear on the restraint and the curl (`hand-h2d.md` §3, `hand-h2e.md` §3, `hand-h2h.md` §3 and §8, `hand-h2q.md`); the hand sections of `execution-ledger.md`; `crates/biomech_arm/tests/common/lp.rs`; `biomech_arm::passive_range`; `biomech::integrate`. No helper (the brief forbade sub-agents).

**Labels.** *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, 45 W, the machine shared with another repository's builds, cargo `-j 2`, `nice -n 10`, one run at a time). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it.

**Terms.**
- **LP**: the linear programme of a strength test; each muscle's force lies between 0 and its **capacity** (`common::lp::capacity`: full activation, rigid tendon, active plus passive fibre force along the tendon).
- **l**: a muscle's fibre length over its optimal fibre length. The arm's passive curve was measured to **l = 1.344** (`persad2021`; 3.63 µm over 2.7 µm). Beyond it the code keeps the curve's own exponential (passive round M2: "flag, not fit"): rate 9.86 / 0.50 = 19.7 per unit of l, so it grows e-fold every 0.05 of l (1 F0 at l 1.50, 5 F0 at 1.58).
- **The CMC's deflection** (hand H2h): the thumb's base (carpometacarpal joint) yields under a pinch until its three passive laws (`kalshoven2024`) carry the moments the LP gave them; `deflected` finds that pose by Newton's method. Since H2q the flexion and abduction laws are of the **measured angles** (Euler angles of the metacarpal in the trapezium's joint coordinate system), not of the model's coordinates (turns about Crisco's two axes).
- **Fault pass**: a measured check that passes only because of a modelling fault; it does not count.
- **Jacobian**: the matrix of how the state's rate changes with each part of the state; the implicit integrator (TR-BDF2) forms it by nudging each part in turn (finite differences).

## Summary

| Item | Outcome |
|---|---|
| 1. The thumb's strength limits | **Cause found: a solver fault, then a real extrapolation.** (a) The CMC's deflection search took full Newton steps on the measured (Euler) angles and landed on other branches: CMC coordinates −215°, −564°, +580°, where the thumb's muscles reached **l = 3.45** and capacities **8 × 10¹⁸ N** (adductor pollicis oblique; FPB deep 5 × 10¹⁶, adductor transverse 8 × 10¹², APB 8 × 10¹¹ N). Only `hand_h2_grip`'s T-P4 and T-P5 (Li's envelope and median block) reached them; T-P3 and the li2003 report reached l 1.65. **Fixed**: steps of at most 2° keep the search on the posture's branch. (b) Even so, at the corner where all three CMC laws sit at their measured ends together (extension 32.5°, abduction 28.7°, rotation 49.0°), the adductor reaches **l = 2.08** (capacity 1.5 × 10⁷ N). Kalshoven measured each range with the other rotations locked, so that corner is unmeasured. **Flagged, not capped** (M2's rule): every thumb reading now names any LP muscle past l 1.344 and any CMC measured angle outside Kalshoven's range; a flagged reading cannot pass. |
| Verdicts | **None changed; no fault pass exposed** (every flagged reading was already a failure). Moved: T-P4 area **5,557 → 5,668 N²** (−1.95 → −1.93 SD), 39 of 72 directions flagged; T-P5 **2,800 → 3,108 N²** (−1.77 → −1.70 SD; 50.4 → 54.8 % of before), 48 of 72 flagged. Nothing else moved in any hand test (capacities bit-identical). |
| 2. The `hand_h2_curl` derivative error | **Not H2v's, nor any recent round's.** On `d358d057` (before H2v's merge) it fails identically. H2d's report (the test's first round) already saw "an activation of 1.0000001" at the first step. **Cause: the Jacobian.** The start holds 10 muscles at activation 1 (clamped); the forward difference nudges each to 1 + 10⁻⁷, which the muscle model's input check refuses. Not a law past its range, not a non-smooth curve. **Fixed** in `biomech::integrate`: a column whose forward point is outside the derivative's domain is taken backward, from inside; the check is not loosened. The curl now runs: 10 ms in 542 steps (6 rejected), elbow strayed 0.003°, margin 1.65. **Not run to its end**: about 18 µs steps (H1 240 µs), 419 s per 10 ms, so about 17 hours for the 1.5 s curl; its verdict is not known. |
| 3. Workspace counts | **The untraced pass is GPU2's** `biomech_cuda` `tests/cholesky.rs::a_shift_on_the_device_is_the_shift_on_the_host` (added in `75a1dbb5`, merged `b630cd0a` at 01:40). J26's workspace run (02:03) was on a branch that had merged ST5 but not GPU2, so J26's 1,557 lacked it; J27 and H2v (both on `05e4fc99`, which has GPU2) each counted it. Found by diffing the J26 and H2v workspace logs test by test (`tools/research/h2w/diff_workspace_logs.py`). Base counts: see section 3. |

## 1. The thumb's strength limits

### 1.1 Which muscles, which postures (measured, on the base)

A temporary log in `capacity` (every evaluation with l > 1.344), over `hand_h2`, `hand_h2_grip` and `grasp` with their ignored tests. `hand_h2` and `grasp`: none. `hand_h2_grip`:

| Test | Muscles past l 1.344 (largest l; capacity there) |
|---|---|
| T-P4 `the_thumbs_force_envelope_at_its_proximal_phalanx_against_li2004` and T-P5 `the_median_block_takes_its_measured_share_of_the_thumbs_force` (Li's envelope, CMC free to deflect) | adductor pollicis oblique 3.45 (7.9 × 10¹⁸ N), FPB deep 3.30 (5.1 × 10¹⁶), adductor transverse 2.79 (7.7 × 10¹²), APB 2.69 (8.1 × 10¹¹), FPB superficial 2.16 (1.2 × 10⁷), opponens 1.87 (1.1 × 10⁵), APL 1.75 (2.3 × 10⁴), FPL 1.73 (1.6 × 10⁴), EPB 1.63 (800), EPL 1.39 (33) |
| T-P3 `the_thumb_tips_force_in_five_directions_against_valerocuevas2003` | adductor oblique 1.65 (3,331 N), adductor transverse 1.47 (58), APL 1.41 (85) |
| `the_thumbs_force_at_its_ip_compared_with_li2003` (a report) | adductor oblique 1.62 (1,830 N), adductor transverse 1.47 (57) |

The pinches (`the_thumbs_pinches_against_the_norms`) and every finger test: none.

**The postures.** A second log in `deflected` (1,656 deflections in T-P4) showed every deflection meeting its laws' arguments to 10⁻¹² rad, but 815 leaving the coordinates' ranges, some by whole turns: from (65.4°, −67.1°, 38.8°) one step went to (−215.5°, −139.4°, −29.8°), and the largest seen was flexion +579.9°, abduction −563.9°. The measured angles are Euler angles of the three turns (`CmcAngles::of`: `atan2` and `asin`), so they repeat on other branches; Newton's full steps from a pose far from the target jump to them. There the metacarpal is turned about two axes that do not meet, so the bone is not where the in-range turns put it (the model's axes pass 9.7 mm apart; Crisco measured 9.2), and the thumb's muscles stretched to l 3.45 (derived reading of the mechanism; the stretch is measured).

### 1.2 Where the measured range ends, and how the code extends it

- `persad2021` (full; one human whole muscle, gracilis, in vivo) to l = 1.344; no human whole-muscle passive force beyond it (R43a). `[fibre_dynamics.passive]`: k 9.86, e0 0.50 (passive round M1, derived).
- The code: `PassiveForceLength::value` is the exponential at every l; `passive_range::measured_to` = 1.344 records the range, and `passive_range::flags` prints "PASSIVE CURVE EXTRAPOLATED" lines for the dynamic and strength tests that ask (M2's decision: flag, not fit; real arm muscles reach l 1.41–1.56 at joint limits in surgery, per `passive_range`'s notes).
- `common::lp::capacity` (H2v's) used the curve with no flag.

### 1.3 The choice (by the brief's three options)

- **Limit to the measured range** (cap the passive part at its value at 1.344): rejected. It would contradict M2's standing decision for the same curve, and a cap at 1.344 would make a muscle at l 2 weaker than a living one at its joint limit (`passive_range`'s surgical measurements reach 1.56), an unmeasured choice either way.
- **A physically grounded extension**: no measurement supports one (R43a: none past 1.344 in any human whole muscle). Not built.
- **Flag the postures** (chosen), as the elbow rigs' cartilage validity does (`common::validity`, J23): a reading taken past a measured range is not a pass.

And first the solver fault, which no flag should paper over:

- **`deflected`** (`hand_h2_grip.rs`): Newton steps limited to `DEFLECTION_STEP` = 2° (judged) per coordinate, at most `DEFLECTION_ITERATIONS` = 400; an error if the arguments are not met (before, it returned silently after 60). Where full steps stayed near the pose, the short steps reach the same solution (the pinches' and T-P3's numbers are unchanged to the printed digit).
- **`outside_measured`** (new): one line per cause, for the pose a reading was taken in:
  - a CMC measured angle (each law's argument) outside the range its law was measured over (`kalshoven2024`; `CmcLaw::range`), tolerance 10⁻⁹ rad;
  - the thumb's MCP or IP outside its coordinate's range;
  - an LP muscle (not blocked) with l past `passive_range::measured_to` (`common::lp::beyond_measured`, new; `fibre_stretch` shares `capacity`'s geometry).
  The CMC's own coordinates are not checked against the builder's ranges: those are derived (each from its measured angle with the other coordinates at zero), and the measured angles are what was measured. After the fix every CMC measured angle stayed within Kalshoven's ranges; the coordinates leave the builder's box by up to 29° at the corners (abduction 61.2° against 32.4°).
- **Where the flags count**: T-P3 (a cell within 1 SD with a flag is a miss), T-P4 and T-P5 (the area passes only with no direction flagged), the pinches (a pinch within 1 SD with a flag is a miss); li2003's report prints them. `capacity` itself is unchanged, bit for bit (the earlier draft's reordered product moved the least-activation grip's Σa² by 10⁻⁴, within `CHOICE_TOLERANCE`; reverted).

### 1.4 What remains: the CMC's corner

After the fix the largest stretch is the adductor oblique's **l = 2.080** (capacity 1.55 × 10⁷ N; the transverse head 1.83, 4.3 × 10⁴ N; FPB deep 1.71; APB 1.46; APL 1.38; FPB superficial 1.37) at measured angles flexion **−32.5°** (Kalshoven's extension end), abduction **28.7°** (its abduction end), rotation **49.0°** (its internal-rotation end). The LP's free restraint (H2h) bounds each law at its own range end independently, so the yielding base can sit at all three ends at once. `kalshoven2024` (registry notes, full text read by H2h; 5 M, 5 F) measured flexion and abduction with the axial rotation locked at 0°, and the rotation with the other two locked. That corner was never measured; a living adductor at l 2.08 is past any sarcomere length at which its filaments overlap (judged), so the corner is very likely beyond the living joint's reach. Not changed here (a thumb round's question: a coupled restraint); flagged, and in data requests.

### 1.5 Every hand test re-run (`hand_h2`, `hand_h2_grip`, `hand_h2k`, `hand_lp`, `grasp`, ignored included)

Base and after, one thread each, every printed line compared (`tools/research/h2w/run_hand_tests.sh`, `diff_numbers.py`).

**Verdicts: none changed.** `hand_h2` 11 / 1; `hand_h2_grip` 14 / 10 with ignored (the export test fails without its environment variable, as before); `hand_h2k` 3 / 0; `hand_lp` 4 / 0; `grasp` 15 / 2. **No fault pass exposed.**

**Numbers that moved** (every one):

| Where | Base | H2w |
|---|---|---|
| T-P4 the envelope's area | 5,557 N² (−1.95 SD) | **5,668 N² (−1.93 SD)**; 39 of 72 directions flagged (adductor l up to 2.08); quadrants unchanged 42.5 / 56.2 / 38.7 / 37.5 N |
| T-P5 after the block | 2,800 N² (−1.77 SD), 50.4 % of before | **3,108 N² (−1.70 SD), 54.8 %**; 48 of 72 flagged; the falls unchanged (20.6 / 75.5 / −9.0 / 11.9 %) |
| T-P3 | — | numbers unchanged; flagged: key medial (adductor oblique l 1.414) and opposition lateral (1.367), both already misses |
| li2003 (report) | — | numbers unchanged; deflected abduction flagged (adductor oblique l 1.610) |
| The pinches | — | numbers unchanged; none flagged |

`hand_h2`, `hand_h2k`, `hand_lp`, `grasp`: every line identical. `hand_h2_grip`'s other lines: identical but for wall times. The chapter's quotes of T-P4 and T-P5 (5,704 and 2,901 N², H2q) were already stale against the base (5,557 and 2,800); `arm/thumb.md` now gives both.

## 2. The `hand_h2_curl` derivative error

### 2.1 Which round

- **On `d358d057`** (J27's merge, the commit before H2v's): `the derivative failed at 0.0000 s: muscle flexor_digitorum_superficialis_ring: … activation between 0 and 1; activations (0.01, 1.0000001)`; `Error: Derivative(Muscle { flexor_digitorum_superficialis_ring, InvalidInput })`, 0.18 s. Identical on `3b6b5f0a`.
- H2v's LP is not in the curl's path. The fault is older: the test was written in hand round H2d (`4089d9c5`), whose report says "The first integration step then has an activation of 1.0000001. The muscle model rejects it." Every hand round since has reported "fails at t = 0" (H2e, H2f, H2g, H2h's "activation is not finite", H2p), read as the muscles' shortfall. No round introduced it after H2d; it was there from the start.

### 2.2 The cause (traced)

- The test clamps the start's wanted activations to 1 (`a.min(1.0)`; 10 muscles saturated: FDS ring, little, radial little; DI1, DI2; PI2; lumbricals 1–4).
- `tr_bdf2` forms its Jacobian by forward differences with step `1e-7 · max(|y|, 1e-3)`: for an activation of 1 the nudged state is **1.0000001** exactly as printed.
- `MuscleParameters::rigid_tendon` (and `tendon_force_rate`) refuse an activation outside [0, 1] (`MuscleError::InvalidInput`), and `difference_jacobian` returned the error, ending the integration at t = 0.
- Not a law used past its range, not a non-smooth curve: the solver stepped outside the derivative's domain.

### 2.3 The fix

`biomech::integrate::difference_jacobian`: if the forward point is outside the domain (the derivative returns an error), the column is the backward difference `(f0 − f(y − δ)) / δ`, from inside; if both fail, the forward error is returned. Where the forward point is in the domain the Jacobian is unchanged bit for bit. The muscle model's input check is untouched; the Newton stages still reject any trial point outside the domain and retry shorter, as before. New unit test `a_state_on_the_edge_of_the_domain_gets_its_jacobian_from_inside` (the backward slope; the forward column kept exactly inside; a state held at the edge integrates; a start outside still errors). Every other `biomech` `integrate` test passes unchanged.

The test (`hand_h2_curl.rs`): out-of-domain evaluations are now counted, not printed (each Jacobian makes ten, one per saturated muscle); the integrator's work is printed; `KENOMA_CURL_UNTIL` (seconds) stops the run early for a diagnosis, and a stopped run never passes.

### 2.4 The run

To 10 ms (`KENOMA_CURL_UNTIL=0.01`), measured:

| | Steps (rejected) | Jacobians | Out-of-domain evaluations | Elbow strayed | Margin (1 = slip) | Squeeze held / planned | FDS + FDP | Wall |
|---|---|---|---|---|---|---|---|---|
| H2 (fingers) | 542 (6) | 548 | 5,481 | 0.003° | 1.65 | 159.5–159.6 / 159.6–161.4 N | 407–416 N | 419 s |
| H1 (lumped) | 42 (8) | 50 | 0 | 0.000° | 1.85 | 147.7–147.8 / 133.5–135.1 N | 592–596 N | < 1 s |

- The steps are limited by accuracy (6 rejected in 548), not by the domain: about 18 µs on H2 against 240 µs on H1, each step one Jacobian of 125 states, each evaluation a controller solve.
- **Derived**: the 1.5 s run needs about 81,000 steps, about 17.5 hours at this rate (45 W, under contention). Not run. An earlier unbounded run reached 26 ms in about 10 minutes before it was stopped (one long run at a time).
- **Verdict: not known.** The test stays ignored; it no longer fails at t = 0. The start is still short of its joint forces (middle PIP −0.226 of 0.621 N·m, little DIP −0.146 of 0.104, middle MCP +0.202 of 2.077), so the muscles' shortfall may still show as a slip or a stray once it runs.

## 3. Workspace counts

### 3.1 The untraced pass

Both J27 and H2v counted one pass more than their arithmetic. The workspace logs of J26 (`/tmp/j26/final_ws.log`, 02:03) and H2v (`/tmp/h2v/workspace.log`, 04:11), compared test by test (`diff_workspace_logs.py`, keyed by binary and name):

- new passes: `grasp::the_braced_grip_at_30_degrees_of_flexion_against_didomizio2008`, `hand_h2_grip::the_braced_grip_on_an_mie_handle_…didomizio2008`, `hand_lp` ×4 (H2v's six), and **`biomech_cuda` `tests/cholesky.rs::a_shift_on_the_device_is_the_shift_on_the_host`**;
- new failures: H2u's two; new ignored: H2u's two diagnoses.

The cholesky test is GPU2's (commit `75a1dbb5`, "shifts on the device"; merged into the working branch at `b630cd0a`, 01:40). J26's branch (`ebacad07`) had merged ST5 (`7e68d6cf`, 01:15) but not GPU2, so J26's 1,557 lacks it. J27's and H2v's branches both start at `05e4fc99`, which has it. Arithmetic: J26 1,557 / 51 / 146; + H2u (0 / +2 / +2); + J27 (+2 / +1 / +1); + GPU2 (+1 / 0 / 0) = J27's 1,560 / 54 / 149. H2v: J26 + H2u + H2v (+6 / 0 / 0) + GPU2 = 1,564 / 53 / 148.

### 3.2 The base (`3b6b5f0a`)

`cargo test --profile measure --workspace --no-fail-fast -- --test-threads=4` (cargo `-j 2`, `nice -n 10`, 45 W, shared): **1,567 passed, 54 failed, 149 ignored** (`/tmp/h2w/ws_base.log`, compared test by test).

Against J26's run, every difference by name:
- **passed +10**: H2v's six (`hand_lp` ×4, the two Di Domizio tests); J27's two (`real_elbow_seating::flexion_axis_against_the_humeral_diaphysis_bottlang_j27`, `arm_builder` `elbow::diaphysis::tests::a_tilted_tube_with_a_flared_end_gives_its_own_axis`); ST6's one (`biomech_arm` `tissue_viscoelastic::tests::the_staged_forearm_ratio_reaches_the_forearm_only`); GPU2's one (the cholesky shift, above);
- **failed +3**: H2u's two (`hand_h2_grip`: the held-wrist test against `mogk2003`, the solved posture against `shimawaki2019`) and J27's `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27`;
- **ignored +3**: H2u's two diagnoses and J27's `membrane_transfer_against_pfaeffle_traced_j27`;
- no test changed verdict; none disappeared.

Against H2v's run: +3 passed (J27's two, ST6's one), +1 failed and +1 ignored (J27's). ST6's own run counted two more passes (1,561 on its branch): `biomech`'s `threads_give_the_same_grid_to_the_last_bit` and `the_multigrid_gives_the_same_bits_on_one_thread_and_on_several`, which exist only with the `parallel` feature and are not in a default workspace run. The tests added since `bb7f2f87` (`git diff bb7f2f87 3b6b5f0a`) are H2v's six, ST6's one, J27's two and J27's trace; GPU2's cholesky test was added before it (`2f1f765c..bb7f2f87`), which is why the reports since `bb7f2f87` did not list it.

The 54 failures: H2v's 53 by name, plus J27's ulnar diaphysis.

### 3.3 After this round

The same command on this round's code (`db5ae2fb`): **1,568 passed, 54 failed, 149 ignored** (`/tmp/h2w/ws_after.log`). Against the base, test by test: one new pass, `biomech` `integrate::tests::a_state_on_the_edge_of_the_domain_gets_its_jacobian_from_inside` (this round's); nothing else differs. The 54 failures are the base's, and none is in code this round touched. By area (H2v's grouping, with J27's): wrist muscles 10 (`atlas_forearm` ×6, `carpus_round4`, `carpus_round5`, `carpus_round6` ×2); wrist bones 2 (`joint_round20`); elbow 20 (`atlas_arm` ×4, `atlas_forearm` Ettema ×4, `flexor_sharing` ×4, `real_elbow` ligaments, `real_elbow_round9` T4k, `real_elbow_seating` Bottlang's shaft and J27's ulnar diaphysis, `real_elbow_round19` relaxed rest, `arm_part` Murray, `joints` ×2); shoulder 1; hand 13 (`grasp` held and Kaufmann, `arm_catchup` braced against Bhardwaj, `hand_h2` T-F2, `hand_h2_grip` ×9); soft tissue 2; nerves 2; the base's `tissue_belly` ×2, the real elbow's curl, and the desktop window check (`headless`, environmental).

`hand_h2_curl`'s curl is ignored in the workspace run, as before.

## 4. Checks

- **Workspace**: section 3 (base 1,567 / 54 / 149; after 1,568 / 54 / 149).
- **`biomech_labs`** (`cargo test --profile measure -p biomech_labs`): **330 passed, 4 failed, 5 ignored**, as H2v: `arm_catchup` braced grip against Bhardwaj, `arm_part` Murray, `joints` ×2 (the base's).
- **Hand tests** with ignored: section 1.5; `biomech`'s `integrate` unit tests: all pass (one new).
- `cargo clippy --profile measure -p biomech -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean. rustfmt: the changed files clean.
- `arm_builder --check` and `--volume --check`: pass; `arm.json` unchanged (no model value changed).
- `python3 tools/book/sources.py check`: 2,642 sources ok.
- `./book/build.sh`: built (the usual warnings: mdbook-katex's version, the large search index, the unclosed `<run>` tag in `appendix/sources.md`). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.
- The commit before H2v's merge (`d358d057`) was checked out only to run the curl, then the branch restored.
- **After merging `feature/accurate-arm-baseline` (`bbf0dd3d`, J28: a measured ulna, staged off):** the ledger and book-pass conflicts were append-only and both sides kept; J28 touched no hand file and no quote of this round. On the merge: `arm_builder --check` and `--volume --check` pass, `hand_h2` 11 / 1 as before, `sources.py check` 2,642 ok. The workspace was not run again (J28's report gives its own tests).

## 5. For the owner and the lead

1. **The thumb's base at its corner.** The free CMC restraint lets the yielding base sit at all three of Kalshoven's range ends at once, which the study never measured together; there the adductor's fibres reach twice their length. Flagged here, and every reading there now fails. A thumb round could bound the three laws together (a coupled restraint), once a measurement of the combined ranges exists (data requests 1.H2w); until then the flag stands.
2. **The H2 curl's cost.** It now runs, but a whole run is about 17 hours at today's rate. Is a long unattended run wanted (one run, overnight, 45 W), or should it wait for a solver lane (reusing the Jacobian across steps, or the CUDA back end) before its verdict is read?

## 6. Sources and requests

**New sources:** none. **Used, already registered:** `persad2021`, `kalshoven2024`, `crisco2015`, `li2004block`, `valerocuevas2003`, `li2003thumbmotor`.
**Data requests** (`data-requests.md` 1.H2w; listed, not sent): `kalshoven2024`'s combined-direction tests per specimen with sex; the thumb CMC's passive range in combined directions with the axial rotation free; the adductor pollicis's fibre or sarcomere length across the CMC's range, women and men.
