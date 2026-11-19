# Muscle round (lane M): the weight curl's heaviest weight and a like-for-like evoked twitch

Lane M, 2026-11-19. Base `feature/accurate-arm-baseline` at `d4b9d12a`. Source: `reports/r19d-curl-capacity-twitch.md` (R19d), with `reports/tissue-round14-defaults.md` section 7, item 3. Both changes were approved by the owner on 2026-11-19.

Not in this round, as the owner ruled: R19c's per-study activation rules and the re-fit of the specific tension. Both change muscle sizes and wait until the carpus and shoulder lanes merge.

## Summary

| Item | Result |
|---|---|
| 1. Weight curl, heaviest weight 8.5 kg | **Done.** The two failing weight-curl tests pass. At 8.5 kg the default move finishes. |
| 2. Evoked twitch, like for like | **Rebuilt. Still FAILING**, for a different reason, reported below and not tuned. The size now matches with a pulse as short as a twitch's. The relaxation is 4.9 ms short of its target. |

No model value changed. The only code change outside the tests is a new type, `Potentiation`, in `crates/biomech/src/muscle/activation.rs`. Nothing in the model uses it by default.

## 1. The weight-curl lab's heaviest weight

**Change.** In `crates/biomech_labs/src/labs/arm/weight_curl.rs` the weight control now runs from 0 to **8.5 kg** in steps of 0.5 kg. Before, it went to 9 kg.

**Evidence (R19d, section 1.6).**
- Take the angle-and-speed strength of `freylaw2012`'s 30 young men and scale it to the atlas man (÷ 1.313, the model's own rule). The mean man can move **8.8 kg** in the default move: 20° to 110° in 1 s along the smoothest path. A man 1 SD weaker can move 6.3 kg.
- 8.5 kg is the largest slider step at or below both that figure and the model's own limit. The model raises 8.7 kg. At 9 kg it falls 0.2 N·m short at 0.20 s.
- The men and the model reach about the same weight, but they fail in different places:
  - the men fail mid-way, where the move is fastest;
  - the model fails near the start, where its flexors' leverage (moment arms) is small.
- That weakness near extension stays a recorded model disagreement (register finding `elbow-flexion-near-extension`). The code comment says so.

**Tests** (`crates/biomech_labs/tests/arm.rs`, all 7 `weight_curl_*` pass):
- `weight_curl_raises_its_heaviest_weight_with_muscles_at_full_activation` now lifts 8.5 kg:
  - the run finishes at 110°, within 2° of its target;
  - the peak activation is above 0.999;
  - the energy account closes;
  - in 0.5 s the run stops with "cannot supply".
  - The test also checks that the control refuses 9 kg.
- `weight_curl_gives_the_numbers_its_chapter_quotes`, step 7, at 8.5 kg (rigid tendons, 1 s):

| Quantity | 9 kg before tissue round 14 | **8.5 kg now** |
|---|---|---|
| Run | finished | **finished** (1.5 s) |
| Fibre work | 34.95 J | **33.34 J** |
| Largest distance from the target | — | **0.04°** (0.0359°) |
| Long head of biceps fully active during the lift | a third (0.33 s) | **a fifth (0.200 s)** |
| Any muscle fully active in the hold | none | none |
| Highest activation at the end of the hold | brachioradialis 0.59 | **brachialis 0.77** (biceps long 0.35, brachioradialis 0.37, biceps short 0.30) |
| The same weight in 0.5 s | stops, 9.8 N·m short | stops at 0.02 s, **8.3 N·m short** |

- `weight_curl_stays_in_view…` uses 8.5 kg in place of 9 kg in its heavy case, and passes.

## 2. The evoked twitch, like for like

### 2.1 What was rebuilt

`crates/biomech_arm/tests/muscle_dynamics.rs`, `an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured`, following R19d section 2.4 and `arney2025`'s methods:

1. **Stimulated muscles: both heads of biceps and brachialis.**
   - `arney2025` placed the cathode over the biceps belly and the anode over the distal biceps tendon (section 2.2.4).
   - `todd2003` describes the same placement as stimulating "intramuscular nerve fibres innervating biceps and brachialis".
   - Brachioradialis is left unstimulated.
2. **Potentiation (`kohn2018`).** A potentiated twitch is the larger twitch a muscle gives just after a maximal effort. `arney2025`'s resting doublets came just after each maximal effort, so they were potentiated.
   - `kohn2018`'s single twitches grew from 22.1 to 34.9 N: from 0.103 to 0.163 of the maximal voluntary force, a factor of 1.58.
   - **Modelled as** `Potentiation { factor: 1.58 }`. It is a gain on the stimulated fibres' active state, capped at full activation: the fibres produce force as if their activation were min(1, 1.58 a).
   - At a given fibre length and speed, the active force below a = 0.63 is exactly 1.58 times the rested force. Force at full activation does not change.
   - The cap is a stated assumption, not a value measured here: the twitch grows and the maximal force does not.
   - In the held twitch the measured gain in torque is **1.45–1.50**, not 1.58. The fibres of a stronger twitch shorten further against their stretching tendons, which lowers the force their length and speed allow.
3. **Target: the young men's own share, 0.201 (bounds 0.191 to 0.228).**
   - That is 15.1 N·m (doublet, young men) over the young men's derived maximal voluntary torque of 75.3 N·m (R19d, section 2.2).
   - It replaces 0.228, which was the young men's doublet over the mean of all 31 men.
4. **Denominator: a voluntary maximum.** Every flexor is at 96 % activation, `arney2025`'s voluntary activation in young men (96.0 (3.7) %, by transcranial magnetic stimulation).
   - Antagonists (triceps) are not subtracted. R19c's per-study activation rules come later.
