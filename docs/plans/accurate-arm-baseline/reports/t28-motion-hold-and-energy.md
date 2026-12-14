# T28: why the curl holds with high flexor activation, and where the energy term went

Tissue round T28 ran on 14 December 2026, on branch `worktree-agent-af323c2503af2bfd8` from `feature/accurate-arm-baseline` at `e97ff839` (W11 and XR1 merged).

**The question.** The default curl (T27) holds 2 kg at 110° with brachialis at activation 0.592 and brachioradialis at 0.416. Held still at 90° under Naito's 7.2 N·m, the same bodies need brachialis at 0.396 (T27 section 3.2); Naito et al. measured 0.36 ± 0.14 (`naito1998`). T27 read the difference as coming "from the moving arm and its controller". The controller's estimate of the bodies' shortfall against their line stand-ins is −19.0 N·m at the end. And the account's term fibres − (work + stored) rose from +0.91 J (T26) to +2.13 J (T27), unexplained. The brief: compare like for like, find the cause by sampled steps (no whole curls), explain the +2.13 J from the ledger's parts, fix the cause in the derivation behind a switch, and measure against Naito and R55.

**Labels.** *Measured* numbers come from this round's runs; logs are in the worktree's `target/t28/` (not committed); the scripts and job lists are in `tools/research/t28/`. *Derived* numbers are computed from measured ones by a stated rule. **(judgement)** marks a reading no single number decides. Measured values from the literature carry their registry ids.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Every sample ran on the card (`KENOMA_SOLVER=cuda`), `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, each capped by `timeout`; cargo `-j 2` under the build lock. The machine was shared (load 4–5; lane V1's sanitizer runs on the card in some of the time), so wall times are not compared; counts are.

## Summary

- **Like for like, the motion is not the cause** (section 1, measured). Held still at 110° under the curl's own hold activations (1.70 s), the bodies give 6.348 N·m after settling, and the line model in the same state 25.680 N·m: a shortfall of −19.33 N·m. The curl's hold gives 6.64 N·m and its controller estimates −19.0 N·m. So the curl's activations are what the still bodies need at 110°. The controller's feedforward and shortfall correction do their job, the triceps are at their floor (0.01, no co-activation), the viscous and Prony losses do not lower the held moment, and the hold is settled.
- **The cause is the bodies' moment at 110°** (sections 2–3, measured). From 90° to 110° at the same activations the bodies' moment falls to 0.552 of its value (11.495 → 6.348 N·m); the lines' falls to 0.920, and the measured maximal flexion moment of men to 0.935 (`freylaw2012`). For Naito's 7.2 N·m the bodies need brachialis at 0.364 at 90° but 0.632 at 110°.
  - **Brachialis makes 59 % of the fall** (−3.03 of −5.15 N·m), biceps 30 %. Its body gives 0.40 of its line's moment at 90° and 0.18 at 110°. Its lever (moment over pull) falls from 20.8 to 11.2 mm, against its line's 26.8 and 28.2 mm and the measured 26 ± 3 mm at its peak (`murray2000`) and at least 13.6 mm for every part of it to 120° (`ettema1998`).
  - **Nearly relaxed, it pushes the elbow open.** At an activation of 0.03 the brachialis body presses on its attachments with 105.6 N at 110° (its line pulls 21.5 N; 15.8 N and −0.004 N·m at 90°) and gives −1.66 N·m, extending. Its fibres are not stretched (mean normalised length 0.856 against its line's 0.812), and the tendon laws carry no compression, so the push is the belly's squeezed ground substance. All the relaxed bodies give −2.08 N·m at 110°, outside the −0.9 to 0.9 N·m the measured relaxed elbow allows there (`wiegner1986`, `ellis2023`, inferred).
- **Against R55's measured activations** (section 2). Near 110° measured brachialis lies at 0.26–0.34 moving and 0.32–0.36 holding (R55's table: `date2024`, men only; `naito1998`). The curl's 0.592 is what its bodies need at 110°; it is the bodies that are too weak there, by about 1.6 times **(derived)**.
- **The +2.13 J, partly explained** (section 4, measured). Line for line, the term is what the account leaves out by design: the Prony laws (0.88 J over the curl's path replayed), the contact's numerical loss, the residual and the contact updates, plus the difference between the account's and the ledger's reckoning of the fibres' work. Like for like, on one move and on the curl's own path replayed under both laws, the measured tendon law changes the term by −0.37 to +0.09 J, through the contact's lines; it does not make the +1.22 J rise. Replayed on its own path, T27's tissue gives a term of +0.65 J, and its fibre work matches the ledger's to 0.03 J; the curl itself gave +2.13 J, with the fibre work 1.13 J above the ledger's. So about 1.5 J arises only in the curl's loop, and is **not explained**. The likeliest place **(judgement)** is balances that the account counts and the ledger leaves out; T27's log is gone, and F1's re-recording would decide it.
- **The fix: not made** (section 5). The cause lies in how the bodies at the front of the elbow meet past 90°. Any change there moves every curl number and needs the curl recorded again, now on top of F1. No default was changed. Among the six flexors alone, the brachialis–brachioradialis pair (43.9 N) is what squeezes brachialis; biceps is not.
- **Checks** (section 6). The workspace's tests fail as in the base (1,624 / 82 / 163, the same 26 binaries); clippy is clean; the builder's check, the sources, the book and its 113 laboratories pass.

## 1. Like for like: the hold at 110°, held still

`SOLVER_SAMPLE=move:110:1.70` (`crates/biomech_arm/tests/solver_cost.rs`) builds the arm as the curl does, balances it at 12°, moves the elbow to 110° in steps of 1° (98 solves) with the curl's activations at 1.70 s, then holds it still for 12 more solves of 50 ms (`SOLVER_SAMPLE_SETTLE=12:0.05`), then repeats the settled hold with every activation scaled (`SOLVER_SAMPLE_SCALES`). At each balance it now prints the line model's moment and pulls in the same state, each body's own share of the elbow moment (`TissueElbow::body_moments_now`, through `BodyLoad::link_forces`), the bodies' contact with bone, and each body's fibre length and active capacity beside its line's, with its line's lever (`TissueElbow::fibre_lengths_now`). Every reading is on the card, under the default `TISSUE_PATH` with `near,ledger`. Two runs of the same job (`h110`, `b110`) repeat every printed number.

| At 110° (measured) | Bodies' moment | Lines' moment | Bodies less lines | Brachialis activation, pull (line's) |
|---|---|---|---|---|
| The curl's hold, 1.70 s (T27's recording) | 6.64 | | −19.0 (the controller's estimate) | 0.592, 165.9 N |
| Still, unsettled | 2.31 | | | 0.592 |
| **Still, settled** (12 × 50 ms; the last solves move it by under 0.05 N·m) | **6.348** | **25.680** | **−19.332** | 0.592, 192.0 N (430.7 N) |
| Scaled ×0.05 (nearly relaxed) | −2.078 | 1.180 | −3.258 | 0.030, 105.6 N (21.5 N) |
| ×0.6 | 3.392 | 15.364 | −11.972 | 0.355, 120.9 N (258.4 N) |
| ×0.8 | 5.099 | 20.522 | −15.423 | 0.473, 147.4 N (344.6 N) |
| ×1.15 | 8.229 | 29.549 | −21.320 | 0.680, 195.6 N (495.3 N) |

**The tissue alone on the curl's path** (`SOLVER_SAMPLE=replay:0.85:1.70`, new). The sample brings the elbow and forearm to the recording's pose at 0.85 s (87.6°) with its activations, then places them on the recording's pose and activations every 5 ms to 1.70 s (170 solves): no controller and no skeleton dynamics. The bodies then give the recorded curl's moment (measured):

| Time | 0.90 s | 1.00 s | 1.10 s | 1.20 s | 1.30 s | 1.50 s | 1.70 s |
|---|---|---|---|---|---|---|---|
| Elbow | 94.1° | 103.6° | 107.8° | 108.6° | 109.2° | 109.9° | 110.0° |
| Replayed bodies' moment, N·m | 6.211 | 5.120 | 5.680 | 6.626 | 6.716 | 6.671 | 6.652 |
| The curl's (T27's recording) | 5.905 | 4.954 | 5.481 | 6.565 | 6.635 | 6.679 | 6.641 |
| Lines' moment in the same state | 26.03 | 24.03 | 24.82 | 26.33 | 26.35 | 25.94 | 25.67 |

The replay starts from rest rather than from the curl's history, so it differs by 0.3 N·m in the first tenths of a second and by 0.01–0.08 N·m from 1.20 s on. Brachialis pulls 171.9 N at 1.70 s against the curl's 165.9 N.

So, for the candidates the brief named:
- **The controller's feedforward and shortfall correction:** not the cause. The still bodies at 110° need the curl's activations to give the curl's moment, and fall short of their lines by what the controller estimated (−19.33 against −19.0 N·m).
- **Antagonist co-activation:** none. The three heads of triceps are at the floor, 0.010, throughout the hold. R55 reads the lateral head at 0.07–0.10 near 110° in a measured curl (`date2024`), so the model has less co-activation than people, not more.
- **Viscous and Prony losses:** they do not lower the held moment. Held still, with no motion for them to resist, the settled bodies give what the moving curl gives (6.35 against 6.64 N·m).
- **An unsettled hold:** unsettled, the bodies give only 2.31 N·m (T27 recorded the same trap at 90°); settled, 6.35. The curl's hold, 0.70 s after the move, gives a little more than the settled still bodies.
- **The bodies' moment shortfall:** the cause (sections 2 and 3).

## 2. The same activations at 90° and 110°

| Same activations (the curl's at 1.70 s), settled | 90° | 110° | 110° / 90° |
|---|---|---|---|
| Bodies' moment (measured) | 11.495 | 6.348 | **0.552** |
| Lines' moment (measured) | 27.909 | 25.680 | 0.920 |
| Men's maximal isometric flexion, palm up (`freylaw2012`, 30 men; mean ± SD) | 60.3 ± 12.6 | 56.4 ± 14.0 | 0.935 |
| Bodies, nearly relaxed (×0.05; measured) | +0.090 | −2.078 | |
| Bodies' moment per unit of scale, ×0.6 → ×1 (derived) | 11.18 | 7.39 | 0.66 |
| Scale for Naito's 7.2 N·m (derived, linear between the bracketing scales) | 0.615 | 1.068 | 1.74 |
| Brachialis activation for 7.2 N·m (derived) | 0.364 | 0.632 | |

`freylaw2012` prints women's isometric flexion only at 65°, so the angle ratio is the men's; it cannot be weighted by sex. The line model's own fall with angle (0.920) is within 1.5 % of the measured (0.935).

**Against R55** (`reports/r55-flexor-activation.md`, section 1).
- Holding at 90° with the palm up at 7.2 N·m, Naito's subjects used brachialis 0.36 ± 0.14 (`naito1998`; 6 men and 3 women, pooled by n). The bodies need 0.364 (from the 1.70 s mix; T27's 0.396 was from the 0.85 s mix).
- Moving, palm up, loaded, at 60°/s, brachialis reads 0.256 ± 0.076 over 84–112° and 0.344 ± 0.115 over 112–140° (`date2024`; 20 men, so not weighted by sex; its load's moment is unclear and probably small, R55's judgement).
- EMG against force follows one curve at every angle once force is taken as a share of that angle's maximum (`doheny2008`, abstract, via R55). With `freylaw2012`'s ratio, holding 7.2 N·m at 110° should then take about 1/0.935 = 1.07 times the 90° activation **(derived)**, about 0.39 for brachialis from Naito's 0.36. The bodies take 1.74 times. **So the bodies at 110° are about 1.6 times too weak (1.74 / 1.07, derived)**, and the curl's high hold activation is their weakness there, not the motion.
- R55 also notes that measured movement shifts load toward biceps, where the model's curl raises brachialis. In this model the shares about the elbow are set by the line controller (least squared activation over the line muscles), so the bodies cannot change them; it is not tested here.

## 3. Which bodies lose the moment

Each body's own elbow moment (its attachments and its contact with the bones; measured), beside its line muscle's pull times its line's lever in the same state (**derived** from the printed line pulls and levers; they add up to the printed totals within 0.02 N·m). Both heads of biceps are reported together: the short head is tied to the long head's tendon, so its force reaches the radius through the long head's body.

| Body | 90°: body | line | ratio | 110°: body | line | ratio | 110°: body less line | Nearly relaxed, 90° | Nearly relaxed, 110° |
|---|---|---|---|---|---|---|---|---|---|
| biceps (both heads) | 3.598 | 8.242 | 0.44 | 2.046 | 6.461 | 0.32 | −4.41 | +0.164 | +0.036 |
| **brachialis** | **5.193** | 13.084 | 0.40 | **2.159** | 12.146 | **0.18** | **−9.99** | −0.004 | **−1.659** |
| brachioradialis | 3.736 | 5.508 | 0.68 | 3.317 | 5.942 | 0.56 | −2.63 | +0.152 | +0.118 |
| pronator teres | 0.113 | 0.494 | | 0.027 | 0.500 | | −0.47 | −0.004 | −0.109 |
| ECRL | −0.293 | 0.908 | | −0.288 | 0.953 | | −1.24 | −0.071 | −0.083 |
| triceps (three heads) | −0.723 | −0.369 | | −0.761 | −0.371 | | −0.39 | −0.158 | −0.382 |
| ECRB | −0.128 | 0.036 | | −0.152 | 0.035 | | −0.19 | +0.011 | +0.002 |
| **all** | **11.495** | 27.909 | 0.41 | **6.348** | 25.680 | 0.25 | **−19.33** | +0.090 | −2.078 |

- **Brachialis is half the shortfall at 110° (−9.99 of −19.33 N·m) and 59 % of the fall from 90° (−3.03 of −5.15).** Biceps is 30 % of the fall, brachioradialis 8 %.
- **Its lever collapses.** Its moment over its pull (the size of the force on its attachments) is 20.8 mm at 90° and 11.2 mm at 110°, where its line has 26.8 and 28.2 mm and the measured peak is 26 ± 3 mm at 76–102° (`murray2000`, `murray2002`; every part of the muscle keeps at least 13.6 mm to 120°, `ettema1998`). Its pull is 0.51 and 0.45 of its line's.
- **Its fibres are not the cause.** At 110° and the curl's activation its fibres are at a mean normalised length of 0.794 and an active capacity (cos α · f_L, a share of peak stress) of 0.568; its line's fibres are at 0.812. At 90°, 0.824 and 0.597 against its line's 0.923. The body's capacity changes little between the two angles.
- **Relaxed, it pushes.** At 110° the nearly relaxed body presses on its attachments with 105.6 N and extends the elbow by 1.66 N·m; at 90° it pulls 15.8 N and gives nothing. Its fibres are not stretched (0.856 against the line's 0.812), and no tendon law carries compression (`ToeLinearTendon` and `TendonFibre` are zero below slack). The push is its ground substance, squeezed as the elbow closes. The bodies' contact with the bones gives only −0.08 N·m of the −2.08.
- **Its active gain falls too.** From nearly relaxed to the curl's activation its moment rises by 5.20 N·m at 90° and 3.82 N·m at 110° (derived).

**Alone, brachialis is not weak at 110°** (measured; `tests/tissue_muscles.rs measure_how_a_body_turns_the_elbow`, CPU, 8 mm cubes, each body alone against the bones, no weight, `TISSUE_ANGLES=90,110`, `TISSUE_ACTIVATIONS=0.03,0.5916`; log `target/t28/alone.log`):

| Alone, 8 mm | 90°, 0.03 | 90°, 0.592 | 110°, 0.03 | 110°, 0.592 | Together in the arm, 110°, 0.592 |
|---|---|---|---|---|---|
| brachialis: moment; pull; lever | +0.260 N·m; 11.8 N; 22.0 mm | +6.460; 269.4 N; 24.0 mm | **+0.097; 5.6 N; 17.2 mm** | **+5.182; 208.9 N; 24.8 mm** | +2.159; 192.0 N; 11.2 mm |
| biceps long head: moment; pull; lever | +0.170; 5.3 N; 31.9 mm | +4.480; 125.6 N; 35.7 mm | +0.071; 3.1 N; 22.6 mm | +2.590; 88.8 N; 29.2 mm | (with the short head) +2.046 |
| its line's lever | brachialis 26.8 mm, biceps 48.6 mm | | brachialis 28.2 mm, biceps 47.0 mm | | |

- **Brachialis alone keeps its lever at 110° (24.8 mm, inside the measured 26 ± 3 mm), keeps 0.80 of its 90° moment, and relaxed it pulls 5.6 N with no push.** Together with the other bodies at 110° it gives 2.16 N·m instead of 5.18, and relaxed it pushes with 105.6 N (−1.66 N·m) instead of pulling 5.6 N (+0.10 N·m). At 90° together it gives 5.19 against 6.46 alone. **So the brachialis's loss at 110° is made by its neighbours**: squeezed between them and the bones as the elbow closes, it presses on its own attachments. Which neighbour is measured next.

**Which neighbour** (measured; tissue round 18's `measure_the_flexors_together_at_the_front_of_the_elbow`, CPU, 8 mm cubes, the six flexors in front of the elbow without triceps, ECRB or the weight, turned at rest to 110° and raised to the curl's 1.70 s activations; `tools/research/t28/together.sh`, logs `target/t28/t110*.log`):

| Six flexors at 110° | brachialis: moment; pull; lever | biceps long: moment; lever | brachioradialis: moment; lever | all six | the largest pair force |
|---|---|---|---|---|---|
| Every neighbouring pair kept apart (the default) | +3.73 N·m; 174.6 N; 21.3 mm | +1.94; 27.7 mm | +3.06; 44.3 mm | +8.34 | brachialis on brachioradialis 43.9 N, 0.31 mm deep |
| The same, biceps free of brachialis | +3.73; 174.6 N; 21.3 mm | +1.94; 27.7 mm | +3.06; 44.3 mm | +8.34 | (the same) |
| No pairs kept apart | **+5.15; 207.7 N; 24.8 mm** | +1.98; 28.9 mm | +3.72; 53.2 mm | +9.54 | — |

- **Biceps does not squeeze brachialis at 110°**: the two press on each other with 4.5 N, and leaving them free of each other changes nothing to 0.01 N·m.
- **Brachialis and brachioradialis do**: they press on each other with 43.9 N, and without the pairs brachialis is back to its alone value (5.15 against 5.18 N·m, 24.8 mm) and brachioradialis gains 0.66 N·m.
- **The full arm loses more** (brachialis 2.16 N·m against the six flexors' 3.73). What the six-flexor measurement leaves out (the three heads of triceps, ECRB, the weight and the forearm's turn) makes the other 1.6 N·m and the relaxed push; that was not separated here, because leaving the pairs out of the whole arm's sample fails to build (`UnknownBody { body: 2, count: 11 }`, `TISSUE_PAIRS=0` in `solver_cost.rs`; the switch was removed again).
- **Biceps's lever is short even alone**: 35.7 mm at 90° and 29.2 mm at 110°, where its line has 48.6 and 47.0 mm and cadavers about 47 mm at the peak (`murray2000`). That is the body's own path at the elbow, and it costs biceps about a third of its line's moment at any angle; it is smaller than brachialis's loss and changes less with angle.

## 4. The energy term, +0.91 → +2.13 J

**What the term is.** The elbow's account (`crates/biomech_arm/src/tissue_elbow.rs`, `WorkAccount`) adds up three things over the curl:
- *fibres*: the active fibres' work, the trapezoid of each muscle cube's active stress times its fibres' shortening;
- *work*: the bodies' work on the skeleton;
- *stored*: the change of `CoupledTissue::passive_energy`, the tissue's energy with every activation zero and no history: ground substance and passive fibres (U), contact (C) and the tissue's weight (G).

The ledger (`crates/biomech/src/tissue/coupled/ledger.rs`) balances, step by step, `W_muscle + W_bones + W_contact-update = ΔK + ΔU + ΔC + ΔG + D_viscous + D_numerical + (ΔB + D_Prony) + residual`. With the bodies' work on the skeleton equal to minus the bones' work on the tissue, the term is, line for line (**derived**):

```text
fibres − (work + stored) = (fibres − W_muscle) + D_viscous + D_numerical + (ΔB + D_Prony)
                           + residual − W_contact-update + ΔK
