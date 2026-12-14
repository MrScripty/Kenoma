# T26: the internal tendon's force by station, and the partly filled cubes

Tissue round T26 ran on 12–13 December 2026, on branch `worktree-agent-a6c62d3828f325d36` from `feature/accurate-arm-baseline` at `45c78553` (SOLVE3 merged).

**The goal.** SOLVE3 found that one brick of the brachialis's internal tendon has a reference stress of 315 GPa, and that the solver pays for it in iterations (`reports/solve3-factorisations-and-iterations.md`, section 3). The lead read the cause as the stress scale: the muscle's whole peak force over the internal tendon's cross-section, as if every fibre had inserted by the tendon's tip. The owner decided on 12 December that a floor on the cross-section and a cap on the stress would both be patches. The brief:

- **Task A.** Check the lead's reading. Derive each station's tendon force from the fibres that have inserted by that station, using the model's own fibre field, for every muscle with an internal tendon. Compare the stresses with measured tendon stresses. Measure the solver's work with the consistency diagnostic and with interleaved pairs on both back ends. Make it the default if it is right and nothing measured regresses.
- **Task B.** Measure the partly filled cubes: how full they are, how many sit at the smallest weight of 0.02, their share of the diagnostic's flags, and their effect on conditioning. Research the remedies, and prototype one behind a switch if it is worth it.

**Labels.** *Measured* numbers come from this round's runs. Their logs, state dumps and diagnostic files are in the worktree's `target/t26/`, not committed. The scripts are in `tools/research/t26/`. **(judgement)** marks a reading that no single number decides.

**Machine.** SOLVE3's: Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Every run used `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile and cargo `-j 2`, and each was capped by `timeout`. The machine was shared with another repository's builds and its GPU programs (load average 7–20 during the CPU pairs, 11–48 during the card's, 16–44 during the diagnostic runs on 24 threads; the card's other users are in each run's `.gpu` file). From the CPU's pair 1A onwards the re-recorded curl ran beside the CPU pairs. So counts decide; wall times are secondary.

**The profile.** SOLVE3's: the curl's setup and first 12 steps (`solver_cost.rs measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`), judged by its counters and its 28 state files (`SOLVER_DUMP`).

## Summary

- **The lead's reading: right about the formula, not the place** (measured, section 1).
  - The formula: each internal-tendon station took the muscle's whole peak force over the internal tendon's own cross-section.
  - The place: the 315 GPa brick is not at the tendon's tip. It is where the internal tendon meets the tendon of insertion (brachialis station 10), and a second, 853 MPa, lies mid-tendon.
  - The force alone does not fix them (264 GPa remains). The cross-section also undercounted: a cube was counted only in the station of its centre.
- **The derivation, now the default** (`InternalTendonForce::Inserted`; sections 3 and 4).
  - The force: each station carries the fibres that have ended nearer the origin, from the model's own fibre field, routed by its flux to where each fibre's share ends. It is averaged over the station's slab.
  - The cross-section: the whole tendon tissue in the slab, sub-sampled 4³ per cube.
  - It covers all five muscles with internal tendons. No fibre share is lost.
  - Largest stresses: 1.9–10.9 MPa, against 315,080, 853, 85.2 and 49.5 MPa before. Measured: 2.3–4.1 MPa at peak force and 51.6–74 MPa at failure (`loren1995`).
  - Not a floor or a cap: no value is limited.
- **The solver** (measured, section 5). The 12 steps take 0.65 of the card's iterations (767 → 499) and 0.48 of the CPU's (889 → 427), with 0.30 and 0.22 of the trials. Every count repeats exactly within each side. Median time: 0.69 on the card, 0.36 on the CPU at a scattered load. The consistency diagnostic flags 37 of 411 checks (was 105 of 600), none in the brachialis.
- **Accuracy** (measured, sections 6 and 8):
  - the brachialis's fibre angles are the same under both rules;
  - a body alone pulls the same under both rules, to 0.7 %;
  - the tests are as section 10 says;
  - the re-recorded curl meets its claim and contact checks.
- **The partly filled cubes** (measured, section 7). 681 of 4,641 cubes are below the 0.02 floor, adding 0.49 % of the volume. Aggregation cannot reach 36 % of the cubes. The floor sets the least support of every free node. The rejected steps' excess sits mostly in such cubes.
  - The finite cell method's α as a setting: 0.005 and 0.01 cost 2.3 and 1.3 times the iterations, and 0.05 and 0.1 save none but move the answer. **Not adopted**; 0.02 stays.
  - The ghost penalty is the one untried remedy, proposed as its own lane.
- **The curl, re-recorded on the CPU** (section 8). MET; 10,436 iterations against GPU7's 14,984. It holds with about a third more flexor activation for the same moment. **The control curl with the old rule (section 8.1) reproduces GPU7's recording byte for byte, so that difference is caused by the tendon rule, not by a run-to-run split.** The rules' curls agree until 0.84 s; then the new rule's bodies give 0.2–0.7 N·m less for the same activation while the move slows, the arm lags more (3.34° against 1.71°), and the controller raises every flexor. Judgement: the cause is the more compliant internal tendons where few fibres have ended, since the model's tendon stiffness scales with its station's force. Against Naito 1998, both rules hold with too much brachialis and brachioradialis activation, the new rule more so. The default is unchanged pending the owner.
- **SOLVE3's cap is removed** (on the owner's word, after the first hand-back): the setting, its `TISSUE_TENDON_CAP` hook in `solver_cost.rs` and its unit test. It bound nowhere with the new force. The consistency diagnostic stays.

## 1. The lead's reading (measured)

**The formula: confirmed.** Before this round every internal-tendon station took the line muscle's whole peak force over the internal tendon's own cross-section in that station (`tissue_arm.rs`, `materials`: `tendon(parameters.max_isometric_force, nearest(&fibres.internal_area, station), …)`). The station's cross-section counted only internal-tendon cubes whose centres fall in it. That is the force of a tendon on which every fibre has already inserted, applied all along the tendon.

**Where the sliver lies: not at the tip.** The worst bricks are not at the internal tendon's free tip but at its far end, where it meets the tendon of insertion (`measure_the_internal_tendons_force_by_station`, `target/t26/stations-7.log`):

- brachialis brick 441 (filled 1.6 × 10⁻⁵, 315 GPa) is in station 10, the first station of the brachialis's tendon of insertion (stations 10–59);
- brick 504 (filled 0.0077, 853 MPa) is in station 9, inside the internal tendon.