5. **Posture:** `arney2025`'s, with the shoulder flexed 50°, the elbow at 90° and the forearm supinated. Before, the arm hung at the side.

What was not changed:
- the deactivation time (85 ms);
- the pooled half-relaxation target (76.9 ms);
- the 50-ms pulse search;
- the 2-ms tolerance.

### 2.2 The model's values

With the arm's deactivation time of 85 ms, the twitch's peak as a share of the voluntary maximum (49.3 N·m) is:

| Pulse | Rested | Potentiated | Gain | Half-relaxation (potentiated) |
|---|---|---|---|---|
| 2 ms | 0.094 | 0.140 | 1.49 | 52.2 ms |
| 5 ms | 0.168 | 0.251 | 1.50 | 80.6 ms |
| 10 ms | 0.244 | 0.366 | 1.50 | 80.1 ms |
| 20 ms | 0.339 | 0.491 | 1.45 | 68.3 ms |

Fitted to the target share:

| Target share | Pulse | Peak | Half-relaxation |
|---|---|---|---|
| 0.191 (lower bound) | 3.1 ms | — | 69.0 ms |
| **0.201** | **3.4 ms** | **9.92 N·m** | **72.0 ms** |
| 0.228 (upper bound) | 4.2 ms | — | 77.6 ms |

The model now reaches the measured size with a pulse as short as a twitch's: 3.4 ms. Before, it needed 149 ms of biceps alone to reach the old 0.228, and could not reach it within the 50-ms search.

### 2.3 Result: FAILING, not tuned

- The size assertion passes: 0.201 against 0.201.
- **The half-relaxation assertion fails.** The twitch relaxes to half in **72.0 ms**, against the pooled 76.9 ms. It is 4.9 ms short; the tolerance is 2 ms.
- **The reason:** the deactivation time, 85 ms, was fitted to the old comparison: biceps alone, unpotentiated, against 0.228, at the side.
  - Twitches of stimulated brachialis, which is larger, and twitches that are potentiated and shorter relax faster with the same deactivation.
  - The ignored fit `fit_the_deactivation_time_to_the_pooled_half_relaxation`, run on the new comparison, gives **96.9 ms**.
  - That re-fit is R19d section 2.4, step 4. It was not in the approved list, so it is **not applied**.
- Against the young men alone, the target the share now uses, 72.0 ms lies within 1 SD of their 66.1 (10.6) ms.
  - Whether the half-relaxation target should also be the young men's own, rather than the young adults' pooled time, is a question for the owner.
- The half-relaxation is not monotone in the pulse length: 52 ms at 2 ms, 81 ms at 5 ms, 68 ms at 20 ms. Across the target's bounds it runs from 69.0 to 77.6 ms. So the fitted deactivation time depends on the uncertainty in the young men's derived maximal torque.
- The test's last check, that the published 60 ms relaxes faster, is not reached, because the test stops at the failing assertion.

## 3. Code

- `crates/biomech/src/muscle/activation.rs`: `Potentiation { factor }`, with `NONE` (1.0), `AFTER_MAXIMAL_EFFORT` (1.58, `kohn2018`) and `active_state(a) = min(1, factor·a)`, plus a unit test.
  - Nothing in the model uses it. The model does not track the contraction history that potentiation comes from, so it stays off. The twitch test applies it because `arney2025` measured just after maximal efforts.
  - It is plain arithmetic, so it builds for wasm32.
- `crates/biomech_arm/tests/muscle_dynamics.rs`:
  - the twitch rebuilt as in section 2.1, with new constants `VOLUNTARY_ACTIVATION`, `STIMULATED` and `YOUNG_MEN_MAXIMAL_TORQUE` (with its bounds);
  - a helper, `twitch_of_pulse`;
  - the ignored fit updated to the same comparison.
- `crates/biomech_labs/src/labs/arm/weight_curl.rs`: the maximum weight and its comment.
- `crates/biomech_labs/tests/arm.rs`: the three weight-curl tests.

## 4. For the owner

1. **The twitch's deactivation time:** re-fit it to 96.9 ms for the like-for-like comparison (R19d section 2.4, step 4)? That would change every run's activation dynamics a little, and every recorded number. It would also need the records in `models/arm/spec.toml` (`[activation]` note) and `models/arm/register/arm.toml`:134 brought up to date. Both still describe the old biceps-only fit against 0.228.
2. **The half-relaxation target:** keep the young adults' pooled 76.9 ms, or use the young men's 66.1 ms to match the share's group?
3. **Potentiation's form:** the cap at full activation is a stated assumption. A source on how potentiation changes force across activation (or across stimulation frequency) would settle it. None is registered.

## Sources

Registered: `arney2025`, `freylaw2012`, `zoughaib2026`.

Not registered (as in R19d; the registry is not edited here):

| Proposed id | Citation | DOI | Licence | Read depth |
|---|---|---|---|---|
| `kohn2018` | Kohn S, Smart RR, Jakobi JM (2018). Voluntary activation and twitch potentiation of the elbow flexors across supinated, neutral, and pronated forearm orientations. Physiol Rep 6:e13560. | 10.14814/phy2.13560 | CC BY | full (R19d) |
| `todd2003` | Todd G, Taylor JL, Gandevia SC (2003). Measurement of voluntary activation of fresh and fatigued human muscles using transcranial magnetic stimulation. J Physiol 551:661–671. | 10.1113/jphysiol.2003.044099 | free PMC copy; licence not checked | methods (R19d) |