```

So the term is not an error of the account: it is what the account leaves out by design, the Prony laws' stored energy and dissipation, the viscous and numerical losses and the contact updates, plus the difference between the two quadratures of the fibres' work.

**Like for like on one move** (measured). The move sample from 12° to 110° (98 steps of 1°, the curl's hold activations held), once under each tendon law, with the ledger:

| J | Force law (T26's) | Measured law (T27's, the default) | Measured − force |
|---|---|---|---|
| fibres (the account) | 7.176 | 7.141 | −0.035 |
| W_muscle (the ledger) | 6.896 | 6.945 | +0.049 |
| fibres − W_muscle | 0.280 | 0.197 | −0.083 |
| bones' work on the tissue: bound; contact | −4.527; −0.048 | −4.728; +0.072 | −0.201; +0.120 |
| contact updates | 0.349 | 0.476 | +0.127 |
| ΔU; ΔC; ΔG | 1.477; 0.302; 0.126 | 1.453; 0.012; 0.122 | −0.024; **−0.290**; −0.004 |
| D_viscous | 0.008 | 0.008 | 0 |
| D_numerical (of which contact) | 0.309 (0.306) | 0.739 (0.727) | **+0.430 (+0.421)** |
| Prony, ΔB + D_Prony (derived from the balance) | 0.627 | 0.628 | 0 |
| residual | −0.178 | −0.197 | −0.019 |
| stored (the account) | 1.924 | 1.721 | −0.203 |
| **the term**, fibres − (work + stored) | **+0.677** | **+0.764** | **+0.087** |

(The account's own skeleton work is not kept when the sample places the elbow by hand, so *work* here is minus the bones' work in the ledger; the line-for-line sum gives +0.697 and +0.899, within 0.14 J.)

On the same move, the measured law ends with 0.29 J less energy in contact and loses 0.42 J more in the contact's numerical line (the quadrature's error on the contact's energy, step by step), while the Prony laws and the fibres' quadrature are unchanged. The stiffer tendons pass 0.20 J more to the bones. The term rises by 0.09 J, all of it through *stored*: the contact's stored energy is lower at the end.

**Like for like on the curl's own path** (measured). The replays (section 1) place the tissue on T27's recorded path and activations, once under each law, each with its own account and ledger over the replayed stretch only:

| J | 0.85–1.70 s, force law | 0.85–1.70 s, measured law | measured − force | 0–0.85 s, force law | 0–0.85 s, measured law | measured − force |
|---|---|---|---|---|---|---|
| fibres (the account) | 3.409 | 3.406 | −0.003 | 11.020 | 10.879 | −0.141 |
| W_muscle (the ledger) | 3.468 | 3.580 | +0.113 | 10.497 | 10.675 | +0.178 |
| fibres − W_muscle | −0.059 | −0.174 | −0.115 | +0.523 | +0.204 | −0.319 |
| bones' work on the tissue: bound; contact | −2.332; −0.027 | −2.440; +0.041 | −0.108; +0.068 | −8.149; −0.311 | −8.521; +0.011 | −0.372; +0.322 |
| contact updates | 0.107 | 0.135 | +0.028 | 0.248 | 0.262 | +0.014 |
| ΔU; ΔC; ΔG | 0.775; −0.044; 0.032 | 0.797; −0.054; 0.030 | +0.022; −0.010; −0.002 | 1.495; 0.091; 0.097 | 1.561; 0.065; 0.094 | +0.066; −0.026; −0.003 |
| D_viscous | 0.003 | 0.002 | | 0.017 | 0.017 | |
| D_numerical (of which contact) | 0.243 (0.242) | 0.379 (0.372) | +0.136 | 0.222 (0.220) | 0.400 (0.395) | +0.178 |
| Prony: stored; dissipated | 0.041; 0.253 | 0.027; 0.243 | −0.014; −0.010 | 0.293; 0.313 | 0.292; 0.317 | 0; +0.004 |
| residual | −0.086 | −0.108 | −0.022 | −0.242 | −0.320 | −0.078 |
| stored (the account) | 0.876 | 0.959 | +0.083 | 1.716 | 1.771 | +0.055 |
| **the term** | **+0.174** | **+0.048** | **−0.126** | **+0.844** | **+0.598** | **−0.246** |

The replay from 0 s follows the curl's moment within 0.3 N·m at every frame (0.21 N·m at 0.85 s). Each stretch starts from a balance at rest at its first pose (the 0.85 s replay's history is not the curl's), so adding the two stretches is an approximation.

**What this says about +0.91 → +2.13 J.**
- **The tendon law, like for like, lowers the term.** Over the curl's own path the measured law gives +0.646 J (0.598 + 0.048) and the force law +1.018 J (0.844 + 0.174): 0.37 J less. On the plain move it gives 0.09 J more. Either way the law moves the term by tenths of a joule, not by +1.22 J. The parts that move with it are the contact's: the measured law loses 0.14–0.43 J more in the contact's numerical line, while the Prony laws and the viscous term change by 0.02 J or less.
- **On the curl's path the account and the ledger agree.** The account's fibre work and the ledger's muscle work differ by +0.03 J over the two replayed stretches under the measured law (+0.204 − 0.174), and by +0.46 J under the force law. In T27's curl they differ by 1.13 J (14.816 against 13.69 J), and in T26's by 0.31 J (15.066 against 14.76 J).
- **So most of T27's +2.13 J arises only in the curl itself, with its skeleton dynamics and controller in the loop.** The tissue on the same path gives +0.65 J; the curl gives +2.13 J. The 1.5 J between them is not in the tissue's mechanics under either law, and the 1.1 J by which the curl's account of fibre work exceeds its ledger is most of it.
- **(judgement) The likeliest place is the balances the ledger leaves out.** The ledger's printed totals keep only the balances that are time steps (`write_ledger`, "balances without one, left out"), while the account adds the fibres' work of every balance. A curl that balances again without a step would put fibre work into the account and not into the ledger. The replays have no such balances, and in them the two agree. T27's curl log, which printed how many balances it left out, no longer exists (`target/t27` is gone), so this is not checked here. Lane F1's re-recording will print the same lines; its count of balances left out, beside the account, would decide it.
- **Not explained, then:** about 1.5 J of T27's term. The part the tendon law makes is explained: between −0.37 and +0.09 J, through the contact's lines.

## 5. The fix: not made; for the lead

**No fix was made, and no default changed.** The brief asks for the cause to be fixed in the derivation, behind a switch, and for a stop before anything that needs the curl recorded again.

- **Where the cause is.** It is not the controller, the motion, the tendon law or the fibres' law. It is how the bodies at the front of the elbow meet as it closes past 90°: brachialis alone holds its lever and pull at 110°, and among its neighbours it loses 3.0 N·m and pushes the elbow open when relaxed. A second, smaller cause is biceps's own short lever (29–36 mm against about 47 mm).
- **Why not here.** Each change that could remove it moves every body at the front of the elbow and so every curl number: how the pairs are kept apart, the intermuscular filler's laws (soft-tissue round ST1), or the brachialis's own shape (R13a's two heads, a superficial head on a round tendon and a deep head on the coronoid, `holzbaur2005`; tissue round 18 named it the fix for the same loss on the volume's surfaces). None can be judged by the sampled steps alone, and making any of them the default needs the curl recorded again. F1 is now recording it again for the exact fill fractions, so any such fix belongs on top of F1's merged state.
- **What would decide it** (measured, a few minutes each): `tools/research/t28/together.sh` runs tissue round 18's measurement of the six flexors together at 110° at the curl's activations, with every pair kept apart, with biceps free of brachialis, and with no pairs (section 3). It found the brachialis–brachioradialis pair, not biceps, squeezing brachialis among the six; what squeezes it further in the whole arm is not yet separated. The next measurement is the whole arm with single pairs dropped, which needs `solver_cost.rs` to build the arm with `MuscleContact::Between` (the six-flexor test's way), not `None`.
- **The measured targets to hold a fix to:** brachialis's lever 26 ± 3 mm at its peak and at least 13.6 mm for every part to 120° (`murray2000`, `ettema1998`); the relaxed elbow within about ±0.9 N·m at 90° and 110° (`wiegner1986`, `ellis2023`, inferred); and the 110°/90° strength ratio 0.935 (`freylaw2012`, men). Then, as activations: brachialis 0.36 ± 0.14 at 90° held (`naito1998`) and 0.26–0.34 moving near 110° (`date2024`, men).

**R55's data arrived** (`reports/r55-flexor-activation.md`, merged at `36afbac1`) and are used above.

## 6. Checks

**What was built** (diagnostics only; no result of any run changes, no default changes):
- `crates/biomech_arm/src/tissue_elbow.rs`: `line_moment_and_pulls_now`, `body_moments_now` (each body's elbow moment through `BodyLoad::link_forces` and the skeleton's generalised force), `fibre_lengths_now` (per body: mean normalised fibre length and active capacity over its muscle cubes, its line's fibre length and lever).
- `crates/biomech_arm/tests/solver_cost.rs` (ignored measurements): the prints above at every balance; `SOLVER_SAMPLE=replay:FROM:TO` with its own account and ledger; `SOLVER_SAMPLE_ACTIVATIONS`, `SOLVER_SAMPLE_PROBE`; the account of work at the end of each sample. `tests/common/solver.rs`: the ledger's print gains the Prony laws' lines.
- `tools/research/t28/`: `run_cost.sh`, `samples.sh` and its job lists, `samples_table.py`, `together.sh`.

**Checks** (on `ff3f9115` and after, with R55 and V1 merged; 45 W, shared with F1):
- Workspace tests, `measure` profile, no `cuda`, `--no-fail-fast`: **1,624 passed, 82 failed, 163 ignored**, the same counts as V1's base, in the same 26 test binaries (`target/t28/workspace-tests.log`). None of the failing binaries reads what this round changed: the new functions are read only by the ignored `solver_cost.rs` measurements.
- Clippy, `measure` profile, the whole workspace with all targets, `-D warnings`: clean.
- `arm_builder --check`: passes (exit 0). No `--volume --check`: nothing in the builder or the volume changed.
- `python3 tools/book/sources.py check`: 2,733 sources ok.
- `./book/build.sh` (the main checkout's `.tools`): built, with the base's three warnings.
- `node tools/labcheck/labcheck.mjs`: 113 laboratories checked, 0 failed.
- No proofs were touched.

**Failures and dead ends, recorded:** `TISSUE_PAIRS=0` in the whole arm's sample fails to build the arm (`UnknownBody { body: 2, count: 11 }`) and was removed again; the account's own skeleton work is not kept when a sample places the elbow by hand, so section 4 takes it from the ledger.
