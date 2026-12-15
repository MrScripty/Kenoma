# T29: what presses on the bodies as the elbow closes (front and back)

Tissue round T29 ran on 14 December 2026, on branch `worktree-agent-a0d6bf6efa6890dfb` from `feature/accurate-arm-baseline` at `e45e3878` (T28 and F1 merged).

**Labels.** *Measured* numbers come from this round's runs; logs are in the worktree's `target/t29/` (not committed); scripts and job lists are in `tools/research/t29/`. *Derived* numbers are computed from measured ones by a stated rule. **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Samples ran on the card (`KENOMA_SOLVER=cuda`), `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, each capped by `timeout`; builds under `/tmp/kenoma-build.lock` with cargo `-j 2`. The machine was shared with other repositories, so wall times are not compared.

## Summary

- **Separated (measured).** At 110° with the curl's hold activations, pronator teres presses on brachialis with 174 N while pulling its own insertion with 30 N; nearly relaxed it presses with 111 N, which is T28's relaxed push. Leaving that one contact out gives brachialis its lever back (11.2 → 24.8 mm). Brachioradialis takes less, and biceps, the fascia and the filler little (section 1).
- **The cause (measured, derived).** Every origin was bound through all eight corners of every 8 mm cube holding a piece of it. That holds a block of muscle a cube deep rigidly to the bone: pronator teres's proximal part (39 nodes) props brachialis as the elbow closes. Behind the elbow the medial head of triceps (186 nodes) gave the long head a rigid block to press into. Brachialis's insertion had the same fault until tissue round 17 (section 1.4).
- **The fix, behind a switch (off by default).** `TISSUE_ORIGIN_REACH=fleshy` (`OriginBinding::FleshyAtSurface`) holds the six fleshy origins (`gray1918`) only at the corners within half a cube of their footprint's surface, round 17's rule. Tendons of origin keep the old rule: held the same way, biceps's short head hangs from one node and the arm does not balance. No number is fitted (section 3).
- **Met with the switch:** brachialis's lever 24.4 / 23.9 mm at 90° / 110° (26 ± 3); relaxed +0.33 / −0.25 N·m (±0.9); Naito's hold at 90° with brachialis 0.352 (0.36 ± 0.14); **Murray passes with sampled and exact fills** (F1's exact stall at 120° gone) (sections 3–4).
- **Not met:** the 110°/90° ratio, 0.648 against 0.935 (base 0.552), so 7.2 N·m at 110° takes brachialis 0.562. Brachialis held at its surface pulls a third less at 110°, alone too. Biceps's own lever is short for a reason of its own: its tension enters the near side of its insertion's bound block (section 2). `date2024`'s moving activation needs a curl and was not judged.
- **The A/B pairs** (exact against sampled, with the switch, on the card): deterministic; exact fills cost 1.35 of the iterations, where without the switch they cost 0.84 (section 5).
- **Not changed:** the default. Making the switch (and exact fills) the default moves the whole curl and needs it re-recorded: the owner's decision (section 7).

## Status

Complete as reported here; the checks are in section 6.

## 1. Separating the cause in the whole arm (measured)

### 1.1 How the whole arm is built with pairs left out

`MuscleContact::NearExcept(pairs)` keeps apart every pair the default keeps and leaves out the named ones, with any law of their own (the filler's tethers). The brief named `MuscleContact::Between`, as the six-flexor test uses; in the whole arm it is not like for like: with the fascia on (the default), the default keeps **every** pair of the arm's bodies apart (tissue round 18: the sleeve presses bodies together that lie more than a cube apart as built), while `Between` keeps only named pairs that lie within a cube as built. With nothing left out `NearExcept` builds exactly the default's pairs.

### 1.2 The base, term by term (110°, the curl's hold activations at 1.70 s, settled)

`SOLVER_SAMPLE=move:110:1.70`, `SOLVER_SAMPLE_SETTLE=12:0.05`, `SOLVER_SAMPLE_SCALES=0.05`, `TISSUE_PATH=near`, with `SOLVER_SAMPLE_TERMS` (job `base110`). It reproduces T28's b110 to every printed digit: unsettled 2.3058 N·m, settled **6.3482 N·m**, lines 25.6804 N·m, brachialis pulling 191.99 N; nearly relaxed −2.0783 N·m with brachialis pressing on its attachments with 105.57 N.

`CoupledTissue::term_moments` splits what acts on each body into its terms: the force each term applies to the body's own nodes, its moment about the elbow's axis, and the bindings' reactions by link. On a body in balance the entries sum to about zero (brachialis +0.37 N·m of entries of up to 4.6 N·m: the static evaluation leaves out the step's history). A contact's moment on one body is not by itself a share of the elbow moment (it is passed between bodies), but where a contact's force goes is read directly.

What presses on brachialis at 110° (measured, newtons on its nodes):

| Term | Curl's hold (×1) | Nearly relaxed (×0.05) |
|---|---|---|
| **pronator teres on brachialis** | **173.5 N** (7 points, 0.00 mm deep) | **110.6 N** (3 points) |
| brachialis on brachioradialis; brachioradialis on brachialis | 59.3; 21.4 N | 4.4; 1.0 N |
| biceps long on brachialis; brachialis on biceps long | 25.1; 4.9 N | 3.1; 0.6 N |
| brachialis on the medial head; the lateral head on brachialis | 6.4; 1.9 N | 1.5; 0.4 N |
| the humerus (contact) | 31.7 N | 4.3 N |
| the fascia's sleeve | 4.7 N | 0.6 N |
| the filler's tethers (biceps long, brachioradialis) | 0.45, 0.09 N | 0.45, 0.08 N |
| its binding on the humerus; on the ulna | 202.2; 183.1 N | 12.8; **102.8 N** |

- **Pronator teres is what presses on brachialis**: 173.5 N while it pulls its own insertion with only 30.1 N, and nearly relaxed 110.6 N, which is the relaxed push T28 found (brachialis's ulnar binding takes 102.8 N; T28's 105.6 N). Pronator teres passes the force to its own binding on the humerus (188.9 N there, −3.05 N·m), so it acts as a strut held at its bound origin, not as a cord (a cord wrapped over brachialis with 30 N of tension could press with at most twice that).
- Brachioradialis presses less (59.3 + 21.4 N) and biceps 25.1 N; the fascia's sleeve 4.7 N and the filler's tethers under 0.5 N.

### 1.3 One contact left out at a time (measured, 110°, settled, the curl's hold activations)

Each job builds the whole arm without the named contact (and its law) from the start and moves it to 110° as base110 (jobs `jobs-drops.txt`). Bodies' moments in N·m; levers are moment over pull (derived).

| Left out | All bodies | brachialis: moment; pull; lever | biceps (both heads) | brachioradialis | pronator teres | triceps (3 heads) | What presses on brachialis then |
|---|---|---|---|---|---|---|---|
| nothing (base110) | **6.348** | 2.159; 192.0 N; **11.2 mm** | 2.046 | 3.317 | +0.027 | −0.761 | PT 173.5 N, BR 59.3 + 21.4 N, biceps 25.1 N |
| pronator teres–brachialis | 7.405 (+1.06) | **4.662; 188.0 N; 24.8 mm** | 2.249 | 3.239 | **−1.289** | −1.043 | BR 56.4 + 23.1 N, biceps 26.4 N; PT presses the ulna with 49.7 N |
| brachioradialis–brachialis | 7.819 (+1.47) | 3.000; 186.2 N; 16.1 mm | 2.188 | 3.983 | −0.213 | −0.752 | PT 126.1 N |
| biceps (both heads)–brachialis | 6.596 (+0.25) | 2.251; 191.6 N; 11.7 mm | 2.223 | 3.312 | +0.038 | −0.795 | PT 170.3 N, BR 51.8 N |
| the fascia (`TISSUE_FASCIA=none`) | 6.842 (+0.49) | 2.602; 178.0 N; 14.6 mm | 2.087 | 3.335 | −0.049 | −0.683 | PT 138.5 N, BR 53.7 N |
| the filler (`TISSUE_FILLER=off`) | 6.700 (+0.35) | 2.627; 171.8 N; 15.3 mm | 2.062 | 3.303 | −0.072 | −0.782 | PT 132.5 N, BR 60.7 N |

- **Left free of pronator teres, brachialis gets its lever back**: 24.8 mm, its value alone (T28: 24.8 mm) and inside the measured 26 ± 3 mm (`murray2000`). But pronator teres then sinks into it and behind the elbow's axis (−1.29 N·m, against its line's +0.50 N·m; issue I38's wrong sign), pressing on the ulna, so the arm gains only 1.06 N·m. Leaving the contact out is a diagnosis, not a fix: pronator teres does lie on brachialis in the cubital fossa (`gray1918`).
- Nearly relaxed without that contact the hold did not balance (`NotConverged`, 0.68 N left after 400 iterations); that job's relaxed figures are missing.
- **Brachioradialis** takes less: without its contact brachialis gives 3.00 N·m (16.1 mm), brachioradialis gains 0.67 N·m, and pronator teres still presses with 126 N. Nearly relaxed the arm still gives −1.77 N·m (base −2.08) with pronator teres pressing brachialis with 108.2 N.
- **Biceps's contact with brachialis takes almost nothing** (+0.25 N·m in all; biceps itself +0.18). So biceps's short lever is not brachialis pressing on it (section 2).
- **The fascia** (sleeve and septa) takes 0.49 N·m; without it pronator teres still presses brachialis with 138.5 N, and nearly relaxed the arm gives −2.05 N·m (base −2.08), pronator teres pressing with 121.6 N.
- **The filler** (ST1's tethers, which also stand between bodies) takes 0.35 N·m; without it pronator teres still presses with 132.5 N, and nearly relaxed −2.00 N·m (pressing with 115.6 N). Neither the fascia nor the filler is the cause.

### 1.4 Why pronator teres is a strut: its origin is bound through whole cubes (measured, derived)

- **The bound origin.** Pronator teres's humeral origin (the builder's rule: the area within the contact reach of the humerus, less what lies nearer the insertion than the line's fibre length) is 64 vertices, 418 mm², from 7 mm below to 25 mm above the elbow's centre (median 11.4 mm above; `tools/research/t29/pronator_origin.py`). Of pronator teres's vertices, 33 lie within 3 mm of brachialis as built, several of them bound, 5 to 17 mm up.
- **How an origin is bound.** An insertion marked as held at its enthesis (brachialis's, tissue round 17) binds only the cube corners within half a cube edge of its footprint. Every origin binds **all eight corners of every cube** that holds one of its vertices (`tissue_arm.rs`: "a fleshy origin is held over its whole area"). On 8 mm cubes that holds the body rigidly up to a cube and more below its surface. Counted at build (measured, the `bound` lines of `solver_cost.rs`):

| Body | Bound at its origin, whole cubes (the default) | At the footprint's surface (half an edge; `TISSUE_ORIGIN_REACH=all`; `fleshy` gives the same for the first six and keeps the first column for the last three) | Body's nodes |
|---|---|---|---|
| pronator teres | 39 | 11 | 378 |
| brachialis | 200 | 56 | 1000 |
| brachioradialis | 38 | 10 | 690 |
| ECRL | 50 | 11 | 523 |
| triceps, medial head | 186 | 33 | 594 |
| triceps, lateral head | 110 | 33 | 871 |
| triceps, long head (scapula) | 45 | 8 | 923 |
| biceps, long head (scapula) | 8 | 2 | 749 |
| biceps, short head (scapula) | 16 | 1 | 589 |

- A tenth of pronator teres (39 of 378 nodes, spread over the 37 mm of humerus its origin covers, in a body whose largest section is 3.3 cm²) moves with the humerus. As the elbow closes and brachialis thickens, the rigid part cannot give, so it props brachialis with 173.5 N; its pull on the radius (30 N) does not set that force. Tissue round 17 found the same fault at brachialis's insertion: binding whole cubes cost brachialis 18 % of its moment at 90° (9.8 against 12.0 N·m) and depended on the cube size, where binding at the footprint's surface gave the same moment on 8, 6 and 5 mm cubes.
- **Pronator teres alone** (TURN report, `turn-pt-{off,on}.log`; the moment on the forearm, positive flexing):

| Pronator teres alone, 8 mm | 90°, a 0.124 | 90°, a 1 | 110°, a 0.124 | 110°, a 1 |
|---|---|---|---|---|
| Origin through whole cubes (39 nodes, −9.5 to 27.2 mm up) | −0.400 N·m | −2.169 | −0.803 | −3.254 |
| Origin at its surface (11 nodes, 0.8 to 23.9 mm up) | −0.116 | −0.718 | −0.330 | −1.324 |
| Its insertion's lever, whole cubes; surface | 14.0; 17.4 mm | 6.7; 12.1 | 13.3; 15.5 | 5.0; 9.0 |
| Measured flexion moment arm | `murray2000` peak 17 ± 3 mm; `ettema1998` 10.5–37.4 mm at 70–120° (three arms, always flexing) | | | |

  Alone, pronator teres turns the elbow the wrong way (issue I38) under either rule: its belly presses on the forearm's bones and the bones take an extending moment (contact −0.5 to −3.9 N·m). Bound at its surface it extends a third as much. **(judgement)** What is left of I38 is the body's own path over the forearm's bones (no ulnar head is built; "humeral head only"), not its origin; it is not solved here.
- **Brachialis alone** under both rules (TURN, activation 0.592; `turn-brachialis-*.log`):

| Brachialis alone | 90°: moment; pull; lever | 110°: moment; pull; lever | Fibres: median normalised length at 110°; volume beyond 1.2 | Active fibre force at 110° |
|---|---|---|---|---|
| 8 mm, whole cubes (200 bound nodes) | 6.46 N·m; 269 N; 24.0 mm | 5.18; 209 N; 24.8 mm | 0.73; **15.5 %** (7 mm from bound nodes, 57° off the line's path) | 319 N |
| 6 mm, whole cubes (298) | 7.62; 300 N; 25.4 mm | 5.41; 210 N; 25.8 mm | 0.70; 10.7 % | 320 N |
| 8 mm, fleshy origin at its surface (56) | 5.18; 208 N; 24.8 mm | **3.51; 140 N; 25.1 mm** | 0.67; 0.7 % | 257 N |
| 6 mm, at its surface (93) | 6.10; 237 N; 25.8 mm | 3.78; 148 N; 25.6 mm | 0.66; 2.8 % | 260 N |

  Its lever does not depend on the rule (24–26 mm, inside `murray2000`'s 26 ± 3 mm): brachialis's lost lever in the arm is pronator teres's doing, not its own origin's. But held at its surface, brachialis alone pulls a third less at 110° (140 against 209 N): its fibres shorten further (median 0.67 against 0.73). Bound through whole cubes, a sixth of its volume next to the bound block is sheared to beyond 1.2 of its fibres' optimal length, at 57° to its line, which a body held at its surface does not show. Neither rule is independent of the cube size within 5 % at 90° (both 16 %); at 110° the surface rule differs by 7 %, whole cubes by 4 %.
- **(judgement)** The cause is the binding rule for origins, not the contact law: the contact keeps the bodies apart with no overlap (0.00 mm deepest), and pronator teres does lie on brachialis in a real arm (`gray1918`), so leaving out their contact is no fix.

## 2. Biceps's own short lever (measured, derived)

The long head of biceps alone (`measure_how_a_body_turns_the_elbow`, `TISSUE_MUSCLES=biceps_long`, activation 0.5916, CPU; logs `turn-biceps*.log`), its TURN report's station levers:

| Long head alone, activation 0.592 | 90°: pull; moment; lever | 110°: pull; moment; lever | Bound insertion nodes (centre from the axis) |
|---|---|---|---|
| 8 mm cubes, insertion bound through whole cubes (the default) | 125.7 N; 4.48 N·m; **35.7 mm** | 88.9 N; 2.59 N·m; **29.2 mm** | 16 (45.9 mm) |
| 6 mm cubes, whole cubes | 146.8 N; 5.05 N·m; 34.4 mm | 116.0 N; 3.18 N·m; 27.4 mm | 24 (46.5 mm) |
| 8 mm cubes, insertion bound at its surface (`TISSUE_BIND_REACH=all:0.5`) | 86.9 N; 3.77 N·m; **43.3 mm** | 46.6 N; 1.77 N·m; **38.0 mm** | 3 (47.5 mm) |
| 6 mm cubes, at its surface | 133.5 N; 5.52 N·m; 41.4 mm | 91.2 N; 3.36 N·m; 36.8 mm | 6 (47.1 mm) |
| its line muscle | | | lever 48.6 mm (90°), 47.0 mm (110°) |
| `murray2000` (Table 2, ten arms) | | | peak 47 ± 4 mm; mean over 20–120° 37 ± 3 mm |

- **Not the geometry of the insertion.** The body's insertion lies where the line's does: its bound vertices' centre is 46.9 mm from the axis against the line's 48.8 mm (`insertion.py`), and the bound nodes' centre 45.9 mm.
- **Not the tendon's path above the elbow.** No forearm bone takes any moment (contact +0.000 N·m), and the tension's lever is the same at every station of the insertion tendon (35.7 mm from station 47 to 56). Brachialis's contact with it takes almost nothing (section 1.3).
- **It is where the tension enters the bound block.** At 90° the tension crosses station 56, 33 mm from the axis, square to the radius, and enters the proximal side of the 16 bound nodes; their centre is 46 mm out but the line of the pull is 35.7 mm out. Bound at the footprint's surface (3 nodes), the lever is 43.3 mm at 90° and 38.0 mm at 110°, and 41.4 and 36.8 mm on 6 mm cubes: within 2 mm across cube sizes and within `murray2000`'s peak ± 1 SD at 90° (43–51 mm). Whole cubes give 34–36 mm on either size.
- **But the pull at the surface rule is not converged on 8 mm cubes**: 86.9 N against 133.5 N on 6 mm (whole cubes: 125.7 and 146.8 N). Three nodes hold a tendon of 1.1 cm²; the tendon stretches next to them and the fibres shorten (median normalised length 0.65 against 0.72). So the surface rule fixes the lever and not the pull on 8 mm cubes **(judgement)**; it is a finding for the biceps insertion, not a fix made here.

## 3. The fix behind a switch: fleshy origins held at their surface

**The change (derived from anatomy and tissue round 17's rule).** `BodySettings::bind_reach_origins` (`OriginBinding`; `TISSUE_ORIGIN_REACH=off|fleshy|all` in the measurements; default `off`, the rule before). With `fleshy`, the six muscles whose fibres arise from bone over an area (`FLESHY_ORIGINS`, from `gray1918` pp. 444–452: brachialis, the lateral and medial heads of triceps, pronator teres's humeral head, brachioradialis, ECRL) are bound only at the cube corners within half a cube edge of the footprint's surface (`ENTHESIS_REACH`, as brachialis's insertion since tissue round 17). The tendons of origin (both heads of biceps, the long head of triceps) are bound as before. No number is fitted: the reach is round 17's, and which origins are fleshy is anatomy.

**Why not every origin (`all`, measured).** With every origin held at its surface, biceps's short head is held by a single node (its 0.55 cm² tendon on 8 mm cubes) and the long head's origin by two; a body held at one node is free to spin about it. The whole arm's move to 110° stopped: `NotConverged`, 0.48 N left after 400 iterations at (0.099, 1.307, 0.140) m, at the shoulder end (job `orig110`, 1181 s). A tendon of origin is a tendon bound across its whole section at the enthesis, so binding the cubes that hold it is not the fault there.

### 3.1 At 110°, the curl's hold activations (measured; job `fl110`)

| 110°, settled | Base (whole cubes) | Fleshy origins at their surface | Target |
|---|---|---|---|
| All bodies, ×1 | 6.348 N·m | **7.567 N·m** (+1.22) | |
| Brachialis: moment; pull; lever (derived) | 2.159; 192.0 N; 11.2 mm | 2.984; 124.8 N; **23.9 mm** | 26 ± 3 mm (`murray2000`) |
| Brachialis fibres: mean normalised length; active capacity | 0.794; 0.568 | 0.668; 0.482 | its line's 0.812 |
| Pronator teres on brachialis | 173.5 N | **24.2 N** | |
| Pronator teres's own moment | +0.027 | +0.073 | its line's +0.500 |
| ECRL; triceps (3 heads) | −0.288; −0.761 | −0.046; −0.962 | |
| Nearly relaxed (×0.05), all bodies | **−2.078 N·m** | **−0.252 N·m** | within ±0.9 N·m |
| Nearly relaxed: brachialis's pull; its moment; pronator teres on it | 105.6 N pressing; −1.659; 110.6 N | 6.5 N; +0.093; 3.2 N | |

- **The front of the elbow is fixed at its cause.** Pronator teres no longer props brachialis (24 N against 174 N; nearly relaxed 3 N against 111 N). Brachialis's lever is back to 23.9 mm, inside `murray2000`'s 26 ± 3 mm, and nearly relaxed the arm no longer pushes itself open (−0.25 N·m against −2.08).
- **But brachialis pulls less** (124.8 against 192.0 N at the same activation), as it does alone (section 1.4): its fibres sit shorter (mean 0.668 against its line's 0.812). The arm gains 1.22 N·m, not the 2.5 N·m the lever alone would give.

### 3.2 At 90°, and the targets (measured; jobs `fl90`, `fl110s`)

| Same activations (the curl's at 1.70 s), settled | Base 90° | Base 110° | Fleshy 90° | Fleshy 110° | Target |
|---|---|---|---|---|---|
| All bodies, ×1 | 11.495 | 6.348 | **11.677** | **7.567** | |
| 110° / 90° | | 0.552 | | **0.648** | 0.935 (`freylaw2012`, men); the lines 0.920 |
| Nearly relaxed (×0.05) | +0.090 | −2.078 | **+0.326** | **−0.252** | within ±0.9 N·m |
| Brachialis: moment; pull; lever | 5.193; —; 20.8 mm | 2.159; 192.0 N; 11.2 mm | 4.826; 197.4 N; **24.4 mm** | 2.984; 124.8 N; **23.9 mm** | 26 ± 3 mm at its peak, ≥ 13.6 mm to 120° (`murray2000`, `murray2002`) |
| Biceps (both heads) | 3.598 | 2.046 | 3.571 | 1.994 | |
| Brachioradialis | 3.736 | 3.317 | 3.973 | 3.567 | |
| Pronator teres on brachialis | | 173.5 N | 8.5 N | 24.2 N | |
| All bodies, ×0.6; ×0.8 | | | 7.265; 9.577 | 4.447; 6.091 | |
| Brachialis activation to hold 7.2 N·m (derived, linear between the bracketing scales) | 0.364 | 0.632 | **0.352** | **0.562** | 0.36 ± 0.14 held at 90° (`naito1998`); about 0.39 at 110° (derived in T28 from `freylaw2012`'s 0.935 and `doheny2008`) |

- **Met:** brachialis's lever (24.4 and 23.9 mm, against 26 ± 3), the nearly relaxed elbow (+0.33 and −0.25 N·m, within ±0.9), and Naito's hold at 90° (brachialis 0.352 against 0.36 ± 0.14).
- **Not met: the 110°/90° ratio**, 0.648 against 0.935 (base 0.552). From 90° to 110° biceps still loses 44 % (3.57 → 1.99; its own lever, section 2) and brachialis 38 % (its pull falls from 197 to 125 N while its lever holds). So holding 7.2 N·m at 110° takes brachialis 0.562 (base 0.632), against about 0.39 expected.
- **Not judged: `date2024`'s moving brachialis near 110°** (0.26 ± 0.08 over 84–112°, 0.34 ± 0.12 over 112–140°). It is the curl's activation while moving, which only a recorded curl gives; no curl was run (the lead's rule).
- The ×1 hold at 110° was run twice (`fl110`, `fl110s`): 7.5665 N·m both times.

## 4. Behind the elbow: Murray's triceps test with the switch (measured)

`the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do` (three heads alone, half active, 8 mm cubes, CPU, `nice -n 10`, capped at 5400 s; `tools/research/t29/measured_tests.sh FILL fleshy`; logs `target/t29/tests-*-murray.log`). With the switch the medial head is bound at 33 nodes instead of 186 and the lateral head at 33 instead of 110 (section 1.4); the long head's tendon of origin is unchanged. The back of the elbow was not held in the whole arm at 120°: the curl stops at 110°, F1's stall was in this test, and the bound-node counts and this test together answered it. That is a gap in what the brief asked.

| Whole triceps: body lever (line muscles' lever), mm | 30° | 44° | 60° | 75° | 90° | 120° | Peak | Result | Time |
|---|---|---|---|---|---|---|---|---|---|
| F1, sampled fills, whole cubes (F1 §4, control) | 23.4 | 23.1 | 21.7 | 19.7 | 17.5 | 14.3 | 23.4 at 30° | passes | 633 s |
| F1, exact fills, whole cubes (F1 §4) | 23.4 | 23.1 | 21.7 | 19.6 | 17.6 | **stalls** | | **fails** | |
| This round's control: sampled, whole cubes, same binary | 23.4 (24.6) | 23.1 (24.2) | 21.7 (23.1) | 19.7 (21.8) | 17.5 (20.0) | 14.3 (16.2) | 23.4 at 30° | passes | 1513 s |
| **Sampled fills, fleshy origins at their surface** | 23.4 (24.6) | 23.2 (24.2) | 21.8 (23.1) | 19.8 (21.8) | 17.7 (20.0) | 14.0 (16.2) | 23.4 at 30° | **passes** | 1635 s |
| **Exact fills, fleshy origins at their surface** | 23.4 (24.6) | 23.2 (24.2) | 21.8 (23.1) | 19.7 (21.8) | 17.7 (20.0) | **14.3** (16.2) | 23.4 at 30° | **passes** | 2075 s |
| `murray2002` (ten arms) | | | | | | | 23 (18–28) mm at 31–62° | | |

- **With exact fills the switch passes Murray**, where F1's exact run stalled at 120° with the long head 7.97 mm inside the medial head. At 120° the deepest overlap between the heads is 0.39 mm (sampled 0.30 mm) and the hold balances, in 20,418 iterations (sampled 11,871). **(judgement) The back of the elbow had the same cause as the front**: the medial head was bound at 186 nodes, most of its thickness over the distal humerus, so the long head pressed into a rigid block; held at its surface (33 nodes) it gives way.
- **Sampled, the switch passes Murray** and moves the whole triceps's lever by at most 0.3 mm from the control. Iterations at 120°: 11,871 with the switch against the control's 12,033 (exact with the switch 20,418); at 90° 2,793 against 3,273. Wall times (1635 s against 1513 s) are not compared: the machine was shared.
- In all three runs the medial head's own lever shrinks as the elbow closes (−18.7 mm at 30°, −9 to −10 at 90°, −3.0 to −4.7 at 120°), and at 120° it pulls 282–358 N where its line pulls 147 N. That is the same with either binding, so it is not this round's change; it is noted for the triceps.

## 5. The 12-step A/B pairs for exact fills, with the switch (measured)

Murray passes under both fills with the switch, so the brief's pairs were run: `tools/research/t29/pairs.sh cuda` (F1's pattern), the curl's setup and 12 steps with `TISSUE_ORIGIN_REACH=fleshy`, B = sampled fills (the default), A = exact, B A B A B A, the same binary (`solver_cost-d`), on the card, each capped, state files dumped; tables by `pairs_table.py`. 14 December from 15:35. **The machine was heavily loaded by other work (load 18–48)**, so the times say nothing.

| Run | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|
| 1B | 486 | 1087 | 545 | 830 | 737 / 286 | 107.3 s | 237.1 s | 18.915822°, 4.237795 N·m |
| 1A | 656 | 1352 | 719 | 1151 | 1087 / 448 | 208.2 s | 345.9 s | 18.919317°, 4.233668 N·m |
| 2B | 486 | 1087 | 545 | 830 | 737 / 286 | 153.1 s | 303.9 s | as 1B |
| 2A | 656 | 1352 | 719 | 1151 | 1087 / 448 | 133.9 s | 267.2 s | as 1A |
| 3B | 486 | 1087 | 545 | 830 | 737 / 286 | 179.3 s | 306.8 s | as 1B |
| 3A | 656 | 1352 | 719 | 1151 | 1087 / 448 | 120.2 s | 313.1 s | as 1A |

| Pair | Iterations A/B | Trials A/B | Factorisations A/B | 12 steps A/B | Whole run A/B |
|---|---|---|---|---|---|
| 1 | 1.350 | 1.244 | 1.387 | 1.940 | 1.459 |
| 2 | 1.350 | 1.244 | 1.387 | 0.875 | 0.879 |
| 3 | 1.350 | 1.244 | 1.387 | 0.670 | 1.021 |
| median | 1.350 | 1.244 | 1.387 | (0.875) | (1.021) |

- **Deterministic:** each side gave the same counts in every pair, and its 28 state files were the same byte for byte (1A = 2A = 3A, 1B = 2B = 3B).
- **With the switch, exact fills cost more on the 12 steps**: 1.350 of the iterations, 1.244 of the trials, 1.387 of the factorisations. Without it (F1 §3, the card) they cost less: 0.838, 0.652, 1.014. The setup's first balance takes 290 iterations exact against 385 sampled; the turn to 20° 371 against 328.
- **The switch on its own, sampled fills** (against F1's B, the same code with whole cubes: 525 iterations, 1,264 trials, 845 factorisations, step 12 at 18.922278°, 4.106795 N·m): 486, 1,087 and 830 (0.926, 0.860, 0.982), step 12 at 18.915822° and 4.237795 N·m (+0.131 N·m). Not the same binary's like-for-like run; F1's B reproduced T27's counts exactly, as base110 here reproduced T28's.
- **Exact against sampled with the switch, step 12:** +0.0035°, −0.004 N·m.

## 6. Checks

- **Workspace tests** (measure profile, no `cuda`, `--no-fail-fast`): **1,626 passed, 82 failed, 165 ignored**, in the same 26 binaries as F1's base (1,626 / 82 / 164; one more ignored here, not traced). The failures are the base's known ones; in this round's binaries, `tissue_muscles` fails `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` as in F1, and `biomech_arm --lib` fails `tissue_fat_pads::…the_built_pads_hold_the_nine_donors_volume_in_m3s_levels`, a base failure. The switch is off by default, so no default result can move.
- **Clippy** (measure, workspace, all targets, `-D warnings`): clean without and with `biomech/parallel,biomech/cuda` (one `type_complexity` fixed by the alias `biomech::tissue::system::TermForces`).
- **`arm_builder --check`:** passed (no model data changed).
- **`python3 tools/book/sources.py check`:** 2,733 sources ok.
- **`./book/build.sh`** (under the lock, the main checkout's `.tools`): written; the base's three warnings (mdbook-katex's version, an unclosed `<run>` in `appendix/sources.md`, the search index's size).
- **`node tools/labcheck/labcheck.mjs`:** 113 laboratories, 0 failed.
- No proofs touched.

## 7. For the lead

1. **Whether the switch becomes the default** (the owner's decision; the brief says stop and hand back). It fixes the cause at the front and the back of the elbow, meets four of the measured targets, and lets Murray pass with exact fills, which F1's default was waiting on. It does not meet the 110°/90° ratio, and brachialis pulls less. Made the default, together with exact fills, the curl would be recorded once on top of both. **(judgement)** Recommended.
2. **The energy term.** T28's unexplained ~1.5 J (the curl's loop only) waits for that re-recording; no curl was run for it.
3. **Next causes, not fixed here:** biceps's insertion (its bound block; binding at the surface gives the measured lever but a cube-size-dependent pull on 8 mm cubes); brachialis's fall in pull from 90° to 110° held at its surface; pronator teres still extends the elbow alone (I38), through its belly pressing on the forearm's bones; the medial head's lever falling to 3–5 mm at 120° in Murray's test under either binding.
4. **Files.** All changes are in `crates/biomech`, `crates/biomech_arm`, `tools/research/t29/`, the report, the book chapters named in the brief plus `tissue/attachment.md` (where the binding rule is described), `issues.md` (I38) and the plan records. No model data, `arm_builder` or `tissue-spec.toml` changed: the fix needed none.