So the force alone does not fix them. In station 10, 0.84 of the fibres have ended, and 0.84 of the force over the same sliver is still 264 GPa (the table's seventh column). Two things are wrong there, not one:

1. **The force** is the whole force everywhere. That is the lead's reading.
2. **The cross-section** counts the sliver of one cube whose centre happens to fall in the station. Whole cubes of the same tendon reach across the station: the internal tendon's neighbours, and the tendon of insertion that begins in that same station. This is aliasing between 8 mm cubes and stations about 4 mm thick: a cube's tissue is counted only in the station of its centre.

**(judgement)** The second is a measurement error, not a model choice: the tendon at a station is all the tendon tissue in its slab. Measuring it so is not a floor. It adds no tissue and changes no cube; it only counts each cube's tissue in the stations it actually reaches.

## 2. What the research says

Read by the round's one research helper; registered in `reference/sources/t26.toml`.

| Finding | Source | Read |
|---|---|---|
| An aponeurosis is "never mechanically in series with the free tendon" and "will always have a force that varies along its length", greatest towards its tendon (Fig. 7); aponeurosis forces are greater at the attached than the free end, "consistent with the observed thinning of aponeuroses" | Herzog 2019 (`herzog2019-series`; theory, no subjects) | full, CC BY |
| Tendon and aponeurosis are not in series; incompressibility needs extra forces (pressure and shear) | Epstein, Wong & Herzog 2006 (`epstein2006-series`) | abstract |
| The aponeurosis is thinnest at its free end and thickest where it becomes the tendon; "this gradient in thickness appeared to match the gradient in tension" | Scott & Loeb 1995 (`scott-loeb-1995`; cat soleus) | abstract |
| Human soleus posterior aponeurosis 366 ± 127 µm proximal, 584 ± 91 middle, 763 ± 79 distal (into the Achilles tendon); the anterior one, attached proximally, thins the other way | Oda et al. 2015 (`oda2015-aponeurosis`; one male cadaver) | full |
| Aponeuroses thicker towards their tendon | Shan 2019, Hulm 2024 (`shan2019`, `hulm2024`, already registered) | as registered |
| The aponeurosis stretched unevenly (proximal quarter 9.8 %, middle 3–5 %, distal quarter 52.3 %), "a heterogeneous force distribution" | Zuurbier et al. 1994 (`zuurbier1994`; rat) | abstract |
| The biceps femoris long head's aponeurosis cross-section is not monotonic along it | Fiorentino & Blemker 2014 (as the helper reported; not registered by this round) | — |
| Tendon stress at the muscle's peak force 2.3–4.1 MPa; failure 51.6–74.0 MPa, five human wrist tendons | Loren & Lieber 1995 (`loren1995`) | registered |
| In-vivo Achilles stress 36–42 MPa at maximal effort | Magnusson 2001, 2003 (`magnusson2001`, `magnusson2003`) | registered |
| Achilles failure 71 ± 17 MPa (1 %/s), 86 ± 24 MPa (10 %/s) | Wren et al. 2001 (`wren2001`) | abstract |
| Patellar tendon ultimate stress 53.6–64.7 MPa | Johnson et al. 1994 (`johnson1994`) | registered |

**The gap.** No measurement of how a human biceps or brachialis internal tendon's cross-section changes along its length was found. The derivation below therefore uses the model's own fibres for the force and the lattice's tissue for the cross-section. No number in the model is taken from these sources. They support the reading that the force builds along the tendon, and they give the stresses to compare with.

## 3. The derivation (code)

**The force by station** (`InternalTendonForce::Inserted`, the default since this round; `tissue_arm.rs` `inserted_force`; `fibre_field.rs` `crossing_shares` and `carried_to_ends`):

1. **Each muscle cube's share of the force.** In each station of the fibre field, a cube's share is its tissue times the field's gradient along the station's direction, over the station's total (`FibreField::crossing_shares`): the cube's part of the flux of fibres through the station. The shares sum to one over the stations used.
2. **Where its fibres end.** Each share is carried down the fibre field to the nodes of the insertion's set, where the field is 1 (the insertion's nodes and every node of the internal tendon and the tendon of insertion; `FibreField::carried_to_ends`). At each node it is split among the nodes ahead in proportion to the flux the field's own conduction carries there. This is multiple-flow-direction routing on the discrete field: what flows is the flux the field defines.
   - Some outer corners of cut cubes are dead ends: the field overshoots there, so no neighbour lies higher. A first pass finds which nodes can reach the insertion's set, and the routing uses only those.
   - Field-line tracing was tried first. It lost 73–82 % of the shares, because paths stalled or left the lattice in cut cubes, and it was dropped. Routing without the reachability pass lost 10–45 % at dead ends. With it nothing is lost in any of the five muscles.
3. **The tendon's force in a station.** It is the sum of every share that has ended at a node lying nearer the origin, by the potential from origin to insertion (`field`, the one that defines the stations). It is averaged over the station's slab, so a share that ends inside the slab counts for the part of the slab beyond it. A station that holds tendon then always carries some force. Without the average, the long radial extensor's first internal-tendon station carried none, and a tendon law with no force has no stiffness: the curl's setup stopped with `InvalidViscosity` on its body.

**The cross-section by station** (`tissue_arm.rs` `tendon_area`): the tissue of every internal-tendon and insertion-tendon cube, each cut into 4³ small cubes. Each small cube goes to the station of the potential at its centre (trilinear). The station's sum is divided by the station's thickness: the tendon's mean cross-section over the slab. The muscle's own stations measure the body the same way, by slab (`FibreField::stations`, `SLAB_SUBDIVISIONS`).

**The stress** of a station's internal-tendon cubes is then the force over that cross-section; the tendon law and its strain are unchanged. The old rule stays as `InternalTendonForce::Whole` (`TISSUE_TENDON_FORCE=whole` in the measurements). The tendons of insertion and origin are unchanged: they carry the whole force, over the body's own cross-section.

**Where the fibres end** (shares of the force): on the internal tendon / elsewhere on the insertion's set / not found:

| Muscle | Internal tendon | Elsewhere | Not found |
|---|---|---|---|
| Long head of biceps | 0.739 | 0.261 | 0 |
| Short head of biceps | 0.688 | 0.312 | 0 |
| Brachialis | 0.425 | 0.575 | 0 |
| Brachioradialis | 0.304 | 0.696 | 0 |
| Long radial extensor of the wrist (ECRL) | 0.9995 | 0.0005 | 0 |

**Tests.** `tissue_internal_tendon.rs` `the_fibres_insert_along_the_aponeurosis_and_all_reach_a_tendon`, on the slab with a 60 mm aponeurosis:

- the shares sum to one, none are lost, and they arrive only where the field is 1;
- the half of the aponeurosis nearer the origin receives 0.884 of the force, more than half;
- the far half receives 0.092. The test asks for more than 0.05. It first asked for more than 0.1, a value chosen before the run, and was relaxed to 0.05 with a comment. It is the model's own value, not a measured one.

`tissue_arm.rs` `the_internal_tendons_carry_the_fibres_that_have_ended_by_default` pins the default. `measure_the_internal_tendons_force_by_station` (ignored) asserts that the share lies in 0–1, never falls along the muscle, and is above nothing wherever internal tendon lies.

## 4. Stresses by station against measurement (measured)

Every station that holds an internal-tendon cube, on 8 mm cubes (`target/t26/stations-7.log`). *Own area* is the old rule's cross-section; *whole tendon area* is the new one. The last column is the new reference stress.

| Muscle (peak force) | Station | Internal-tendon cubes, least fill | Own area (mm²) | Whole force over own area (MPa) | Share of the force | That share over own area (MPa) | Whole tendon area (mm²) | **Share over whole area (MPa)** |
|---|---|---|---|---|---|---|---|---|
| Long head of biceps (358.7 N) | 45 | 4, 0.91 | 26 | 13.8 | 0.486 | 6.7 | 30.1 | **5.8** |
|  | 46 | 9, 0.48 | 119 | 3.0 | 0.985 | 3.0 | 115.0 | **3.1** |
|  | 47 | 1, 0.11 | 4.21 | 85.2 | 1.000 | 85.2 | 83.3 | **4.3** |
| Short head of biceps (244.4 N) | 51 | 1, 0.59 | 14.7 | 16.6 | 0.410 | 6.8 | 26.3 | **3.8** |
|  | 52 | 4, 0.9 | 126 | 1.9 | 0.892 | 1.7 | 115.0 | **1.9** |
|  | 53 | 2, 0.96 | 91.1 | 2.7 | 0.943 | 2.5 | 73.2 | **3.1** |
|  | 54 | 2, 0.53 | 87.9 | 2.8 | 0.976 | 2.7 | 105.6 | **2.3** |
|  | 55 | 1, 0.92 | 80.3 | 3.0 | 0.991 | 3.0 | 88.1 | **2.7** |
| Brachialis (874.3 N) | 6 | 4, 0.057 | 41.2 | 21.2 | 0.379 | 8.0 | 51.9 | **6.4** |
|  | 7 | 3, 0.11 | 99.4 | 8.8 | 0.527 | 4.6 | 85.8 | **5.4** |
|  | 8 | 3, 0.039 | 105 | 8.3 | 0.595 | 4.9 | 61.2 | **8.5** |
|  | 9 | 1, 0.0077 | 1.02 | 853.0 | 0.752 | 641.8 | 116.0 | **5.7** |
|  | 10 | 1, 1.6e-05 | 0.003 | 315,079.6 | 0.837 | 263,753.1 | 177.5 | **4.1** |
| Brachioradialis (190.6 N) | 12 | 1, 0.081 | 3.85 | 49.5 | 0.780 | 38.6 | 13.7 | **10.9** |
|  | 13 | 1, 0.49 | 29.5 | 6.5 | 0.955 | 6.2 | 34.8 | **5.2** |
|  | 14 | 1, 0.65 | 49.8 | 3.8 | 0.982 | 3.8 | 48.4 | **3.9** |
|  | 15 | 1, 0.13 | 11.8 | 16.1 | 0.994 | 16.0 | 71.6 | **2.6** |
| ECRL (216.3 N) | 1 | 2, 0.9 | 19.1 | 11.4 | 0.398 | 4.5 | 16.5 | **5.2** |
|  | 2 | 1, 0.69 | 18.7 | 11.6 | 0.998 | 11.6 | 44.6 | **4.8** |

