# T30: the rest of the 110° weakness, the new defaults, and the curl re-recorded

Tissue round T30 ran on 15 December 2026, on branch `worktree-agent-adaf8c352cf224141` from `feature/accurate-arm-baseline` at `83421cd9` (T29 and F1 merged).

**Labels.** *Measured* numbers come from this round's runs. Logs are in the worktree's `target/t30/` (not committed); scripts and job lists are in `tools/research/t30/`. *Derived* numbers are computed from measured ones by a stated rule. **(judgement)** marks a reading that no single number decides.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit, with an NVIDIA GeForce RTX 5090 Laptop GPU. Runs used `RAYON_NUM_THREADS=8`, `nice -n 10` and the `measure` profile, each capped by `timeout`. Builds ran under `/tmp/kenoma-build.lock` with cargo `-j 2`. The machine was shared with other repositories, so wall times are not compared; counts are.

Single bodies were measured with `tissue_muscles.rs measure_how_a_body_turns_the_elbow` (the TURN report), alone, on the CPU, at the curl's 110° hold activation for brachialis and biceps (0.5916), unless stated (`tools/research/t30/turn.sh`, `turns.sh`, `jobs-alone-*.txt`).

## Summary

- **Brachialis's fall, located, not fixed (measured; section 1).**
  - Alone and held at its surface, it keeps 0.68 of its 90° moment at 110°; on 6 mm cubes, 0.62.
  - Without its aponeurosis it keeps 0.81. Its line keeps 0.93.
  - Maximal whole-elbow strength keeps 0.94 (`freylaw2012`, sexes equal; `pinter2010`). That is a different experiment from fixed activations, so the gap is a lead, not a measured error.
  - Its lever holds at 24–26 mm, and its fibre lengths (0.70 → 0.67) lie in the measured span.
  - What falls is how much of the fibres' force reaches the tendon. The fibres' own force falls 7 %, the pull 33 %.
  - The aponeurosis's extent up the muscle is constructed, not measured, so no derived fix exists. Issue I50.
- **Biceps's insertion: an anchor over the measured footprint (built; the default; section 2).**
  - 481 points over 113 mm² (measured 108–259 mm²), each held with its share of the area, at a stiffness derived from the tendon modulus.
  - **Convergence: not met (section 2.3, owner review).** On the final defaults, with tolerances declared before the runs (3 % for pull and moment, 2 mm for the lever), 8 against 6 mm cubes differ by 11 % in pull and 12–21 % in moment, and 6 against 5 mm by 4–6 % in pull. The first battery's 7.5–8.4 % ran on the sampled fills (749 nodes, not the final 740) under a 10 % tolerance chosen after its runs; that claim is withdrawn.
  - **The lever:** 35.3 / 28.3 mm, below the specimen range read off `murray2002`'s Fig. 5 (about 41–54 mm at 90°, 37–49 mm at 110°; peak 47 ± 4). Murray's forearms were neutral; the model's reference pose is supinated, so this is not like for like. It does not move with stiffness, cube size (down to 5 mm) or tendon law, so it is the tendon body's path, not its binding. Issue I51.
- **I38 (section 3):** pronator teres's belly presses on the coronoid, where the unbuilt ulnar head arises. A missing head, not a binding rule: reported, not fixed.
- **Triceps medial head (section 4):** alone, 14.6 mm at 120°. The 3–5 mm in Murray's test is the long head pressing through it, and the whole triceps passes. Explained, not changed.
- **The ledger (section 5)** now books the anchors and the tendons that run on as lines.
- **New defaults, each with its switch back (section 6):** fleshy origins at their surface, exact fills, the anchored insertion.
  - **Murray and Ettema pass.**
  - Held still: brachialis's lever 24.5 / 24.1 mm and the nearly relaxed elbow +0.35 / −0.22 N·m, met. Naito's hold takes brachialis 0.344, a model interpolation between activation scales, against the EMG comparator 0.36 ± 0.14.
  - These holds used T27's recording's activations at 1.70 s (brachialis 0.591628), not T30's curl's, because `solver_cost.rs` embeds whichever recording exists at build time (section 1.3).
  - **A lead, not a measured miss:** 110°/90° is 0.665 at fixed activations, where maximal voluntary strength keeps 0.937 (`freylaw2012`). The experiments differ. At fixed activations, 7.2 N·m at 110° takes brachialis 0.531.
