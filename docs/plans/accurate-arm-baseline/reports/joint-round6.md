# Joint round 6: the atlas elbow's cartilage law, the notch's measured arc, and what made T1, T2 and T6 worse

Written on 2026-11-18 by one delegated implementation task (lane J), on branch `worktree-agent-ae14c7f86037f021d`, base `feature/accurate-arm-baseline` at `7f60d8cf`. It follows `joint-round5-seating.md` (JR5), `r18h-elbow-followups.md` (R18h) and `r14m-joint-geometry.md` (R14m), under the owner's approval of 2026-11-18 of four items.

**Labels.** "Measured" numbers come from this round's runs (logs in this worktree's `tmp/runs/`, not committed). **Computed here** marks a script in `tools/research/jr6/`. **Derived** marks a value computed from sourced values plus a stated assumption. **(judgement)** marks a reading of the evidence. Read depths: `full` = the methods and the passages the numbers come from were read; `abstract` = the abstract only, so its numbers are leads, not model inputs. One research helper (literature and the MULTIS CT) worked beside this task. Its findings are marked as its own where they are not checked here.

## Summary

1. **The atlas elbow now uses the large-strain cartilage law** (`bei2004`, equation 2), as the seated elbow does. It is on by default, in `elbow-spec.toml [contact] large_strain`.
   - The lab numbers move by up to 0.54°. The cut joint at 60° changes most, 13.47° → 12.93°.
   - The chapter numbers that move are listed in `book-pass-numbers.md` and in section 1.
   - The generated ligament bodies' proximal radio-ulnar cartilage follows the elbow's law (`ligaments.json`, one flag).
2. **The notch's measured arc (research, then build).**
   - The real bony notch spans about 180° about the trochlear centre: 180 ± 15° in three MULTIS CT donors (computed by the helper), 182° (153–204) on MRI (`giannicola2015`, abstract), and 183–204° derived from `kilgus2022` (full).
   - The model's 191° matches the atlas bone. The atlas notch runs to its tips: without the builder's 6.5 mm reach cut it still ends at −111.7° and +80.3° (192°, computed here). **The model's notch is not short of the measured bony arc.**
   - JR5's "the tip is only about 5° past the equator" is the arc beyond 180°, halved. Measured bone gives about 0–1°.
   - Cartilage runs on past the bone at both tips: 6° (2–12) at the olecranon and 9° (2–16) at the coronoid (`giannicola2015`, abstract only).
   - Built in that lead's form as a test variant only, it lifts the cut joint's Solitro slope from 0.56 to 0.64–0.88 N·m/° with the hinge height held. **FAIL** against 0.94–1.58. The angle at 5 N·m and the posterior bundle's tension then pass. Because the source is an abstract, it is not made a model input.
   - **`misir2021`'s 0.13–0.16 mm posterior trochlea is not credible** (helper, from its Figure 2 and its own text). `miyamura2019` (full, Appendix 3 Table II) gives 0.82 ± 0.16 mm there. The model's uniform 0.96 mm is therefore close, and JR5's "thinner cartilage" lead is withdrawn.
   - **Solitro's rig, anterior bundle cut, hinge height held: still FAIL**, at 0.07 (light hanging weight, gives way) and 0.56 N·m/° (heavy). This is the only rig asserted now. Section 2.5 records why the height-free rig cannot be Solitro's.
3. **T1, T2 and T6 got worse because of the notch's tip cap, not the large-strain law.** Separated by runs, section 3.
   - The cap is kept: `eckstein1993` (read in full today) states that the joint space at the front and back of the notch is "everywhere less than 0.3 mm".
   - The conflict is between `eckstein1993` and `eckstein1994`'s casts and the Tekscan area of `smithson2021` (T6). It is left to the owner. **T1 at 90°, T2 and T6 remain failures.**
4. **P20's second try is kept.** The lab's 1° sweep holding 2 kg passes with the new law.

## 1. The atlas elbow's cartilage law (owner's item 1)

- **Changed:** `[contact] large_strain = true`, with a note and a provenance entry (`cartilage pressure law`, `bei2004`).
- **Rebuilt by `arm_builder`:**
  - `elbow.json`: the flag and the provenance;
  - `elbow-seated.json`: the provenance copied in, and the seated note's last sentence;
  - `ligaments.json`: the `radioulnar` cartilage flag.
- **Not changed:** `cartilage.json` (the solid layers).

The joint labs, measured with both laws (a temporary dump test, deleted):

