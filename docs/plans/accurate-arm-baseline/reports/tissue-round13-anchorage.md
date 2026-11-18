# Tissue round 13: where the tissue bodies are anchored, on the default (atlas) path

Round of 2026-11-18, lane A1, on branch `worktree-agent-ab4564453e7c6294d` (from `feature/accurate-arm-baseline` at `f7f60017`; `9fa748ea`, with P21, merged before hand-back). The owner approved it the same day under the rule that **the model must anchor and let slide as the anatomy does**. Round P18 (`p18-volume-moment.md`) found that the long head of biceps' `held_on = ["humerus"]` rule bound nodes of its belly and distal tendon to the humerus, and fixed it on the volume's surfaces only. This round:

1. applies that fix to the default path;
2. audits every body's bindings on the default path against the measured attachments, fixes what the evidence says is wrong, and weighs binding by area (with P21's finding on the long head of triceps);
3. re-records the 2 kg curl.

**Labels.** "Measured" is a number this round's runs or scripts printed (section 7). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Wall times were taken at machine loads of 5–13 (other agents' runs) and are for the record only.

## Summary

| | Before (base `f7f60017`) | After this round |
|---|---|---|
| Long head of biceps on the humerus | the tendon in the groove, plus 6 nodes of the belly's first station (P18) | the tendon of origin only (`held_tendon_of_origin_only`, now on both paths) |
| Lateral head of triceps, origin | 32.2 cm², 58–241 mm above the epicondyles. This is the fibre-span rule's area, which crosses the radial nerve's groove and runs below it | **17.2 cm², 123–241 mm**: above the groove (`gray1918`, `carlan2007`). This is round 12's band, now committed |
| Brachioradialis, insertion | its far 15 mm of contact, 3–16 mm from the radial styloid's tip, on the styloid process | **17–31 mm** from the tip, on the base of the styloid (`gray1918`; `koh2006`, a lead) |
| Medial head of triceps, origin | fibre-span rule, 30.0 cm² | unchanged. A band below the groove was tried and **failed** (section 3.3) |
| Binding by area | — | a toggle, `TISSUE_BIND=area` (`BodySettings::bind_by_area`), off |

1. **Step 1, the long head of biceps.** `arm_builder` now writes `held_tendon_of_origin_only` for every muscle with a held area, on both surfaces. On the atlas this drops the nodes bound at the belly's start: 92 nodes are now bound to the humerus through the held area.
   - Setup and 12 steps: 3.789 N·m at 19.3777°, against 3.791 N·m at 19.3799° on the base (−0.002 N·m).
2. **Step 2, the audit (section 2).** The nine bodies have 19 bound areas. Three were bound where the anatomy has no attachment, and all three are fixed:
   - the long head's belly start (step 1);
   - the lateral head of triceps, over and below the radial groove. That is 15 cm² of bone the head does not arise from, and on the nerve's strip the radial nerve lies on the periosteum and slides (R18f section 5);
   - brachioradialis, on the styloid's tip.

   Section 2.3 lists the real attachments that are missing. None could be added with the bodies the model has: no forearm fascia, no capsule body, no septa, and one fibre length per body.
3. **The lateral head now follows its line muscle.** Alone and relaxed it pulls 35.9 / 47.1 N at 90 / 110°, against its line muscle's 34.6 / 47.3 N. The base pulled 88.0 / 127.7 N, 2.5–2.7 times the line muscle.
4. **The 2 kg curl, re-recorded (section 5): MET.**

   | | P17 | This round |
   |---|---|---|
   | Peak | 110.5° | 110.3° |
   | End, off 110° | 0.29° | 0.21° |
   | Largest stray | 1.86° | 1.56° |
   | Moment at the end | 6.72 N·m | 6.85 N·m |
   | Newton iterations | 5,318 (9.3 a solve) | **4,942 (8.1 a solve)** |
   | Steps | 794 s | 887 s (at load 10) |

   Contact: 0.39 mm into bone and 0.40 mm between paired muscles, which passes; P17 had 0.38 and 0.39 mm. Folds 395, against P17's 507.