- **A/B pairs (section 7):** deterministic. Over the 12 steps the new defaults take 1.10 (CPU) and 0.99 (card) of the iterations, and 1.20 / 1.19 of the factorisations. Over the whole short test (first balance, turn and 12 steps) they take +6 % iterations and +9 % factorisations on the CPU, **+30 % and +40 % on the card**.
- **The curl (section 8), one CPU run:**
  - It met its aim (0.12° off, stray 1.16°), but **its test failed the contact check**: the check read 1.03 mm against 1.00 mm.
  - **What the check read (section 8.1, owner review).** It mixes a contact's penetration with a sliding interface's displacement from rest, both ways (the owner's `gap.rs` reproduces this). A replay of 0.50–0.66 s puts the check's largest value on the ECRB–ECRL sliding interface at every step, an **opening** at 0.625, 0.630 and 0.635 s (0.69, 0.61, 0.66 mm, against presses of 0.58, 0.53, 0.49 mm), with no contact deeper than 0.32 mm. The replay runs 0.33–0.41 mm below the curl there, so the curl's own sign is not recovered.
  - The check is now split, and both halves are asserted beside the old one: penetration under 1 mm, and a tie's displacement under a **derived** 0.8 mm (the design pressure over the pairs' penalty). The curl's 1.03 mm would fail either reading. The test stays failing; nothing was loosened.
  - **The recording is not installed.** The committed `elbow-curl.kenrun` is again T27's, the last that passed, from model revision `ea423f2c`. T30's is kept as experimental in `tools/research/t30/curl/elbow-curl-t30-failed-contact.kenrun`.
  - 8,591 iterations (1.02 of T27's). Hold: brachialis 0.516, brachioradialis 0.342. Shortfall −15.7 N·m.
  - Brachialis while moving is about 0.50 against `date2024`'s 0.26. That is a mismatched comparison: normalised surface EMG at another speed and load. `tax1990`'s shift is not reproduced.
  - T28's energy term closes line for line, to 0.06 J.

## Status

Complete as reported here, with the owner's review answered (sections 2.3 and 8.1). The checks are in section 9. The curl's test failed its contact check. Its recording is kept as experimental, not installed; the committed recording is T27's (section 8).

## 1. Brachialis's fall in pull from 90° to 110° (measured, derived)

### 1.1 Alone

Brachialis alone, 8 mm cubes, origin held at its surface (T29's fleshy rule), 0.59 active. This battery ran before the defaults changed (`229bc38e`) and set no fill, so it used the sampled fills: brachialis had 1,000 nodes, against 994 with the final defaults' exact fills (owner review). The moment is on the forearm, positive flexing. "Fibres" is the median normalised fibre length by volume, cube by cube.

| Brachialis alone | 90°: pull; moment; lever | 110°: pull; moment; lever | Moment 110° ÷ 90° | Fibres, active: 90° → 110° | Fibres, relaxed (0.03): 90° → 110° |
|---|---|---|---|---|---|
| Surface origin, with its aponeurosis (the default) | 208.4 N; 5.178 N·m; 24.8 mm | 139.5 N; 3.507 N·m; 25.1 mm | **0.677** | 0.70 → 0.67 | 0.88 → 0.84 |
| The same on 6 mm cubes | 237.2 N; 6.109; 25.8 | 147.6 N; 3.784; 25.6 | **0.619** | 0.70 → 0.66 | |
| Surface origin, **no aponeurosis** (`TISSUE_FIBRES=line`) | 292.6 N; 7.121; 24.3 | 232.3 N; 5.790; 24.9 | **0.813** | 0.72 → 0.68 | 0.89 → 0.84 |
| Origin through whole cubes (T29's base) | 269.4 N; 6.460; 24.0 | 208.9 N; 5.182; 24.8 | 0.802 | 0.78 → 0.73 (17 % of the volume beyond 1.2) | 0.92 → 0.87 |
| Its line muscle, in balance at the same activation | 484.4 N; 12.992 | 426.6 N; 12.038 | 0.927 | 0.915 → 0.804 | 0.922 → 0.811 |
| Maximal voluntary whole-elbow flexion (a different experiment: see below) | | | **0.937** (`freylaw2012`, the sexes weighted equally: women 0.938, men 0.935); 0.936 (`pinter2010`) | | |

A note on what this ratio compares (owner review). The model's ratio holds the activations fixed. `freylaw2012`'s ratio is maximal voluntary whole-elbow strength, every muscle at the most its owner can drive. These are different experiments, so the gap is a lead to investigate, not a measured anatomical error.


- **The lever is not the cause.** It stays at 24–26 mm with every rule, inside `murray2000`'s 26 ± 3 mm.
- **Nor is the cube size.** On 6 mm cubes the fall is larger (0.619 against 0.677).
- **The fibres' force does not fall much.** The fibres' own force, the sum of active stress × volume ÷ belly length, falls 7 % (277 → 257 N). The pull at the insertion falls 33 % (208 → 140 N), and the belly's stations carry 180–210 N at 90° and 125–150 N at 110°. **What falls is how much of the fibres' force reaches the tendon** (about 0.75 at 90°, 0.54 at 110°; derived).
- **Most of the extra fall goes with the constructed aponeurosis.** Without it, the surface-held body keeps 0.81 of its 90° moment at 110°, against 0.68 with it. Its belly is also better aligned with its pull: by thirds from the origin, the cosine is 0.75 / 0.98 / 0.94 at 90° without the aponeurosis, against 0.68 / 0.87 / 0.69 with it.
- The aponeurosis is `[muscles.internal_tendon]` of brachialis in `models/arm/tissue-spec.toml`: from 75 mm above the insertion, on the face away from the humerus. Its extent is **constructed, not measured** (R10b: "How far up the muscle the aponeurosis reaches has not been measured"). The fibres are then re-routed so that their median length is the measured fibre length.
- **(judgement)** So the 110° fall in the alone body has two parts:
  - the aponeurosis's constructed extent, about 0.68 against 0.81;
  - the rest of the belly's transmission, 0.81 against the line's 0.93 (maximal strength keeps 0.94, but that is a different experiment).

  No measurement fixes the first, and leaving the aponeurosis out is not a fix: brachialis does insert by a tendon and an aponeurosis (`gray1918`, `leonello2007`). **Not fixed**; recorded as issue I50.

  **A hypothesis, not a finding (owner review).** Removing the internal tendon also re-routes the fibres, so 0.677 → 0.813 shows sensitivity, not the right extent. The next step is to vary the constructed 75 mm extent within anatomically justified bounds, log how the fibres' directions and lengths change, and compare them with independent geometry. The extent must not be tuned to the whole elbow's torque ratio.

### 1.2 Fibre lengths against measurement (measured, derived)

| Brachialis normalised fibre length (of `murray2000`'s l₀ 9.9 ± 1.6 cm) | 90° | 110° |
|---|---|---|
| Body, active 0.59 (median by volume) | 0.70 | 0.67 |
| Body, nearly relaxed | 0.88 | 0.84 |
| Its line muscle | 0.92 | 0.80 |
| `murray2000`'s model, Fig. 5 (excursion 0.38 l₀ over 20–120°), derived | ≈ 0.75 | ≈ 0.66 |
| `murray2000` Fig. 2B: flexor sarcomeres in specimens frozen near 90°, 2.58 µm of 2.8 µm (measured, passive) | 0.92 | |
| `li2005tong` (one man, relaxed, ultrasound): 7.4 ± 0.1 cm at 90° over l₀ 9.9 cm (derived) | 0.75 | (not measured) |

- **(judgement)** The body's active lengths sit inside the range the measurements span: 0.75 relaxed by ultrasound, 0.92 passive by sarcomere, and Murray's model 0.75 → 0.66.
- The fibres are not on the steep part of the force–length curve. The 7 % fall in the fibres' own force agrees with that.
- So the fibre lengths are not the cause.

### 1.3 In the arm, term by term

The whole arm, held still at 90° and 110° on the card with the curl's hold activations at 1.70 s, settled for 12 steps of 0.05 s, then at the activations scaled.

**Which activations (owner review).** `solver_cost.rs` embeds `models/arm/recordings/elbow-curl.kenrun` at build time. These holds were built before T30's curl, so they used **T27's recording's** activations at 1.70 s (brachialis 0.591628), not T30's curl's (0.516). That recording is again the committed one (section 8). To reproduce them on a later build, extract it with `git show ea423f2c:models/arm/recordings/elbow-curl.kenrun` to a local file and set `SOLVER_SAMPLE_RECORDING` to its absolute path. These are T29's `fl90` and `fl110s` on T30's defaults (`tools/research/t30/jobs-holds.txt`; logs `target/t30/d90.log` and `d110.log`).

| Same activations, settled | T29 base 90° | T29 base 110° | T29 fleshy (sampled) 90° | T29 fleshy 110° | **T30 defaults 90°** | **T30 defaults 110°** | Target |
|---|---|---|---|---|---|---|---|
| All bodies, ×1 | 11.495 | 6.348 | 11.677 | 7.567 | **12.007** | **7.988** | |
| 110° ÷ 90° | | 0.552 | | 0.648 | | **0.665** | maximal strength 0.937 (`freylaw2012`; a different experiment); the lines 0.920 |
| Nearly relaxed (×0.05) | +0.090 | −2.078 | +0.326 | −0.252 | **+0.354** | **−0.221** | within ±0.9 N·m |
| Brachialis: moment; pull; lever | 5.193; —; 20.8 mm | 2.159; 192.0 N; 11.2 mm | 4.826; 197.4 N; 24.4 mm | 2.984; 124.8 N; 23.9 mm | **4.988; 203.7 N; 24.5 mm** | **3.013; 125.3 N; 24.1 mm** | 26 ± 3 mm (`murray2000`) |
| Biceps's long head: moment; pull; lever | | | | | 3.743; 107.6 N; 34.8 mm | 2.408; 87.6 N; 27.5 mm | about 41–54 mm at 90°, 37–49 at 110° (`murray2002` Fig. 5, neutral forearm) |
| Biceps (both heads) | 3.598 | 2.046 | 3.571 | 1.994 | **3.743** | **2.408** | |
| Brachioradialis | 3.736 | 3.317 | 3.973 | 3.567 | 4.003 | 3.614 | |
| ×0.6; ×0.8 | | | 7.265; 9.577 | 4.447; 6.091 | 7.429; 9.701 | 4.768; 6.458 | |
| Brachialis activation to hold 7.2 N·m (derived: a model interpolation, linear between the bracketing scales) | 0.364 | 0.632 | 0.352 | 0.562 | **0.344** | **0.531** | 0.36 ± 0.14 at 90° (`naito1998`); about 0.39 at 110° (T28) |

- **Met:**
  - brachialis's lever, 24.5 and 24.1 mm;
  - the nearly relaxed elbow, +0.35 and −0.22 N·m;
  - Naito's hold at 90°: the model's interpolation gives brachialis 0.344, against the EMG comparator 0.36 ± 0.14 (`naito1998`).
- **The 110°/90° ratio: a lead.** It is 0.665 at fixed activations, better than T29's 0.648 and the old base's 0.552. Maximal voluntary strength keeps 0.937, but that is a different experiment (see 1.1).
  - Biceps loses 36 % from 90° to 110° (T29: 44 %), the anchored insertion's gain.
  - Brachialis loses 40 %, its pull falling from 204 to 125 N with its lever held: section 1.1's fall.
  - So 7.2 N·m at 110° takes brachialis 0.531 (T29 0.562), against about 0.39.
- **Term by term at 110°, ×1** (measured): on brachialis, pronator teres presses with 20.7 N (T29 base: 173.5 N), biceps's long head with 21.0 N and the humerus with 21.8 N. **(judgement)** No neighbour props it; its fall is its own (section 1.1).

## 2. Biceps's insertion: an anchor over the measured footprint (measured, derived)

### 2.1 The change, behind a switch

`biomech::tissue::anchor` (new) adds an energy term `AnchorTerm`:
- Points are spread over the insertion footprint's triangles: 4 per edge, 481 points over 113.2 mm² for biceps.
- Each point is embedded in the body's cubes by its trilinear weights.
- Each point is held to its place on the bone by a penalty of stiffness k × its area: energy ½ k A |x − X|².
- The load is therefore shared by area over the measured footprint, not over whatever corners a cube happens to have.

Supporting changes:
- `CoupledTissue::add_anchor` registers anchors.
- Their pulls go to the bone's link forces and the attachment loads, like bound nodes' reactions.
- `BodySettings::anchored_insertions` selects the muscles (`ANCHORED_INSERTIONS = ["biceps_long"]`, whose tendon is drawn with the short head's). The insertion's nodes are then not bound; they bound the fibre field and are kept out of contact, as before.
- `tissue_binding::footprint_samples` places the points.
- Measurements set `TISSUE_INSERTION=anchor|nodes` and `TISSUE_ANCHOR_STIFFNESS`.
- Unit tests check that:
  - the gradient and stiffness are the energy's derivatives (finite differences);
  - the bone's load is minus the nodes' force.

**The stiffness (derived, no fitted number).** `anchor_penalty` is the tendon tissue's modulus (785.6 MPa, `loren1995`, T27) over a twentieth of a cube. That is the contact penalty's rule with the modulus as the stress: 1.96 × 10¹² Pa/m on 8 mm cubes. Under any stress a tendon carries, a point parts from its place by a small fraction of what the tendon stretches over a cube (measured largest separation 0.16–0.18 mm on 8 mm, 0.09–0.13 mm on 6 mm). The anchor stands for bound nodes, which hold rigidly. As k rose, the pull rose toward a limit (table).

### 2.2 Biceps's long head alone, 0.59 active

| Insertion held by | 8 mm: 90° pull; lever | 8 mm: 110° pull; lever | 6 mm: 90° pull; lever | 6 mm: 110° pull; lever | 8 vs 6 mm pull |
|---|---|---|---|---|---|
| Bound nodes through whole cubes (T29 base) | 125.7 N; 35.7 mm | 88.9 N; 29.2 mm | 146.8 N | | 14 % at 90° |
| Bound nodes at the surface (T29, 3 nodes) | 86.9 N; 43.3 mm | | 133.5 N; 41.4 mm | | 35 % at 90° |
| Anchor, k = 2.5 × 10⁹ Pa/m (the contact penalty) | 120.7 N; 38.5 | 89.4 N; 33.4 | 131.8 N; 41.1 | 90.3 N; 36.0 | 8.4 %; 1.0 % (separation 4.2–4.5 mm) |
| Anchor, k = 2.5 × 10¹⁰ | 128.8 N; 37.5 | 96.6 N; 31.7 | | | (separation 1.2 mm) |
| Anchor, k = 2.5 × 10¹¹ | 131.7 N; 36.4 | 100.0 N; 29.5 | 142.5 N; 37.0 | 107.6 N; 31.2 | 7.6 %; 7.1 % |
| **Anchor, k = `anchor_penalty`** (the default) | **134.9 N; 35.3** | **104.2 N; 28.3** | **145.9 N; 35.4** | **113.7 N; 32.0** | **7.5 %; 8.4 %** |
| Anchor, k = 2.5 × 10¹¹, 5 mm cubes | | | 148.9 N; 37.4 (5 mm) | 114.5 N; 32.1 (5 mm) | |
| Anchor, k = 2.5 × 10¹¹, the tendon's force law (`TISSUE_TENDON_LAW=force`) | 117.0 N; 36.4 | 88.8 N; 29.5 | | | |
| Its line muscle | 164.2 N; 48.6 mm | 99.2 N; 47.0 mm | | | |
| `murray2000` peak; `murray2002` Fig. 5 (10 specimens, neutral forearm) | | | | | peak 47 ± 4 mm; Fig. 5 about 41–54 mm at 90°, 37–49 mm at 110° |

- **The footprint (measured against measured).** The model's footprint is 113 mm². Measured: 108 mm² (`athwal2007`, 15 limbs), 156 mm² (`cho2011`), 219 ± 60 mm² (`bachoura2013`, 24 elbows, abstract), 259 mm² (`jobin2009`, abstract). The model's lies at the small end. No study splits the footprint by sex.
- **Convergence (this battery): within 10 %, a tolerance chosen after the runs, so no evidence; withdrawn.** This battery ran on the sampled fills (749 nodes at 8 mm; the final default has 740), and its 5 mm row used another stiffness. Section 2.3 repeats it on the final defaults with tolerances declared first, and it is **not met**. T17's enthesis rule gives brachialis's moment within 0–3 % on 8, 6 and 5 mm cubes, and the anchor does not reach that.
  - With the anchor: 7.5 % at 90° and 8.4 % at 110°.
  - Bound nodes through whole cubes: 14 %. Three surface nodes: 35 %.
  - On 5 mm cubes the anchor's pull is 148.9 / 114.5 N (at k = 2.5 × 10¹¹), so the 6 mm values are within 2–5 % of the finer cubes.
- **The lever: not met.**
  - 35.3 mm at 90° and 28.3 mm at 110°, against the line's 48.6 / 47.0. Murray measured the forearm in neutral rotation, while the model's reference pose is supinated, so the comparison is not like for like. Read off `murray2002`'s Fig. 5, the ten specimens span about 41–54 mm at 90° and 37–49 mm at 110°.
  - The lever does not move with the anchor's stiffness (38.5 → 35.3 mm as k rises), the cube size (36.4 → 37.0 → 37.4 mm on 8, 6 and 5 mm), or the tendon's law (36.4 mm both ways).
  - The footprint's centre is 46.8 mm from the axis, like the line's insertion, so **the footprint is in the right place**. The force's line of action passes 11 mm nearer the axis than that centre.
  - Station by station, the tendon's carried force has the same 35–37 mm lever all down the tendon (5 mm cubes).
  - At 90° the body's tendon runs 43–46 mm from the axis while descending, where the line runs at 58 → 48 mm. The body's tendon therefore lies nearer the axis than the line's path, and its own line of action nearer still.
  - **(judgement)** This is the tendon body's own path and its stiff fibres (785 MPa) carrying a bending moment across a section one or two cubes wide, not the binding. Alone, nothing holds the tendon off the axis. In the arm, brachialis lies under it.
  - **Not fixed.** The lever's cause is outside the insertion binding, and T29's 43.3 mm with three surface nodes came with a pull that did not converge (35 %).
- **Adopted as a default (judgement; the convergence part withdrawn by section 2.3).** The anchor meets the brief's footprint requirement, raises the long head's pull at 110° by 17 % (104.2 against 88.9 N) with the same lever, and makes the short lever a property of the tendon, not of the cubes. `TISSUE_INSERTION=nodes` gives back the rule before.

### 2.3 The convergence repeated on the final defaults (owner review; measured, derived)

**What ran.** Biceps's long head alone, 0.59 active, at 90° and 110°, on the card (`KENOMA_SOLVER=cuda`), with the final defaults written out (`TISSUE_FILL=exact TISSUE_ORIGIN_REACH=fleshy TISSUE_INSERTION=anchor`), each angle reached as the TURN test reaches it, at 8, 6 and 5 mm cubes (`tools/research/t30/jobs-bic-final.txt`; logs `target/t30/turn-bic-final-*.log`). The anchor's stiffness follows its rule, `anchor_penalty` = 785.6 MPa / (0.05 × spacing): 1.96 × 10¹², 2.62 × 10¹² and 3.14 × 10¹² Pa/m (derived).

**Tolerances, declared before the runs** (committed in `82d5bfa9` before they started): pull and moment between successive spacings within 3 %, the attachment convergence standard the project used for brachialis's enthesis (T17); the lever within 2 mm, half of `murray2002`'s 4 mm standard deviation of biceps's peak, so the cube size cannot move the comparison with the specimens by more than half a standard deviation. The first battery's 10 % was chosen after its runs and is not used.

| Cubes (nodes) | 90°: pull; moment; lever | 110°: pull; moment; lever | Largest separation of an anchor point |
|---|---|---|---|
| 8 mm (740, the default) | 137.4 N; 4.821 N·m; 35.1 mm | 107.2 N; 3.025 N·m; 28.2 mm | 0.21 mm |
| 6 mm (1,331) | 153.7 N; 5.452 N·m; 35.5 mm | 121.0 N; 3.832 N·m; 31.7 mm | 0.13 mm |
| 5 mm (1,886) | 147.3 N; 5.429 N·m; 36.9 mm | 113.9 N; 3.582 N·m; 31.4 mm | 0.14 mm |

| Successive spacings (derived) | Pull 90°; 110° | Moment 90°; 110° | Lever 90°; 110° |
|---|---|---|---|
| 8 against 6 mm | −10.6 %; −11.4 % | −11.6 %; **−21.1 %** | −0.4; **−3.5 mm** |
| 6 against 5 mm | +4.3 %; +6.2 % | +0.4 %; +7.0 % | −1.4; +0.3 mm |
| 8 against 5 mm | −6.7 %; −5.9 % | −11.2 %; −15.5 % | −1.8; −3.2 mm |

- **Not met.** Of the twelve differences between successive spacings, three pass: the moment at 90° and the lever at both angles from 6 to 5 mm. The pull is not monotone (6 mm pulls more than 5 mm at both angles), so three levels do not show the error shrinking steadily either.
- **What it means for the default (derived).** On 8 mm cubes the long head's moment is 11 % below the 5 mm value at 90° and 16 % below at 110°, and its 110°/90° ratio is 0.627 against 0.660 on 5 mm cubes. Part of the 110° fall in section 1.3 is therefore the cube size, not the anatomy.
- **The lever.** It stays 35–37 mm at 90° on every spacing, so the short lever against `murray2002`'s specimens (section 2.2) does not come from the cube size.
- **Not changed.** The default is kept as it is; whether it stays, and the finer cubes it would need, is for the owner. No stiffness, factor or tolerance was changed. ANCHORED_INSERTIONS's documentation and the attachment chapter now say this.

## 3. I38: pronator teres extending the elbow alone (measured)

Pronator teres alone, origin at its surface, 8 mm cubes, positive flexing.

| | 90°, a 0.124 | 90°, a 1 | 110°, a 0.124 | 110°, a 1 |
|---|---|---|---|---|
| Elbow moment (contact's share) | −0.116 (−0.475) | −0.718 (−1.923) | −0.330 (−0.660) | −1.403 (−2.340) |
| Insertion: pull; moment; lever | 20.6 N; +0.359; 17.4 mm | 99.7 N; +1.205; 12.1 mm | 21.2 N; +0.330; 15.5 mm | 108.5 N; +0.937; 8.6 mm |
| Contact on the ulna: net; moment; centre of pressure | 5.1 N; −0.139; (33.0, −3.9, −14.9) mm | 35.9 N; −1.058 | 11.6 N; −0.320 | 54.3 N; −1.339 |
| Contact on the radius: net; moment | 5.4 N; −0.335 | 17.5 N; −0.865 | 5.4 N; −0.339 | 19.7 N; −1.002 |
| Its line in balance: moment | +0.494 | +3.949 | +0.493 | +3.831 |

- **The cause.** The insertion turns the elbow the right way, but less than the line (lever 8.6–17.4 mm against `murray2000`'s 17 ± 3 mm peak). The belly presses on both forearm bones, and those contacts' moments outweigh it.
  - The ulnar contact is centred about 33 mm from the axis, just distal and deep to the joint: the coronoid process, where the **ulnar head** arises.
  - The model builds the humeral head only (`tissue-spec.toml`). The ulnar head is present in 86 % of arms (`olewnik2018`) and is about a tenth of the muscle (PCSA 0.4 against 3.3 cm², `abrams2005`).
  - With an ulnar head bound to the coronoid, that load would be an attachment inside the forearm. It would turn the elbow neither way (derived: both ends on the forearm).
  - Alone, the radial contact is the belly lying on the radius where in the arm brachialis and the flexor mass lie under it.
- **Not the same family.** The cause is a missing origin (attachment data, a second head), not how an origin is bound. **Not fixed; reported.** I38 stays open with this cause recorded, and the ulnar head is noted for the builder's attachment data.

## 4. The medial head of triceps at 120° (measured)

Medial head alone, origin at its surface, 0.5 active, 8 mm cubes, negative extending.

| Medial head alone | 90°: pull; moment; lever | 120°: pull; moment; lever | Contact on the humerus (held), 120° |
|---|---|---|---|
| Insertion through whole cubes (the default) | 196.7 N; −3.144; −16.0 mm | 204.8 N; −2.993; **−14.6 mm** | 99.0 N |
| Insertion at its surface (`TISSUE_BIND_REACH=all:0.5`) | 162.5 N; −2.045; −12.6 mm | 178.8 N; −1.513; −8.5 mm | 126.5 N |
| Its line | 192.0 N; −3.940; −20.5 mm | 146.8 N; −2.284; −15.6 mm | |
| Measured | `murray2002`, whole triceps: 18.9 ± 1.7 mm at 90°, 16.5 ± 2.7 at 120° (men 16.9, women 15.7); `sugisaki2010` 17.4 ± 1.3 at 110° | | |

- **Alone, the medial head's lever at 120° is 14.6 mm**, inside `murray2002`'s whole-triceps 16.5 ± 2.7 mm and near its line's 15.6 mm. Its own path and binding do not give the 3–5 mm. Binding its insertion at the surface makes it worse (8.5 mm), so that is no fix.
- **The 3–5 mm comes from the three heads together (derived from T29 §4).** In Murray's test the medial head's own "lever", its insertion's moment over its insertion's pull, falls to 3.0–4.7 mm at 120°, while its insertion pulls 282–358 N against its line's 147 N. The extra pull is the long head pressing on it, about 99 N against the humerus alone.
  - The medial head lies between the long head and the distal humerus, so part of the long head's force reaches the ulna through the medial head's insertion.
  - The ratio is then not the medial head's moment arm. The whole triceps's lever, which `murray2002` measures, is 14.3 mm at 120° (16.2 for the lines; murray2002 16.5 ± 2.7), and Murray's test passes (section 6).
- **(judgement)** Nothing to fix in the medial head. The per-head ratio should not be compared with a per-head moment arm when the heads press on each other: real triceps heads share one tendon. Explained, not changed.

## 5. The ledger books anchors and tendon lines (derived)

The energy ledger (`crates/biomech/src/tissue/coupled/ledger.rs`) left out:
- the tendons that run on from bodies as lines (lane T, stage F0);
- now, the anchors.

Both are stored energies of the shape and the skeleton's pose, but their forces were in no line of the balance. Their work on the free nodes fell into the residual (`newton`) line, and on the bones into no line. `held_of` now books both as contact with bones is booked:
- the contact's state (C);
- the tissue's share along the step (Gauss panels);
- the bones' share through contact.

This changes no result; it changes only the ledger's lines. The curl's account is in section 8.

## 6. The new defaults and the measured suite (measured)

`BodySettings::with_spacing` now has three new defaults, each with a switch back:
- `bind_reach_origins: OriginBinding::FleshyAtSurface`; `TISSUE_ORIGIN_REACH=off` gives the rule before;
- `fill: CubeFill::Exact`; `TISSUE_FILL=sampled`;
- `anchored_insertions: &ANCHORED_INSERTIONS`; `TISSUE_INSERTION=nodes`.

The ledger change has no switch: it changes no result.

Each test ran on the CPU on 8 mm cubes, `tools/research/t30/measured_tests.sh exact fleshy` (`target/t30/tests-exact-fleshy-*.log`).

| Test | Result | Numbers |
|---|---|---|
| Murray's three heads of triceps (`murray2002`) | **passes** (1,590 s) | whole triceps 23.4, 23.2, 21.8, 19.7, 17.7, 14.3 mm at 30–120° (lines 24.6 … 16.2), identical to T29's exact-fleshy run; peak 23.4 mm at 30° against 23 (18–28) mm; at 120° 20,418 iterations, deepest between heads 0.39 mm |
| Ettema's staged ECRB (`ettema1998`) | **passes** | lever 4.2, 4.9, 4.7 mm at 60°, 85°, 110° against the three arms' 0.7–13.9, 1.3–17.0, 3.4–19.7 mm |
| Pennation and shape (`herbert1995`; a measurement, no assertion) | runs | brachialis's fibre angle to its line 26.1° → 34.4° relaxed at 90°, 40.7° fully active; biceps 6.4° → 6.9° |
| Single bodies beside their lines (a measurement), 0.8 active | runs | brachialis 284.4 N, 7.07 N·m at 90°; 183.5 N, 4.67 N·m at 110° (0.66 of its moment); biceps's long head 177.1 N, 6.25 N·m; 134.9 N, 3.82 N·m (0.61) |
| Naito's hold; the nearly relaxed elbow; brachialis's lever (arm holds, section 1.3) | **met** | 0.344 (0.36 ± 0.14); +0.35 / −0.22 N·m (±0.9); 24.5 / 24.1 mm (26 ± 3) |

No measured test failed, so the brief's step 7 (the curl) went ahead.

**Like for like with the defaults before T30** (the same binary; `TISSUE_ORIGIN_REACH=off TISSUE_FILL=sampled TISSUE_INSERTION=nodes`; `target/t30/tests-sampled-off-*.log`):

| 0.8 active, alone | Before: 90°; 110°; ratio | T30: 90°; 110°; ratio | Line |
|---|---|---|---|
| Brachialis: pull; moment | 350.8 N, 8.43 N·m; 276.2 N, 6.90 N·m; **0.82** | 284.4 N, 7.07 N·m; 183.5 N, 4.67 N·m; **0.66** | 17.54; 16.25 N·m; 0.93 |
| Biceps's long head: pull; moment | 162.8 N, 5.81 N·m; 115.3 N, 3.37 N·m; 0.58 | 177.1 N, 6.25 N·m; 134.9 N, 3.82 N·m; **0.61** | 10.32; 5.59 N·m; 0.54 |
| Pennation, fully active at 90°: brachialis; biceps | 44.3°; 7.1° (426.1 N; 194.9 N) | 40.7°; 6.9° (346.7 N; 211.3 N) | |

- **(judgement)** Biceps gains at both angles.
- Brachialis alone loses more at 110° with the new defaults. That is section 1.1's surface-held origin (T29 found it): the old origin through whole cubes kept 0.80–0.82 by shearing a sixth of the body beyond 1.2 of its fibre length.
- In the arm the balance goes the other way. There the old origins propped brachialis through pronator teres (T29), and the new defaults hold more at 110° (7.988 against 6.348 N·m).

## 7. The 12-step A/B pairs (measured)

`tools/research/t30/pairs.sh` (T29's, changed so that B is the defaults before T30 and A is T30's, the same binary `sc-d`). Each run is the curl's setup and 12 steps, B A B A, each capped, with its state files dumped. Card: 3 pairs; CPU: 2 pairs. Tables are by `pairs_table.py`. The machine was loaded by other work (load 7–25), so the times say nothing.

| Run (12 steps) | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | Step 12 |
|---|---|---|---|---|---|---|
| Card B (each of 3) | 525 | 1264 | 585 | 845 | 727 / 241 | 18.922278°, 4.106795 N·m |
| Card A (each of 3) | 520 | 1013 | 583 | 1007 | 878 / 405 | 18.909315°, 4.222724 N·m |
| CPU B (each of 2) | 449 | 923 | 513 | 746 | 651 / 212 | 18.921242°, 4.091594 N·m |
| CPU A (each of 2) | 495 | 940 | 558 | 897 | 791 / 314 | 18.908620°, 4.229995 N·m |

| A ÷ B | Iterations | Trials | Factorisations |
|---|---|---|---|
| Card | **0.990** | 0.801 | 1.192 |
| CPU | **1.102** | 1.018 | 1.202 |

- **Deterministic.** On each back end every count of each side repeated exactly, and each side's state files are byte for byte the same across pairs. B's counts are T27's defaults (CPU 449, card 525).
- **Cost (measured, counts).**
  - The new defaults take 0.99 of the iterations on the card and 1.10 on the CPU, and 1.19–1.20 of the factorisations.
  - That is less than T29's 1.35 for exact fills alone with the switch (judgement: the anchor and the fleshy origins together ease the solve).
  - At step 12 the answer moves by −0.013° and +0.12–0.14 N·m on both back ends alike.

**The whole short test (owner review; derived from the same logs).** The table above counts only the 12 steps (`pairs_table.py` reads the third work line). The first balance and the turn to 20° come before them, and an investigator waits for those too. Summing the three work lines of each run:

| Balance + turn + 12 steps, B → A | Iterations | Factorisations |
|---|---|---|
| CPU | 1,087 → 1,155 (**+6 %**) | 2,019 → 2,202 (**+9 %**) |
| Card | 1,138 → 1,475 (**+30 %**) | 2,053 → 2,883 (**+40 %**) |

So on the card the new defaults cost more where the bodies are first balanced and turned (301 → 416 and 312 → 539 iterations), though not over the 12 steps. The 12 steps end near 19°, in the lead-in, far from 90° or 110°.

## 8. The curl re-recorded (measured)

**What ran.** `tissue_lift.rs measure_the_tissue_elbow_curling_a_two_kilogram_weight` on T30's defaults, on the CPU (`KENOMA_SOLVER=cpu`, `TISSUE_PATH=near,ledger`, `RAYON_NUM_THREADS=8`, `nice -n 10`), T27's way (`tools/research/t30/curl.sh`).
- **Guards.** It was capped at 6 h by `timeout`, with T27's progress watchdog and a memory guard on the recorded pid (`watchdog.sh`, `memguard.sh`). Neither acted. Available memory was under 15 GB at 4 of 470 checks (lowest 8 GB, from another repository's build), never for two checks in a row.
- **When.** Pid 4082817, 17:50–21:45 on 15 December, at 45 W, with a load of 18–69 beside it.
- **Output.** The log, ledger, load and guard records are kept in `tools/research/t30/curl/`. The recording was first installed as `models/arm/recordings/elbow-curl.kenrun` (`147f1c8a`). After the owner's review it is kept as experimental in `tools/research/t30/curl/elbow-curl-t30-failed-contact.kenrun`, and the committed recording is T27's again (from `ea423f2c`), the last that passed, with its model revision. **This was the one approved curl; no other was run.**

**The failure, stated plainly.**
- The curl met its aim: peak 110.1°, ending 0.12° from 110°.
- But **the test failed its contact check**: a kept pair of muscles overlapped by **1.03 mm**, against the 1.00 mm the test allows (`PENETRATION_TOLERANCE`).
  - It went over at 0.625–0.640 s, near 52° in the middle of the move, and was 0.62 mm through the hold.
  - The bone contact (0.39 mm) and the surfaces (0.55 mm) are within their limits.
- The recording was written before the assertion (the test writes its bytes first). It was installed as the brief asked, then taken back out after the owner's review: only a run that exits 0 is promoted. `curl.sh` now ends with the run's own exit status, not `uptime`'s.
- No tolerance was changed.

### 8.1 What the 1.03 mm was (owner review; measured, derived)

**The ambiguity.** The check reads `TissueLoad::deepest_in_body`, the largest `deepest` of every body term. For a shared interface that is its `largest_gap`, which for the sliding law is `|g − g₀|`: an opening and a press of the same size read alike. The owner's reproduction (`local/diagnosis/t30/gap.rs`, not committed) moves one sample 1.029 mm out of and into a sliding interface's triangle: the signed change reads +1.029 and −1.029 mm, and `largest_gap` reads 1.029 mm both times.

**The diagnostic.** `CoupledTissue::pair_depths` (new, `crates/biomech/src/tissue/coupled/depths.rs`) gives every pair term's press and opening apart, against the held plane the load reads and against the surface's true closest point. `solver_cost.rs` prints them after each replayed step with `SOLVER_SAMPLE_DEPTHS=MM`.

**The run.** The recording keeps the pose and activations every 5 ms, but the tissue's shape only as surfaces every 50 ms, which miss 0.625–0.635 s. So the steps were replayed: T30's recording, brought to its pose at 0.50 s and stepped to 0.66 s on the CPU with T30's binary (`SOLVER_SAMPLE=replay:0.50:0.66`, `target/t30/depths-cpu.log`; 1 h cap, 3,058 s).

| Sample | The curl's check | The replay's check | Its term | Pressed beyond rest | Opened beyond rest | True closest point: pressed; opened |
|---|---|---|---|---|---|---|
| 0.625 s | 1.022 mm | 0.694 mm | ECRB on ECRL, sliding | 0.575 mm | **0.694 mm** | 0.555; 0.625 mm |
| 0.630 s | 1.012 mm | 0.606 mm | ECRB on ECRL, sliding | 0.531 mm | **0.606 mm** | 0.531; 0.607 mm |
| 0.635 s | 1.029 mm | 0.658 mm | ECRB on ECRL, sliding | 0.486 mm | **0.658 mm** | 0.480; 0.643 mm |

- **Measured, in the replay.** At every one of the 32 steps the check's largest value is the ECRB–ECRL sliding interface's displacement from rest. It presses and opens by similar amounts (pressed 0.43–0.79 mm, opened 0.46–0.78 mm), and the opening is the larger at 17 of the 32 steps. At the three flagged samples it is an **opening**. No contact, with bone or between bodies, went deeper than 0.32 mm (pronator teres on brachialis, 0.31 mm at 0.635 s).
- The tethered pairs' points move 0.8–2.1 mm from their rest gaps. Their law has no normal tie: their contacts report how deep they go, and those stayed under 0.32 mm. So those movements are neither penetration nor a tie's displacement.
- **Not recovered.** The replay starts from a balance at 0.50 s, not from the curl's moving state, and its check reads 0.46–0.79 mm where the curl's read 0.71–1.03 mm (from 0.07 mm above the curl to 0.49 mm below it; 0.33–0.41 mm below at the three flagged samples). So it does not tell which sign the curl's 1.03 mm had. **(judgement)** The same interface very likely carried it, since it leads at every replayed step, but its sign in the curl is unknown. The owner's README reaches the same limit.

**The check, split (built).**
- `InterfaceLoad` gains `largest_press` and `largest_opening` (`largest_gap` split by sign) and `tie_displacement`. `TissueLoad` gains `deepest_press_in_body` (a contact's penetration, or a sliding or touching interface's press beyond its rest gap) and `widest_tie_displacement` (a sliding or bonded interface's `|g − g₀|`). `ElbowSample` carries both, and the curl prints them each step. No result changes: the solver reads none of them.
- The curl now asserts **three** things: the old mixed check, unchanged, kept until the owner decides on it; penetration under the same 1 mm; and a tie's displacement under its own limit.
- **The tie's limit (derived, no new number).** A sliding tie holds `g = g₀` by a penalty, the pairs' `pair_penalty` (0.1 × the muscle's bulk modulus over the cube, 1.25 × 10⁹ Pa/m on 8 mm cubes; the NIKE3D/DYNA3D rule, `lsdyna-theory-r14`). The solver's design contact pressure is `SolveSettings::contact_pressure`, 1 MPa, about twice the fibres' peak stress (what a muscle can press on its neighbours with). The tie's displacement at that pressure is 1 MPa / 1.25 × 10⁹ Pa/m = **0.8 mm**. Beyond it the tie carries more than the design pressure. It is the same rule that sets bone contact's 0.4 mm target (a twentieth of a cube at that pressure, against twice the penalty). No measured limit for the loose tissue between ECRB and ECRL was found.
- **So the curl still fails, under either reading.** Pressed in, 1.03 mm is over 1 mm. Opened, it is over 0.8 mm. **(judgement)** T27's recording read 0.81 mm on the mixed check. If that was the same tie, it was at the new limit; whether it was is not known.
- **Next (not done).** The approved curl was the only one. The split's own numbers for a whole curl need the next authorised run, with the per-step press and tie lines this change prints.

| | T27 (CPU, 13 Dec) | **T30, new defaults (CPU, 15 Dec)** |
|---|---|---|
| Claim | MET: peak 110.0°, end 0.03° off | MET: peak 110.1°, end 0.12° off; **contact check failed (1.03 mm)** |
| Stray: lead-in; from the move's start | 1.58°; 1.53° | 1.57°; **1.16°** |
| Contact: into bone; kept pairs; surfaces (1 mm each) | 0.40; 0.81; 0.62 mm | 0.39; **1.03**; 0.55 mm |
| Hold at the end: brachialis; brachioradialis; biceps's long head | 0.592; 0.416; — | **0.516; 0.342; 0.334** |
| Controller's estimate of the bodies' shortfall, end | −19.0 N·m | **−15.7 N·m** |
| Work on the skeleton, unaccounted | −0.0001 J | −0.0002 J |
| Fibres delivered; fibres − (work + stored) | 14.816; +2.130 J | 14.125; **+1.914 J** |
| Ledger residual | −0.370 J | **−0.052 J** |
| Curl's iterations; factorisations | 8,401; 15,655 | **8,591; 16,411** (1.023; 1.048 of T27's) |
| Setup: first balance | 93 s | 381 s (load 18–69, not compared) |
| Curl's steps; whole run | 3,666 s; 3,890 s | 13,418 s; 14,091 s (load not comparable; counts are the evidence) |

**Against R55's targets.**

| Target | The curl | Met? |
|---|---|---|
| Naito's hold, brachialis 0.36 ± 0.14 at 90° (`naito1998`) | 0.344, held still (section 1.3) | **met** |
| `date2024`, brachialis while moving: 0.26 ± 0.08 at 84–112°, 0.34 ± 0.12 at 112–140° | about 0.50–0.52 from 0.85 to 1.10 s (94–108°); 0.516 at the end | **a mismatched comparison**: date2024 is normalised surface EMG at 60°/s with another load, and the model's activation is not that quantity; about twice, noted, not a target miss |
| `tax1990`: biceps's share rises from 36 % in holds to 48 % while moving | biceps's share of the flexor bodies' pull is 0.33 halfway and 0.35 at the end (pulls, not moments; derived) | **not reproduced** **(judgement)**: the activations come from the line muscles' sharing rule, which has no such shift |

**T28's 1.5 J, settled from the new log (derived).** The term is fibres − (work on the skeleton + stored) = +1.914 J. Line for line, it closes within 0.06 J. In descending size:

| Line | J |
|---|---|
| Fibre work in the account but not in the ledger's printed totals: the **one balance without a step**, at the curl's start, which the ledger leaves out ("1 balances without one, left out"; its row in the ledger CSV holds 0.571 J of muscle work) | 0.571 |
| The Prony laws, stored + dissipated (0.341 + 0.575) | 0.916 |
| The rest of fibres − W_muscle: the account's trapezoid of each cube's stress × shortening against the ledger's mean forces | 0.375 |
| The ledger's numerical line (of which contact 0.215, inertia 0.119) | 0.339 |
| Viscous; kinetic | 0.024; 0.001 |
| Contact updates (taken off) | −0.200 |
| Residual | −0.052 |
| **Sum** | **+1.974** (the term +1.914; bones' work in the ledger −10.500 against the account's 10.534) |

- So T28's judgement holds in part.
  - The balance the ledger leaves out carries 0.57 J.
  - The Prony laws carry 0.92 J (T28 replay: 0.88 J).
  - What is left of the account–ledger difference is 0.38 J of quadrature (T28 replays: 0.03 J). That is no longer "unexplained", but neither is it zero.
- This round's ledger change (section 5) books the anchors and the tendon lines. **(judgement)** Most of the residual's fall from −0.37 to −0.05 J is that, because the tendon lines' forces had been landing in it.

## 9. Checks

- **Workspace tests** (measure profile, no `cuda`, `--no-fail-fast`, before the owner's review): **1,626 passed, 84 failed, 165 ignored**, against T29's 1,626 / 82 / 165. The two more were default pins this round's defaults broke, not results:
  - `tissue_arm::tests::the_internal_tendons_carry_the_fibres_that_have_ended_by_default` asserted the sampled fills;
  - `tissue_muscles::the_bodies_build_the_same_way_every_time` expected bound insertion nodes on biceps's long head, which the anchor holds instead.

  Both now pin T30's defaults (`8341927a`), and both pass when rerun. The other 82 are the base's (in this round's binaries `tissue_muscles` fails `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` as in F1 and T29, and `tissue_fat_pads::…the_built_pads_hold_the_nine_donors_volume_in_m3s_levels`). `tissue_belly` fails its two base tests.
- **After the review's changes:** `biomech`'s tissue unit tests 155 passed; `tissue_interface::a_sliding_interfaces_press_and_opening_are_kept_apart` (new) passes; the curl's test was not run again (no curl was authorised), so its split assertions are built and unexercised on a whole curl.
- **Clippy** (measure, workspace, all targets, `-D warnings`): clean without and with `biomech/parallel,biomech/cuda`, after one `type_complexity` in this round's belly-by-thirds print was fixed by the alias `StationRow`.
- **`arm_builder --check`:** first failed, because the shape relaxation built its bodies with the new defaults. It is now pinned to the bindings the committed shapes were relaxed with (origins through whole cubes, no anchored insertions), as lane F1 pinned its fills, and `tissue.json` matches a fresh build. `models/arm/tissue-report.md`, which describes the bodies as built by default, was regenerated for T30's defaults (exact fills; biceps's long head with no bound insertion nodes). The check then passes.
- **`python3 tools/book/sources.py check`:** 2,736 sources ok.
- **`./book/build.sh`** (under the lock, the main checkout's `.tools`): written; the base's warnings (an unclosed `<run>` in `appendix/sources.md`, the search index's size).
- **`node tools/labcheck/labcheck.mjs`:** 113 laboratories, 0 failed.
- **`cargo fmt --check`** is not clean across the workspace, in base files as well as this round's; not changed here.

## Sources read for this round

New in the registry (`reference/sources/t30.toml`):
- `li2005tong`, read in full;
- `bachoura2013`, abstract;
- `jobin2009`, abstract.

Also cited from the registry: `murray2000`, `murray2002`, `freylaw2012`, `pinter2010`, `athwal2007`, `cho2011`, `olewnik2018`, `abrams2005`, `sugisaki2010`, `loren1995`, `gray1918`.
