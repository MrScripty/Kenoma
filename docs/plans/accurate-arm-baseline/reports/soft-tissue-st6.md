# Soft-tissue round ST6: the forearm's cross-fibre ratio staged; why the anterior sections found no balance

Soft-tissue lane, round ST6, 2026-12-01. Base `feature/accurate-arm-baseline` at `be4b14c5` (R53a merged), merged
again at `bb7f2f87` before the workspace tests. Brief: the
lead's decisions on R53a and ST5:
1. stage R53a's forearm ratio;
2. re-run T-F3 with it on and off;
3. make the anterior sections balance;
4. the staged curl, only after tissue round 22 merges;
5. recommend on the default.

**Step 4 was not run: tissue round 22 had not merged into `feature/accurate-arm-baseline` at hand-back** (last checked
at `bb7f2f87`). No default changed.

**Labels.**
- *Measured*: a number a source gives, or one this round's runs printed (logs in `tools/research/st6/out/`).
- *Derived*: computed from measured values.
- *Judged*: a reading no measurement decides.

Timings are at 45 W on a machine shared with another repository's builds (cargo `-j 2`, `RAYON_NUM_THREADS=4`). Costs
are given by counts where they matter.

## Summary

| Step | What was done | Outcome |
|---|---|---|
| 1. Stage the forearm ratio | `TISSUE_PATH` item `matrix-anisotropic:forearm` (off by default): the forearm's 24 line-model muscles (flexor and extensor compartments) take `FOREARM_TRANSVERSE_RATIO` 0.61 in place of 0.2696; every other muscle keeps its own. The probe reads it with `ST6_FOREARM=staged` | done; registered (`code.toml`), on the gap list (rank 25), the abstract-only input flagged |
| 2. T-F3 on and off | plane strain, all four sites; LA_P's mesh scatter; the bands' ends; the limb's sections; T-M-transverse under both options | **LA_P passes with the staged ratio: 323 mm/MPa (310–325 over five meshes) against 263 ± 102**, and 330 on the limb's section; off it fails (398, section 407). T-M-transverse passes under both (biceps and brachialis unchanged) |
| 3. Anterior sections | traced the failures; changed the ramp's step control; added a check that the fat's layers do not pass through each other; a contact by present position as a sensitivity | **Not resolved.** The failure is not at the first push. UA_A's contact set cycles because ST5's contact holds nodes the skin has slid 5 mm past the face's edge; LA_A runs out of halvings at 16–19 mm. With the ramp fixed, LA_A reaches its peak only with the membranous layer's two sides passed through each other (by 51 mm off, 2.3 mm on): **a fault, not counted**. No tolerance a measured test rests on was changed |
| 4. Staged curl | not run | **pending tissue round 22** |
| 5. Recommendation | section 5 | keep staged until the staged curl confirms it; then make it the forearm's default |

## 1. The staged forearm ratio (step 1)

### 1.1 What was built