5. **Binding by area is supported, and built as a toggle (section 4).** The vertex rule's count of bound nodes depends on the triangles' density. On the same footprint and lattice, cutting the atlas triangles in four binds up to 32 % more nodes; the volume's 2 mm triangles move none.
   - Binding the corners of each cube that holds at least 0.1 of a cube face of footprint area makes the two surfaces agree: brachialis origin 187 and 187 nodes, against 141 and 208 by the vertex rule.
   - **P21's long head of triceps:** half active in the atlas pose it pulls **0.852** of its line muscle on the rebuilt tissue with the default binding, against 0.819 at base. It pulls **0.873** with `TISSUE_BIND=area`. `a_muscle_held_at_both_ends_pulls…` now passes on either binding, by 0.002 on the default.
   - **Recommended:** run the curl with the toggle, then make it the default.

## 1. Step 1: the long head's tendon of origin only

`crates/arm_builder/src/tissue.rs`: `definition.held_tendon_of_origin_only = !definition.held.is_empty()` (was `source.is_volume() && …`). `models/arm/tissue.json` gains one line for `biceps_long`. The P18 regression test is renamed `both_surfaces_bind_the_long_head_to_the_humerus_only_by_its_tendon_of_origin` (`crates/biomech_arm/tests/volume_moment.rs`). It now checks the atlas's body as well: no node is bound to the humerus beyond the belly's first station.

Measured with `solver_cost.rs`, setup and 12 steps, today's defaults, 8 threads:

| Tissue | Iterations: first balance / turn / 12 steps | Step 12 | Wall |
|---|---|---|---|
| base (`f7f60017`) | 206 / 1,203 / 171 | 19.379874°, 3.791259 N·m | 3:28 |
| step 1 | 228 / 1,172 / 227 | 19.377712°, 3.789293 N·m | 4:02 |
| **final (steps 1 and 2)** | **208 / 1,547 / 150** | **19.396843°, 3.784106 N·m** | 5:59 |
| tried: with the medial band (section 3.3) | 173 / 2,179 / 165 | 19.396041°, 3.771103 N·m | 6:34 |

P17's 3.905 N·m, quoted in the brief, is the legacy path's (`TISSUE_PATH=legacy` with the old model; P17 section 6.1). On today's defaults the base gives 3.791 N·m, and this round moves it by −0.007 N·m. The turn to 20° costs 29 % more iterations (1,547 against 1,203), and the 12 steps 12 % fewer.

## 2. Step 2: the audit

### 2.1 Method

- **Vertex level.** `tools/research/tissue13/anchorage_audit.py` is pure Python; run it with `python3 -I`. It reads `tissue.json` and the atlas landmarks. For every bound vertex set it prints the area and where the set lies along its bone's axis, measured from the landmark the measured footprints are given from.
- **Node level.** `crates/biomech_arm/tests/anchorage.rs`, `audit_the_bound_nodes_of_every_body` (ignored), builds every body alone on 8 mm cubes, on both surfaces. For each bound area it prints:
  - the vertex rule's cubes and nodes;
  - how far the bound nodes lie from the footprint;
  - what an area rule would bind (section 4).
- **Compared against:**
  - R13a (distal attachments);
  - R18f sections 5–6 (where muscle is bonded to periosteum and where it slides);
  - the footprint tables `reference/measurements/i_elbow_attachment_footprints.csv`, `i_multi_arm_muscle_footprints_r10b.csv` and `i_multi_elbow_muscle_footprints_round3.csv`.

### 2.2 Every bound area against the anatomy (atlas, after this round)

Distances are in mm along the bone's axis:
- **humerus:** up from the middle of the epicondyles; the head's centre is at 266.9;
- **ulna:** from the olecranon tip;
- **radius:** from its proximal end; the styloid tip is at 238.4.

