# P15: contact frozen within each time step, and a consistent start

Round P15, 2026-11-17. It builds r14j's option (a) (`r14j-integrator-contact-numerics.md`, section 3) and its consistent starting acceleration (section 1, item 6), after R13b section 8.1 and P9's ledger (`p9-tissue-damping.md`, section 6). Base `feature/accurate-arm-baseline` at 77b2e8d1; branch `worktree-agent-a0d7c2edd526c02d7`.

**Labels.** "Measured" numbers come from runs made in this round. Logs, ledgers and recordings are in this worktree's `tmp/runs/` (not committed). **(judgement)** marks a judgement. The machine's load average was 150–200 throughout (24 cores shared by many agents). Wall times are therefore not cost figures; Newton iterations are.

**Failure to report.** The arm curls did not finish in this round. At the time of writing, the fast curls (0.7 s) had reached 0.22–0.235 s, which is before the stop. The slow 2 kg curls (1.7 s) had reached 0.93 s. Everything below on the arm is over those common times only. The stop and the hold, where P9 found most of the 1.74 J, are not measured. To relieve the overloaded machine, the runs were then **stopped**: the fast curls at 0.22–0.235 s and the slow curls at 0.93 s. Their partial logs and ledger lines are kept in `tmp/runs/{F0..F4,S0..S2}` (not committed). Because they were stopped, no recordings were written.

## 1. Summary

- **Built (all off by default; bit-exact when off):**
  - `contact=lagged`: the contact state is updated once between steps and held through each step's single solve. The state is the pressures against bones, the pressures between paired bodies, and the held planes. Each update's energy is booked.
  - `contact=lagged-limited`: an update is taken only as far as it creates no energy.
  - `contact=lagged-relaxed:F`: an update is taken only as far as it creates at most F times the tissue's kinetic energy.
  - `start=consistent`: a step from rest starts from `M a₀ = f − ∇E(x₀)`.
- **Bit-exact off.** The curl's setup and 12 steps (`solver_cost.rs`, `SOLVER_DUMP`) match the base binary in 28 of 28 files with every toggle off. They also match 28/28 on the dynamic path (`gravity,dynamics=bossak:0.5,damping=voigt:20,voigt-rate=backward,ledger`) with the new toggles off.
- **The booking is exact.** The ledger's `contact_update` line equals the sum of the lagged updates' energies (asserted to 10⁻¹² on the block). It agrees with the updates' own record on the arm too: 0.1511 = 0.1511 J on the fast curl at 0.22 s.
- **Finding: a pressure update is dual ascent.** With the contact energy `(p² − λ²)/(2k)`, where `p = max(0, λ − k g)`, setting `λ' = p` at a fixed shape changes the energy as follows:
  - a point penetrating by `d` gains `k d²`;
  - so does a point held open by its pressure at a gap `−d`;
  - a point that has left contact gains `λ²/(2k)`.

  An update of the pressures therefore **never lowers the stored energy**; only renewing the held planes can. "Limited, never create energy" reduces to **no pressure updates**: the plain penalty, with plane renewals that release energy. On the 12 steps, 25 of 26 limited updates were refused.
- **r14j's prediction is not borne out on what was measured.** It predicted that lagging the contact would make ρ∞ = 0.8 and the trapezoidal rule hold energy.
  - On the fast curl to 0.22 s, the lagged update puts **3.2 times** the energy into the tissue that the in-solve updates do: 0.151 against 0.047 J with Bossak 0.5.
  - With Bossak 0.8 it puts 0.152 J. With the trapezoidal rule it puts **0.352 J**, and its numerical line is 0.238 J against 0.022 J.
  - The trapezoidal run's tissue kinetic energy is 1.26 times the base's at 0.22 s, and its iterations are 1.5 times the base's.
  - Energy does not hold with either the trapezoidal rule or ρ∞ = 0.8 once contact is lagged.
  - The limited form holds the books (update 0 J, numerical 7.5 mJ against 22 mJ). But it moves the elbow 0.31° from the base, beyond I46's 0.13°.