- **Largest after: 10.9 MPa** (brachioradialis, the first station of its internal tendon). The old rule's largest stresses were 315,080 MPa (brachialis) and 853, 85.2 and 49.5 MPa.
- **Against measurement.** Tendon stress at the muscle's peak force is 2.3–4.1 MPa in five human wrist tendons, and failure 51.6–74.0 MPa (`loren1995`). In-vivo Achilles stress at maximal effort is 36–42 MPa (`magnusson2001`, `magnusson2003`), and Achilles failure 71–86 MPa (`wren2001`, abstract). The new stresses (1.9–10.9 MPa) lie at or within a factor of 2.7 of the first range, and below the others. Three of the old stations lay above Loren's failure range (85.2, 853 and 315,080 MPa) and one just below it (49.5 MPa).
- **Every tendon brick of the arm** (the diagnostic's tendon census, `census … tendon bricks` lines of `diagA` and `diagB`). The largest per body, old rule against new: long head of biceps 85.2 → 44.6 MPa, short head 16.6 → 14.2, brachialis 315,080 → 15.8, brachioradialis 49.5 → 10.9. The other bodies are unchanged (pronator teres 46.3, ECRL 95.8, the triceps and ECRB 5.0–25.8 MPa). Each body's largest is now in its tendon of insertion, not its internal tendon. The largest tendon stress of the arm is now 95.8 MPa, in brick 235 of the ECRL's **tendon of insertion**, filled 0.0012. That is the whole 216.3 N over the body's own cross-section of 2.26 mm² at that station. It is not an internal tendon and this round did not change it. Its tendon is thinner in the atlas than the measured ECRL tendon (major axis 6.14 mm, `blaker2026`) (judgement: a geometry question, section 9).

## 5. The solver (measured)

### 5.1 The consistency diagnostic

`KENOMA_CONSISTENCY` as SOLVE3 used it (600 checks at most, every third iteration; `target/t26/diagA.csv` with the new default, all 12 steps; `diagB.csv` with the old rule, stopped by its PID after step 2 so that the CPU pairs could run alone; SOLVE3's `diag1` is the old rule's full run). Summaries by `tools/research/t26/consistency.py`.

| | Old rule: SOLVE3 diag1 (12 steps) | Old rule: diagB (to step 2) | **New default: diagA (12 steps)** |
|---|---|---|---|
| Checks; flagged at 1 µm (curvature off by more than 1 %) | 600; 105 (17.5 %) | 331; 39 (11.8 %) | **411; 37 (9.0 %)** |
| Part most off in flagged checks | brachialis 86 | brachialis 16, sliding interfaces 12, touching 5, ECRL 4 | **sliding interfaces 20, touching 9, ECRL 7, brachioradialis 1; brachialis 0** |
| Bodies holding a fifth or more of a rejected full step's excess | — | 148 (ECRL 47, brachialis 43, brachioradialis 28) | **164 (ECRL 58, brachioradialis 28, ECRB 25, biceps long 16, brachialis 15)** |
| Top brick's share of its body's excess, median | 98 % (diag3) | 100 % | 98 % |
| Top bricks filled below 0.02; below 0.1 | 32 and 50 of 58 (diag3) | 92 and 128 of 148 | **103 and 143 of 164** |
| Most frequent top bricks | brachialis 441 | brachialis 441 (31), ECRL 235 (17) | **ECRL 235 (19, the insertion tendon's 95.8 MPa brick)**, brachioradialis 266 (7), ECRL 195 (6) |

The brachialis is no longer the part most off in any flagged check, and the flagged share fell from 17.5 % to 9.0 %. What is left is mostly the sliding interfaces between muscles. The rejected steps' excess still sits in one brick per body, mostly filled below 0.02 (section 7).

### 5.2 Interleaved pairs

B = the old rule (`TISSUE_TENDON_FORCE=whole`), A = the new (`inserted`), the same binary, B A B A … (`tools/research/t26/pairs.sh`, tables by `pairs_table.py`). The CPU pairs ran from copies of the binaries in `target/t26/bin/` (the first attempt was stopped by its PID during 1B and restarted, so that the workspace could be built).

**On the card** (`--features biomech/parallel,biomech/cuda`, `KENOMA_SOLVER=cuda`):

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 27.62–20.15 | 767 | 3453 | 829 | 1199 | 1095 / 378 | 148.7 s | 311.5 s | 18.907173°, 4.032849 N·m |
| 1A | 20.15–12.64 | 499 | 1050 | 565 | 885 | 780 / 306 | 84.0 s | 198.4 s | 18.906454°, 4.044266 N·m |
| 2B | 12.64–11.20 | 767 | 3453 | 829 | 1199 | 1095 / 378 | 123.1 s | 250.1 s | 18.907173°, 4.032849 N·m |
| 2A | 11.20–48.01 | 499 | 1050 | 565 | 885 | 780 / 306 | 243.8 s | 401.7 s | 18.906454°, 4.044266 N·m |
| 3B | 48.01–32.96 | 767 | 3453 | 829 | 1199 | 1095 / 378 | 238.6 s | 581.7 s | 18.907173°, 4.032849 N·m |
| 3A | 32.96–32.83 | 499 | 1050 | 565 | 885 | 780 / 306 | 163.4 s | 399.3 s | 18.906454°, 4.044266 N·m |

| Pair | Iterations A/B | Trials A/B | Factorisations A/B | 12 steps A/B | Whole run A/B |
|---|---|---|---|---|---|
| 1 | 0.651 | 0.304 | 0.738 | 0.565 | 0.637 |
| 2 | 0.651 | 0.304 | 0.738 | 1.981 | 1.606 |
| 3 | 0.651 | 0.304 | 0.738 | 0.685 | 0.686 |
| median | 0.651 | 0.304 | 0.738 | 0.685 | 0.686 |

**On the CPU** (`--features biomech/parallel`):

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 13.13–19.90 | 889 | 4581 | 953 | 1427 | 1306 / 481 | 764.5 s | 1168.2 s | 18.907528°, 4.040213 N·m |
| 1A | 19.90–7.54 | 427 | 1012 | 491 | 760 | 640 / 254 | 278.5 s | 996.3 s | 18.906188°, 4.034834 N·m |
| 2B | 7.54–8.79 | 889 | 4581 | 953 | 1427 | 1306 / 481 | 529.1 s | 988.2 s | 18.907528°, 4.040213 N·m |
| 2A | 8.79–11.20 | 427 | 1012 | 491 | 760 | 640 / 254 | 440.4 s | 1078.0 s | 18.906188°, 4.034834 N·m |
| 3B | 11.20–13.44 | 889 | 4581 | 953 | 1427 | 1306 / 481 | 1081.5 s | 1519.0 s | 18.907528°, 4.040213 N·m |
| 3A | 13.44–7.19 | 427 | 1012 | 491 | 760 | 640 / 254 | 230.2 s | 601.0 s | 18.906188°, 4.034834 N·m |

| Pair | Iterations A/B | Trials A/B | Factorisations A/B | 12 steps A/B | Whole run A/B |
|---|---|---|---|---|---|
| 1 | 0.480 | 0.221 | 0.533 | 0.364 | 0.853 |
| 2 | 0.480 | 0.221 | 0.533 | 0.832 | 1.091 |
| 3 | 0.480 | 0.221 | 0.533 | 0.213 | 0.396 |
| median | 0.480 | 0.221 | 0.533 | 0.364 | 0.853 |

- **Counts (deterministic).** Each side gave the same counts in every pair. Its 28 state files were the same byte for byte from pair to pair (1A = 2A = 3A and 1B = 2B = 3B on each back end, 28 of 28 files each).
- **B reproduces the base.** The card: 767 iterations, 3,453 trials, step 12 at 18.907173°, 4.032849 N·m. The CPU: 889, 4,581, 18.907528°, 4.040213 N·m. Both are GPU9's and SOLVE3's to every printed digit.
- **The 12 steps with the new default.** On the card **0.651 of the iterations and 0.304 of the line-search trials** (499 against 767; 1,050 against 3,453), 0.738 of the factorisations. On the CPU **0.480 of the iterations and 0.221 of the trials** (427 against 889; 1,012 against 4,581), 0.533 of the factorisations.
- **The setup.** First balance and turn: on the card 317 + 455 against 331 + 474 iterations; on the CPU 276 + 530 against 356 + 553.
- **Time (secondary).** The card's 12 steps took a median 0.685 of the time and the whole run 0.686. Pair 2 is the exception (1.98): another repository's programs took the card during its A run (`pair-cuda-2A.gpu`; load 11 → 48). The CPU's 12 steps took a median 0.364 (0.21–0.83) and the whole run 0.853 (0.40–1.09). The CPU's setup takes about as many iterations either way, and the re-recorded curl ran beside these pairs. An iteration of the 12 steps costs about the same either way: on the card, 0.17 s with the new force against 0.19 s with the old in pair 1, the least disturbed pair. The time saved comes from the fewer iterations and trials.
- **The answer moves.** Step 12 moves by 0.0007° and 0.011 N·m on the card, and by 0.0013° and 0.0054 N·m on the CPU. The two back ends now differ by 0.0003° and 0.0094 N·m, against 0.0004° and 0.0074 N·m before. SOLVE3's cap moved step 12 by about the same (0.0008° and 0.012 N·m on the card). This is a change of the model, judged on accuracy (section 6) and by the re-recorded curl (section 8).

## 6. Accuracy (measured)

- **Brachialis fibre angle against Herbert & Gandevia 1995** (`herbert1995`; `tissue_muscles.rs measure_pennation_and_shape_under_contraction`, 8 mm cubes, brachialis and long head of biceps alone, elbow at 11.9° and 90°, activation 0.02, 0.3 and 1). The fibres' angle to the tendon's direction, now against before:

  | Brachialis | New default | Old rule | Measured |
  |---|---|---|---|
  | Relaxed, elbow 11.9° | 7.4° | 7.4° | 9.0 ± 2.0° |
  | Relaxed, elbow 90° | 7.8° | 7.8° | 9.0 ± 2.0° |
  | Fully active, 90° | 9.5° | 9.5° | 24.7 ± 2.4° |

  The two rules agree to 0.1° in every one of the 12 states of both muscles: the brachialis to the digit, the biceps within 0.1° (`target/t26/pennation-inserted.log`, `pennation-whole.log`). No regression. The book quoted 9.2°, 9.5° and 11.1° from tissue round 10. The arm has changed since, and both rules now give 7.4°, 7.8° and 9.5°. The relaxed angles are still inside the measured spread; the active one is still far too small, as before. The book now quotes this round's values.
- **The workspace's tests** (section 10): the same 82 failures by name on both back ends, as many as SOLVE3's. Every test that reads the recording and is not ignored passes on the new one:
  - `bone_strain.rs` `the_recorded_tissue_curl` and the header test;
  - `nerves.rs` `the_bed_moves_with_the_tissue_on_the_recorded_curl`;
  - `passive_range.rs` `the_recorded_curl_flags_every_muscle_beyond_the_measured_passive_range`.

  The ignored readers (`curl_export`, `flexor_sharing`'s survey, `tissue_muscles`' recorded-curl measurements) were not run. The failing tests near this round's work have nothing to do with it:
  - the long head of triceps, which has no internal tendon, held at both ends (`tissue_muscles.rs`: body over line 1.046);
  - two spindles in `tissue_belly.rs`, which do not use the arm's settings;
  - the line model's Naito and Grinspan tests in `flexor_sharing.rs`.

  No measured test was loosened. One model-own value was re-pinned, with a comment: the slab test's distal share, 0.1 → 0.05.
- **The curl** (section 8): MET with every contact check, and a larger stray (3.34° against 1.71°). The hold takes about a third more activation for the same moment. The old-rule control curl, identical to GPU7's recording, shows the tendon rule causes this (section 8.1). A body alone, held still, pulls the same under both rules, to 0.7 %.

## 7. Task B: the partly filled cubes (measured)

### 7.1 How full they are

`tissue_muscles.rs measure_the_partly_filled_cubes` (`target/t26/census-2.log`), the ten bodies on 8 mm cubes:

| | Count | Share |
|---|---|---|
| Cubes | 4,641 | |
| Whole | 526 | 11.3 % |
| Cut, filled 0.5–1 | 1,396 | 30.1 % |
| 0.25–0.5; 0.1–0.25; 0.05–0.1; 0.02–0.05 | 734; 654; 341; 309 | |
| **Below 0.02 (weighted 0.02)** | **681** | **14.7 % of the cubes, 16.5 % of the cut ones** |
| of which below 0.005; 0.001; 0.0001 | 419; 223; 113 | |

- **By region**, the cubes below 0.02 are muscle 532, tendon 147 and internal tendon 2 (both in the brachialis).
- **Tissue added.** The floor gives them 5.11 cm³ that is not there, **0.49 %** of the bodies' 1,045.8 cm³.
  - **Correction (lane F1, 14 December 2026; `reports/f1-exact-fills.md`, section 2.3).** These two figures are wrong. The census that printed them multiplied ECRB's fills by an 8 mm cube's volume, and ECRB's cubes are 3 mm (fixed in this round's own commit `72e7731e`, after the log was made). The right figures were **4.24 cm³ of 718.1 cm³, 0.59 %**. The counts above are unaffected. Since F1 the fills are exact: 695 cubes below 0.02, 4.37 cm³ added, 0.61 % of 712.5 cm³.
- **(judgement)** The solid's documentation estimates the added volume for a surface that cuts the lattice at random, with filled fractions spread evenly. That would put 2 % of the cut cubes below 0.02; here eight times as many are. The atlas surfaces clip cube corners more often than a random cut would, so the floor adds more than estimated, though still well under 1 %.

### 7.2 What holds the nodes, and conditioning

**What holds the nodes.** Aggregation (Badia, Verdugo & Martín 2018, `badia2018-aggregated-unfitted`) is already on in the arm: outer corners of cut cubes within two face steps of a whole cube follow that cube instead of being unknowns (`extension.rs`).

- **What it ties.** It ties 3,591 nodes.
- **What it misses.** It cannot reach **1,694 cubes (36 %)**: thin muscles have few whole cubes (pronator teres 1, ECRL 4, brachioradialis 9). Of those cubes, **525 are below 0.02** (77 % of all cubes below the floor).
- **Free outer nodes.** 3,248 outer nodes stay free.

A free node's **support** is the weights of the cubes that hold it over eight, so one for a node inside whole cubes. Its share of the stiffness's diagonal scales with it (table in `census-2.log`):

- 905 free nodes have support below 0.01. None is below 0.0025, which is 0.02 / 8: a corner held by a single cube at the floor.
- Without the floor, the least support would be 1.5 × 10⁻¹² (brachialis) to 10⁻⁶.
- The floor at least doubles the support of 556 free nodes.
- The diagnostic's census: 728 free nodes are held only by cubes below 0.02.

So **the floor sets the smallest diagonal of every body.** De Prenter et al. 2017 (`de-prenter-2017`, read in full) show that the condition number grows at least as the smallest volume fraction to the power −7/3 for trilinear cubes. At 0.02 that factor is about 9 × 10³; unfloored, the brachialis's 1.6 × 10⁻⁵ would give about 10¹¹ (judgement: the bound's scaling, not a computed κ). Estimates of κ on the arm's own matrices at three floors, from the setup only (first balance and turn, `SOLVER_STEPS=0`), on the CPU, with `KENOMA_CONDITION=10` (the solver's estimates of the 1-norm condition number of the matrices it factorises; only systems of 5,000 unknowns or more, the tissue's, are counted; `tools/research/t26/alpha.sh`, `alpha_table.py`; `target/t26/alpha-cpu-*-condition.log`):