| Item | As built | Label |
|---|---|---|
| Option | `matrix-anisotropic:forearm` in a `TISSUE_PATH` list. It replaces the default `matrix-anisotropic` (same key, `tissue_defaults::resolve`). Off unless named | — |
| Value | `tissue_viscoelastic::FOREARM_TRANSVERSE_RATIO` = 0.61 | flexors derived (`yin2018swe`, abstract only); extensors an analogue, judged |
| Bands | flexors 0.51–0.72 (±1 SD of the FCR's transverse value); extensors 0.51–0.86 (the same times the extensor factor 1.00–1.19) | derived; extensor factor judged (R53a 3.3) |
| Flexors (11) | pronator teres (both heads), FCR, palmaris longus, FCU (both heads), FDS (both heads), FDP, FPL, pronator quadratus | R53a's list; pronator quadratus judged (same compartment) |
| Extensors (13) | brachioradialis, ECRL, ECRB, ECU (both heads), ED, EDM, extensor indicis, EPL, EPB, APL, supinator, anconeus | R53a's list; brachioradialis and the thumb's and index's deep extensors judged (same compartment) |
| Probe | `ST6_FOREARM=staged` in `soft_tissue_probe.rs` reads the same function (`staged_forearm_ratio`) | — |

In the tissue arm the option reaches the bodies of brachioradialis, pronator teres and ECRL (`tissue.json`) and ECRB
(`tissue-forearm.json`), with the default `matrix=prony`. Nothing else changes.

### 1.2 Where 0.61 comes from (R53a section 3)

- **Flexors, derived.** `yin2018swe`: 20 adults, 10 men and 10 women, 25 ± 5 years, the relaxed FCR scanned across its
  fibres: E 9.2 ± 1.6 kPa (2-D SWE). μ_T = E/3 = 3.07 kPa at the scanners' 1,000 kg/m³, 3.25 kPa at the model's 1,060.
  r = 3.25 / (5.23 × 1.012) = 0.614. With 10 men and 10 women the pooled mean weights the sexes equally; no value by sex
  is given.
- **Read in abstract only.** The posture, the scanner and how rest was confirmed are unknown. This is an abstract-only
  model input: it is marked in the register, and the registry's `register` report lists it.
- **Extensors, an analogue, judged.** No cross-fibre measurement of any forearm extensor exists. `smith2023mre` (MRE,
  11 M / 2 F) puts the extensors above the flexors (sign only). `romano2021` (along-fibre SWE, 15 M / 12 F) puts ECR over
  FDP by 1.19 in modulus. The flexor's value is carried at a factor of 1.00.
- **Not fitted to MULTIS.** LA_P stays a check. A ratio fitted to the trials (about 0.84 to hit LA_P's mean) was not
  made.
- **The value it replaces.** The forearm's 0.2696 is brachialis's (`gennisson2010`, Table 1, one volunteer), carried from
  an upper-arm muscle. The only other measured arm ratio is the biceps's 0.69 (the same volunteer's wave speeds). The
  register's entry for `constants.matrix_transverse_ratio` now says so.

## 2. T-F3 with the option on and off (step 2)

### 2.1 Plane strain, the flat block (`out/plane.txt`, `out/plane_after.txt`)

| Site | Off: fat / fat + muscle (mm/MPa) | On (staged 0.61) | Measured (mean ± SD, sexes equal) | Verdict |
|---|---|---|---|---|
| UA_A | 38.5 / **561.9** | unchanged | 62.4 ± 100.7 / 591.0 ± 207.5 | both within |
| UA_P | 113.0 / **1,079.2** | unchanged | 272.7 ± 362.0 / 922.3 ± 390.9 | both within |
| LA_A | 55.3 / 314.8 | 54.0 / 281.0 | 85.7 ± 65.6 / 314.5 ± 112.5 | **not counted** either way (the flat block's floor at 11.3 mm; ST5 4.3) |
| LA_P | 22.4 / **398.3** | 16.6 / **323.1** | 36.4 ± 39.2 / 263.3 ± 101.6 | off: **fails, +1.33 SD**; on: **passes, +0.59 SD** |

Costs: 16–47 s a site, 1,372–4,278 nodes. Off reproduces ST5 to 0.2 mm/MPa (LA_P 398.1 then). The base's line model
moved the extensors' relaxed length from 1.035 to 1.031 since ST5.

### 2.2 LA_P's mesh scatter and the bands (`out/mesh_bands.txt`)

| Case at LA_P | Off (ST5) | On |
|---|---|---|
| default (0.5 mm across, 1 mm top cell, 2 wedges a mm) | 398.1 | **323.1** |
| 0.25 mm across | 348.4 | 310.2 |
| 4 wedges a mm through the fat | 391.3 | 325.4 |
| mesh halved (0.25 mm, 0.5 mm top cell, 4 wedges a mm) | 358.0 | 316.4 |
| finest (0.125 mm, 0.25 mm top cell, 8 wedges a mm; 9,170 nodes) | 379.6 | 311.4 |
| **range against 263.3 ± 101.6** | 348–398: outside on four of five | **310–325 (+0.46 to +0.61 SD): inside on all five** |

| r (every forearm layer, `ST5_RATIO`) | LA_P (mm/MPa) | R53a's interpolation | LA_A, flat (not counted) |
|---|---|---|---|
| 0.51 (both bands' low end) | 333.1 (+0.69 SD) | 342 | 291.1 |
| 0.61 (staged) | 323.1 (+0.59 SD) | 316 | 281.0 |
| 0.72 (flexors' high end) | — | — | 269.2 |
| 0.86 (extensors' high end) | 285.4 (+0.22 SD) | 258 | — |

The whole extensor band passes at LA_P. R53a's linear interpolation was within 9 to 27 mm/MPa.

### 2.3 The limb's sections (`out/sections.txt`; ST5's contact, ST6's ramp and crossing check)

| Site | Off: fat / fat + muscle | On | Measured | Verdict |
|---|---|---|---|---|
| UA_P | 45.6 / **855.6** (layers crossed 0.03 mm) | unchanged | 272.7 ± 362.0 / 922.3 ± 390.9 | both within (ST5: 860.5) |
| LA_P | 0.5 / **407.3** | 18.2 / **330.1** | 36.4 ± 39.2 / 263.3 ± 101.6 | off: **fails, +1.42 SD** (ST5: 404.0); on: **passes, +0.66 SD** |
| LA_A | 2,295.9 / 2,375.0 at a 66 mm push, layers crossed **50.9 mm** | 128.1 / 309.6, layers crossed **2.3 mm** | 85.7 ± 65.6 / 314.5 ± 112.5 | **not counted** (a fault: section 3) |
| UA_A | no result (the contact set did not settle at 11.8 mm) | unchanged | 62.4 ± 100.7 / 591.0 ± 207.5 | no result |

Costs (balances / Newton iterations): LA_P 201 / 5,980 off and 120 / 1,865 on; UA_P 140 / 2,080; LA_A on 153 / 1,547;
5–12 minutes a site.

**The geometry does not change the verdicts.** With the bones, the membrane, the fascia, the septa and the table, LA_P
reads within 2 % of the flat block, off and on. The staged ratio passes on both.

### 2.4 T-M-transverse under both options (`muscle_transverse_swe.rs`)

| Muscle | Off | On | Measured | Verdict |
|---|---|---|---|---|
| biceps (both heads) | 3.66 kPa at 300 Hz | 3.66 | 2.35–6.52 | **inside under both** |
| brachialis | 1.43 | 1.43 | 1.10–3.36 | **inside under both** |
| FCR (printed only) | 1.43 | 3.23 | `yin2018swe` 3.25 ± 0.57 kPa (×1.06) | not a check: the staged ratio is derived from it |
| brachioradialis (printed only) | 1.43 | 3.23 | no cross-fibre measurement | — |

The test now asks the solver's own option path (`Viscoelasticity::matrix_law`) for each body's ratio under each option,
and asserts that neither option changes biceps or brachialis.

**Brachioradialis and FCR.** No measured value applies to them as a check:
- brachioradialis has no cross-fibre measurement;
- FCR's is the staged value's own basis.

No other test reads a forearm muscle's cross-fibre stiffness.

## 3. Why the anterior sections found no balance (step 3)

### 3.1 The traces (`out/diagnosis.txt`)

ST5 reported "no balance at the first push" for LA_A and "the probe's contact did not settle" for UA_A. Run again
with the solver's output on, **neither fails at the first push**: both reach their preload and fail near their peak.

- **LA_A.** The preload is reached at a push of 6.79 mm (0.866 N). The ramp steps to 10.9 and 15.1 mm, then a step to
  19.3 mm fails (Newton: 28 iterations, residual 0.029 N).
  - Halved, the probe's contact set cycles at 16.1 mm (12 passes of the active set, three sets in turn).
  - The ramp then succeeds at 16.06 and 16.37 mm and aims straight at the peak again, a 2.8 mm step.
  - That fails. It is the sixth failure of the ramp in all, and ST5's rule stopped at five: "no balance at push
    19.2 mm".
  - The volume's 31 mm of soft muscle under the probe is why the pushes are this large.
- **UA_A.** The preload is reached at 2.44 mm. At 11.8 mm the active set never settles. The trace shows why:
  - the nodes held on the probe's face have slid up to **9.1 mm** from its centre, while the face's edge is at 4.0 mm;
  - a node built at −3.5 mm is now at +1.7 mm, so the skin under the frictionless face has slid about 5 mm across it;
  - ST5's contact took the nodes built under the face and held them at the face's level wherever they slid, so the probe
    in effect pressed with a face twice its width;
  - the pulling reactions are about 10⁻⁴ N and the penetrations 0.5–10 μm. Each pass trades one small violation for
    another.

### 3.2 What was changed, and what it showed

| Change | Where | Default? | Effect |
|---|---|---|---|
| The ramp counts its failed steps in a row, not over the whole ramp, and after a failure lets the next step grow at most twofold per success | `soft_tissue_block::indent` | yes | flat block unchanged to the digit (all four sites, off and on); UA_P 860.5 → 855.6 and LA_P 404.0 → 407.3 (with the base's merge); LA_A now reaches its peak (below) |
| Every reading checks, on the probe's centre line, how far the superficial fat's bottom lies below the deep fat's top; above 0.1 mm the reading is a fault and not counted | `Column::crossed`, `LAYERS_CROSSED`; `site_medians` | yes | flat block 0.00–0.01 mm at every site; UA_P section 0.03 mm |
| The probe's contact where the nodes are now: a node inside the probe goes to the nearer of its face and its side walls; nodes are let go when they pull or slide off; a cycling set is taken only within 10⁻⁴ of the force and 25 μm; the layers read where the centre line crosses them | `ST6_CONTACT=present` | **no** (a sensitivity) | see 3.3 |

What the ramp's fix reveals at LA_A:
- **Off:** the probe reaches the peak force only at a 66 mm push, with the superficial fat **51 mm** below the deep fat's
  top. It has passed through the deep fat, the fascia and the muscle.
- **On:** 309.6 mm/MPa at a 14.2 mm push, but with the layers crossed by **2.3 mm**.

Neither is a reading. Both are faults of the solver, and neither is counted.

### 3.3 The contact by present position (`out/sections_present.txt`)

| Site | Off | On | Verdict |
|---|---|---|---|
| UA_A | 480.4 at a 13.7 mm push; side/normal 0.023; layers crossed **8.6 mm** | — | not counted |
| LA_A | 415.4; layers crossed **6.6 mm** | no result (element inverted at the probe's edge) | not counted |
| UA_P | no result (no push carries the preload over the held step) | — | no result |
| LA_P | no result (as UA_P) | 355.6 (+0.91 SD), layers crossed 0.00 | on: within |

The contact by present position does let UA_A reach its peak: no contact set cycled, and the side walls took up to
0.03–0.06 of the force across the limb. But:
- it loses the two posterior sections at the preload;
- it reaches the anterior peaks only with the fat's layers passed through each other.

Its column trace at UA_A (`out/diagnosis.txt`) shows how:
- from the sixth reading on, the superficial fat's bottom falls below the deep fat's top on the centre line;
- by the peak the skin lies at 28.2 mm, under the deep fat's top (35.0) and the muscle's (33.0);
- one deep-fat node has been dragged 7 mm down with it.

It stays a sensitivity.

### 3.4 The cause, as far as it was traced

- **ST5's probe contact** held a face twice the probe's width on an uneven section. This is fixed in the sensitivity,
  not in the default.
- **The membranous layer's interface.** It is a tied normal, paired within 1 mm and renewed between two solves of a
  balance. It does not keep its two sides apart under the slide and the depth of push of the anterior sections:
  - with the pairing's reach at 4 mm (`ST6_REACH`) the crossing at UA_A persists, 4.5 mm at its last reading;
  - with eight renewals a balance (`ST4_SOLVES=8`) the press fails before the preload.

  This is a solver question: the interface's pairing under large slide.
- **The probe's square edges.** The skin wraps them, so the contact set must hold nodes on the side walls. A rounded
  face is the like-for-like probe, but ST4's penalty version stalled Newton's method. The probes' edge radius is a data
  request.

**What was not done.** No tolerance a measured test rests on was loosened. The Newton tolerances, the readout, the
targets and the probe's frictionless face are as in ST5. LA_A and UA_A stay without a like-for-like reading.

## 4. Step 4: the staged curl

Not run. Tissue round 22 had not merged into `feature/accurate-arm-baseline` at hand-back (last checked at
`bb7f2f87`: GPU2, H2u and J26 merged). The following all wait for it:
- the two-kilogram curl and the sweep with `TISSUE_SOFT=all`;
- T-A5, T-S11, T-B1, T-A6;
- the passive stiffness against M1's gap;
- now also the curl with `matrix-anisotropic:forearm`.

## 5. Recommendation: should the staged forearm ratio become the default?

**Not yet. Make it the forearm's default once the staged curl confirms it.**

For:
- **It is the best-informed value for the forearm.** The 0.2696 the forearm carries now is one volunteer's brachialis.
  The 0.61 is the forearm's own flexor, measured in 20 people with the sexes equal. Research beats assumption.
- **It passes the one check that reads it, at every mesh.** T-F3 at LA_P passes on all five meshes (310–325 against
  263 ± 102) and on the limb's section (330).
- **It touches nothing measured upstream.** T-M-transverse is unchanged.

Before it becomes the default:
1. **The confirming run in the tissue arm.** The option changes the cross-fibre stiffness of brachioradialis, pronator
   teres, ECRL and ECRB in the default tissue arm. The owner's rule wants a confirming run of the curl with no measured
   check broken. That run waits for tissue round 22.
2. **The label stays.** It is "derived (flexors) / analogue, judged (extensors); abstract-only input" in the register
   and on the gap list until `yin2018swe`'s full text or an extensor measurement replaces it (data requests 1.R53a).

## 6. For the lead

1. **LA_P passes with the staged ratio, without fitting**: 323 mm/MPa (+0.59 SD; 310–325 over five meshes), section
   330. It is an analogue resting on one abstract, labelled so.
2. **LA_A and UA_A are not resolved.** The traces show where the solver fails: ST5's contact over a slid skin, and the
   ramp's halvings. Fixing those exposes a deeper fault: the membranous layer's sides pass through each other under the
   anterior sections' large slide and deep push. The new check catches it, so no such reading counts. A solver lane
   would be needed for:
   - the interface's pairing under large slide;
   - a rounded probe face with exact contact.
3. **The trials' side force.** The trials carry a side force of 0.10–0.11 of the normal force on the upper arm and 0.27
   on the forearm (site medians, ST4's table). The section's side walls give 0.02–0.04 of it. That gap is a candidate
   reason for the slide. MULTIS's force streams by direction are a data request.
4. **Owner question.** Should the staged forearm ratio become the forearm's default on a confirming curl alone? Or
   should it wait for `yin2018swe`'s full text, so that a default does not rest on an abstract?

## 7. Checks

**Workspace tests:** measure profile, `--no-fail-fast`, run after merging the base at `bb7f2f87` (E2, J21–J26, H2u,
GPU2 and others since ST5). **1,561 passed, 53 failed, 148 ignored**, against ST5's 1,548 / 48 / 142.

- **This round's two soft-tissue failures, both honest:**
  - `soft_tissue_probe::the_probe_section_matches_each_sites_measured_compliance` (T-F3). The default is unchanged, so
    LA_P fails (398.3) and LA_A is not counted (the floor);
  - ST4's `tissue_fat_pads` pads test, unchanged.
- **The other 51** are in code this round does not reach: the line model, the joints, the hand, the carpus, the nerves,
  the labs, `tissue_belly` (2) and the desktop's `headless`. ST5 listed the same targets; `real_elbow_round9` is new and
  came with the merged base.
- **Why nothing else can have moved:**
  - the forearm option is off by default, and with `matrix-anisotropic` the solver's ratios are as before
    (`matrix_law` gives each body its own);
  - the block's changes reach only the probe tests;
  - the flat block's T-F3 reproduces its numbers to the digit.
- **New tests, passing:**
  - `tissue_viscoelastic::the_staged_forearm_ratio_reaches_the_forearm_only`;
  - T-M-transverse under both options.

**Other checks:**
- Clippy (`biomech_arm`, all targets, measure profile): clean after one type alias. rustfmt on the changed files.
- `arm_builder --check` and `--volume --check`: pass. No model file changed.
- `sources.py check`: 2,642 ok.
- `./book/build.sh`: built. Its one HTML warning is in the generated `appendix/sources.md` and was there before.
- `labcheck`: 113 laboratories, 0 failed.
- Proofs not touched.

## 8. Sources

No new registry entries. Cited, already registered:
- `yin2018swe`, `smith2023mre`, `romano2021`;
- `gennisson2010`, `vuorenmaa2022`, `knight2021`, `ngo2022`;
- `eby2015`, `multis-simtk`, `multis-wiki-invivo`, `neumann2018`.

Data requests (listed, never sent): `data-requests.md` 1.ST6:
- the probes' face geometry;
- MULTIS's side force by direction;
- LA_A's deep boundary read again.

Files:
- `crates/biomech_arm/src/tissue_viscoelastic.rs` (the option, the constant, the lists, a unit test);
- `crates/biomech_arm/tests/soft_tissue_block/mod.rs` (ramp, crossing check, `ST6_CONTACT`, `ST6_REACH`,
  `ST6_COLUMN`);
- `crates/biomech_arm/tests/soft_tissue_probe.rs` (`ST6_FOREARM`, the costs and the crossing printed);
- `crates/biomech_arm/tests/muscle_transverse_swe.rs`;
- `models/arm/register/{code,tissue,gaps}.toml`;
- `tools/research/st6/` (the run script and the logs).