- **Block drop.** The unrestricted lagged update injects several times the drop energy: 1.7 × 10⁻⁴ J against a drop energy of 4.3 × 10⁻⁵ J. The relaxed update with F = 0.1 cuts this fivefold, and ends with half the in-solve run's kinetic energy.
- **Consistent start.** On P9's released block the first step's numerical error falls from 2.213 × 10⁻⁶ J (P9's figure) to 1.0 × 10⁻¹³ J. On the arm it is not a no-op: a₀ is built from the setup balance's Newton residual. The 12 steps change by 0.003° and 0.009 N·m, with 165 iterations against 151.
- **Recommendation (judgement).**
  - Do not adopt `contact=lagged` as built for impacts.
  - r14j already recommends an **IPC barrier for skin against outside objects and for any pair that opens and recloses with impact**. These measurements support that: a lagged augmented Lagrangian kicks at every update, and limiting it leaves only the penalty.
  - Keep lagged updates for the permanent-contact surfaces r14j names (bursae, joint cavity), where the walls touch almost always and updates are small. They should be re-measured once R13c's interfaces replace the 20 muscle–muscle pairs, which make most of the update energy here.
  - The relaxed form (F ≈ 0.1) is the most promising lagged variant on the block, and is worth trying on the arm.

## 2. What was built

| Toggle | `TISSUE_PATH` item | Where | What it does |
|---|---|---|---|
| Lagged contact | `contact=lagged` | `biomech::tissue::coupled::in_time` (`ContactInTime::Lagged`, `CoupledTissue::lagged_update`, `lagged_updates`) | At the start of each time step: each obstacle point's pressure becomes `max(0, λ − k g)` and each pair's pressure the same against its held plane. The planes are taken again with those pressures. All of this is done in the shape and pose the last step ended in. The state is then held through one solve. Holds keep the in-solve updates. |
| Limited | `contact=lagged-limited` | same | Tries the shares 1, ½, ¼, ⅛, 1/16 and 0 (planes alone) of the pressure change, and takes the first whose contact energy does not rise. If none qualifies, nothing is updated. |
| Relaxed | `contact=lagged-relaxed:F` | same (`ContactInTime::LaggedRelaxed`) | The same shares, taking the first whose energy rise is at most F × the tissue's kinetic energy at the step's start (a construction). |
| Consistent start | `start=consistent` | `CoupledTissue::consistent_starts` | For a group starting a step from rest: `a₀ = −∇Π_static(x₀)/m` at the free coordinates, using the lumped mass and the last balance's pose and activations, without inertia or viscous terms. The bound coordinates start with no acceleration. |

**Edits to shared files.**
- `coupled.rs`:
  - two `TissuePath` fields (`contact_in_time`, `consistent_start`);
  - three private fields (`last_balance`, `lagged_updates`, `step_kinetic`);
  - in `advance`: the consistent start, the pose of the last balance, and recording it;
  - in `solve_augmented`: a lagged branch at the start and an early return after the first solve.
- `ledger.rs`: `contact_of` is now `pub(super)`.
- `tests/common/solver.rs`: the parsing, and a summary line of the lagged updates printed by `write_ledger`.
- **Duplication noted:** `proposed_pressures` repeats the pressure computation of the in-solve update loop. That loop was left untouched to keep the merge small.

**Tests.** New `crates/biomech/tests/tissue_lagged_contact.rs` (2 tests):
- the dropped block with every contact treatment, under the trapezoidal rule and Bossak 0.8;
- the released block with and without the consistent start.

## 3. The block

**Drop.** A 16 mm cube of relaxed muscle (μ 5.23 kPa, κ = 100 μ) falls 1 mm onto a rigid plate, with weight, 48 steps of 2.5 ms. The penalty is sized for 10× the weight pressure. The drop energy m g h is 4.3 × 10⁻⁵ J. Measured:

| Integrator | Contact | Update line (J) | Numerical (J) | Kinetic at end (J) | Deepest (mm) |
|---|---|---|---|---|---|
| trapezoidal | in-solve | −1.40e-5 (solves' record +2.35e-5) | −1.72e-5 | 1.62e-5 | 0.018 |
| trapezoidal | lagged | +1.70e-4 | +1.03e-4 | 3.23e-5 | 0.202 |
| trapezoidal | limited | 0 | +1.42e-5 | 2.24e-5 | 0.122 |
| trapezoidal | relaxed 0.1 | +3.35e-5 | +5.2e-6 | 8.35e-6 | 0.157 |
| trapezoidal | relaxed 0.01 | +6.0e-7 | +1.45e-5 | 2.35e-5 | 0.122 |
| Bossak 0.8 | in-solve | −1.26e-5 | +2.40e-5 | 1.67e-5 | 0.016 |
| Bossak 0.8 | lagged | +7.14e-5 | +8.84e-5 | 2.38e-5 | 0.123 |
| Bossak 0.8 | limited | 0 | +3.92e-5 | 1.30e-6 | 0.109 |
| Bossak 0.8 | relaxed 0.1 | +1.92e-5 | +4.17e-5 | 1.33e-5 | 0.114 |

- Every run closes its ledger to the unbalanced force's work (< 10⁻⁹ of the drop energy).
- The in-solve updates hold the block 10 times shallower, because they re-solve up to four times a step.
- The unrestricted lagged update injects 4 times the drop energy under the trapezoidal rule. Each update raises the energy by `k d²` (section 1). With the mass, the pressure then acts as a delayed integral controller on the overlap (judgement).

**Released block (P9's ring, trapezoidal, 2.5 ms, 40 steps).** First-step numerical error: 2.213e-6 J at rest, 1.0e-13 J with the consistent start. The largest later step is 5e-9 J. Over 40 steps: 2.23e-6 J at rest, 2.1e-8 J with the consistent start.

## 4. The arm

### 4.1 Setup and 12 steps (dynamic path, Bossak 0.5, `voigt:20`, backward rate, ledger)

| | Step 12 angle / moment | Iterations | Contact updates (ledger; record) | Numerical | Overlap left by the steps |
|---|---|---|---|---|---|
| off | 19.374154° / 3.876969 N·m | 151 | +8.71 mJ (8.54) | 3.06 mJ | — |
| lagged | 19.370469° / 3.884874 | 142 | +8.39 mJ (8.39) | 0.94 mJ | median 0.11, largest 0.26 mm |
| limited | 19.377429° / 3.892982 | 121 | −0.03 mJ (25 of 26 refused; the full updates would have made +136 mJ) | 0.16 mJ | median 0.37, largest 0.58 mm |
| consistent start | 19.377019° / 3.867678 | 165 | +7.59 mJ | 1.50 mJ | — |

### 4.2 The fast curl (1 kg, 20° → 110° in 0.3 s after 0.1 s; frames 10 ms), to 0.22 s

Ledger to 0.22 s, and the largest frame-by-frame difference from F0 (same settings, in-solve updates):

| Run | Contact updates | Numerical | Kinetic at 0.22 s | Its/solve | Δ angle (max) | Δ moment (max) |
|---|---|---|---|---|---|---|
| F0 Bossak 0.5, in-solve | +0.047 J (record 0.052) | +0.022 | 18.3 mJ | 9.7 | — | — |
| F1 Bossak 0.5, lagged | +0.151 J | +0.090 | 19.3 mJ | 9.5 | 0.020° | 0.125 N·m |
| F2 Bossak 0.5, limited | 0.000 J | +0.0075 | 18.0 mJ | 8.6 | **0.310°** | 0.274 N·m |
| F3 Bossak 0.8, lagged | +0.152 J | +0.079 | 15.7 mJ | 10.8 | 0.030° | **0.518 N·m** |
| F4 trapezoidal, lagged | **+0.352 J** | **+0.238** | 23.1 mJ | **14.9** | 0.040° | 0.352 N·m |

- The fibres' work is 8.94–8.99 J in all five runs.
- At the same time, the in-solve updates put 0.047 J into the potential, 0.5 % of it.
- The lagged update puts in 1.7 %, and 3.9 % with the trapezoidal rule.

**Verdicts against I46's tolerances** (0.13°, 6 N, 1.1 % / 0.35 N·m as P5 proposed), up to 0.22 s:
- **Lagged, Bossak 0.5:** within them in angle and moment. It is not an energy improvement: the update line is 3.2 times larger.
- **Lagged, ρ∞ = 0.8:** the moment moves by 0.52 N·m, beyond 0.35. The update line is the same as at 0.5, and the iterations are 1.1 times F0's. r14j's insensitivity test (section 2.5 item 4) needs the stop, which was not reached. **No sign yet that 0.8 becomes viable** (judgement).
- **Lagged, trapezoidal:** energy grows. The numerical line is 10 times F0's, the kinetic energy is 1.26 times, and the iterations 1.5 times. **It does not hold energy.**
- **Limited:** books close (update 0, numerical a third of F0's), but the angle moves 0.31°, beyond 0.13°.

### 4.3 The slow 2 kg curl (claim's plan), to 0.925 s

| Run | Contact updates | Numerical | Its/solve | Δ angle (max) | Δ moment (max) |
|---|---|---|---|---|---|
| S0 Bossak 0.5, in-solve | +0.084 J (record 0.085) | +0.091 | 7.9 | — | — |
| S1 lagged | +0.060 J | +0.065 | 8.3 | 0.070° | 0.264 N·m |
| S2 limited | 0.000 J | +0.0105 | 8.4 | **0.170°** | 0.270 N·m |

- On the slow curl lagging *lowers* the update line, by 29 %. Its path stays within I46's angle tolerance and P5's 0.35 N·m.
- The limited run strays 0.17° in angle, and its fibres do 2.6 % more work (12.46 against 12.14 J): it holds more overlap (judgement: the controller makes up for the softer contact).

## 5. Penetration

- The 12 steps leave the deepest point at 0.26 mm lagged and 0.58 mm limited. The in-solve run's tolerance is a tenth of the penalty's design depth.
- The per-frame `deepest_in_bone` and `deepest_in_muscle` of the curls are in the logs. Their end-of-run summaries come when the runs finish.

## 6. Book sentences that would change

None while the toggles are off. If `contact=lagged` were adopted, the following sentences would change:
- `book/src/tissue/contact.md`'s description of the augmented Lagrangian, which says the balance is sought again after each update, would hold only for balances without a step;
- P9's "contact updates 1.74 J" paragraph, if quoted, would need the lagged figure.

The dual-ascent fact (section 1) belongs in R13b's proposed "Energy is the referee" section.

## 7. Checks

- **Workspace tests** (`cargo test --release --workspace --no-fail-fast`): 953 passed, 7 failed. The failures are the known seven: Frey-Law elbow strength, wrist strength, the atlas 2 kg curl, supraspinatus fibre lengths, the two chapter-table tests, and `a_muscle_held_at_both_ends_pulls…`.
- **Clippy** (`-p biomech -p biomech_arm --all-targets --features biomech/parallel`): clean. **rustfmt**: clean on the changed files.
- **`./book/build.sh`** (with the WASM build): passes.
- **`node tools/labcheck/labcheck.mjs`**: 74 labs, 0 failed.

## 8. Owner decisions

1. **Lagged contact for impacts: no** (recommended). Use r14j's IPC barrier for skin against outside objects and for pairs that reclose with impact. Re-measure lagged updates on the bursae and the joint cavity once R13c's interfaces are in.
2. **Whether to allow lagged updates to raise energy** (r14j decision 3):
   - unrestricted: books exactly, but injects energy;
   - limited: equals no pressure updates;
   - relaxed (F ≈ 0.1): the compromise to test on the arm next.
3. **`start=consistent`:** keep it for blocks and releases from out-of-balance shapes. On the arm a₀ comes from the previous balance's Newton residual. The owner decides whether to start from the residual or from rest.
4. **ρ∞ = 0.8:** not shown viable yet. Decide after the runs reach the stop.

## 9. Sources

Registry ids used: `li2020-ipc`, `simo-laursen-1992`. Proposed earlier and used at their proposers' depth: `laursen-chawla-1997` (abstract), `acary2014-energy` (r14j). No new sources.