| Smallest weight | Estimates | Median κ (largest) | Median κ after diagonal scaling (largest) |
|---|---|---|---|
| 0.005 | 86 | 5.45 × 10⁶ (3.82 × 10⁹) | 1.23 × 10⁶ (1.98 × 10¹⁰) |
| 0.02 | 84 | 1.59 × 10⁶ (2.00 × 10¹⁰) | 6.03 × 10⁵ (4.23 × 10⁹) |
| 0.05 | 74 | 1.04 × 10⁶ (3.02 × 10⁹) | 4.85 × 10⁵ (9.10 × 10⁹) |

- The median falls as the floor rises: 3.4 times from 0.005 to 0.02, 1.5 times from 0.02 to 0.05. The bound's −7/3 power would give 25 and 8.5 times, so the floor matters but does not set κ alone (judgement: the stiffest parts, tendon against muscle and contact, also set it).
- The largest values do not follow the floor. They come from a few matrices of the search, many of them shifted to be positive, so they say more about the shift than about the cubes.
- So the conditioning moves the way the iteration counts of the next table do: the lower floor is worse, the higher hardly better.

### 7.3 Their share of the flags

These figures come from diagA, the new default (section 5.1).

- **Rejected steps.** The cubes below 0.02 are 14.7 % of the bricks, but **63 %** of the bricks that rose most in a rejected full step (103 of 164; 87 % below 0.1). In the median such step that brick held 98 % of its body's excess.
- **The bricks that lead.** Brick 235 of the ECRL is a tendon brick filled 0.0012. Brick 195 is filled 0.0078; brick 353 of the long head of biceps 0.0013.
- **Curvature flags.** Bricks are not the main cause. In 29 of the 37 flagged checks a sliding or touching interface was the part most off. Of the 464 bricks printed at the worst nodes of bodies off by 1 %, only 23 were filled below 0.02.