| Lab number (atlas elbow) | Linear | **Large-strain** |
|---|---|---|
| Intact valgus, 2 N·m, at 30 / 60 / 90 / 120° | 2.683 / 2.462 / 2.279 / 1.747° | 2.680 / 2.459 / 2.277 / 1.744° |
| Varus, 2 N·m, at 30 / 60 / 90 / 120° | −3.863 / −3.688 / −3.305 / −2.988° | **−3.801 / −3.611 / −3.251 / −2.964°** |
| Anterior bundle cut, 2 N·m, at 30 / 60 / 90 / 120° | 29.308 / 13.465 / 8.535 / 4.291° | **29.472 / 12.926 / 8.231 / 4.146°** |
| Cut at 60°: posterior bundle; ulna and radius on humerus | 104.7; 106.4 and 75.6 N | 103.1; 105.0 and 74.1 N |
| Varus at 60°: ulna on humerus; radial collateral, LUCL | 39.2; 28.2, 22.1 N | 39.0; 27.7, 22.2 N |
| 4 N·m at 60° | 3.65°; band 73.7 N | 3.64°; 73.7 N |
| Gap choices at 60° (0 / 0.25 / 0.5 mm) | 1.385 / 2.215 / 2.820° | 1.382 / 2.213 / 2.818° |
| 90°, 1–4 N·m | 1.756 / 2.279 / 2.761 / 3.191° | 1.755 / 2.277 / 2.756 / **3.183°** |
| Slopes at 90°: soft; 2–4 N·m | 0.878; 2.194 N·m/° | 0.878; **2.207** N·m/° |
| 2 kg held at 110 / 60 / 25°; range 10–140° | 224.5 / 277.1 / 300.2 N; 219.6–301.6 N | 224.6 / 277.2 / 300.2 N; 219.7–301.7 N |
| Posterior bundle holding at 140 / 139°; varus at 140 / 130° | 8.35 / 8.09; 9.07 / 7.32 % | 8.36 / 8.10; 9.06 / 7.30 % |
| Least force under 134 N | 147.50 N | 147.48 N |

- **Atlas 2 kg curl** (`real_elbow.rs`), linear → large-strain:
  - time steps 1,750 → 1,782;
  - largest slide 1.196 → 1.184 mm;
  - deepest overlap 17.7 → 17.0 %;
  - peak joint force 404.1 → 404.4 N (radius 107.9 → 106.3 N);
  - fibre work 8.789 → 8.788 J;
  - energy stored in the cartilage 25.1 → 23.8 mJ.

  The test failed before and after, as a known failure: its pinned values (408 N, 1,753 steps) predate this round.
- **Lab tests** (`biomech_labs/tests/joints.rs`): updated to the new values. They pass, except `the_real_elbow_agrees…`, which fails before and after on its pinned 280.2 N at 60° (the model gives 277.1 N, then 277.2 N). That is one of the known chapter-number failures; the book pass will update it.
- **Why the change is small** (judgement): the intact joint works at depths well under 18 % of the 1.87 mm combined layer, where the two laws differ by under 10 %. Only the cut joint and the varus contacts go deep.

## 2. The notch's measured shape (owner's item 2)

### 2.1 Values

| Measure | Value | n; population; method | Source (read) |
|---|---|---|---|
| Bony arc about the trochlear centre (groove section) | 166°, 178°, 196°: **180 ± 15°**; medial facets 168 / 187 / 192°, lateral facets 152 / 153 / 194° | 3 cadaver arms, MULTIS (set: 4 F / 5 M, 39–65 y); CT, 400–450 HU; axis fitted to the humerus; rays in 1° bins; tip reach 6 mm (8 mm: within 3°) | `multis-simtk`, `schimmoeller2020`; **computed by the helper**, `tools/research/jr6/` |
| Same, central ±5 mm | median 165 / 178 / 192° | as above | as above |
| Bone to bone; with the cartilage caps | 182° (153–204); 198° (167–222); olecranon cap 6° (2–12), coronoid cap 9° (2–16) | 78 elbows (39 healthy, 28 y); MRI; vertex at the trochlear centre | `giannicola2015` (abstract) |
| Opening angle; relative depth | 88.5 ± 6.9°; 62.7 ± 6.0 % of the fitted diameter | 34 controls (47 ± 16 y); 1.5 T MRI | `kilgus2022` (full, CC BY) |
| Arc derived from it | 183° (tips on the circle) to about 204° (tips at 1.25 r) | – | derived (helper) |
| Depth from the tip line; coronoid height; olecranon height | 11.5 ± 1.3; 15.8 ± 2.0; 24.5 ± 1.8 mm | 113 embalmed ulnae, 79 y; photographs | `sircar2023` (full, CC BY) |
| Notch circle radius; depth; chord (CT) | 11.9 / 12.4 / 10.2; 10.6 / 14.4 / 10.6; 24.3 / 26.5 / 21.3 mm | MULTIS 005 / 006 / 007 | computed by the helper |
| The coronoid tip off the notch floor's circle | 4.5–6 mm beyond the floor radius (the olecranon tip 0.5–1.7 mm) | MULTIS | computed by the helper |
| Atlas, seated pose, no reach cut | facing surface −111.7° to +80.3° (192°); the olecranon beak at r 12.3 mm, 3.4 mm off the trochlear bone | BodyParts3D 4.0, one man | `bodyparts3d-2009`; computed here, `jr6_atlas_notch.py` |
| One notch's articular area | 1090 mm² (the model's outline: 663 mm²) | one ulna | `eckstein1994` (full, as R17 read it) |