| Body, end | Bound | Where (mm) | Measured or described | Verdict |
|---|---|---|---|---|
| biceps long, origin (scapula) | 1.16 cm² | supraglenoid tubercle | labral footprint 11 × 3 mm (`nguyen2026-lhb`, full) | larger than measured. The scapula does not move in these motions, so this has no effect **(judgement)** |
| biceps long, held (humerus) | 18.4 cm², 92 nodes | 162–289 | the tendon lies in the intertubercular groove inside a synovial sheath, so it **slides** (R18f section 5; R18g) | kept bound while the shoulder is held, as `tissue-spec.toml` chose; tendon of origin only since step 1. A known deviation (section 6) |
| biceps long, insertion (radius) | 1.39 cm² | 26.5–41.4 | the footprint starts 23 mm below the articular margin and is 18.7–22 mm long, 108–156 mm² (`athwal2007`, `hutchinson2008`, `forthman2008`, `cho2011`; abstracts) | agrees |
| biceps short, origin | 0.45 cm² | coracoid | conjoint tendon footprint 48.9 mm² (`chahla2018`, full, n = 10) | agrees |
| biceps short, tied to the long head | 3.89 cm² | 20 mm above the elbow | the heads join above the elbow (`gray1918`) | agrees |
| brachialis, origin | 35.9 cm² | 73.5–169.5 | lower half of the front of the humerus, from the deltoid insertion to 2.5 cm above the articular margin (`gray1918`). The deltoid tuberosity lies 81.8 mm above the brachioradialis's origin (round-3 table), at about 176 mm here *(our arithmetic)* | the top agrees. **The lowest 45 mm are missing** (fibre-span rule; section 2.3) |
| brachialis, insertion | 4.20 cm² | 35.9–59.6 | measured footprint (`cage1995`, `kamineni2015-brachialis`, `cucchi2022`) | agrees (committed footprint) |
| brachioradialis, origin | 4.11 cm² | 43.8–94.2 | upper two-thirds of the supracondylar ridge (`gray1918`), above ECRL's origin (`bernholt2020`). Its top at 176 − 81.8 = 94 mm *(our arithmetic)* | agrees |
| **brachioradialis, insertion** | was 1.76 cm², 3–16 mm from the styloid tip; **now 1.61 cm², 17.4–31.2 mm** | 207–221 | "into the lateral side of the base of the styloid process" (`gray1918`, full). 17 mm from the tip, 15 mm long, 11 mm wide (`koh2006`, abstract) | **fixed** (section 3.2) |
| pronator teres, origin | 5.03 cm² | −15 to 17 | the medial epicondyle and the ridge above it (`gray1918`; round-3 footprints) | agrees **(judgement)**. Its ulnar head, present in 86 % of limbs (`olewnik2018`, full), is not built |
| pronator teres, insertion | 1.01 cm² | 106–122, i.e. 0.45–0.51 of the radius | "middle of the lateral surface" (`gray1918`) | agrees |
| ECRL, origin | 4.61 cm² | −6.5 to 46.6 | lower third of the ridge, up to 45.2 mm; 451 mm² measured (`bernholt2020`, full) | agrees |
| ECRL, insertion | 0.70 cm² | base of the 2nd metacarpal | `gray1918` | agrees (the hand is rigid) |
| triceps long, origin | 5.61 cm² | infraglenoid tubercle | 31.2 mm wide dorsally (`nasu2019`, full) | agrees **(judgement)** |
| the three triceps insertions | 2.55 / 1.62 / 6.77 cm² | 7.5–21.1 | the capsule reaches 7.4 mm (`wegmann2022`); footprint height 16.6 mm (`kamineni2024`) | agree (committed footprints) |
| **triceps lateral, origin** | was 32.2 cm², 57.7–241.2; **now 17.2 cm², 123.2–241.2** | | the back of the shaft above the radial groove (`gray1918` pp. 211–212, 444). The radial nerve lies on the bone from 109 to 171 mm above the lateral epicondyle (`carlan2007`) | **fixed** (section 3.1) |
| triceps medial, origin | 30.0 cm² | 54.6–206.8 | below the groove, down to 2.5 cm above the trochlea (`gray1918`) | bound above the groove and on the nerve's strip (11.8 cm² by round 12's band); **its lowest 25 mm are missing**. A fix was tried and failed (section 3.3) |