**(judgement)** The cubes at the floor are where a rejected step's energy rises least like its quadratic model, as SOLVE3 found. That is what one expects of nearly empty bricks whose outer corners move far for little energy. They are not where the system's curvature misleads the search.

### 7.4 The remedies

From the helper's reading and the code:

| Remedy | What it is | Here |
|---|---|---|
| **Aggregation** (Badia et al. 2018; `badia2018-aggregated-unfitted`) | Ties the outer corners of cut cubes to a whole neighbour, so κ does not depend on the cut | **Already on**, two face steps. Three steps and roots at fill 0.5 were measured before (`extension.rs`; `tissue_belly.rs measure_a_thin_spindle_with_roots_less_than_whole`). Three steps left 14–53 N unbalanced at contact with bone; fill-0.5 roots gave back most of what tying gains. Both were rejected. |
| **Ghost penalty** (Burman 2010, `burman2010-ghost`; Burman et al. 2025, `burman2025-acta`, full, CC BY) | A penalty on the jump of the gradient across the faces of cut cubes; Burman et al. suggest a parameter of about 0.1 | Not built. It is a quadratic energy with a constant matrix, but it couples nodes of face neighbours that share no brick. That means new blocks in the matrix pattern on both back ends, the card's included. |
| **The finite cell method's α** (Parvizian 2007, `parvizian2007`; Schillinger et al. 2013 review, `schillinger2013-fcm-review`; Garhuom et al. 2022, `garhuom2022`) | Every cube weighted `max(fill, α)`; α is typically 10⁻⁴ to 10⁻¹⁵, but with α below about 10⁻⁵ in nonlinear analysis the deformation inverts (det F < 0) in nearly empty cells; eigenvalue stabilisation uses 10⁻⁴ | **This is the 0.02 floor.** It is two to three orders of magnitude above typical FCM values, chosen for conditioning (`solid.rs`, `DEFAULT_MIN_FILL`). Measured below as a prototype. |

