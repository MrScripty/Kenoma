# Own-mesh round 2b: stage 2's checks finished, and stage 1b, the hand bones of the nine MULTIS donors

Written on 2026-11-28 by the own-mesh lane, on branch `worktree-agent-aa9406b8b80df46c9` (fast-forwarded to `feature/accurate-arm-baseline` at `26fc146d`). CPU limit 45 W throughout; the machine carried other lanes' load (load average 13–22 on 24 threads), so wall times below are indicative only. No Rust, model, builder, book or proof file was changed. No helper was used. Stage 3 was not started (the owner's two questions are open, `ownmesh-stage2.md` section 6).

**Labels.** **Computed here** marks `tools/research/ownmesh2b/` and `tools/research/ownmesh2/`; every number below is in `tools/research/ownmesh2b/out_tables.txt` (hand) or `tools/research/ownmesh2/out_tables.txt` (stage 2). **Constructed** marks a rule chosen here; **(judgement)** a reading of the evidence.

**What is committed** (the owner's rule of 2026-11-28, now in the common brief): the scripts, the derived tables (`out_tables.txt`, `ownmesh2b_bones.csv`, `ownmesh2b_spaces.csv`) and per donor the frames, landmarks, checks and joint spaces (`out/d<d>_hand.json`, `out/d<d>_spaces.json`; 0.5 MB). **The 243 hand meshes are not committed**: no crate or the builder reads them yet. They are in `local/research-data/ownmesh2b/meshes/` (28 MB, each with MULTIS's CC BY 4.0 credit in its header), with the crops, labels and check images. `run.sh` rebuilds them.

## Summary

1. **Stage 2's checks are finished.**
   - The measurement check ran on every donor's fit and on three donors' surfaces.
   - `bone_shape -- . --check` rebuilt all seven files byte for byte ("all 7 files identical", 400 s).
   - The crate's 14 tests pass.
   - The workspace tests show 24 failures in 17 test files. All are in model tests that this lane did not touch; section 6 lists them.
2. **The hand bones resolve.** 223 of the 243 bone-donor cases pass the stated checks (27 bones × 9 donors):
   - carpals: 67 of 72;
   - metacarpals: 45 of 45;
   - proximal phalanges: 44 of 45;
   - middle phalanges: 30 of 36;
   - distal phalanges: 37 of 45.
   - **The method:** Andreassen 2026's three CT hands (`andreassen2026data`) are registered bone by bone onto each donor and used as the prior. The prior gives one large seed per bone, and a watershed on the CT places every boundary.
   - **Why the other 20 fail:** a seed misplaced relative to its bone, or a bone absorbing its neighbour. The pisiform takes the hamate's hook in 005, and 012's fit fails. Donor 010's flexed fingers fail too.
   - No case fails for field of view: every hand is whole in the scan (stage 1).
3. **Joint spaces:** all 18 of the joint fit's pairs, in every donor, read on the CT's own half-maximum edge (sections 3–4).
   - **The CT's limit:** the narrowest joints are fused at that level in up to 8 of 9 donors. These are the distal row's joints (trapezium–trapezoid 4 of 7, capitate–hamate 3 of 8), triquetrum–hamate (2 of 8) and the DRUJ (8 of 9). Their contact lies below the 0.6 mm slices.
   - **Where MULTIS agrees with Andreassen, raw against raw:** the wide spaces (lunate–ulna 3.06 ± 1.01 mm against 2.04–4.71; triquetrum–capitate; lunate–hamate; pisiform–hamate), scaphoid–lunate (1.29 ± 0.40 against 0.61–2.11) and lunate–radius (1.37 ± 0.34 against 0.78–1.55).
   - **The narrow articular joints read 0.5–0.9 mm wider than in Andreassen's 0.2 mm photon-counting CT.** For example, lunate–triquetrum is 1.34 ± 0.29 against 0.52–0.78. The CT rule differs, so these readings cannot be pooled.