**Cartilage thickness:**

| Region | Thickness | Source |
|---|---|---|
| Notch: coronoid part / olecranon part / bare area | 1.04 / 0.78 / 0.27 mm; rising towards the tips | `miyamura2019` (full) |
| Posterior trochlea (planes at 210–270°) | **0.82 ± 0.16 mm** | `miyamura2019`, Appendix 3 Table II (helper) |
| Coronoid tip; lateral olecranon tip | 3.0 (1.7–4.6) mm; 1.9 ± 1.0 mm | `rafehi2012`, `bexkens2019` (abstracts) |
| `misir2021` posterior points I–K | 0.13–0.16 mm, **not used**: two layers in contact on 2 mm slices at 1.5 T, below the resolution. The authors call the posterior measurements limited | helper, from `misir2021`'s Figure 2 and text |

### 2.2 The model against them

- **Arc** (computed here):
  - The seated notch runs from −111.7° (olecranon) to +79.7° (coronoid) about the trochlear axis, measured from the notch points' mean direction. That is 191.4°.
  - The atlas bone gives the same with no reach cut (2.2), so the builder's selection loses nothing.
  - 191° lies inside every measured bony range above: the CT mean 180 ± 15°, the MRI 182° (153–204), and 183–204° from Kilgus.
- **JR5's "5° hook"** is the arc's excess over 180°, halved. It is a geometric fact of any notch near 180°. Measured bone gives 0–1°, so it is not a defect of this model.
- **Relative to the forearm's axis**, the olecranon tip lies 59° beyond the plane square to the forearm (computed here; the forearm axis is at −142.6° about the trochlear axis). The ulna does not escape along the forearm. In JR5's logs it escaped along the notch's own bisector, which is what an arc near 180° allows.
- **The cartilage at the tips** (lead only): `giannicola2015`'s caps would make the articular arc 191° + 6° + 9° = 206°, beyond its own cartilage mean of 198°.
- **Two shape facts the model lacks** (judgement):
  - The notch is not concentric with the trochlea. The coronoid flares 4.5–6 mm off, but in life its thicker cartilage and Eckstein's casts show that the front of the notch still touches.
  - The real notch's articular area may be larger: one notch of 1090 mm² against the model's 663 mm².

### 2.3 What was built: an arc variant, staged (owner's rule: a toggle)

- `ELBOW_VARIANT` (now `tests/common/elbow_variant.rs`, shared by joint rounds 3 and 5) gains `olecranon:D` and `coronoid:D`.
  - Each lengthens the seated notch's patch by D degrees at that tip, along the trochlea, keeping the incongruity mapped tip to tip.
  - Each drops the articular outline (`articular_cells`), whose cells no longer match.
- **It is not in the model.**
  - The only measured value for the overhang is an abstract's.
  - The bony arc already matches.
  - The full-text sources give no arc beyond the bone.

### 2.4 Solitro's rig with the hinge height held (`solitro2021` bands: cut 0.94–1.58 N·m/°; 4.9–10.1° at 5 N·m above intact 0.5 N·m; posterior bundle below 158.9 N, `vantrigt2021`)