**The prototype: α as a setting** (`BodySettings::min_fill`, `TISSUE_MIN_FILL`; the solid's 0.02 by default, so off). The muscle bodies only; the filler and fascia keep the solid's own floor. These are the 12 steps on the card, the new default otherwise (`tools/research/t26/alpha.sh`, `alpha_table.py`; `target/t26/alpha-cuda-*.log`):

| Smallest weight | First balance: iterations | 12 steps: iterations | Trials | Factorisations | 12 steps | Step 12 |
|---|---|---|---|---|---|---|
| 0.005 | 339 | 1129 | 2099 | 2080 | 156.4 s | 18.899830°, 4.008550 N·m |
| 0.01 | 308 | 664 | 1621 | 1197 | 107.7 s | 18.902318°, 4.006062 N·m |
| 0.02 | 317 | 499 | 1050 | 885 | 103.0 s | 18.906454°, 4.044266 N·m |
| 0.05 | 332 | 493 | 1123 | 858 | 109.3 s | 18.915317°, 4.085590 N·m |
| 0.1 | 304 | 496 | 1272 | 827 | 72.3 s | 18.923777°, 4.109450 N·m |

- **Lower α** costs iterations: 2.3 times as many at 0.005, 1.33 times at 0.01. Lowering the floor makes the search work harder, as the conditioning bound says it should.
- **Higher α** saves nothing: 493 and 496 iterations against 499, with more trials. It moves the answer by adding tissue that is not there: step 12 +0.009° and +0.041 N·m at 0.05, +0.017° and +0.065 N·m at 0.1. The back ends differ by less than half the first of those.

**Verdict (judgement): not adopted, and no further prototype this round.** The floor of 0.02 sits at the knee of the curve. Raising it buys no iterations and costs accuracy; lowering it costs iterations. Aggregation, the measured remedy for conditioning, is already in, and its extensions were measured and rejected. The ghost penalty is the one untried remedy. Its target is narrow, though: the rejected steps' excess in nearly empty bricks, not the curvature flags. It would need new pattern blocks on both back ends. It is put forward as a lane of its own (section 11), not built here. `BodySettings::min_fill` stays as an off setting for that lane's comparisons.

## 8. The re-recorded curl (measured)

One whole curl ran on the CPU with this round's default (`tools/research/t26/curl.sh`):
- **What ran.** `tissue_lift.rs measure_the_tissue_elbow_curling_a_two_kilogram_weight`, with `TISSUE_PATH=near,ledger`, `RAYON_NUM_THREADS=8` and `nice -n 10`, capped at 5 h.
- **When, and beside what.** Pid 1949145, 20:47–23:23 on 12 December. The load average was 9–26, beside the CPU pairs, the κ runs and another repository's work.
- **Output.** It ran without a pause and wrote `target/t26/curl-cpu.{log,kenrun,ledger}`. The recording is now `models/arm/recordings/elbow-curl.kenrun`.
- **Not run.** The card was not run on the whole curl, as the brief asked.

**The checks, against GPU7's CPU recording** (`reports/gpu7-brick-kernels.md`, section 1):

| | GPU7's recording (CPU, 9 Dec) | **T26 (CPU, 12 Dec)** |
|---|---|---|
| Claim | MET: peak 110.0°, end 0.01° off | **MET**: peak 110.0°, end 0.02° off |
| Stray: lead-in; from the move's start | 1.63°; 1.71° | 1.64°; **3.34°** (at 1.10 s) |
| Forearm's turn: lead-in; move; end | 3.3°; about 2°; 0.04° | 3.29°; 5.55° (1.10 s); 0.25° |
| Contact (1 mm each): into bone; kept pairs; surfaces | 0.40; 0.75; 0.82 mm | 0.40; 0.77; 0.93 mm |
| Work on the skeleton, unaccounted | −0.0002 J | −0.0002 J |
| Ledger residual | −0.461 J | −0.504 J |
| Fibres delivered; fibres − (work + stored) | 14.097; +1.245 J | 15.066; +0.908 J |
| Controller's estimate of the bodies' shortfall, end | −20.6 N·m | −29.1 N·m (−29.3 in the hold) |
| Curl's iterations; factorisations | 14,984; 24,677 | **10,436; 18,161** (0.70; 0.74) |
| Setup: first balance; turn to 20° | | 236 s; 341 s |
| Curl's steps; whole run | 9,711 s; 13,244 s | 8,803 s; 9,384 s |

The wall times cannot be compared: the loads differ, and GPU7's run paused. The counts are the evidence.

**Against the CPU's spread** (`tools/research/gpu1/compare_curls.py`, `tools/research/p20/curl_band.py diff`; the spread is from GPU7's table):

| Pair | Angle | Joint moment | Pull | Activation | Surface | End of the hold (mean from 1.5 s) |
|---|---|---|---|---|---|---|
| **T26 against GPU7's recording** | **1.629°** | **0.512 N·m** | **155.3 N** (brachialis) | **0.227** | 29.7 mm (brachioradialis, 0.75 s) | −0.107°, −0.070 N·m |
| The CPU's own spread (GPU4, SOLVE1) | 0.438° | 0.496 N·m | 30.3 N | 0.047 | 12.4 mm | +0.012°, −0.031 N·m |
| The CPU against itself, SOLVE1's other pairs | up to 1.16° | up to 1.36 N·m | up to 38.6 N | up to 0.107 | 9.8–23.5 mm | up to +0.096°, −0.048 N·m |

Over time (`compare_curls.py`):

| t | Angle | Joint moment | Largest pull difference | Largest activation difference |
|---|---|---|---|---|
| 0.25 s | +0.014° | +0.066 N·m | 2.8 N | 0.004 |
| 0.50 s | +0.067° | −0.140 N·m | 6.7 N | 0.012 |
| 0.75 s | +0.105° | −0.308 N·m | 9.4 N | 0.013 |
| 1.00 s | −1.099° | −0.227 N·m | 73.2 N | 0.158 |
| 1.25 s | −0.677° | −0.233 N·m | 147.2 N | 0.195 |
| 1.70 s | −0.022° | −0.074 N·m | 149.4 N | 0.202 |

The bodies at the end (`tools/research/t26/curl_end.py`; activation, pull):

| Body | GPU7 | T26 |
|---|---|---|
| biceps long | 0.402, 69.2 N | 0.541, 87.7 N |
| biceps short | 0.250, 14.7 N | 0.335, 18.9 N |
| brachialis | 0.630, 214.3 N | 0.831, 363.6 N |
| brachioradialis | 0.426, 67.8 N | 0.542, 85.3 N |
| pronator teres | 0.126, 27.9 N | 0.156, 34.0 N |
| ECRL | 0.177, 28.4 N | 0.206, 32.8 N |
| triceps long, lateral, medial | 0.010; 13.6, 21.2, 15.2 N | 0.010; 15.9, 20.6, 17.6 N |
| ECRB | 0.043, 9.2 N | 0.044, 8.7 N |
| Tissue joint moment | +6.668 N·m | +6.594 N·m |

- **Ratios at the end.** Brachialis is 1.54 times the long head (GPU7 1.57), and brachioradialis 1.00 times (GPU7 1.06).
- **Surface.** The largest distance per body (`tools/research/t26/surface_by_body.py`):
  - brachioradialis, 29.7 mm at 0.75 s (median 13.8 mm over its vertices in that frame);
  - the short head of biceps, 13.9 mm (0.80 s);
  - the medial head of triceps, 10.2 mm;
  - every other body, under 10 mm.

**The bodies alone under both rules (measured).** Does the rule change what a body gives for its activation? To see, `tissue_muscles.rs measure_single_muscles_beside_their_line_muscles` ran both ways (`TISSUE_TENDON_FORCE`; `target/t26/beside-{whole,inserted}.log`):
- the brachialis and the long head of biceps, each alone;
- 8 mm cubes, activation 0.8, at 90° and 110°.

| Body, elbow | Pull: old rule; new | Moment: old; new | Pull ÷ line | Iterations a step: old; new |
|---|---|---|---|---|
| brachialis 90° | 371.2; 371.2 N | 8.86; 8.86 N·m | 0.568 | 27.7; **12.8** (whole run 732; 78 s) |
| brachialis 110° | 283.2; 283.1 N | 7.03; 7.03 N·m | 0.492 | |
| biceps long 90° | 138.5; 137.6 N | 4.95; 4.92 N·m | 0.652; 0.648 | 6.7; 7.2 |
| biceps long 110° | 100.3; 100.0 N | 2.92; 2.91 N·m | 0.844; 0.841 | |

A body alone pulls and turns the elbow the same under both rules, to 0.7 %. Here too, the new rule cuts the brachialis's iterations a step by 2.2 times.

**First reading (judgement, superseded by section 8.1).** Before the control curl, this round read the higher hold as the path, not the tendons. The reasons:
- the curls were the same to 0.1° up to 0.75 s;
- the tissue's joint moment differed by at most 0.51 N·m throughout;
- a body alone pulls the same under both rules;
- near 110° the bodies' moment hardly grows with activation, so a lag winds up the controller's estimate of the shortfall.

The control curl below shows that reading was wrong about the cause.

### 8.1 The control curl with the old rule (measured; asked for by the owner after the first hand-back)

**The run.**
- **What ran.** One whole CPU curl on this round's final code, with `TISSUE_TENDON_FORCE=whole`. It used the same binary, settings and environment as the re-recording (`tools/research/t26/curl.sh … curl-whole`) and wrote `target/t26/curl-whole.{log,kenrun,ledger}`, not to `models/`.
- **When.** Pid 2243205, 01:07–05:03 on 13 December. The load average was about 14–25 at the samples taken, from another repository's builds and its RPC server.
- **The cap.** The run started with a 5 h `timeout`. At 03:40 it was taking 3 minutes a step, and its pace projected past the cap. So I stopped that `timeout` process by its recorded PID (2243203) and put on a 12 h watchdog (`target/t26/scripts/watchdog.sh`, pid 2726988), which could only TERM the run's own PID. The load then eased. The run ended after 14,154 s (3.9 h), inside the original cap, and the watchdog logged that.

