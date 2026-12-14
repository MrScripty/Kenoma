# T27: the tendon tissue's own stiffness, from measurement

Tissue round T27 ran on 13 December 2026, on branch `worktree-agent-aa96080941c48a3af` from `feature/accurate-arm-baseline` at `2cbc6684` (T26 merged).

**The goal.** Until this round the tissue arm's tendon cubes (internal tendons, aponeuroses and the tendon regions at each body's ends) took their law from the force they carry. `TendonFibre` (`crates/biomech/src/tissue/fibre.rs`) is De Groote's exponential scaled by a **reference stress**, the station's force over its cross-section, and it reaches the line tendon's strain at that stress whatever the stress is. So a station's stiffness rose and fell with the force it carries and its area. Under T26's `InternalTendonForce::Inserted`, stations where few fibres have ended became 3–4.5 times more compliant, and the curl's hold took brachialis activation 0.83 against 0.63 before; Naito et al. 1998 measured 0.36 ± 0.14 (`naito1998`). The owner rejects floors and caps, so the brief asked for a derivation: a law from measured tendon and aponeurosis tissue whose stiffness does not depend on force or area, on both back ends, measured by samples rather than whole curls, and made the default only if better founded with no measured regression.

**Labels.** *Measured* numbers come from this round's runs; their logs and state files are in the worktree's `target/t27/` (not committed); the scripts are in `tools/research/t27/`. *Derived* numbers are computed from measured ones by a stated rule. **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Every run used `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile and cargo `-j 2`, and each was capped by `timeout`. The machine was shared with another repository's builds and GPU programs; each run's load and the card's other users are in its `.load` and `.gpu` files.

## Summary

- **The research** (section 1).
  - No human elbow flexor tendon has been tested in vitro, and no fresh human aponeurosis.
  - The like-for-like tissue is five fresh human wrist tendons tested at their own muscles' peak force (`loren1995`): linear modulus 541–1021 MPa, and peak force lies in the toe.
  - The in vivo distal biceps's modulus is 811 MPa in men and 935 MPa in women (`smart2022-thesis`).
  - No sex difference in modulus has been found.
  - 13 sources registered; 175 data rows with n, sex, age and method.
- **The law** (section 2). `ToeLinearTendon`: an exponential toe, then a straight line of slope E.
  - E is 785.6 MPa, measured. The toe ends at 2.617 % strain with shape 4.511, derived: it passes through each tendon's measured stress, strain and slope at peak force.
  - No force and no area enter it, so every tendon cube has the tissue's stiffness.
  - It runs on both back ends; the card's form matches the CPU's to 3 × 10⁻¹⁶, Prony branches included.
  - The switch is `BodySettings::tendon_law` / `TISSUE_TENDON_LAW=force|measured|measured-internal`; `measured` is the default since the owner's decision; `force`, the law before, switches back.
  - T26's force by station is kept for the stress against `loren1995` and for the old law.
- **Accuracy without a whole curl** (section 3, measured).
  - **Held still at 90°**, every law gives Naito's 7.2 N·m at a brachialis activation of 0.39–0.40, against the measured 0.36 ± 0.14 (`naito1998`). The curls' high hold activations (0.63 and 0.83) are not the bodies' static strength.
  - **In the stretch where T26's curls part**, the measured law moves the bodies' moment by −2.8 % at 88° and +3.8 % at 103°.
- **Cost** (section 4, measured, counts).
  - The 12 steps take 1.05 of the iterations and 0.96–0.98 of the factorisations on both back ends. The turn to 20° takes 0.65–0.69, and the large moves 0.76–0.88.
  - The consistency diagnostic flags 28 of 363 checks (9.0 % → 7.7 %), and ECRL's brick 235 is no longer singled out.
- **Tests** (section 5). No measured test regresses like for like: ECRB's lever (Ettema), the triceps's lever (Murray), the brachialis's fibre angles (Herbert). Bodies alone change by 2–18 % against their lines; the long head of biceps comes nearer its line.
- **The default, on the owner's decision** (section 6). It is better founded and regresses nothing measured.
- **The curl, re-recorded on the CPU** (section 9, measured). MET, 0.03° off at the end. It strays at most 1.53° from its path once the move has begun (T26's 3.34°), takes 8,401 iterations (T26's 10,436; 0.80), and holds 110° with brachialis at 0.592 (T26's 0.831; GPU7's 0.630). Against GPU7's recording it lies within the CPU's spread in angle, moment and activation. The hold's brachialis is still 1.7 standard deviations above Naito's 0.36 ± 0.14, where the 90° static hold gives 0.396.
- **Checks** (section 8). The workspace's tests fail as before: 82 failures, the same by name on both back ends, with every new test passing. Clippy is clean, the builders' checks pass, and the book and its laboratories build.

## 1. What the research says

Read by the round's one research helper and by me; 13 new sources in `reference/sources/t27.toml`, 175 rows with each source's n, sex, age, method and locator in `reference/measurements/d_t27_tendon_stress_strain.csv`, cohorts in `reference/measurements/subjects/t27.toml`. Abstract-only sources are marked.

| Quantity | Value | Source (read) | n, sex, preparation |
|---|---|---|---|
| Linear-region tangent modulus, five wrist tendons (ECRB, ECRL, ECU, FCR, FCU) | 905, 604, 1021, 858, 541 MPa; mean 785.6 (SD 204.8) | `loren1995` (full) | 5 arms, sex and age not reported; fresh-frozen, 37 °C, optical strain over 10 mm |
| Stress and strain at the muscle's peak force P0, same tendons | 2.30–4.06 MPa at 1.78–3.68 %; tangent there 438–726 MPa; "all of P0 lies in the toe" | `loren1995` (full) | as above |
| Finger flexor tendons, the same protocol | toe at P0, modulus of the same order | `ward2006` (full) | fresh-frozen, sex not reported |
| Distal biceps tendon in vivo, incremental modulus 25–75 % MVC | 811 MPa (men), 935 MPa (women) | `smart2022-thesis` (full; read from a figure) | 14 men, 14 women, 23–25 y; ultrasound, elbow 110° |
| Distal biceps in vivo, strain at 25 % and 75 % MVC | 7.6 % and 11.0–12.2 % at 15–55 MPa | `smart2022-thesis`, `smart2017-thesis`, `lizu2015-thesis`, `arefin2015-thesis` (full) | men and women; no correction for joint rotation |
| Distal biceps in vivo, women by cycle phase | 405–686 MPa (20–100 % MVC) | `calkins2026` (full) | 8 women |
| Long head of biceps tendon, tangent 3–6 % | 421 MPa | `mcgough1996` (abstract) | 7, sex not reported |
| Upper-limb tendons in vitro | 1162–1673 MPa | `carlson1993` (abstract) | 42 tendons, sex not reported |
| Patellar tendon whole, in vivo | 2.0 ± 0.5 GPa; toe ends at 3.3 ± 1.9 % | `svensson2012` (abstract) | 5 |
| Patellar tendon, toe-to-linear transition | 3.8 ± 0.8 MPa at 7 % (crosshead strain, an overestimate); men 4.1, women 2.9 MPa | `herbert2016` (full) | 8 donors, 6 men and 2 women |
| Hamstring tendons, tangent 3–6 % | 447–626 MPa | `abramowitch2010` (full) | 10 knees, sex not given |
| Achilles tendon | 816–822 MPa | `wren2001` (abstract) | |
| Triceps surae aponeuroses, longitudinal | 164–323 MPa; linear from 3–5 % | `shan2019` (full) | 13 embalmed donors (6 men, 7 women), about 82 y; no sex difference |
| Achilles tendon and aponeurosis in vivo | maximal strain 5.1 ± 1.1 % and 5.9 ± 1.6 %, not different | `muramatsu2001` (abstract) | 7 men |
| Embalming | stiffens tendon several times | `hohmann2019` (abstract) | long head of biceps, 36 |

What follows from it:

- **No human elbow flexor tendon has been tested in vitro**, and no fresh human aponeurosis. The nearest like-for-like tissue is Loren & Lieber's five wrist tendons: upper-limb, fresh, optically strained, with stress and strain at their own muscles' peak force.
- **Measured moduli agree in size.** In vitro wrist tendons 541–1021 MPa; the in vivo distal biceps's incremental modulus 811–935 MPa (an upper bound: the tendon force is taken as the whole flexion moment over the biceps's arm); Achilles 816–822 MPa.
- **The toe.** At P0 a wrist tendon is still in its toe (`loren1995`). Toe ends measured elsewhere lie near 3 % (`svensson2012`, `shan2019`); the toe's end stress, 3.8 ± 0.8 MPa (`herbert2016`).
- **The in vivo strains are larger.** The distal biceps strains 7.6 % at 25 % MVC (`smart2022-thesis`) where the wrist-tendon law gives about 4 % at the same stress. The in vivo studies do not correct for the joint's movement, which made up 45 % of the patellar tendon's measured displacement until corrected for (`hansen2006`, abstract), and they measure the muscle-tendon junction's displacement, which includes the aponeurosis. **(judgement)** The in vitro law is the better founded for the tissue itself; the gap is recorded, not fitted.
- **Sex.** No source found a sex difference in modulus (`lizu2015-thesis` p = 0.64; `smart2022-thesis`; `shan2019`). Loren & Lieber do not report their donors' sex, so the sexes cannot be weighted; the default is their unweighted mean.
- **Aponeurosis.** The only human aponeurosis moduli (`shan2019`) are from embalmed tissue of donors about 82 years old, and embalming stiffens tendon (`hohmann2019`). In vivo the aponeurosis strains as its tendon does (`muramatsu2001`), though `magnusson2003` (abstract) found 1.4 %. **(judgement)** One law serves tendon and aponeurosis.

## 2. The law

`biomech::tissue::fibre::ToeLinearTendon`: the tendon's first Piola stress along its fibres against its strain ε, with modulus E, toe end ε_t and toe shape k:

- σ = 0 for ε ≤ 0 (a tendon does not push);
- σ = A (e^{kε/ε_t} − 1) in the toe, 0 < ε ≤ ε_t, with A = E ε_t e^{−k} / k;
- σ = σ_t + E (ε − ε_t) beyond, with σ_t = E ε_t (1 − e^{−k}) / k.

The toe's slope E e^{k(ε/ε_t − 1)} meets E at ε_t, so stress and slope are continuous; the stored energy is the exact integral. The strain is ε = λρ − 1, where λ is the brick's stretch along its fibres and ρ the line tendon's normalised length at the built pose, as the old law used it. It has no force and no area in it: **its stiffness is the tissue's**.

**The values** (`models/arm/tissue-spec.toml`, `register/tissue.toml`; `tools/research/t27/fit_toe.py`, which reads the rows of `d_t27_tendon_stress_strain.csv`):

- `tendon_modulus` 785.6 MPa: measured, the mean of `loren1995`'s five linear moduli.
- `tendon_toe_strain` 2.617 % and `tendon_toe_shape` 4.511: derived. For each tendon, ε_t and k are the two numbers that put the law through its measured stress and strain at P0 with its measured tangent modulus there; the defaults are the five tendons' means. The fitted laws give the strains at 25 % and 50 % of P0 read from the source's Fig. 1 within 0.34 % strain.

The mean law, against the old one (derived; the old law at three of T26's stations):

| Stress | New law: strain, slope | Old, brachialis station 6 (6.4 MPa at 4.9 %) | Old, 1.9 MPa at 4.9 % | Old, brachioradialis (10.9 MPa at 4 %) |
|---|---|---|---|---|
| 0.5 MPa | 1.39 %, 95 MPa | 0.90 %, 65 MPa | 2.30 %, 32 MPa | 0.46 %, 120 MPa |
| 1 MPa | 1.77 %, 181 MPa | 1.58 %, 83 MPa | 3.53 %, 50 MPa | 0.84 %, 142 MPa |
| 2 MPa | 2.15 %, 353 MPa | 2.57 %, 120 MPa | 5.02 %, 87 MPa | 1.45 %, 187 MPa |
| 3.26 MPa (Loren's mean at P0) | 2.43 %, 571 MPa | 3.46 %, 166 MPa | 6.18 %, 133 MPa | 2.04 %, 244 MPa |
| 6.4 MPa | 2.86 %, 786 MPa | 4.90 %, 281 MPa | 7.88 %, 248 MPa | 3.06 %, 384 MPa |
| 10 MPa | 3.32 %, 786 MPa | 5.95 %, 412 MPa | 9.05 %, 380 MPa | 3.84 %, 546 MPa |

Under the old law the same stress stretched one station 1.6 % and another 5.0 %, because each station's stiffness was its own force over its own area. Under the new law every tendon brick strains alike at the same stress.

**Where force is still used.** T26's per-station force (`InternalTendonForce::Inserted`) is kept:

- by the old law, which remains selectable;
- to report each station's stress against `loren1995`'s 2.3–4.1 MPa at peak force (`measure_the_internal_tendons_force_by_station`) and in the node census.

With the measured law it sets no stiffness.

**The external tendons.** The tendon regions at each body's ends used the same `TendonFibre` with the line's strain scaled to the region's length (`ε_body = ε_line L_s ρ / L_t`, shared series compliance). The same switch gives them the measured law (`measured`); `measured-internal` gives it to the internal tendons only.

**The Prony branches.** The tendons' viscoelastic branches (`tendon=prony`, a default) are `Scaled` copies of the brick's own law, so they follow the new law with no change; Kelvin–Voigt damping of tendon depends only on its shear modulus.

**The code.**

- `ToeLinearTendon` (`fibre.rs`) with `stress_at_strain` and `energy_at_strain`; its device law `DeviceFibreLaw::ToeLinearTendon([E, ε_t, k, ρ])` (`material.rs`).
- The card: kind 3, `FIBRE_TOE_LINEAR`, in `fibre.cu`'s `fibre_laws` and `prony_fibre_laws`, in the Rust's order of operations (`expm1`, the same products).
- `TissueConstants` gains the three constants (optional, checked positive); `arm_builder` reads them from the spec; `tissue.json` and `tissue-volume.json` gain only them.
- `BodySettings::tendon_law: TendonTissueLaw` — `Measured` (the default since the owner's decision, section 6), `Force` (the law before T27), `MeasuredInternal`; the tests read `TISSUE_TENDON_LAW=force|measured|measured-internal`. With a measured law and no constants the build stops with `NoTendonTissue`.
- `solver_cost.rs`'s move sample gains `SOLVER_SAMPLE_RECORDING` (another recording's activations) and `SOLVER_SAMPLE_SCALES` (the same angle again at scaled activations), and prints the bodies' moment and pulls at each.

**Tests.**

- `fibre.rs`: the toe meets the linear region with the same stress and slope; energy, stress and stiffness agree by central differences on both sides of slack and of ε_t; the stiffness does not depend on any force (pass).
- `tissue_arm.rs`: the law built from the spec carries `loren1995`'s mean stress at its mean strain within 10 %, its slope there within the five tendons' range, and its modulus within theirs (pass).
- `tissue_muscles.rs` `the_measured_tendon_law_gives_every_tendon_cube_the_tissues_own_stiffness`: under each setting, every tendon cube of the brachialis has the law it should, and under `measured` every tendon cube has the same modulus (pass).
- `tissue_cuda_bricks.rs` `the_gpu_evaluates_the_toe_linear_tendon_law_as_the_cpu_does`: energy, forces and stiffness on the card against the CPU, in the toe and the linear region, held still, over a step and under Prony (Green): relative differences 0 to 2.8 × 10⁻¹⁶ (pass; all 7 tests in the file pass).

## 3. Accuracy without a whole curl (measured)

Every sample is `solver_cost.rs`'s move sample on the card (`KENOMA_SOLVER=cuda`, `TISSUE_PATH=near`, 8 mm cubes): the setup's first balance, then the elbow brought from 12° to the angle one degree a solve, 5 ms each, with the bodies' activations going to the committed curl's at the time given (`tools/research/t27/samples.sh`, tables by `samples_table.py`). Four settings, the same binary:

- **old**: the law by force with T26's old force (`TISSUE_TENDON_FORCE=whole`), the rule of GPU7's recording;
- **force**: the law by force with the inserted force, **the default when these samples ran**, the rule of T26's recording;
- **measured**: the tissue's law in every tendon cube (`TISSUE_TENDON_LAW=measured`);
- **measured-internal**: the tissue's law in the internal tendons only.

### 3.1 The stretch where T26's curls part

At the end of the move, with the curl's activations at 0.85 s (brachialis 0.598) and at 1.00 s (0.720):

| Setting | 88° (0.85 s): bodies' moment | Brachialis, ECRL, biceps long pull | 103° (1.00 s): bodies' moment | Brachialis, ECRL, biceps long pull | Iterations to 88°; to 103° |
|---|---|---|---|---|---|
| old | 5.928 N·m | 171.5, 23.8, 55.6 N | 4.400 N·m | 175.6, 26.1, 60.0 N | 7,759; 9,607 |
| force (default then) | 5.890 | 172.7, 23.9, 56.6 | 4.656 | 169.2, 26.2, 59.5 | 5,719; 6,898 |
| **measured** | **5.723** (−2.8 %) | 161.4, 17.4, 59.0 | **4.835** (+3.8 %) | 158.7, 19.2, 65.1 | **4,358; 6,000** |
| measured-internal | 5.774 (−2.0 %) | 168.2, 23.7, 56.1 | 4.930 (+5.9 %) | 168.0, 26.1, 60.9 | 5,509; 7,379 |

- In the curls, the old and new rules part by 0.22 N·m at 0.85 s and 0.23 N·m at 1.00 s (T26 section 8.1). In these samples they part by 0.04 and 0.26 N·m, so the samples see part of it.
- The measured law moves the bodies' moment by −2.8 % at 88° and +3.8 % at 103° against the default then: as large as the old rule's difference, in opposite directions at the two angles. **(judgement)** It neither closes nor widens the curls' gap consistently.
- Under the measured law the brachialis pulls 6–7 % less, the long head of biceps 4–9 % more, and ECRL about 27 % less, for the same activations. The stiffer external tendons leave more of each muscle's length change to its fibres, which moves each along its force–length curve.
- The searches take 0.76 and 0.87 of the iterations under the default then (force).

### 3.2 A held 90° pose, like Naito 1998's

Naito et al. held 7.2 N·m at 90°, palm up (`naito1998`; 9 subjects, 6 men and 3 women). The sample brings the elbow to 90° with the curl's activations at 0.85 s, then balances again with every activation scaled by 0.6, 0.8, 1.15, 1.3 and 1.45 in turn. The activation 7.2 N·m needs is read by linear interpolation.

**First tries, which failed or misled (measured).**

- **The hold's own activations failed.** With the curl's activations at 1.7 s (brachialis 0.831) applied from 12°, the old rule's move stopped: `NotConverged` on every body after 400 iterations, residual 6.8 × 10³² (`hold90-old`). That rule was not tried further.
- **Unsettled balances misled.** Each balance at the angle is one 5 ms solve, so the moment still holds the move's shortening and the tissue's viscous branches. In `hold90b-old` the moment at scale 0.6 (7.14 N·m) came out above that at 1.0 (5.63 N·m).

**Settled.** `SOLVER_SAMPLE_SETTLE=8:0.05` holds each balance still for 8 more solves of 50 ms. The moment then changes by at most 0.06 N·m in the last solve, and is monotonic in activation. Settling raises the moment at the curl's 0.85 s activations from 5.63 to 10.91 N·m.

| Setting | Moment at scale 0.6, 0.8, 1.0 (N·m) | Scale for 7.2 N·m | Brachialis activation then | Brachialis, biceps long, ECRL pull at 1.0 | Iterations, whole run |
|---|---|---|---|---|---|
| old | 6.648, 8.906, 10.891 | 0.649 | **0.388** | 265.1, 92.0, 26.8 N | 11,395 |
| force (default then) | 6.686, 8.896, 10.909 | 0.647 | **0.387** | 265.7, 91.7, 26.9 N | 8,203 |
| **measured** | 6.492, 8.788, 10.824 | 0.662 | **0.396** | 248.8, 105.4, 20.2 N | **7,244** |
| measured-internal | 6.661, 8.898, 10.932 | 0.648 | **0.388** | 266.2, 92.9, 26.8 N | 7,665 |

At the scale that gives 7.2 N·m under the measured law (0.662), the four flexors' activations are biceps long 0.248, short 0.171, brachialis 0.396 and brachioradialis 0.217. Naito measured 0.48 ± 0.22, 0.27 ± 0.14, 0.36 ± 0.14 and 0.15 ± 0.11. **The brachialis is within a standard deviation under every setting.** Brachioradialis is within one, the short head within one, and the long head about one below.

**What this says (judgement).**

- **Held still at 90°, the bodies give Naito's moment at about Naito's brachialis activation, whichever tendon law they have.** The settings differ by 0.009 in activation and by 3 % in moment.
- **So the curls' high hold activations are not the bodies' static strength.** The hold activations are 0.63 (old rule) and 0.83 (new), at 110°. They come from the moving arm and the controller, as T26 section 8.1 found when the curls parted.
- **The tendon law hardly changes the static hold.** Under the measured law the brachialis carries 6 % less and the long head of biceps 15 % more, which moves the share towards Naito's long head (0.48), but slightly.
- **Two limits.** The 90° sample is not the curl's 110° hold. The pose is the atlas's (shoulder by the side), not Naito's (shoulder flexed, supported).

## 4. What it costs (measured)

B = the default then (`TISSUE_TENDON_LAW=force`), A = the measured law, the same binary, B A B A B A: the curl's setup and 12 steps (`tools/research/t27/pairs.sh`, tables by `pairs_table.py`). Within each side every count, and the state file after step 12 (`SOLVER_DUMP`), repeat exactly. B's counts are T26's new default to the digit (499 on the card, 427 on the CPU).

**On the card** (`--features biomech/parallel,biomech/cuda`, `KENOMA_SOLVER=cuda`; another repository's Python program on the card in every run):

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 64.18–18.11 | 499 | 1050 | 565 | 885 | 780 / 306 | 97.3 s | 511.9 s | 18.906454°, 4.044266 N·m |
| 1A | 18.11–10.64 | 525 | 1264 | 585 | 845 | 727 / 241 | 82.9 s | 172.7 s | 18.922278°, 4.106795 N·m |
| 2B | 10.64–8.17 | 499 | 1050 | 565 | 885 | 780 / 306 | 77.6 s | 176.7 s | as 1B |
| 2A | 8.17–9.92 | 525 | 1264 | 585 | 845 | 727 / 241 | 79.9 s | 162.5 s | as 1A |
| 3B | 9.92–6.47 | 499 | 1050 | 565 | 885 | 780 / 306 | 72.9 s | 173.2 s | as 1B |
| 3A | 6.47–5.61 | 525 | 1264 | 585 | 845 | 727 / 241 | 66.3 s | 140.4 s | as 1A |

**On the CPU** (`--features biomech/parallel`; another repository's programs on the card in two runs):

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 4.88–30.33 | 427 | 1012 | 491 | 760 | 640 / 254 | 845.2 s | 1319.6 s | 18.906188°, 4.034834 N·m |
| 1A | 30.33–7.43 | 449 | 923 | 513 | 746 | 651 / 212 | 283.3 s | 1211.6 s | 18.921242°, 4.091594 N·m |
| 2B | 7.43–12.55 | 427 | 1012 | 491 | 760 | 640 / 254 | 343.1 s | 696.4 s | as 1B |
| 2A | 12.55–9.55 | 449 | 923 | 513 | 746 | 651 / 212 | 264.5 s | 648.5 s | as 1A |
| 3B | 9.55–16.73 | 427 | 1012 | 491 | 760 | 640 / 254 | 316.1 s | 1216.2 s | as 1B |
| 3A | 16.73–23.65 | 449 | 923 | 513 | 746 | 651 / 212 | 490.9 s | 901.4 s | as 1A |

| A/B | Iterations | Trials | Factorisations | 12 steps, median time | Whole run, median time |
|---|---|---|---|---|---|
| The card, 12 steps | 1.052 | 1.204 | 0.955 | 0.909 | 0.811 |
| The CPU, 12 steps | 1.052 | 0.912 | 0.982 | 0.771 | 0.918 |
| The card, setup (first balance; turn to 20°) | 317 → 301; 455 → 312 | | 540 → 523; 963 → 685 | | |
| The CPU, setup | 276 → 293; 530 → 345 | | 470 → 519; 1,047 → 754 | | |

- **The 12 steps cost about the same.** There are 5 % more iterations, and 4 % and 2 % fewer factorisations. The trials rise 20 % on the card and fall 9 % on the CPU.
- **The setup costs less.** The turn to 20° takes 0.69 and 0.65 of the iterations and 0.71 and 0.72 of the factorisations.
- **The move samples also cost less:** 0.76 and 0.87 of the iterations to 88° and 103° (section 3.1), and 0.88 over the whole settled hold (section 3.2).
- **The answer moves.** Step 12 moves by 0.016° and 0.06 N·m on both back ends: a model change, not rounding.
- **Wall times** are at 45 W under the load shown, and the loads differ. The counts are the evidence.

### 4.1 The consistency diagnostic

`KENOMA_CONSISTENCY` as T26 ran it: at most 600 checks, every third iteration, the CPU, the setup and 12 steps, here under the measured law. The output is `target/t27/diag-meas.csv`; the summary is from `tools/research/t26/consistency.py`.

| | T26's default: diagA (12 steps) | **Measured law: diag-meas (12 steps)** |
|---|---|---|
| Checks; flagged at 1 µm | 411; 37 (9.0 %) | **363; 28 (7.7 %)** |
| Part most off in flagged checks | sliding interfaces 20, touching 9, ECRL 7, brachioradialis 1 | **sliding interfaces 18, touching 8, ECRB 1, biceps long 1** |
| Bodies holding a fifth or more of a rejected full step's excess | 164 (ECRL 58, brachioradialis 28, ECRB 25, biceps long 16, brachialis 15) | 147 (ECRB 47, brachialis 30, ECRL 20, biceps long 15, biceps short 12) |
| Top brick's share of its body's excess, median | 98 % | 89 % |
| Top bricks filled below 0.02; below 0.1 | 103 and 143 of 164 | 69 and 126 of 147 |
| Most frequent top bricks | ECRL 235 (19), brachioradialis 266 (7), ECRL 195 (6) | brachialis 36 (17; filled 7 × 10⁻⁶ to 0.03), ECRB 18 (5), brachialis 161, brachioradialis 326, ECRL 191 (4 each) |

- **The derivatives agree.** The law's own derivative tests pass; in the arm, no body's bricks are the part most off in more than one flagged check, and ECRL is no longer flagged.
- **ECRL's brick 235** (the insertion tendon's 95.8 MPa brick under the law by force) is no longer among the most frequent top bricks. Under the measured law its stiffness is the tissue's, like every other tendon brick's. What remains is geometry, as T26 said: the atlas body is thinner than the measured tendon.
- **What is left** is mostly the sliding interfaces, and rejected steps whose excess sits in nearly empty bricks. The most frequent is now a brachialis brick filled 7 × 10⁻⁶ to 0.03 (section 7.2 of T26: the partly filled cubes).

## 5. The single muscles' measured tests, like for like (measured)

`tissue_muscles.rs` on the CPU, the same binary under each law (`tools/research/t27/measured_tests.sh`; logs `target/t27/tests-{force,measured}-*.log`).

| Test | Measured | Default (law by force) | Measured law |
|---|---|---|---|
| ECRB's elbow lever, half active, at 60°, 85°, 110° (`ettema1998`, `the_staged_ecrb_body_…`) | the three arms: 0.7–13.9, 1.3–17.0, 3.4–19.7 mm | 4.2, 4.9, 4.7 mm (pass) | 4.2, 4.9, 4.7 mm (pass); pull 2–3 % higher |
| The whole triceps's extension lever, 30°–120° (`murray2002`, `the_three_heads_of_triceps_…`) | ten arms: 23 (18–28) mm peak at 31–62° | 23.1 mm at 30°, 17.4 at 90°, 14.4 at 120° (pass) | 23.4 mm at 30°, 17.5 at 90°, 14.3 at 120°; inside every angle's range (pass) |
| Brachialis fibre angle to its tendon: relaxed at 11.9° and 90°; fully active at 90° (`herbert1995`, `measure_pennation_…`) | 9.0 ± 2.0°; 24.7 ± 2.4° | 7.4°, 7.8°; 9.5° | 7.4°, 7.8°; 9.6° |

**The bodies alone beside their lines** (`measure_single_muscles_beside_their_line_muscles`, T26 section 8's cases: 8 mm cubes, activation 0.8). "Default" here is `force`, the default when these tests ran; its numbers are T26's, from the same code.

| Body, elbow | Pull: default; measured law | Moment: default; measured law | Pull ÷ line | Iterations a step |
|---|---|---|---|---|
| brachialis 90° | 371.2; 350.8 N (−5.5 %) | 8.86; 8.43 N·m | 0.568; 0.536 | 12.8; 11.6 |
| brachialis 110° | 283.1; 276.2 N (−2.4 %) | 7.03; 6.90 N·m | 0.492; 0.480 | |
| biceps long 90° | 137.6; 162.8 N (+18 %) | 4.92; 5.81 N·m | 0.648; 0.766 | 7.2; 8.5 |
| biceps long 110° | 100.0; 115.3 N (+15 %) | 2.91; 3.37 N·m | 0.841; 0.969 | |

- **No measured test regresses.** ECRB's lever is unchanged to the printed digit, the brachialis's fibre angles within 0.1° (fully active 9.6° against 9.5°, both far below the measured 24.7°), and the triceps's lever moves by at most 0.3 mm, inside Murray's ten arms at every angle under both laws.
- **The bodies alone change by 2–18 %.**
  - The long head of biceps pulls nearer its line muscle (0.77 and 0.97 of it, from 0.65 and 0.84). Its long external tendon was the most compliant under the law by force.
  - The brachialis pulls 2–6 % less.
  - These compare the body with its line, not with a measurement (claim A7).
- **The internal tendons' stress against `loren1995`** is unchanged by construction. The force by station and the cross-section are T26's, and the law does not enter them. The stresses are 1.9–10.9 MPa, against 2.3–4.1 MPa measured at peak force; the brachialis station that carries 6.4 MPa now strains 2.9 % where it strained 4.9 %.

## 6. The decision

**Better founded: yes (judgement).**
- The law's stiffness is the tissue's, from a measurement of human upper-limb tendon. No station's stiffness depends on its force or area, which is what the owner asked for.
- The per-station force stays for the stress against `loren1995` and for the old law.

**No measured test regresses** (section 5).

**Made the default, on the owner's decision (13 December 2026).** The first pass left the law behind its switch, because making it the default changes the curl, and asked the lead whether to record the curl again. The owner chose to make `measured` the default and to record the curl once on the CPU (section 9). `TISSUE_TENDON_LAW=force` switches back to the law before. No test's window was re-pinned: no test that passed before fails now (section 8). What the samples showed before the decision:

- **The hold.** Held still at 90°, every law gives Naito's moment at about Naito's brachialis activation (0.387 under force, 0.396 measured; 0.36 ± 0.14 measured). The curls' high hold activations are therefore not the bodies' static strength; they come from the moving arm and the controller. **(judgement)** Whether the law lowers the curl's hold activation could only be learnt from a curl; section 9 shows that it does.
- **The parting stretch.** The measured law changes the bodies' moment by −2.8 % at 88° and +3.8 % at 103° for the same activations. The curls' gap there is 0.2–0.7 N·m.
- **Cost.** About the same in the 12 steps, less in the setup and the large moves.

## 7. Open questions and gaps

- **No in vitro test of a human elbow flexor tendon, and no fresh human aponeurosis.** The law is the wrist tendons'. The in vivo distal biceps strains about twice as much at the same stress (section 1). Both are flagged on the gap list here.
- **The donors' sex** in `loren1995` is not reported, so the default cannot weight the sexes. No source found a sex difference in modulus.
- **The pre-stretch.** ρ, the line tendon's normalised length at the built pose, is kept as the strain's origin, as in the old law. **(judgement)** It is small.
- **The curls' hold activation** is a moving-arm effect, measured here only indirectly. A body driven alone along the curl's path and activations, under each law, would isolate it (T26 section 8.1's proposal).
- **ECRL's brick 235** is no longer singled out by the diagnostic under the measured law. Its geometry, a body thinner than the measured tendon, is unchanged.

## 8. Checks

All on 13–14 December, after `1cb683ae` was merged (the same tree as the base). Each run used the `measure` profile and cargo `-j 2`.

- **Workspace, no `cuda` feature** (`biomech/parallel`, `--no-fail-fast`, `--test-threads=4`): **1,622 passed, 82 failed, 162 ignored** (`target/t27/ws-off.log`, failures by name in `ws-off.log.failed`).
  - T26 had 1,618 / 82 / 162 before its cap test was removed. This round adds five tests, and all pass: three in `fibre.rs`, one in `tissue_arm.rs`, one in `tissue_muscles.rs`.
  - The 82 failures are the base's. None reads the tendon law, whose default was then unchanged (the runs after the default changed are below). In `tissue_muscles` the one failure is the long-standing `a_muscle_held_at_both_ends…`; in the `biomech_arm` lib it is `tissue_fat_pads…the_nine_donors_volume…`.
- **Workspace with `cuda`** (`biomech/parallel,biomech/cuda,kenoma_desktop/cuda`, `KENOMA_SOLVER=cuda`, the main checkout's CUDA 13.2): **1,637 passed, 82 failed, 162 ignored**.
  - The failures are the same 82 by name.
  - The new GPU comparison test passes.
  - Other users of the card at the start and end: another repository's `voxel_live` and a 33 MiB Python process (`ws-cuda.gpu`).
- **Clippy `-D warnings`**, all targets: the workspace without features, and `biomech`, `biomech_cuda`, `biomech_arm`, `kenoma_desktop` with the cuda features. Both clean, after the new unit test was changed from `expect` to `?`.
- **Builds and data.**
  - `arm_builder --check` and `--volume --check` pass, with the three constants in both definitions.
  - `python3 tools/book/sources.py check`: 2,705 sources ok.
- **The book and its laboratories.**
  - `./book/build.sh` built with the base's three warnings, using the main checkout's `.tools/cargo/bin` for `wasm-bindgen`.
  - `node tools/labcheck/labcheck.mjs`: 113 laboratories checked, 0 failed.
- **After the default changed and the curl was recorded again** (13–14 December; the base, `1cb683ae`, unchanged and already merged):
  - The tests that read the recording: `passive_range`, `bone_strain`, `curl_export`, `solver_cost` pass. The failures in `flexor_sharing` (4), `nerves` (2) and `real_elbow` (2) are all on the base's list. The desktop's `replay` (7) and the laboratories' `arm_nerves` (3) pass.
  - Workspace without `cuda`: **1,622 / 82 / 162**, the same 82 by name as before the default changed (`target/t27/ws2-off.log`). With `cuda` and `KENOMA_SOLVER=cuda`: **1,637 / 82 / 162**, the same 82 (`ws2-cuda.log`). No window was re-pinned and no measured test was loosened.
  - Clippy `-D warnings` is clean both ways. `arm_builder --check` and `--volume --check` pass; `sources.py check` reports 2,705 ok. The book built with the base's three warnings; labcheck: 113 checked, 0 failed.
- **Disk.** Free space fell from about 95 GB to 29 GB during the round, mostly from another repository's work. The round's scratch was cleared: its state dumps, and the `dev` profile left by clippy. After the curl and the checks, `target/measure` and the copied test binaries were deleted too.

## 9. The curl re-recorded with the measured law (measured)

**What ran.** `tissue_lift.rs measure_the_tissue_elbow_curling_a_two_kilogram_weight` with the new default, on the CPU (`KENOMA_SOLVER=cpu`, `TISSUE_PATH=near,ledger`, `RAYON_NUM_THREADS=8`, `nice -n 10`), the same way T26 ran it (`tools/research/t27/curl.sh`). It was capped at 6 h by `timeout`, with a progress watchdog on the recorded pid (`tools/research/t27/watchdog.sh`), which never had to act.

- **When, and beside what.** Pid 2344233, 20:52–21:57 on 13 December, at the owner's **45 W** setting. The one-minute load average was 2.80 at the start, 2.7–6.0 during the run and 4.19 at the end (`target/t27/curl-cpu.load`, `curl-cpu.log.watchdog`). Another repository's GPU programs were on the card (`curl-cpu.gpu`). 30 GB of disk was free before it.
- **Output.** `target/t27/curl-cpu.{log,kenrun,ledger}`; exit 0. The recording is now `models/arm/recordings/elbow-curl.kenrun`.
- **Compared with** T26's committed recording and GPU7's before it, from the recordings themselves, because T26's log is gone. The scripts were:
  - `tools/research/gpu1/compare_curls.py`;
  - `tools/research/t26/parting.py`;
  - `tools/research/p20/curl_band.py diff`;
  - `tools/research/t26/curl_end.py`;
  - `tools/research/t26/surface_by_body.py`.

**The checks.**

| | GPU7 (CPU, 9 Dec) | T26 (CPU, 12 Dec) | **T27, measured law (CPU, 13 Dec)** |
|---|---|---|---|
| Claim | MET: peak 110.0°, end 0.01° off | MET: end 0.02° off | **MET**: peak 110.0°, end 0.03° off |
| Stray: lead-in; from the move's start | 1.63°; 1.71° | 1.64°; 3.34° (1.10 s) | 1.58°; **1.53°** (1.13 s) |
| Forearm's turn: lead-in; move; end | 3.3°; about 2°; 0.04° | 3.29°; 5.55°; 0.25° | 3.01°; 2.12° (0.88 s); 0.06° |
| Contact (1 mm each): into bone; kept pairs; surfaces | 0.40; 0.75; 0.82 mm | 0.40; 0.77; 0.93 mm | 0.40; 0.81; 0.62 mm |
| Work on the skeleton, unaccounted | −0.0002 J | −0.0002 J | −0.0001 J |
| Ledger residual | −0.461 J | −0.504 J | −0.370 J |
| Fibres delivered; fibres − (work + stored) | 14.097; +1.245 J | 15.066; +0.908 J | 14.816; +2.130 J |
| Controller's estimate of the bodies' shortfall, end | −20.6 N·m | −29.1 N·m | **−19.0 N·m** |
| Curl's iterations; factorisations | 14,984; 24,677 | 10,436; 18,161 | **8,401; 15,655** (0.80; 0.86 of T26's) |
| Setup: first balance; turn to 20° | | 236 s; 341 s | 93 s; 129 s |
| Curl's steps; whole run | 9,711 s; 13,244 s | 8,803 s; 9,384 s | 3,666 s; 3,890 s |

The wall times cannot be compared: T26's run had a load of 9–26 beside it, this one 3–6. The counts are the evidence.

**(judgement)** The fibres − (work + stored) term rose from +0.91 to +2.13 J. That is because the passive structures and contacts stored less (2.29 J). The ledger itself closes better than T26's. The rise is reported here, not explained further.

**By step, against T26's recording** (`compare_curls.py`, `parting.py`; a positive angle means the new curl is further round):

| t | Angle | Joint moment | Largest pull difference | Largest activation difference |
|---|---|---|---|---|
| 0.25 s | −0.116° | +0.203 N·m | 6.4 N (ECRL) | 0.015 |
| 0.50 s | −0.068° | +0.041 N·m | 5.6 N (ECRL) | 0.006 |
| 0.75 s | −0.201° | +0.411 N·m | 8.5 N (brachialis) | 0.024 |
| 0.85 s | +0.021° | +0.049 N·m | 12.4 N (brachialis) | 0.017 |
| 0.95 s | +0.638° | +0.570 N·m | 61.4 N (brachialis) | 0.102 |
| 1.00 s | +1.273° | +0.321 N·m | 109.8 N (brachialis) | 0.186 |
| 1.10 s | +1.865° | −0.630 N·m | 184.8 N (brachialis) | 0.257 |
| 1.25 s | +0.746° | +0.245 N·m | 183.5 N (brachialis) | 0.222 |
| 1.50 s | +0.245° | +0.162 N·m | 196.6 N (brachialis) | 0.239 |
| 1.70 s | +0.047° | +0.046 N·m | 197.7 N (brachialis) | 0.240 |

- **Until 0.85 s** the two agree to 0.21° in angle and 0.05 in activation.
  - The pulls part earlier, while the elbow stays within 0.15°: by 34.7 N at 0.10 s and 43.3 N at 0.35 s, both brachialis.
  - **(judgement)** This is the same moment carried through a stiffer tendon at low force.
- **From 0.90 s**, as the move slows past 87°:
  - the measured law's bodies give 0.3–0.6 N·m more;
  - the arm lags less;
  - the controller raises the flexors less.
  - This is the stretch where T26's curl parted from GPU7's, and the measured law undoes most of that parting.
- **Surfaces** (`surface_by_body.py`). The largest differences:
  - brachioradialis, 33.0 mm at 0.50 s (median 16.6 mm in that frame);
  - ECRB, 22.1 mm at 1.10 s;
  - the short head of biceps, 18.0 mm at 0.80 s;
  - the other bodies, 6–14 mm.
  - T26 against GPU7 differed by up to 29.7 mm, also in brachioradialis.

**Against GPU7's recording** (the rule before T26):

| | Angle | Moment | Pull | Activation | Surface |
|---|---|---|---|---|---|
| T27 against GPU7 | 0.296° | 0.368 N·m | 49.9 N (brachialis) | 0.043 | 25.4 mm |
| The CPU's own spread | 0.438° | 0.496 N·m | 30.3 N | 0.047 | 12.4 mm |

At the end of the hold the two differ by +0.028° and +0.004 N·m. So the new curl lies within the CPU's spread of GPU7's in angle, moment and activation, but not in pull or surface.

**The bodies at three times** (`curl_end.py`; activation, pull; T26 → T27):

| Body | 0.85 s (87.6°) | 1.00 s (102.4° → 103.6°) | 1.70 s, the hold at 110° |
|---|---|---|---|
| biceps long | 0.375 → 0.365; 65.3 → 66.3 N | 0.478 → 0.344; 73.8 → 63.5 N | 0.541 → **0.369**; 87.7 → 73.0 N |
| biceps short | 0.259 → 0.252; 16.8 → 14.8 N | 0.318 → 0.230; 15.8 → 15.8 N | 0.335 → **0.230**; 18.9 → 17.0 N |
| brachialis | 0.598 → 0.581; 189.8 → 177.3 N | 0.720 → 0.534; 254.8 → 145.1 N | 0.831 → **0.592**; 363.6 → 165.9 N |
| brachioradialis | 0.327 → 0.318; 40.9 → 39.0 N | 0.415 → 0.323; 54.7 → 42.8 N | 0.542 → **0.416**; 85.3 → 66.5 N |
| pronator teres | 0.125 → 0.122; 26.0 → 26.1 N | 0.132 → 0.106; 33.6 → 26.9 N | 0.156 → 0.124; 34.0 → 25.7 N |
| ECRL | 0.186 → 0.185; 30.6 → 24.4 N | 0.191 → 0.168; 29.8 → 23.7 N | 0.206 → 0.175; 32.8 → 23.6 N |
| ECRB | 0.055 → 0.057; 13.0 → 11.9 N | 0.034 → 0.050; 9.3 → 9.8 N | 0.044 → 0.045; 8.7 → 9.4 N |

- **The moment.** The bodies' elbow moment at the end is 6.64 N·m (T26 6.59, GPU7 6.67).
- **The ratios** (derived). Brachialis works at 1.60 times the long head of biceps, and brachioradialis at 1.13 times. T26's were 1.54 and 1.00; GPU7's 1.57 and 1.06.
- **The forearm.** At the end the bodies pronate 0.53 N·m less than their lines (T26 0.51).

**The hold against Naito 1998 and the 90° static hold.** Naito measured the activation, as a fraction of maximum, at 7.2 N·m and 90°, palm up (`naito1998`).

| | Biceps long | Biceps short | Brachialis | Brachioradialis |
|---|---|---|---|---|
| Naito 1998, measured | 0.48 ± 0.22 | 0.27 ± 0.14 | **0.36 ± 0.14** | 0.15 ± 0.11 |
| Static 90° hold, measured law (section 3.2) | 0.248 | 0.171 | **0.396** | 0.217 |
| The curl passing 87.6°, moving (0.85 s) | 0.365 | 0.252 | 0.581 | 0.318 |
| **The curl's hold at 110° (1.70 s)** | 0.369 | 0.230 | **0.592** | 0.416 |
| T26's hold at 110° | 0.541 | 0.335 | 0.831 | 0.542 |
| GPU7's hold at 110° | 0.402 | 0.250 | 0.630 | 0.426 |

- **Brachialis.** The hold's 0.592 is 1.7 standard deviations above Naito's 0.36.
  - T26's 0.831 was 3.4 above, and GPU7's 0.630 was 1.9 above.
  - It is 1.5 times the static 90° hold's 0.396, which lies within one standard deviation.
- **The others.** Brachioradialis is 2.4 standard deviations above (T26 3.6). The two heads of biceps lie within one.
- **(judgement)** The measured law closes about half of the gap that T26's rule had opened between the curl's hold and the static hold, and brings the hold a little under GPU7's.
  - What remains comes from the moving arm and the controller. The controller's estimate of the bodies' shortfall is still −19.0 N·m, while the static hold shows that the bodies can give the moment at Naito's activation.
  - The postures differ: the curl holds at 110° with the shoulder by the side, and Naito's subjects at 90° with it flexed. So this compares sizes; it is not a test.

**Tests and windows.** No test was re-pinned. The tests that read the recording fail only where the base fails (section 8):

- `passive_range`, `bone_strain`, `nerves`, `flexor_sharing`, `real_elbow`, `solver_cost` and `curl_export`;
- the desktop's `replay`;
- the laboratories' `arm_nerves`.