**At node level,** every bound node lies within one cube of its footprint, by construction:
- the mean distance to the nearest footprint vertex is 5.3–7.7 mm;
- the largest is 7.4–13.7 mm; a cube's diagonal is 13.9 mm;
- this holds on both surfaces.

No body binds a node through a footprint that lies elsewhere.

### 2.3 Real attachments the model does not have

| Missing | Evidence | Why it is not built here |
|---|---|---|
| Brachialis origin over its lowest ~45 mm (from 73.5 down to 25–30 mm above the epicondyles); the medial head's lowest ~25 mm | `gray1918`; R13a sections 1–3 | Bound there, the fibres from origin to insertion are a few centimetres long and stretch far past their optimum. In rounds 9, 10 and 12 the relaxed medial head pulled 15–22 times its line muscle. Needs per-region fibre lengths, or the articularis as its own body (R13a ranks 2–4) |
| Bicipital aponeurosis (lacertus fibrosus), into the deep fascia of the forearm | 4.5–6.2 cm long, 0.5–2.6 cm wide (`caetano2018`, full, 58 arms). A lead that it halves the biceps's flexion moment arm beyond 80° (`miller2025`, abstract) | No forearm fascia body. **The most consequential gap at the curl's end at 110° (judgement)** |
| Brachioradialis tendon bound to the antebrachial fascia | `koh2006` (abstract) | No forearm fascia |
| Pronator teres, ulnar head | present in 86 % of 50 limbs (`olewnik2018`, full) | The line model has the humeral head only (lane C's `arm.json`) |
| Septal origins: brachialis and both triceps heads from the intermuscular septa; brachioradialis from the lateral septum | `gray1918`; R10a | The round-9 septa are not in the committed model (round 10) |
| Deep fibres of brachialis, and the articularis cubiti, to the joint capsules | `kamineni2015-brachialis` (19 of 50 elbows); `benes2024`, `tubbs2006subanc` (proposed ids); R13a section 1.3 | No capsule body (round 12) |

## 3. Step 2: the fixes

### 3.1 The lateral head of triceps above the radial groove (committed)

- **Spec:** `[radial_groove]` and the lateral head's `[[origin_bands]]` in `tissue-spec.toml` lose their `option`. `crates/arm_builder/src/tissue.rs` already built the groove whenever a wanted band needed it.
- **Bound:** 17.2 of the head's 33.2 cm² of contact.
- **Left free:**
  - 6.7 cm² on the strip along the nerve;
  - 9.3 cm² below the groove, where the head lies on the medial head and the septum, as round 12 measured.
- **Sources:** the band and its sources are round 12's. `carlan2007` is now in the registry; the spec's entries still name it in their notes.
- **Option:** `triceps_origins` still builds round 12's medial band as before.

**Validation.** The owner's rule makes a part default once it is validated. Here the head was measured relaxed and alone on 8 mm cubes (`tissue_muscles.rs`, `measure_the_passive_elbow_moment_of_every_muscle`):

| Elbow | lateral head, base | **after** | its line muscle |
|---|---|---|---|
| 11.9° | 9.0 N | 10.1 N | 13.7 N |
| 50° | 37.9 N | 20.5 N | 20.6 N |
| 90° | 88.0 N | 35.9 N | 34.6 N |
| 110° | 127.7 N | 47.1 N | 47.3 N |

### 3.2 Brachioradialis on the base of the styloid (committed)

- **Spec:** in `tissue-spec.toml` the insertion becomes the whole contact with the radius (`region` "footprint"), cut to a new footprint.
- **Landmark:** the footprint is measured from a new landmark, `radial_styloid_tip`, along the radius's axis from the styloid tip toward the centre of the radial head (`crates/arm_builder/src/tissue.rs`).
- **Footprint:** it starts at 17 mm and is 15 mm long. Both values are *chosen from a lead* (`koh2006`, abstract), as the brachialis's start already is from `cage1995`. Gray's "base of the styloid" (full text) agrees in direction.
- **Result:**
  - atlas: 42 of the 222 contact vertices kept, 161 of 707 mm², 17.4–31.2 mm from the tip;
  - volume: 65 vertices, 221 mm², 17.0–32.0 mm.
- **Effect:** relaxed, brachioradialis pulls 47.3 / 29.8 / 11.6 / 5.8 N at 11.9 / 50 / 90 / 110°. The base pulled 50.3 / 31.4 / 12.0 / 6.1 N, and its line muscle pulls 59.3 / 36.8 / 15.1 / 10.0 N. The body is 16–18 mm shorter along its fibres.

### 3.3 Tried and failed: the medial head bound only below the groove

The band bound the medial head below the nerve's strip and then applied the fibre-span rule as before. It is built with a new field, `fibre_span`, of `OriginBandSpec`.

- **Bound area:** 18.2 cm² (54.6–118.3 mm), against 30.0 cm².
- **Relaxed pull:** alone, it pulled 20.5 / 26.3 N at 90 / 110°, against its line muscle's 16.6 / 21.8 N. That is 1.2 times; R14a's pass mark is about twice.
- **Curl:** met its claim, with peak 110.5°, end 0.29° off, stray 1.58°, and 7,761 iterations (9.7 a solve).
- **Failure:** the freed upper part of the medial head lay **8.6 mm inside the short head of biceps at the curl's start, and up to 12.8 mm during it** (`measure_where_the_recorded_bodies_overlap`). The contact does not keep that pair apart; 19 pairs are kept apart. On the base's recording the overlap is absent.

The band is left out, and the spec keeps the entry commented out with this note. Making it work needs that pair kept apart, and a look at why the atlas puts the medial head's upper part on the far side of the groove. A different bond is not the fix.

## 4. Binding by area

The vertex rule binds the eight corners of every cube that holds a footprint vertex. On the atlas's sparse triangles a broad footprint leaves some cubes without a vertex; on the volume's 2 mm triangles it leaves none.

Measured with `anchorage.rs`, final tissue, 8 mm cubes; counts are nodes:

| Bound area (atlas / volume) | atlas: vertex rule | atlas, triangles cut in four | volume: vertex rule | volume, cut in four | atlas: area ≥ 0.1 face | volume: area ≥ 0.1 face |
|---|---|---|---|---|---|---|
| brachialis origin (35.9 / 37.7 cm²) | 141 | 164 | 208 | 208 | 187 | 187 |
| brachialis insertion (4.2 / 4.9 cm²) | 36 | 36 | 44 | 44 | 34 | 38 |
| triceps lateral origin (17.2 / 19.7 cm²) | 106 | 112 | 142 | 142 | 114 | 128 |
| triceps medial origin (30.0 / 29.2 cm²) | 132 | 174 | 216 | 219 | 220 | 196 |
| triceps long insertion (2.55 / 2.26 cm²) | 28 | 28 | 22 | 24 | 20 | 22 |
| biceps long, held (18.4 / 24.4 cm²) | 127 (92 on tendon) | 149 | 279 (121 on tendon) | 281 | 171 | 232 |
| biceps long insertion (1.39 / 2.30 cm²) | 12 | 12 | 33 | 33 | 16 | 22 |
| pronator teres origin (5.0 / 5.0 cm²) | 39 | 44 | 45 | 45 | 47 | 43 |
| ECRL origin (4.6 / 5.2 cm²) | 48 | 50 | 58 | 58 | 44 | 46 |

What the table shows:
- **Density alone moves the vertex rule.** Cutting the triangles in four changes neither the shape, nor the footprint, nor the lattice. On the atlas it adds up to 32 % (medial head 132 → 174; brachialis 141 → 164). On the volume it adds nothing, because the volume's density has converged.
- **The area rule removes that dependence.** It binds the corners of each cube that holds at least 0.1 of a cube face (6.4 mm²) of footprint area. Where the two footprints agree in area, the two surfaces then agree within 0–12 %. The vertex rule differs by up to 48 % on the same footprints (brachialis origin 141 against 208; medial head 132 against 216). The rest of the difference follows the footprints' own areas (biceps insertion 1.39 against 2.30 cm²).
- **Other thresholds do worse.** "Any area" over-binds slivers (brachialis origin 221 / 232 nodes). A quarter of a face under-binds small insertions (12 nodes for 1.4 cm²).

**Built as a toggle** (the owner's rule):
- `BodySettings::bind_by_area: Option<f64>` (`crates/biomech_arm/src/tissue_arm.rs`), with the rule itself in the new module `crates/biomech_arm/src/tissue_binding.rs`;
- selected by `TISSUE_BIND=area[:share]` in `tissue_muscles.rs` and `tissue_lift.rs`;
- off by default. With it off the code path is the previous expression, and the curl and the 12 steps above ran with it off;
- it binds ends on bone and the held area. Ties to another muscle keep the vertex rule.

**P21's long head of triceps.** The test is `a_muscle_held_at_both_ends_pulls…`, half active, body pull over line pull:

| | atlas pose (11.9°) | 60° |
|---|---|---|
| base (P21) | 0.819 (fails, limit 0.85) | 0.902 |
| this round, vertex rule | **0.852** (passes) | 0.926 |
| this round, `TISSUE_BIND=area` | **0.873** (passes) | 0.952 |

The pass on the default binding comes from the rebuilt shapes, not from a fix. The builder relaxes the overlap with the new ends bound, and that moves the long head's surface too, with 28 insertion nodes against P21's 38. The test's margin is 0.002. With the area rule the long head binds 20 insertion nodes on the atlas and 22 on the volume, and pulls 0.873. That supports P21's diagnosis that the ratio follows the discretisation of the binding, and binding by area makes it less sensitive to it **(judgement)**.

**Recommendation:** run the 2 kg curl with `TISSUE_BIND=area`. If it holds, make it the default and rebuild `tissue.json`, because the builder's overlap relaxation binds through the same code. It was not made the default here: the fibre field is solved from the bound nodes, so the toggle also moves fibre directions and stations, and that needs its own curl.

## 5. Step 3: the 2 kg curl on the new default

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`: 8 threads, `nice -n 10`, today's defaults. The recording was rewritten to `models/arm/recordings/elbow-curl.kenrun` (2,015,408 bytes). The stress file (8.6 MB) is kept locally in `tmp/runs/round13.kenstress` and is not committed.

| | P17 (committed before) | **This round** | Tried: with the medial band |
|---|---|---|---|
| Claim | MET, 110.5°, 0.29° off | **MET, 110.3°, 0.21° off** | MET, 110.5°, 0.29° off |
| Largest stray (from the move's start) | 1.86° | **1.56°** (0.88° in the lead-in) | 1.58° |
| Moment at the end (tissue) | 6.72 N·m | **6.85 N·m** | 6.74 N·m |
| Newton iterations (a solve) | 5,318 (9.3) | **4,942 (8.1)** | 7,761 (9.7) |
| Steps / whole run | 794 s / 969 s | 887 s / 1,167 s (load 10) | 1,319 s / 1,677 s (load 12) |
| Into bone; between paired muscles | 0.38; 0.39 mm | **0.39; 0.40 mm (passes)** | 0.40; 0.40 mm |
| Deepest overlap of unpaired surfaces | — | 2.02 mm (biceps long in brachioradialis) | **12.84 mm** (medial head in the short head) |
| Folds (near origins) | 507 (311) | **395 (207)** | 407 (228) |
| Fibre work; work on the skeleton | 13.97; 11.11 J | 12.90; 11.10 J | 12.73; 11.11 J |
| Peak memory | — | 434 MB | 511 MB |

At the end, the relaxed lateral head pulls 59.3 N against its line muscle's 44.1 N in the same state. The flexors' activations at the end are 0.33–0.44, against the line model's 0.16–0.20. The controller's estimate of the model's error at the end is −9.69 N·m.

## 6. For the owner

1. **The long head's tendon in the groove is still bound.** Anatomically it slides in a synovial sheath (R18f section 5, R18g). The spec binds it while the shoulder is held, because the contact of an older solver could not balance the thin tendon. Retry with today's solver before the shoulder moves.
2. **The medial head of triceps** is still bound by the fibre-span rule:
   - over 11.8 cm² above the groove and on the nerve's strip, which the anatomy leaves free;
   - without its lowest 25 mm.

   Both fixes fail on today's model (section 3.3; round 12).
3. **Binding by area** (section 4): approve a curl with `TISSUE_BIND=area`, and its adoption if the curl holds?
4. **The lacertus fibrosus** is the largest missing attachment for elbow flexion beyond 80° (section 2.3). It needs a forearm fascia.
5. **`a_muscle_held_at_both_ends_pulls…` passes by 0.002** on the rebuilt tissue. Its comment still quotes 0.88 / 0.93, which were measured before M-A and I46. That comment is not changed here (P21 section 2).

## 7. Runs and checks

| Run | Command (all `cargo test --profile measure --features biomech/parallel -p biomech_arm`) | Wall |
|---|---|---|
| 12 steps, base / step 1 / with medial band / final | `--test solver_cost -- --ignored measure_the_curl_setup_and_its_first_steps` | 3:28 / 4:02 / 6:34 / 5:59 |
| curl with the medial band (tried) | `--test tissue_lift -- --ignored measure_the_tissue_elbow_curling_a_two_kilogram_weight` | 27:59 |
| **curl, final (recorded)** | same, `TISSUE_STRESS_OUT=tmp/runs/round13.kenstress` | 19:37 |
| folds and overlaps, both recordings | `--test tissue_lift -- --ignored measure_folds_in_the_recorded_curl measure_where_the_recorded_bodies_overlap` | 1 min |
| passive pulls, base / tried / final | `--test tissue_muscles -- --ignored measure_the_passive_elbow_moment_of_every_muscle` with `TISSUE_MUSCLES`, `TISSUE_ANGLES=11.9,50,90,110` | under 1 min |
| long head held at both ends, default / `TISSUE_BIND=area` | `--test tissue_muscles a_muscle_held_at_both_ends` | 10 s |
| audit | `--test anchorage -- --ignored`; `python3 -I tools/research/tissue13/anchorage_audit.py` | 2 s |

**Checks, after merging `9fa748ea`:**
- workspace tests (measure profile): 1,174 passed and 3 failed, all known (wrist strength, supraspinatus fibre range, the atlas 2 kg curl of the line model). `a_muscle_held_at_both_ends…` now passes;
- `interfaces_remesh.rs` had its expectations updated, because the long head's relaxed surface moved; the chapter's numbers are in `book-pass-numbers.md`;
- clippy is clean;
- `arm_builder --check` and `--volume --check` pass;
- `sources.py check` passes. The register's key for the brachioradialis origin footprint is now `footprints[brachioradialis.origin]`, and the insertion has new entries;
- `./book/build.sh` built;
- labcheck: 100 laboratories, 0 failed.

**Tests added:**
- `anchorage::the_atlas_bodies_are_bound_where_their_attachments_are_measured`: the lateral head's origin lies above 100 mm, and brachioradialis's insertion 17–32 mm from the styloid tip;
- `volume_moment::both_surfaces_bind_the_long_head…`;
- the ignored audit.

## Sources

**Registry ids:** `gray1918`, `carlan2007`, `koh2006`, `athwal2007`, `hutchinson2008`, `forthman2008`, `cho2011`, `chahla2018`, `nguyen2026-lhb`, `nasu2019`, `bernholt2020`, `olewnik2018`, `caetano2018`, `miller2025`, `cage1995`, `kamineni2015-brachialis`, `cucchi2022`, `wegmann2022`, `kamineni2024`.

**Proposed and still unregistered** (from R13a and R14a): `benes2024`, `tubbs2006subanc`.

No new sources.