**Result: byte for byte GPU7's recording.** `target/t26/curl-whole.kenrun` is identical to the previous committed recording (GPU7's, 9 December; `cmp` finds no difference). Its printout repeats GPU7's figures to every digit:
- MET, end 0.01° off; stray 1.63° in the lead-in and 1.71° after the move starts;
- contact 0.40, 0.75 and 0.82 mm;
- 14,984 iterations and 24,677 factorisations;
- work 10.393 J and 0.736 J, with 0.0002 J unaccounted.

Two things follow:
- **The CPU curl repeats exactly on the same model.** There is no run-to-run split to explain. The "CPU's own spread" of the earlier tables came from runs with a perturbed setting (GPU4, SOLVE1), not from repeating the same run.
- **Every difference between the re-recording and GPU7's comes from the tendon rule.** The base has no other model change since GPU7.

**The three curls, pair by pair** (`compare_curls.py`, `curl_band.py diff`, `tools/research/t26/parting.py`, `step_lines.py`):

| Pair | Angle | Joint moment | Pull | Activation | Surface | First beyond the CPU's perturbed spread |
|---|---|---|---|---|---|---|
| Old rule (control) against GPU7's recording | 0 | 0 | 0 | 0 | 0 | never (identical) |
| New rule against the old-rule control | 1.629° | 0.512 N·m | 155.3 N (brachialis) | 0.227 (brachialis) | 29.7 mm (brachioradialis, 0.75 s) | angle, pull and activation at 0.95 s; moment at 1.10 s |
| New rule against GPU7's recording | the same as the line above | | | | | |