4. **The like-for-like correction** runs joint round 19's rules (`ct_bias.py`) on the MULTIS spaces themselves.
   - MULTIS's own intercarpal bias is 0.39 mm, against Andreassen's 0.98. Its per-surface radiocarpal bias is 0.05 mm, against 0.30.
   - With its own bias, every MULTIS window overlaps joint round 20's window for the same pair.
   - For the cartilage-type joints, the centres agree by construction and the windows are wider (n 9 against 3, and the wrists' postures vary).
   - For the wide spaces, the windows are independent and overlap.
   - **A shortcut that is not like for like:** adding Andreassen's bias to the MULTIS readings puts 0–2 of n inside the narrow joints' windows. That bias corrects Andreassen's CT rule, not this one.
5. **Posture.** The nine wrists lie in 20° mean ulnar deviation (9–29°) and flexion −11 to +38°, in the radius frame (`hand_spaces.py`). Andreassen's static wrists are near neutral. This is a confounder for every comparison of spaces.

## 1. Stage 2's checks (`ownmesh-stage2.md` section 8)

- **Measurement check** (`measure_shapes.py . mesh:008 fit:012 mesh:012 fit:005 fit:006 fit:007 fit:009 fit:010 fit:011`, then `check_tables.py --write`; 15–20 min per case under the session's load):
  - The fits reproduce the voxel readings on every length and width within 0.7 mm. The largest |fits − voxels| over nine donors:
    - H1: 0.44 mm;
    - TEW: 0.67 mm;
    - ulna M1: 0.37 mm;
    - radius M1: 0.43 mm;
    - ulna − radius: 0.54 mm.
  - The fits' mean ± SD equals the voxels' within 0.25 mm on all of them:
    - H1: 324.1 ± 33.6 against 324.0 ± 33.6 mm;
    - ulna − radius: 17.65 ± 2.57 against 17.40 ± 2.48 mm.
  - **Fit − surface on 004, 008, 012:** ≤ 0.31 mm on every length and elbow relation. There are two exceptions:
    - the head sphere radius: −0.44, −0.92, −0.53 mm;
    - the posture-dependent styloid and rim relations: up to 1.54 mm (radial styloid, 012).
  - **The mean shape against the fits (in the fits' SDs):** within ±0.4 SD everywhere except four relations:
    - the two ulnar styloid rules: −1.10 and −1.43 SD;
    - the radial styloid beyond the rim: −1.29 SD;
    - the radial distal-shaft-axis styloid: −1.34 SD.
  - This confirms stage 2's finding that averaging blunts the styloids. The notch arc is −0.76 SD.
  - Committed: `tools/research/ownmesh2/out/`, `out_tables.txt`, `ownmesh2_measures.csv`.
- **`cargo run --profile measure -p bone_shape --bin bone_shape -- . --check`:** "all 7 files identical". It took 237 s (humerus), 90 s (ulna) and 73 s (radius) at 45 W under load. Stage 2's committed shape models therefore reproduce.
- **`cargo test --profile measure -p bone_shape`:** 14 passed, 0 failed.

## 2. Stage 1b: the hand bones (`tools/research/ownmesh2b/`)

### 2.1 Why stage 1 could not separate them, and what was changed

- **Stage 1's finding:** one intensity merge level cannot both split the distal carpal row and keep the osteopenic epiphyses whole (`ownmesh-stage1.md` section 2.3).
- **A second finding here:** the insides of these bones are often darker than the bright bridges across their joints.
  - On donor 004, with small seeds (40 % of each bone's inner depth), the watershed gave the distal half of the capitate to the trapezoid. The trapezoid's front crossed a bright contact before the capitate's own front crossed its dark trabecular waist.
- So the prior must supply each bone's extent, not only a point in it, and the CT must still place each boundary.

### 2.2 The rule (constructed; scripts' docstrings)

1. **Crop** (`crop.py`): the hand and the distal 45 mm of the forearm, from the CT and stage 1's labels.
2. **Prior** (`register.py`): each of Andreassen's three participants is placed on the donor. Their 27 hand bones, radius and ulna come from static CT (0.2 mm photon-counting CT), read from git-ignored `local/research-data/andreassen2026/` (the merged owner's rule took them out of git) and sha256-checked against the committed manifest. The steps:
   - **The radius.** Started from the donor's stage-1 ISB radius frame, at scales 1.0, 1.15 and 1.3 and turns of −40° to 40° about its axis; similarity ICP (`besl1992icp`, with `umeyama1991`'s closed form).
     - From scale 1 alone, the largest donor's radius stopped at a share of 0.54 (scale 0.98). From 1.3 it reached 0.83 (scale 1.24).
   - **The distal row with metacarpals 2–5 as one body.** The outer surfaces only (vertices more than 1.5 mm from any other bone), so joint faces that a fused donor joint does not show are left out. There are 105 starting postures: flexion ±45°, deviation ±30° and axial turn ±20°.
   - **The proximal row as one body.**
   - **Each carpal alone.** Rigid, from 17 small turns. The score is the share within 1 mm, less twice its overlap with the carpals already placed.
   - **Each ray in turn.** The metacarpal first, then each phalanx about the head of the bone before, at 0–100° in 8 directions.
3. **Seeds** (`hand_segment.py`): per bone, the participant whose registered bone fits best. The seed is that bone's inside at least 1.5 mm deep (40 % of the inner depth in bones thinner than 7.5 mm), kept 1 mm away from other seeds.
4. **Watershed** (`beucher1993watershed`, through scikit-image):
   - it runs on the negated CT (Gaussian 0.25 mm), 6-connected;
   - its domain is stage 1's hand voxels at or above 200 HU, without stage 1's fills (stage 1 filled each merged group whole, which closed joint spaces inside a group);
   - then each bone's holes are filled alone (stage 1's `filled`);
   - the radius and ulna stay as stage 1 left them.
5. **Checks** (`tables.py`, constructed thresholds). A bone is resolved when all of these hold:
   - the prior fits (share of its outer surface within 1 mm ≥ 0.6);
   - at least 70 % of the prior's inside lies in the label;
   - the volume against the prior's, divided by the donor's median of that ratio, is within 0.67–1.5;
   - the label is one piece (≥ 90 %).
6. **Meshes and frames** (`hand_mesh.py`). Stage 1's mesh rule at 0.8 mm edges; 243 meshes, closed and one piece; volume against voxels 0.85–0.99. Frames follow `wu-isb-upper-limb-2005` section 4.3 (read in the PDF this round):
   - **Carpals:** O at the volumetric centroid, as the ISB proposes. The axes are meant to be parallel to the radius frame in the neutral wrist; these wrists are not neutral. Each carpal therefore carries the radius-frame axes of its registered prior bone (Andreassen's near-neutral static wrist) through the prior's rotation (constructed).
   - **Metacarpals and phalanges:** Y from the head's centre (sphere fit, distal 6 mm) to the base's midpoint; O midway, at the section centroid; X volar, from the registered prior, made square to Y (constructed); Z = X × Y.
   - **Landmarks:** base midpoint, head centre and radius, proximal and distal ends, length.

### 2.3 Results (n 9: 4 F, 5 M, 39–65 y; `out_tables.txt` sections 1–2)

| Bone | Resolved | Failed (donor: reason) |
|---|---|---|
| Scaphoid, lunate, triquetrum, capitate | 9 of 9 each | – |
| Hamate | 8 | 007: label 1.55 × the prior's volume (took a neighbour's part) |
| Trapezium | 8 | 010: prior outside label, volume 0.53 |
| Trapezoid | 8 | 004: prior outside label, volume 0.60 |
| Pisiform | 7 | 005: volume 1.67; 012: prior fit, prior outside label. Check images: the hook of the hamate and the pisiform trade voxels (judgement) |
| Metacarpals 1–5 | 9 each | – |
| Proximal phalanges | 9, 9, 9, 9, 8 | Fp5 005: prior outside label |
| Middle phalanges 2–5 | 8, 8, 7, 7 | 010 in all four (prior outside label or volume); 008 Sp4; 005 Sp5 |
| Distal phalanges 1–5 | 9, 8, 7, 7, 6 | 008, 010 and 005: volume 1.5–10 (a tuft took the middle phalanx's head, or the reverse) |

- **Resolved bones' size (n 6–9; mean ± SD).** These are read at stage 1's 200 HU edge, so the volumes include its partial-volume rim (the donors' median label/prior volume ratio is 1.14–1.30):
  - Mc3 68.1 ± 5.1 mm long;
  - Mc2 71.3 ± 6.0 mm;
  - Fp3 48.0 ± 4.4 mm;
  - Sp3 30.3 ± 3.2 mm;
  - capitate 3,908 ± 1,118 mm³;
  - lunate 2,260 ± 714 mm³ (`ownmesh2b_bones.csv`).
- **Why bones fail** (judgement, from the check images of 004, 005 and 012 and the per-bone checks):
  - (i) **A misplaced prior:** donor 010's fingers are flexed hardest (wrist flexion 38°), and the chain search sets a middle phalanx on the wrong side of a joint.
  - (ii) **Small bones next to large bright contacts:** the pisiform and the hamate's hook, and the tufts of the distal phalanges.
  - The slice spacing (0.6 mm) is not the cause of a bone failing. It is the cause of the fused joint spaces (section 3).
  - No hand bone lies outside any scan's field of view.
- **Reproducible:** a rerun of donor 004 (`run.sh`, one thread for the linear algebra) gave identical labels (every voxel), and byte-identical `d004_hand.json` and `d004_spaces.json`.

## 3. Joint spaces (`hand_spaces.py`; `out_tables.txt` sections 3–5)

**The rule (constructed).** These are the joint fit's 18 pairs, read as `andreassen2026data`'s were: the least distance between the two bones' surfaces. Each bone's surface is the CT's level-L surface, with two adjustments:
- its own voxels deeper than 1 mm are raised above L, so its dark inside makes no inner surface;
- every voxel outside its label is held below L.

So the surface follows the CT's edge in the bone's outer millimetre, and the watershed's divide where the CT shows no gap. Further details:
- **The surface:** marching cubes (`lewiner2003mc`) on the native voxels; the distance is exact, vertex to surface both ways (`ericson2004rtcd`).
- **L_half:** half-way between the soft tissue (55–65 HU) and the carpal edge (95th percentile, 633–967 HU), so 346–512 HU by donor. This is the half-maximum edge of a blurred step.
- **Sensitivity levels:** 250 and 400 HU.
- **Fused:** a pair's labels touch through voxels at or above L on both sides. The CT does not resolve the joint there.

| Pair | MULTIS at L_half: n, mean ± SD (range), fused | Andreassen, joint fit's vertex rule | Andreassen, this surface rule |
|---|---|---|---|
| Scaphoid–lunate | 9, 1.29 ± 0.40 (0.71–2.01), 0 | 0.61–2.11 | 0.55–2.09 |
| Scaphoid–trapezium | 7, 1.29 ± 0.36, 1 | 0.41–0.75 | 0.34–0.72 |
| Scaphoid–trapezoid | 8, 1.22 ± 0.43, 0 | 0.22–0.53 | 0.18–0.52 |
| Scaphoid–capitate | 8, 1.27 ± 0.24, 1 | 0.36–0.55 | 0.34–0.49 |
| Scaphoid–radius | 9, 1.59 ± 0.47, 0 | 0.62–0.91 | 0.59–0.90 |
| Lunate–triquetrum | 9, 1.34 ± 0.29, 0 | 0.52–0.78 | 0.51–0.74 |
| Lunate–capitate | 8, 1.14 ± 0.20, 1 | 0.53–0.77 | 0.49–0.75 |
| Lunate–hamate | 8, 3.07 ± 1.39, 0 | 0.70–3.86 | 0.67–3.85 |
| Lunate–radius | 9, 1.37 ± 0.34, 0 | 0.78–1.55 | 0.74–1.53 |
| Lunate–ulna | 9, 3.06 ± 1.01, 0 | 2.04–4.71 | 2.03–4.70 |
| Triquetrum–pisiform | 7, 1.10 ± 0.54, 0 | 0.60–0.86 | 0.54–0.84 |
| Triquetrum–capitate | 9, 4.90 ± 2.40, 0 | 2.09–6.96 | 2.07–6.96 |
| Triquetrum–hamate | 6, 1.09 ± 0.22, **2** | 0.40–0.44 | 0.33–0.36 |
| Pisiform–hamate | 6, 4.16 ± 2.01, 0 | 3.83–6.12 | 3.83–6.11 |
| Trapezium–trapezoid | 3, 0.76 ± 0.19, **4** | 0.12–0.20 | 0.01–0.06 |
| Trapezoid–capitate | 6, 0.70 ± 0.18, **2** | 0.07–0.45 | 0.00–0.40 |
| Capitate–hamate | 5, 0.50 ± 0.30, **3** | 0.07–0.29 | 0.00–0.23 |
| Radius–ulna (DRUJ) | 1, 0.57, **8** | 0.12–0.28 | 0.10–0.25 |

**Readings:**

1. **The fused joints are mostly the narrow ones.** The pairs fused most often have Andreassen's smallest spaces (0.0–0.45 mm): trapezium–trapezoid, capitate–hamate, trapezoid–capitate, triquetrum–hamate and the DRUJ. The DRUJ is fused in 8 of 9 (its contact patch is 2–56 mm²). Scaphoid–trapezoid (0.18–0.52 mm) is the exception: it is read in all 8 donors where both bones resolve. Single fused cases of wider joints (scaphoid–trapezium, scaphoid–capitate, lunate–capitate) are all in donor 004. At 0.6 mm slices and 0.31–0.56 mm pixels, these contacts are below the CT's resolution (`prevrhal1999`: 0.7–0.9 mm). This is "fused contact" in the brief's sense.
2. **Where the narrow joints are read, they read wider.** The CT's half-maximum edge on thin osteopenic cortex lies inside the bone, so each surface retreats from the joint.
   - The level matters: at 250 HU the same joints read 0.5–0.7 mm or fuse; at 400 HU they read 0.1–0.2 mm less than at L_half (section 5 of the tables).
   - (judgement) For the narrow joints, the MULTIS reading reflects mainly the CT and the level, not the cartilage.
3. **The wide spaces are posture, not cartilage.** Lunate–hamate, triquetrum–capitate and pisiform–hamate vary by 2–2.4 mm SD across donors whose wrists sit at 9–29° of ulnar deviation. Their means lie inside Andreassen's ranges.
4. **The radiocarpal spaces against a second CT rule.** Scaphoid–radius reads 1.59 ± 0.47 and lunate–radius 1.37 ± 0.34. `burghardt2013`'s HR-pQCT minimum widths (82 µm voxels, edge at 40 % of the maximum, 3 control wrists) are 0.98 ± 0.22 and 1.07 ± 0.22; Andreassen's are 0.59–0.90 and 0.74–1.53.
5. **Andreassen's own rule.** The joint fit's vertex-to-vertex reading (edges about 0.75 mm) is reproduced here to the last digit (`andreassen_spaces.json`). The exact surface rule reads 0.00–0.19 mm less (most for trapezium–trapezoid and capitate–hamate).

## 4. A second source for joint round 20's windows, like for like (`out_tables.txt` section 4)

Joint round 20's windows (`tools/research/jr20/out_windows.json`, merged while this round ran; `tables.py` recomputes them from `jr15/ct_relations.json` and `jr19/out_ct_bias.json` by its rule and reproduces them, e.g. scaphoid–lunate 0.90–2.66, DRUJ 1.10–1.43 mm) are the three wrists' range moved by joint round 19's bias b, widened in quadrature by b's uncertainty.

- **B. Adding Andreassen's b to the MULTIS readings is not like for like.** That b corrects Andreassen's CT rule: 0.2 mm photon-counting CT, semi-automatic threshold and three Laplacian smoothings (`trentadue2024`). The MULTIS rule reads the narrow joints about 0.6 mm wider (section 3, item 2).
  - Done anyway, it puts 0 of 6–9 inside the narrow joints' windows (scaphoid–trapezium, scaphoid–capitate, triquetrum–hamate, trapezium–trapezoid).
  - It puts 7 of 8 inside for lunate–hamate, 8 of 9 for lunate–ulna and 9 of 9 for scaphoid–lunate.
- **C. Like for like: `ct_bias.py`'s own rules run on the MULTIS spaces.** The rules: the cartilage sum less the MULTIS mean; the intercarpal mean bias; twice the radiocarpal per-surface bias. Each window is the MULTIS range moved by MULTIS's own bias and widened the same way.
  - **The two CT rules differ, measured:** the intercarpal mean bias is 0.39 mm for MULTIS against 0.98 ± 0.30 for Andreassen; the per-surface radiocarpal bias is 0.05 against 0.30 ± 0.13.
  - **The windows from MULTIS overlap joint round 20's in all 18 pairs**:
    - scaphoid–lunate 1.09–2.45 against 0.90–2.66;
    - lunate–triquetrum 0.95–1.93 against 1.39–1.79;
    - triquetrum–hamate 1.09–1.79 against 1.36–1.54;
    - lunate–ulna 1.74–4.72 against 2.63–5.34;
    - triquetrum–capitate 2.02–9.42 against 2.68–7.58;
    - pisiform–hamate 1.96–7.86 against 4.41–6.76;
    - the DRUJ (n 1) 0.79–1.12 against 1.10–1.42.
  - **What is independent:**
    - **Rule-1 joints** (cartilage measured on both sides): the centre is the cartilage sum in both sources, by construction. Only the half-width is new: 9 donors' spread against 3, mostly wider.
    - **Rule-2 and rule-3 joints** (capitate's joints, pisiform's, and the wide spaces): the centres come from MULTIS's own spaces and bias, so these windows are an independent second source.
- **Recommendation for joint round 20** (judgement; the lead decides):
  - Keep its windows for the narrow joints. MULTIS cannot resolve them, and with its own bias it only restates the cartilage sums.
  - For the wide spaces (lunate–hamate, triquetrum–capitate, pisiform–hamate, lunate–ulna), the MULTIS windows rest on 6–9 wrists against 3. They are wider because the cadaver wrists sit in 20° mean ulnar deviation and −11 to +38° flexion.
  - A test that pins the model to a wide-space window should name the posture. The like-for-like target is the space at the model's posture; neither source gives that directly.

## 5. What was not done

- **Stage 3:** not started (owner's sex-weighting and size questions, `ownmesh-stage2.md` section 6).
- **Hand shape models** (correspondence and PCA for the 27 hand bones): not built. Stage 2's crate could fit them once meshes of every donor are accepted. With the failures above, the carpals have 7–9 donors each.
- **The hamate's hook and the pisiform** need a better rule: a seed for the hook from the prior, or a local level.
- **Donor 010's flexed digits** need a wider chain search.
- **The joint spaces against the model:** not compared. Joint round 20's test owns that.

## 6. Checks run

- `measure_shapes.py` (9 cases) and `check_tables.py --write`: done (section 1).
- `bone_shape -- . --check`: all 7 files identical. `cargo test --profile measure -p bone_shape`: 14 passed.
- **Hand rerun (reproducibility):** donor 004 run again with `run.sh`: labels, `d004_hand.json` and `d004_spaces.json` identical.
- **`cargo test --profile measure --workspace --no-fail-fast`: 1,464 passed, 24 failed, 122 ignored.** The failures are in model tests. This lane changed no Rust, model, spec or builder file, and `arm_builder --check` passes, so they come with the merged base `26fc146d`, not from this lane. The failing tests:
  - `atlas_forearm`, 4 failures:
    - the three `wrist_strength_compared_with_*` tests, the known failure listed in earlier reports (e.g. extension −1.79);
    - `fibre_lengths_stay_within_reach_over_the_ranges_of_motion` (FCR and PL);
  - `atlas_shoulder::shoulder_fibre_lengths_over_the_ranges_of_motion` (supraspinatus 0.38–1.38);
  - `carpus_round4::ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` (falls 2.9 mm);
  - `grasp`, 2 failures: `a_held_weight_needs_a_squeeze_the_finger_flexors_make` (welded hand 34.5–38.7 N) and `the_arm_curls_two_kilograms_held_by_friction`;
  - `hand_h2::the_index_fingertips_largest_forces_lie_within_the_measured_spread` (palmar 38.8 against 27.9 N);
  - `hand_h2_grip::pinch_between_the_thumb_and_the_index_against_the_norms` (tip pinch 0.27 against 5.80 kg);
  - `nerves::ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` (6.30 %);
  - `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` (time steps 2,097 against 2,074);
  - `real_elbow_round19::the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest` (2.69 against 0.96 ± 0.4 N·m/rad);
  - `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (body over line 1.008);
  - the book labs' quoted numbers, 11 failures:
    - `biomech_labs::arm::weight_curl_gives_the_numbers_its_chapter_quotes`;
    - `arm_catchup::beside_the_bodies_reproduces_the_worked_example`;
    - five in `arm_part` (joint levers, fit to person);
    - `interfaces::the_strips_reproduce_the_worked_example`;
    - `joints::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`;
    - `joints_ct_fit::the_chapter_quotes_the_fit_and_the_built_model` ("joints/fitting-to-ct.md does not quote: extension stop 4.65°").
  - (judgement) These are owned by the model and book lanes, and they need re-measured quotes and the known strength failures.
- `cargo clippy --profile measure --workspace --all-targets`: clean.
- `arm_builder --check`: passes.
- `python3 tools/book/sources.py check`: 2,346 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 labs, 0 failed.
- Proofs: not touched, not run.

## Sources

| Id | Citation | Use |
|---|---|---|
| `multis-simtk`, `schimmoeller2020` | MULTIS in vitro, CC BY 4.0 | the CT (through stage 1) |
| `andreassen2026data`, `trentadue2024` | Andreassen 2026 three CT wrists (CC BY 4.0); their CT methods | the prior; the spaces compared |
| `wu-isb-upper-limb-2005` | Wu et al. 2005 | frames, sections 4.3.3–4.3.5 read in the PDF |
| `besl1992icp` (**new**) | Besl & McKay 1992, IEEE TPAMI 14:239 | ICP, named |
| `beucher1993watershed` (**new**) | Beucher & Meyer 1993, in Mathematical Morphology in Image Processing | the seeded watershed, named |
| `ericson2004rtcd` (**new**) | Ericson 2004, Real-Time Collision Detection | closest point on a triangle, named |
| `lewiner2003mc` (**new**) | Lewiner et al. 2003, J Graphics Tools 8:1 | marching cubes, named |
| `umeyama1991` | Umeyama 1991 | the closed-form similarity |
| `miyamura2020`, `moore2011carpal`, `podolsky2019`, `koff2003` | cartilage layers (through `jr19/ct_bias.py`) | MULTIS's own bias |
| `burghardt2013` | HR-pQCT joint space widths | a second CT rule for the radiocarpal spaces |
| `prevrhal1999` | CT resolution limits | why narrow joints fuse |

The four new entries are in `reference/sources/ownmesh-stage1b.toml`, checked on Crossref, and named as methods, not read.