| Seated notch | Intact slope, light / heavy | Cut: slope; at 5 N·m; PB tension, light hanging (1.5 kg) | Same, heavy (5 kg) | Verdict |
|---|---|---|---|---|
| **Default (this round; same as JR5)** | 1.47 / 1.50 | 0.07; 45.0°; 290 N (gives way between 4 and 4.5 N·m) | 0.56; 10.4°; 174 N | **FAIL** |
| `olecranon:6+coronoid:9` (`giannicola2015`'s caps; lead) | 1.67 / 1.72 | 0.64; 8.8°; 156 N | 0.88; 6.8°; 130 N | **FAIL** (slope; angle and tie pass) |
| `olecranon:6` | 1.63 / 1.67 | 0.65; 8.8°; 156 N | 0.88; 6.8°; 130 N | FAIL (slope) |
| `coronoid:10` | 1.52 / 1.56 | 0.07; 44.5° | 0.55; 10.4°; 174 N | FAIL |
| `olecranon:10` (sensitivity) | 1.75 / 1.80 | 0.92; 6.3°; 121 N | 1.15; 5.4°; 112 N | light FAIL (slope), heavy pass |
| `olecranon:20` / `:30` (sensitivity) | 2.08–2.50 | 1.91 / 2.72; 3.3 / 2.2° | 1.96 / 2.84 | FAIL (too stiff) |

- **Reading (judgement):**
  - The cut joint's slope is very sensitive to the olecranon end of the arc: about 0.06 N·m/° per degree near the default.
  - The coronoid end does nothing. At 90° under valgus the olecranon is the hook.
  - Matching 1.26 N·m/° would need about 12° more arc at the olecranon tip than the atlas bone has. That is twice the median cartilage cap, at the top of its 2–12° range.
  - With `olecranon:10`, the T1 test finds no rest pose near full extension. Not investigated.
- **Not decided here:**
  - whether the patch should stand for the cartilage's outline (bone plus cap) rather than the bone's;
  - how far the cap reaches.

  Both need `giannicola2015` in full, or a cartilage map at the tips.

### 2.5 Why the height-free rig cannot be what Solitro did

- **No rig balances with the hinge's height free** (JR5 section 3; re-run today):
  - with 1.5 or 5 kg hanging, the rig's rest has the humerus fallen over the elbow, −169° and −162° of flexion from 90°: an inverted pendulum standing on the joint;
  - with the weight carried by the actuator, nothing holds flexion.
- **Solitro's specimens held 90° through 0.5–5 N·m** (`solitro2021`, full). Their axial channel therefore held position, which is R18h's first reading.
- **The test now asserts only the height-held rigs**, both hanging weights. The height-free rows print "printed, not asserted" with that reason (`real_elbow_round5.rs`, `HEIGHT_FREE_IS_NOT_SOLITRO`).

## 3. Which of JR5's changes made T1, T2 and T6 worse (owner's item 3)

`ELBOW_VARIANT` now reaches `real_elbow_round3.rs`. The runs use the default play (`RADIAL_PLAY=r17`). "small" is the linear law; "uncapped" removes the tip cap.

| Seated elbow | T1 at 90°, 100 N (≤ 20°) | T2 at 100 N, passes of 8 | T6 over 110 mm², of 12 | T4 mean radial share (50–60 %) |
|---|---|---|---|---|
| **Default: cap + large-strain** | 23.9° FAIL | 1 | 7 | 35.1 % |
| cap + linear | 23.7° FAIL | 1 | 7 | 35.3 % |
| no cap + large-strain | 19.8° pass | 3 | 2 | 37.4 % |
| no cap + linear (≈ JR4) | 19.6° pass | 3 | 2 | 37.6 % |

- **The tip cap is the cause. The law changes nothing here (≤ 0.2°, ≤ 5 mm²).**
- **Where the extra area is:**
  - The ulnotrochlear area at 100 N in neutral rotation is 141–159 mm² with the cap and 97–117 mm² without it.
  - On the articular outline only it is 135–152 mm² (printed now beside the whole patch's). The patch's corners off the real notch explain little of it.
- **Is the cap wrong? No, on the evidence read:**
  - `eckstein1993` (read in full today, open repository copy): at 10 N the joint space "at the ventral and dorsal parts of the surface was everywhere less than 0.3 mm" (group a). The cap holds the gap at 0.3 mm, the top of that cast interval, so it is the least contact consistent with the measurement.
  - The same paper gives the 30° posterior tilt of the notch on the ulnar shaft used in its rig.
- **The conflict is with T6's target:**
  - `smithson2021`'s 77 ± 33 mm² is a Tekscan area: a 0.178 mm sensor in a curved joint, with a pressure threshold.
  - `eckstein1994`'s cast contact on one notch was 159 mm² at 20 N alone (of 1090 mm²).
  - The model's T3 rig gives 71–150 mm² at 20 N and 203–252 mm² at 160 N over its 663 mm² outline.

  By the casts the capped areas are plausible (judgement).
- **Recommendation (not built):**
  - Keep the cap.
  - Have T6 read the area at a pressure threshold like Tekscan's, or move T6 to the cast data.
  - Leave T1 and T2's bearing bands as failures until the radial share (T4, 35 % against 50–60 %) is understood. They move with it.

## 4. P20's second try (owner's item 4)

- Kept, unchanged (`RealElbowLab::settled`).
- `the_real_elbow_holds_2_kg_at_every_degree_of_its_bend_both_ways` passes with the large-strain law.

## 5. Sources

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| `kilgus2022` (new) | Kilgus S et al. (2022). Arch Orthop Trauma Surg 142:3405–3413 | PMC9522744 | CC BY | full (helper) |
| `sircar2023` (new) | Sircar et al. (2023). Surg Radiol Anat | PMC10625508 | CC BY | full (helper) |
| `hopf2020` (new) | Hopf et al. (2020). PLoS One 15:e0232988 | PMC7241821 | CC BY | full (helper) |
| `arrigoni2025` (new) | Arrigoni et al. (2025). J Clin Med 14:3323 | PMC12112592 | CC BY | full (helper) |
| `miyake2026` (new) | Miyake et al. (2026). Bone Joint Res 15:811 | PMC13341216 | CC BY-NC-ND | full (helper) |
| `giannicola2015` (new) | Giannicola G et al. (2015). J Shoulder Elbow Surg 24:1934–1938 | 10.1016/j.jse.2015.06.006 | closed | abstract |
| `rafehi2012` (new) | Rafehi S et al. (2012). J Shoulder Elbow Surg 21:961 | – | closed | abstract |
| `bexkens2019` (new) | Bexkens R et al. (2019). Arthroscopy 35:3025 | – | closed | abstract |
| `beser2014`, `ao2017`, `ting2024`, `matzon2006`, `rouleau2010`, `kieffer2014`, `xiong2025`, `giannicola2016b` (new) | as the helper listed them (`beser2014`: Surg Radiol Anat 36:1023; `ao2017`: J Hand Surg Am 42:471) | – | closed | abstract |
| `eckstein1994`, `eckstein1995` | as R15 and R17 | epub.ub.uni-muenchen.de/7939 | repository copy | as R17 |
| Existing | `eckstein1993` (full, read again today), `bei2004`, `rahman2018mcl`, `solitro2021`, `smithson2021`, `miyamura2019`, `misir2021`, `vantrigt2021`, `multis-simtk`, `schimmoeller2020`, `bodyparts3d-2009` | registry | as registry | as registry |

- **Data:** the MULTIS CT slabs (377 MB) are in the main checkout's git-ignored `local/research-data/multis-ct/`. `run_multis.sh` can re-fetch them, so they may be deleted.
- **Local copies:** no paper's text was committed. The `eckstein1993` PDF was read in the session scratchpad only.

## 6. Checks

- Workspace tests (release, all crates but `kenoma_desktop`): 1,040 passed, 9 failed, the nine known (see the ledger).
- clippy (`biomech`, `biomech_arm`, `arm_builder`, `biomech_labs`, all targets): clean. rustfmt on the changed files.
- `arm_builder --check` and `sources.py check`: pass. `./book/build.sh`: built. labcheck: 100 laboratories, 0 failed.

## 7. For the owner

1. **The notch's tips.** Should the patch stand for the cartilage's outline (bone plus `giannicola2015`'s 6° and 9° caps; abstract only) instead of the bone's? With the caps the cut slope is 0.64–0.88 N·m/°, still short of 0.94. Matching needs about 12° at the olecranon. Obtain `giannicola2015` in full.
2. **T6's target.** Keep the tip cap (`eckstein1993`) and change T6 to a thresholded area or to the cast data? Or keep T6 as it is and let it fail?
3. **What else carries Solitro's slope** (judgement; helper):
   - the guiding ridge's coronal fit in the groove;
   - the sublime tubercle;
   - the real notch's larger area (1090 against 663 mm², one specimen).

   Next: research the notch's width and coronal profile against the atlas.
4. **The coronoid's flare** (4.5–6 mm off the floor circle on CT) disagrees with a notch built as the trochlea's mate. Eckstein's casts still show the front in contact, so no change is proposed.