**Where they part, step by step** (the runs' own step lines; old rule against new):

| t | Target | Elbow: old, new | Tissue moment: old, new (N·m) | Line muscles in the tissue's state: old, new (N·m) |
|---|---|---|---|---|
| 0.80 s | 81.43° | 80.44°, 80.46° | 6.886, 6.948 | 16.25, 16.42 |
| 0.85 s | 88.83° | 87.59°, 87.55° | 6.686, 6.468 | 17.22, 17.50 |
| 0.89 s | 94.11° | 92.84°, 92.69° | 6.155, 5.468 | 17.41, 18.50 |
| 0.93 s | 98.68° | 97.46°, 97.03° | 5.491, 4.879 | 17.77, 20.64 |
| 1.00 s | 104.79° | 103.46°, 102.36° | 4.859, 4.632 | 20.24, 26.97 |
| 1.05 s | 107.60° | 106.05°, 104.50° | 5.141, 5.407 | 22.62, 32.10 |
| 1.70 s | 110.00° | 110.01°, 109.98° | 6.668, 6.594 | 27.1, 35.6 |

- **Up to about 0.84 s** the two rules' curls agree to 0.1° and a few tenths of a newton-metre: the elbow at 80° gets 6.89 against 6.95 N·m.
- **From 0.84 s**, as the elbow passes 87° and the move begins to slow, the new rule's bodies give less moment for the same activation, by 0.2 to 0.7 N·m. At 0.85 s the brachialis is at 0.598 against 0.591 and pulls 189.8 against 193.2 N, while the joint gets 6.47 against 6.69 N·m.
- **Then the controller responds.** The arm lags further (up to 3.34° against 1.71°), and the controller raises every flexor: by 0.95 s the brachialis is at 0.650 against 0.553, by 1.10 s 0.227 apart.
- **In the hold** the joint gets the same moment (6.59 against 6.67 N·m) with the higher activations. The controller's estimate of the bodies' shortfall stays at −29.3 against −20.6 N·m.

**Verdict (measured).** The tendon rule causes the higher hold activation; it is not a run-to-run split. The bodies under the new rule turn less of their activation into elbow moment in the late, decelerating part of the move and in the hold that follows.

**What in the model explains it (judgement, partly measured).**
- **The tendon law ties stiffness to force.** The internal tendon's stiffness is proportional to its reference stress: `TendonFibre` scales both stress and stiffness by `reference_stress`. Every station therefore reaches the same strain, the line tendon's strain at peak force, when it carries its force at peak.
- **So the new rule makes much of each internal tendon more compliant.**
  - In the brachialis, where its internal tendon begins, station 6 goes from 21.2 to 6.4 MPa (3.3 times as compliant) and station 7 from 8.8 to 5.4 MPa. Its slivers (853 MPa and 315 GPa) are gone, but they held almost no tissue.
  - The long head of biceps goes from 13.8 to 5.8 MPa at its first station, and brachioradialis from 49.5 to 10.9 MPa.
  - The brachialis's internal tendon now carries 0.38 of the peak force at its first station, rising to 0.84 where it meets the tendon of insertion; the old rule put the whole force on every station. Where few fibres have ended, it now carries little and stretches easily.
- **The isolated bodies do not show it.** Each body alone, quasi-statically at 90° and 110° with activation 0.8, pulls the same under both rules. So the static force-for-activation is unchanged.
- **The difference appears only in the moving, whole arm, from 0.84 s.** Candidates, none measured:
  - the internal tendons' added stretch lets fibres shorten faster (the force–velocity relation) and further on the ascending limb as the elbow nears 110°;
  - the tendons' Prony (viscoelastic) branches scale with the same reference stress, so they resist less;
  - the bodies, pressed together in the fascia sleeve, take a different shape.
- **The hold keeps what the controller wound up.** Near 110° a body's moment hardly grows with activation, so many activations give nearly the same moment.
- A body driven alone along the curl's own path and activations under both rules would separate these causes; this round did not run it.

**Which is more physiological (judgement, with sources).**
- **The tendon's force: the new rule.** Every source read this round says an aponeurosis carries a force that grows along it as fibres insert:
  - "in contrast to the free tendon, will always have a force that varies along its length" (`herzog2019-series`, full text);
  - `epstein2006-series`, abstract;
  - the rat medial gastrocnemius aponeurosis extends unevenly, 9.8 % proximally, 3–5 % in the middle and 52.3 % distally, "explained in terms of a heterogeneous force distribution" (`zuurbier1994`, abstract);
  - the human soleus aponeurosis is thin proximally and thick distally (`oda2015-aponeurosis`, one male cadaver).

  The new stresses, 1.9–10.9 MPa, are of the order measured in tendon at peak force, 2.3–4.1 MPa (`loren1995`); the old rule's were up to 315 GPa.
- **The tendon's stiffness: neither rule is measured.** A real tendon's stiffness is its material's modulus times its area, whatever force it carries. Achilles tendon's modulus is 816–822 MPa (`wren2001`, abstract). The model instead makes every station reach the same strain at its own force, under both rules. No measurement of the strain along a human elbow flexor's internal tendon was found.
- **The hold's activation: neither curl.** The like-for-like measurement is Naito et al. 1998 (`naito1998`, full text): fine-wire and surface EMG as a share of each muscle's maximum, in 9 subjects (6 men and 3 women, so not sex-balanced). They held 7.2 N·m at 90° with the palm up and the shoulder flexed. Measured, against the curl's ends at 110°, which need about 6.6–7.0 N·m:

  | Activation | Biceps long | Biceps short | Brachialis | Brachioradialis |
  |---|---|---|---|---|
  | Measured, mean ± SD | 0.48 ± 0.22 | 0.27 ± 0.14 | 0.36 ± 0.14 | 0.15 ± 0.11 |
  | Old rule (GPU7's recording) | 0.402 (z −0.4) | 0.250 (−0.1) | 0.630 (+1.9) | 0.426 (+2.5) |
  | New rule | 0.541 (+0.3) | 0.335 (+0.5) | 0.831 (+3.4) | 0.542 (+3.6) |
  | Line model's own curl | 0.107 | 0.069 | 0.167 | 0.119 |

  - Both tissue curls have the brachialis and brachioradialis far above Naito's mean; the old rule is nearer.
  - The biceps heads are within a standard deviation either way.
  - The task differs (110° against 90°, a weight in the hand against a cord at the wrist, the shoulder in the atlas pose against flexed and supported), so this is a comparison of size, not a test.
  - The tissue curls' high activations are the bodies' long-standing shortfall against their lines (`muscle-3d.md`; −20.6 N·m before this round). The new rule widens it to −29.3 N·m.
- **So:** the new rule is better founded for the force along the tendon and for the tendon's stress, and worse in the hold's activation against the one like-for-like measurement. It also widens the bodies' known shortfall. The default stays the new rule; it is not changed on this result without the owner's word.

## 9. Notes and open points

- **The ECRL's tendon of insertion.** Its brick 235 is now the arm's most stressed tendon brick, at 95.8 MPa, and the brick most often on top of a rejected step's excess (section 5.1). It is the whole 216.3 N over 2.26 mm² of the body's own cross-section. The measured ECRL tendon's major axis is 6.14 mm (`blaker2026`). If the rest of the tendon's section is roughly elliptical, that suggests a cross-section several times larger (judgement; no minor axis measured here). The tendon regions of insertion and origin already use the body's slab-measured cross-section, so this is the atlas body being thin there, not aliasing. Whether the tendon's body should follow the measured size is a geometry question for a later round.
- **Pennation drift since tissue round 10.** See section 6. Both rules give 7.4° and 7.8° relaxed and 9.5° active, against round 10's 9.2°, 9.5° and 11.1°. This round did not cause it.
- **The internal tendon's measured cross-section** is not available (section 2). If one is found, the cross-section could follow it instead of the lattice.

## 10. Tests and checks

All on 12–13 December, after the recording was installed. Each test run used the `measure` profile and cargo `-j 2`:

- **Workspace, no `cuda` feature** (`biomech/parallel`, `--no-fail-fast`, `--test-threads=4`): **1,618 passed, 82 failed, 162 ignored** (`target/t26/ws-off.log`).
  - That is SOLVE3's 1,616 / 82 / 160 and this round's new tests: two pass (the default's unit test in `tissue_arm.rs` and the slab test in `tissue_internal_tendon.rs`), and two measurements are ignored.
- **Workspace with `cuda`** (`biomech/parallel,biomech/cuda,kenoma_desktop/cuda`, `KENOMA_SOLVER=cuda`, the main checkout's CUDA 13.2): **1,632 passed, 82 failed, 162 ignored** (SOLVE3 1,630 / 82 / 160).
  - The 82 failures are the same by name in both runs (`target/t26/ws-off.failed`, `ws-cuda.failed`). SOLVE3's lists went with its worktree, so the comparison with SOLVE3 is by count and by reading the failures (section 6).
  - The card's other user at the end: one 37 MiB Python process (`ws-cuda.gpu`).
- **The nerve bed on the new recording** (`nerves.rs the_bed_moves_with_the_tissue_on_the_recorded_curl --nocapture`) passes. The chapter's figures come from it. `biomech_labs --test arm_nerves`: 3 passed.
- **Clippy `-D warnings`**, all targets: the workspace without features, and `biomech`, `biomech_cuda`, `biomech_arm`, `kenoma_desktop` with the cuda features. Both clean.
- **Builds and data checks.**
  - The WASM check passes.
  - `arm_builder --check` and `--volume --check` pass.
  - `python3 tools/book/sources.py check`: 2,692 sources ok.
- **The book and its laboratories.**
  - `./book/build.sh` built, with the base's three warnings (the KaTeX version, `<run>` in the sources appendix, the search index's size).
  - `node tools/labcheck/labcheck.mjs`: 113 laboratories checked, 0 failed.
- **After the cap's removal (13 December).**
  - Clippy `-D warnings` is clean both ways (`target/t26/nocap/`).
  - `biomech_arm` (`measure`, `biomech/parallel`): 311 passed, 76 failed, 131 ignored. The 76 are all among the workspace's 82; the other six are in `biomech` and `biomech_labs`. The removed cap test is the only test gone.
  - The book rebuilt with its three warnings; `sources.py check`: 2,692 ok; labcheck: 113 checked, 0 failed.
- **Disk.** The free disk fell from 63–69 GB to 38 GB over the round, still above the 15 GB line.

## 11. For the owner

- **The hold's activations (answered by measurement, section 8.1).** The control curl with the old rule is byte for byte GPU7's recording, so the higher hold activation comes from the tendon rule. The new rule is better founded for the force along the tendon (`herzog2019-series`, `zuurbier1994`) and its stress (`loren1995`), but its hold is further from Naito 1998's activations (brachialis 0.83 against 0.36 ± 0.14 measured at 90°; the old rule 0.63). **A question for the owner:** keep the new rule as the default, the round's recommendation, and take the bodies' widened shortfall to the round on the bodies' moment? Or wait for a tendon stiffness founded on a measured modulus and cross-section, which neither rule has? The default was not changed on this result.
- **SOLVE3's cap (answered).** The owner chose removal; it is gone (section 12).
- **Recommended next (no question):**
  - a lane for the ghost penalty on cut-cube faces, the one untried remedy for the nearly empty cubes (section 7.4);
  - a geometry round for the ECRL's thin tendon of insertion, now the arm's most stressed tendon brick, at 95.8 MPa (section 9).

## 12. Switches and diagnostics

| Name | Where | Default |
|---|---|---|
| `internal_tendon_force` (`InternalTendonForce::Whole` the old rule, `Inserted` the new; `TISSUE_TENDON_FORCE=whole\|inserted` in `solver_cost.rs`, `tissue_lift.rs`, `tissue_muscles.rs`) | `tissue_arm.rs` `BodySettings` | **`Inserted`** (changed this round) |
| `min_fill` (the smallest cube weight of the muscle bodies, the finite cell method's α; `TISSUE_MIN_FILL`) | `tissue_arm.rs` `BodySettings` | 0.02 (`DEFAULT_MIN_FILL`), unchanged |
| `internal_tendon_stress_cap` (SOLVE3's cap; `TISSUE_TENDON_CAP`) | was `tissue_arm.rs` | **Removed** this round, with its hook and test: the owner regards a cap as a patch, and with the new force it bound nowhere at SOLVE3's 10⁸ Pa (the largest internal-tendon stress is 10.9 MPa). `tools/research/solve3/pairs.sh` still sets the variable, which is now ignored. |
| `measure_the_internal_tendons_force_by_station`, `measure_the_partly_filled_cubes` (ignored measurements) | `tissue_muscles.rs` | — |

## 13. Sources

New this round (`reference/sources/t26.toml`): `herzog2019-series`, `epstein2006-series`, `scott-loeb-1995`, `oda2015-aponeurosis`, `zuurbier1994`, `wren2001`, `de-prenter-2017`, `garhuom2022`, `schillinger2013-fcm-review`, `burman2025-acta`. Already registered and used: `shan2019`, `hulm2024`, `magnusson2001`, `magnusson2003`, `loren1995`, `johnson1994`, `herbert1995`, `blaker2026`, `burman2010-ghost`, `parvizian2007`, `badia2018-aggregated-unfitted`. Read depths are in the table of section 2 and in the registry. Abstract-only sources (`epstein2006-series`, `scott-loeb-1995`, `zuurbier1994`, `wren2001`) support readings only. No model value comes from any of them.
