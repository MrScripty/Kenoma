# P13: a labelled volume of the arm, and one shared surface per interface

Round P13, written on 2026-11-17, on branch `worktree-agent-aff14860f84cc3e6f` (from `feature/accurate-arm-baseline` at `5173cda5`). It builds the tooling R13c section 6 proposed and P10 found missing: a reproducible pipeline from the raw atlas and the published measurements to one gap-free, overlap-free labelled volume of the arm, and from it one surface per interface between two tissues, shared by both, written as the files the tissue builder reads.

**Labels used below.** "Measured" values name a registry source (`reference/sources/*.toml`); "computed here" is this round's arithmetic; **(judgement)** is a choice no source makes. Wall times were taken at a machine load of 170–190 (other agents' runs): only the counts decide.

## Summary

1. **Built.** A new crate, `crates/arm_volume` (library and tool; no new dependency, pure Rust, Apache-2.0 with the rest), and its rules, `models/arm/volume/volume-rules.toml`. One command rebuilds everything from the raw sources in about 2–3 minutes:
   - `cargo run --release -p arm_volume` writes `models/arm/volume/arm-surfaces.json` (the shared surfaces of the builder's bodies) and `volume-report.md` (every number below); `--check` fails if they are stale.
   - `cargo run --release -p arm_builder -- --volume` writes `models/arm/tissue-volume.json` and its report: the same nine bodies, ends, footprints and constants as `tissue.json`, on the shared surfaces.
   - `TISSUE_PATH=surfaces=volume` builds the solver's bodies from `tissue-volume.json`; without it (the default) nothing changes.
2. **The pipeline** (section 1): voxelise 92 bodies (18 bones, 4 cartilages, 9 built ligaments and capsules, the interosseous membrane and flexor retinaculum, 59 muscles of the arm, forearm and hand base) at 1 mm; resolve overlaps (bone > cartilage > ligament > muscle; between muscles the deeper wins; a tendon keeps its course); keep one piece per bone and muscle; close the union by 5 mm to get the deep fascia's envelope; fill the space inside it by rules (axillary fat, elbow fat pads, cubital fossa fat, and along the shaft and forearm the muscles grown into the gap until only the measured filler is left); lay deep fascia, subcutaneous fat and skin outside it by measured thickness (pirri2021, MULTIS young lean men); draw the surfaces on 2 mm cells by multi-label surface nets.
3. **No gaps, no overlaps, by construction and checked.** Every voxel has one label. All 92 + 7 labels' surfaces are closed and consistently oriented; their enclosed volumes add up to the volume inside the outer surface to 1e-15; each triangle belongs to one interface, seen from both sides. In `tissue-volume.json` the deepest point of any muscle inside a bone or another muscle is 0.00 mm (today's `tissue.json`: up to 3.36 mm in bone and 4.39 mm in muscle after relaxation).
4. **Even triangles** (the owner's complaint about the atlas). On the builder's twelve bodies, the smallest angle of a triangle averages 41–42° (atlas 13–17°; bones 27–32°); 1.2–1.6 % of triangles have a smallest angle under 20° (atlas 66–81 % for muscles, 21–37 % for bones), and none under 5° (atlas 11–23 %); the edge-length coefficient of variation is 0.25–0.28 (atlas 0.89–1.24). The cost: about 7–9 times as many triangles (2 mm edges against 4–8 mm on average).
5. **The atlas's gap is mostly the hull.** Measured against a 5 mm closing of the muscles and bones instead of R14f's convex hull, the space no body claims at mid-arm is 1.85 cm² (4.3 % of 42.8 cm² inside the fascia), not 7.2 cm². That is less than the 2.1–3.9 cm² of real filler R14f budgets there (section 3). So along the humeral shaft the muscles did **not** need to grow at all; they grew 1–2.4 mm in the proximal forearm and near the axilla, where the gap exceeded the budget. The elbow and axilla gaps are real and became fat (9.4 cm² of fat at the joint line, where the atlas leaves 14.4 cm²).
6. **The owner's two open choices are selectable and compared** (section 4): `--filler anatomy|atlas`, `--build atlas|composite`. Default `anatomy` + `atlas`. With `atlas` filler the volume holds 178 cm³ of filler instead of 70 cm³ (the difference is in the forearm and the upper arm's ends; at mid-arm both give 1.9 cm²). The composite build scales the biceps (14.5 → 7.2–7.6 cm² largest section; volume 95.6 → 49.5 cm³), brachialis (7.4 → 8.7 cm²) and brachioradialis (7.3 → 6.5 cm²) to Kobayashi 2026, which shrinks the mid-arm section from 68.1 to 60.3 cm².
7. **P10's interfaces on the shared surfaces** (section 7, curl setup and first 12 steps): first balance 56 iterations (P10 on the atlas 136; default 126), turning 784 (P10 1,391; default 322), 12 steps 219 (P10 584; default 296; today's contact on the same volume surfaces 308). Rest gaps are zero on 49–86 % of each interface's area. Better than P10 by 2.7× in the steps, but not R13c's "under half today's"; pressures across the interfaces still reach 2 MPa, because two 8 mm lattices carry the two sides of one 2 mm surface. With every toggle off the 28 state dumps are byte-identical to the base build.
8. **For the owner** (section 9): whether to adopt the volume's surfaces for the next tissue round; the surface cell (2 mm gives 7–9× the triangles); the filler and build choices; the tendon rule; the thin layers that 2 mm cells cannot hold.

## 1. The pipeline, step by step

Every step is in `crates/arm_volume` and reads only committed inputs: the BodyParts3D release-4.0 surfaces (`models/atlas/bodyparts3d/original/release4.0_isa_obj99/`, committed, fetched by `models/atlas/scripts/`), the atlas landmarks, the builder's `cartilage.json` and `ligaments.json`, and the measurement table `reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv`. The rules file names each value's source.

| Step | What | Where | Rule's values |
|---|---|---|---|
| 1. Box | atlas frame, 1 mm voxels; x–y from the bones and the nine bodies plus 24 mm; z from 765 mm (the metacarpal bases, where ECRL inserts) to 1345 mm (above the long head's origin): 196 × 164 × 582 voxels | `label.rs` | `[grid]` |
| 2. Voxelise | a surface by rays along all three axes through the voxel centres (inside where an odd number of crossings lies below; inside where 2 of 3 directions say so, which survives small holes); the built hexahedra by inverting each element's trilinear map | `voxelise.rs` | `[[body]]` |
| 3. Overlaps | 35.0 cm³ claimed twice. Higher kind wins (R13c 6.4); between two muscles the voxel goes to the one it lies deeper in (exact distance transform, Felzenszwalb–Huttenlocher), a Voronoi split. **Tendon rule (judgement):** a muscle no thicker than a 3 mm radius round the voxel keeps it against a bone, a built ligament or a thicker muscle: without it the humerus and the pectoralis major cut the long head's tendon (15–20 mm² in the atlas, about 4.5 mm across) in two, and the capsule cut the triceps from the olecranon | `label.rs` | `[overlap]` |
| 4. Pieces | of each bone and muscle only its largest 6-connected piece is kept | `label.rs` | — |
| 5. Composite (optional) | each muscle group with a measured largest section is scaled across, section by section about its centre, to it | `label.rs` | `[[composite]]` (kobayashi2026) |
| 6. Envelope | the union of all bodies closed by 5 mm (dilate, erode, by exact distance), with every space it encloses: the deep fascia's inner surface | `label.rs` | `[envelope]` (assumed) |
| 7. Gaps | each unclaimed voxel inside the envelope by its level along the arm (0 shoulder, 1 elbow, 2 wrist): axillary fat below level 0.20; in 0.92–1.12 the elbow fat pads (within 9.6 mm of the humerus, in front of or behind it; yamamoto2026) and otherwise cubital fossa fat; elsewhere the muscles grow into it | `label.rs` | `[[gap]]` |
| 8. Growth | from every muscle, through the gap only (never through bone or another label), by geodesic distance (Dijkstra, 26 neighbours); per section the nearest part of the gap becomes the nearest muscle until 6.2 % of the space inside the envelope is left as filler (R14f 1.3: 3.0 of 48.3 cm²); the reach is smoothed over ±5 mm along the arm | `label.rs` | `budget` (gallagher2014 and R14f's sources) |
| 9. Layers | outside the envelope, by the distance from it: deep fascia (pirri2021: 0.60 anterior, 0.80 posterior, 0.71 forearm), subcutaneous fat (MULTIS men 18–35, BMI 18.5–25, 13 subjects, by side and level), skin (MULTIS men), each interpolated round the arm (four sides) and along it (three levels per segment) | `label.rs` | `[[layer]]`, `[levels]` |
| 10. Cells | 2 × 2 × 2 voxels per cell, the most common label (ties to the label nearest the cell's corner: an earlier tie rule to the higher kind grew bones by 5 % and skin by 40 %); tendons broken by the coarsening joined again through cells that hold some of their voxels (105 cells); stray pieces to their neighbours (22 cells) | `surface.rs` | `surface_cell_mm` |
| 11. Edge-manifold | where a label touches itself only along an edge, a voxel joins the stronger label (22,730 cells), so that every label's surface is closed with each edge on exactly two of its triangles | `surface.rs` | — |
| 12. Surfaces | each face between two labels a quad on the cell corners; corners smoothed by 12 Taubin rounds (λ 0.5, μ −0.53), each within 0.45 of a cell of its corner; a corner on a junction line (three or more labels) moves only along it, one where lines meet stays put (Frisken 2022's constraint); quads split on the diagonal with the larger smallest angle | `surface.rs` | `[surface]` |
| 13. Files | the shared vertices once (world frame, 0.1 µm), the triangles of each interface that touches a builder body, the label table | `file.rs` | `[output]` |

**Tools and licences.** Nothing was linked or run from another project: the voxeliser, distance transform, growth, multi-label surface nets and quality measures are written here (about 2,600 lines with tests). `fast-surface-nets` (MIT/Apache) handles one level set only and would have needed the same multi-label extension; Cleaver (MIT) and fTetWild (MPL-2.0) mesh volumes into tetrahedra, which route A of R13c 6.3 does not need. No GPL/AGPL tool was used, even as a cross-check (none was needed: the checks of section 5 are exact identities).

**Licences of the outputs.** The bone and muscle surfaces are a remesh of BodyParts3D and stay CC BY 4.0; `arm-surfaces.json` carries the attribution (`"BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International"`) and the list of changes, as `LICENSE-AND-ATTRIBUTION.md` requires. The layers and fillers are placed from published numbers and are ours. MULTIS (`neumann2018`) is CC BY 4.0 and is credited by its source id on each layer.

## 2. The label table

Each label carries its tissue, its placement rule, its value and its source (`volume-report.md`, "Labels"). The fillers are the real tissues R14f section 3.2 named:

| Label | Tissue | Placement | Value | Source | Volume (cm³) |
|---|---|---|---|---|---|
| `axillary_fat` | axillary fat, nodes, vessels and cords (outside the model's arm) | fill, level < 0.20 | — | `gray1918` (R14f 1.2) | 101.7 |
| `elbow_fat_pads` | fat pads of the olecranon, coronoid and radial fossae | within 9.6 mm of the humerus, in front or behind, level 0.92–1.12 | 9.6 mm | `yamamoto2026`, `mercer2007` | 3.9 |
| `elbow_fat` | cubital fossa fat and loose tissue; fat round the olecranon | fill, level 0.92–1.12 | — | `konschake2017` | 18.5 |
| `intermuscular_filler` | loose areolar tissue and intermuscular fat, septa and neurovascular bundles not yet separated | what the muscles leave, level 0.20–0.92 and > 1.12 | 6.2 % (4.3–8.1 %) of the inside | `gallagher2014` (R14f 1.3) | 70.2 |
| `deep_fascia` | brachial and antebrachial fascia | layer | 0.60–0.80 mm | `pirri2021` | 150.5 (1 mm voxels) |
| `subcutaneous_fat` | subcutaneous fat with the superficial fascia, veins and lymphatics | layer | 1.6–8.7 mm by site | `neumann2018` | 845.8 |
| `skin` | epidermis and dermis | layer | 1.0–2.0 mm by site | `neumann2018` | 251.7 |

Not yet separate labels (R14f 3.2 wants them): the intermuscular septa (the tissue builder constructs them as sheets), the neurovascular channels (need the BodyParts3D vessel meshes, not downloaded) and the nerves. They are lumped in the filler; their measured areas are part of its budget.

R14f 4.1 gives the shaft budget as "3–6 % of the subfascial section"; its own table gives 2.1–3.9 cm² of 48.3 cm² inside the fascia, i.e. 4.3–8.1 % (3–6 % is the share of the whole 68.5 cm² section). The rules use 6.2 % and say so.

## 3. Against the atlas and the measurements

### 3.1 Sections at R14f's levels

R14f's slicing (`slice2.py`) is now `arm_volume::section`, and a test reproduces its numbers to 0.01 cm² (hull 48.34, void 7.25 cm² at z 1183; 14.44 at 1035; 12.77 at 1000). Selected levels (areas in cm²; full table in `volume-report.md`):

| z (mm) | Level | Atlas hull | Atlas void (share) | Envelope here | Muscle here (atlas) | Filler here | Fat inside the envelope | Filler + fat share | Whole section with fat and skin |
|---|---|---|---|---|---|---|---|---|---|
| 1280 | axilla | 76.9 | 31.7 (41 %) | 85.4 | 68.2 (40.3) | 0 | 10.5 | 12.3 % | 137.8 |
| 1220 | 36 % | 41.4 | 7.4 (18 %) | 44.3 | 37.5 (30.8) | 2.6 | 0 | 5.9 % | 82.7 |
| 1183 | mid-humerus | 48.3 | 7.2 (15 %) | 42.8 | 37.8 (38.1) | 1.85 | 0 | 4.3 % | 68.1 |
| 1117 | 75 % | 37.6 | 3.7 (10 %) | 35.6 | 31.3 (31.6) | 1.54 | 0 | 4.3 % | 54.7 |
| 1052 | epicondyles | 28.5 | 4.7 (16 %) | 27.2 | 13.8 (14.9) | 0 | 2.9 | 10.6 % | 45.0 |
| 1035 | joint line | 34.0 | 14.4 (42 %) | 30.8 | 15.3 (16.1) | 0 | 9.4 | 30.3 % | 43.7 |
| 1000 | forearm 15 % | 42.7 | 12.8 (30 %) | 39.8 | 33.3 (26.2) | 2.3 | 0 | 5.8 % | 53.4 |

(At the axilla and in the forearm the volume's muscle area is larger than the atlas column because the volume also labels the rotator cuff, pectoralis major and the forearm's deep muscles that R14f's 32 files left out, and because the forearm muscles grew.)

**Reading.** The 5 mm closing does not bridge the concavities the hull bridges, so along the shaft the space no body claims is 1.5–2.6 cm² (4–6 %), already under the real-filler budget (2.1–3.9 cm²). R14f's "more than half of the gap is geometry" is borne out, and more: nearly all of the hull's gap is geometry. With these rules the shaft's filler is the atlas's own gap, 4–5 % of the inside, and the muscles did not grow there. The forearm's gap (4–10 cm² before growing) was larger than the budget and the muscles grew 1–2.4 mm into it (volume-report, "The space between the muscles"). Since the measured real filler (with its 0.9 cm² of neurovascular bundles) exceeds what is left at mid-arm, a later round may want the filler as a floor, pushing muscle back where the bundles run **(judgement; not done)**.

### 3.2 Largest sections against Kobayashi 2026

| Muscles | Atlas (cm², place) | Volume, atlas build | Volume, composite build | Measured (`kobayashi2026`, 21 young untrained adults) |
|---|---|---|---|---|
| biceps, both heads | 14.55 at 0.50 | 14.53 at 0.49 | 7.55 at 0.50 (7.23 with `--filler atlas`) | 7.2 ± 2.6 at 0.48 |
| brachialis | 7.09 at 0.58 | 7.40 at 0.57 | 8.70 at 0.58 | 8.3 ± 2.6 at 0.56 |
| brachioradialis | 6.57 at 0.40 | 7.33 at 0.37 | 6.46 at 0.37 | 5.6 ± 1.7 at 0.57 |

The places are shares of each group's z extent from its upper end. The atlas's biceps is twice the measured one (R14f 1.2); its brachialis is a little under it. The brachioradialis place differs because Kobayashi measured the length over which the muscle was visible on MRI, while the atlas surface includes the long distal tendon to the styloid. In the composite build with grown muscles the biceps ends 5 % over its target because it grows back into the space the scaling freed.

### 3.3 Volumes

The muscles' voxel volumes match their atlas surfaces to 0.1 % after voxelisation (biceps long 95.45 against 95.46 cm³), lose 0.6–5 % to the overlaps (triceps lateral 129.8 → 125.9 cm³, mostly to the deltoid's spinal part) and gain 0.5–3 % (forearm muscles up to 24 %) by growing. The final surfaces, drawn on 2 mm cells, enclose 2–4 % more than the voxels (biceps long 98.8 cm³, humerus 158.4 against 153.5 cm³) because a layer one voxel thick (the fascia, 150 cm³ at 1 mm, 58 cm³ on the cells) loses half of itself on each side to its thicker neighbours. Skin, at 1–2 mm, cannot be held by 2 mm cells either (252 → 350 cm³).

### 3.4 Fat and skin

At the central levels the subcutaneous fat is 24.6 % of the upper arm's section and 16.7 % of the forearm's, against MULTIS's 21.6 % (SD 7.8) and 14.1 % (SD 5.3) for young lean men: within one SD, a little high. One likely reason **(judgement, not tested)**: the fat is laid with MULTIS's thicknesses round an envelope that hugs the muscles more tightly than a real fascia, so the inner section is smaller.

## 4. The owner's two choices compared

Same rules, all four combinations (`volume-report.md`, last section):

| Quantity | anatomy + atlas (default) | anatomy + composite | atlas + atlas | atlas + composite |
|---|---|---|---|---|
| biceps long / short (cm³) | 95.6 / 74.2 | 49.5 / 38.8 | 94.2 / 73.4 | 45.6 / 36.1 |
| brachialis (cm³) | 75.8 | 92.8 | 74.3 | 86.0 |
| brachioradialis (cm³) | 83.6 | 72.8 | 79.0 | 67.4 |
| triceps long / lateral / medial (cm³) | 132.3 / 127.3 / 62.4 | 134.0 / 129.4 / 65.6 | 131.3 / 125.9 / 61.1 | 131.3 / 125.9 / 61.1 |
| intermuscular filler (cm³) | 70.2 | 67.3 | 178.1 | 195.8 |
| inside the fascia / muscle / filler at mid-arm (cm²) | 42.8 / 37.8 / 1.9 | 36.7 / 31.3 / 2.2 | 42.8 / 37.8 / 1.9 | 36.7 / 31.3 / 2.2 |
| whole mid-arm section (cm²) | 68.1 | 60.3 | 68.1 | 60.3 |

- **Filler from anatomy against the atlas's holes:** 108 cm³ more filler with `atlas`, almost all of it in the forearm and near the axilla; the muscles there are 1–3 cm³ (forearm muscles up to 20 %) smaller. At mid-arm the two are the same, because the atlas's gap there is already under the budget.
- **Composite build:** the biceps halves in volume, brachialis grows by a fifth, brachioradialis shrinks by a tenth, and the mid-arm section falls by 8 cm² (an arm about 1 cm smaller round). The other six of the nine bodies are unchanged (no measured section). The scaling is per section about the group's centre, so it shrinks tendons too; their ends stay on the bone only where the growth gives them back **(caveat)**. The composite surfaces were not built into a tissue definition this round.

## 5. Surfaces and their quality

`arm-surfaces.json` (4.6 MB) holds 1.3 × 10⁵ shared vertices and the triangles of the interfaces of the twelve builder bodies; the whole set has 825 interfaces and 6.3 × 10⁵ triangles (`--out DIR` writes it for any choice). Per body (volume-report, "Triangle quality"):

| Body | Surface | Triangles | Mean edge (mm) | Edge CV | Smallest angle: mean / 5th pct / min | Under 20° | Under 5° | Radius ratio, 95th pct |
|---|---|---|---|---|---|---|---|---|
| biceps long | shared | 13,504 | 1.98 | 0.26 | 41.6° / 26.9° / 7.8° | 1.4 % | 0 | 1.64 |
| biceps long | atlas FJ1478 | 1,426 | 8.10 | 0.96 | 13.6° / 2.2° / 0.3° | 77.8 % | 22.3 % | 67.8 |
| brachialis | shared | 15,120 | 1.99 | 0.25 | 41.2° / 26.8° / 5.5° | 1.5 % | 0 | 1.64 |
| brachialis | atlas FJ1486 | 1,746 | 7.13 | 1.11 | 15.0° / 2.7° / 0.2° | 73.9 % | 17.2 % | 51.7 |
| triceps medial | shared | 11,444 | 2.01 | 0.25 | 41.4° / 27.7° / 4.3° | 1.6 % | 0.01 % | 1.61 |
| triceps medial | atlas FJ1480 | 832 | 8.08 | 1.21 | 17.8° / 3.2° / 0.9° | 65.6 % | 11.2 % | 39.8 |
| humerus | shared | 21,072 | 1.95 | 0.25 | 41.6° / 27.7° / 5.7° | 1.4 % | 0 | 1.63 |
| humerus | atlas FJ3368 | 3,784 | 4.18 | 1.21 | 32.0° / 9.1° / 1.4° | 20.8 % | 1.2 % | 6.58 |

(`tissue.json`, which the solver uses today, has the atlas's triangulation moved by the relaxation, and the same quality.)

**Checks** (volume-report, "Checks", and tests): every voxel carries one label; every label's surface is closed and consistently oriented; the labels' enclosed volumes add up to the outer surface's to 5e-16 (no gap, no overlap); `arm_volume`'s tests check the distance transform against brute force, the voxeliser on a sphere (1 %), the multi-label extraction on three blocks (closed, oriented, volumes adding up, junction lines found), the edge-manifold repair, the bridging of a broken tendon, R14f's sections, and that every body of the committed file is closed and that biceps and brachialis share an interface.

## 6. The tissue builder on the shared surfaces

`cargo run -p arm_builder -- --volume` reuses `tissue::build` with the surfaces taken from `arm-surfaces.json` for the builder's bodies (the scapula and the second metacarpal stay the atlas's, for the attachment search only). Every rule of `tissue-spec.toml` applies unchanged: contact reach, fibre-span rule, footprints, septa, held areas, internal tendons. Two steps are skipped because the surfaces share vertices with their neighbours: the free tendons are not thinned, and the overlap is not relaxed (it is measured: 0.00 mm everywhere). `tissue-volume.json` is 4.8 MB (`tissue.json` 0.75 MB).

Differences from `tissue.json` (both reports):

| Body | Vertices (volume / tissue.json) | Volume cm³ (volume / tissue.json) | Origin cm² (volume / tissue.json) | Insertion cm² (volume / tissue.json) |
|---|---|---|---|---|
| biceps long | 6,752 / 708 | 98.8 / 95.5 | 0.3 / 1.2 (scapula); held on the humerus 24.4 / 17.9 | 2.3 / 1.4 (radius) |
| biceps short | 5,851 / 911 | 77.1 / 74.0 | 0.5 / 0.5 | 2.5 / 3.9 (long head) |
| brachialis | 7,514 / 865 | 78.1 / 76.7 | 37.7 / 36.0 | 4.9 / 4.2 |
| brachioradialis | 7,198 / 2,439 | 86.8 / 79.1 | 4.3 / 4.1 | 2.0 / 1.8 |
| pronator teres | 2,579 / 909 | 15.5 / 12.1 | 5.0 / 5.0 | 1.3 / 1.0 |
| ECRL | 3,816 / 1,231 | 29.9 / 25.3 | 5.2 / 4.6 | 1.0 / 0.7 (second metacarpal) |
| triceps long | 8,113 / 795 | 137.3 / 133.2 | 3.4 / 5.6 (scapula) | 2.3 / 2.5 |
| triceps lateral | 7,667 / 1,303 | 131.6 / 129.9 | 33.7 / 32.2 | **0.9 / 1.6** |
| triceps medial | 5,704 / 417 | 64.8 / 64.1 | 22.1 / 23.5 | **0.5 / 6.8** |

**Concern: the triceps insertions.** The atlas draws the three heads' common tendon as three overlapping surfaces ending on the olecranon. Between tendons the deeper voxel wins, so on the volume the medial and lateral heads reach the ulna over 0.5 and 0.9 cm² (16 and 30 vertices), against 6.8 and 1.6 cm² today; most of their force would pass through the long head and the shared surface between the heads. A later round should give the common tendon one label (or tie the heads to each other there, as the short head is tied to the long one) **(judgement)**.

The forearm muscles are 10–28 % larger than their atlas surfaces (they grew into the forearm's gap, section 3.1); the line muscles' peak forces in `tissue-volume-report.md` follow their volumes.

## 7. P10's interfaces on the shared surfaces

`solver_cost.rs` (`measure_the_curl_setup_and_its_first_steps`: the nine bodies on 8 mm cubes, the first balance, the turn to 20°, the curl's first 12 steps of 5 ms with 2 kg), 8 threads, measure profile, at load 170–190. `print_interfaces` (new in `solver_cost.rs`) prints each interface's rest gaps as paired and its largest slip, pressure and |g − g₀| at the end. P10's interface law is unchanged: tied normal with the saturating shear of loose tissue (1e6 Pa/m, 300 Pa), reach 2 mm, held pairing renewed at each solve's start, penalty 1.25e9 Pa/m.

| Way | First balance | Turning to 20° (9 solves) | 12 steps | of them begun below 1 N | Analyses in the 12 steps | Elbow after 12 steps | Moment after 12 steps | Peak memory |
|---|---|---|---|---|---|---|---|---|
| atlas surfaces, today's contact (default; = P10's "off") | 126 | 322 | 296 | 132 | 84 | 19.3721° | 3.905 N·m | 0.38 GB |
| atlas surfaces, `interfaces=shared` (P10, not rerun) | 136 | 1,391 | 584 | 291 | 42 | 19.2883° | 3.707 N·m | — |
| volume surfaces, today's contact (`surfaces=volume`) | 115 | 1,096 | 308 | 185 | 146 | 18.8668° | 2.115 N·m | 1.33 GB |
| volume surfaces, `surfaces=volume,interfaces=shared` | **56** (1 search, 1 analysis) | **784** | **219** | 166 | 26 | 18.7321° | 1.961 N·m | 1.05 GB |

Wall times (load 170–190, for the record only): default 1,539 s for the whole measurement; volume with contact 3,464 s; volume with interfaces 1,285 s.

**Against P10 and against today's contact.**
- On the shared surfaces P10's method takes **2.7× fewer iterations than on the atlas surfaces** in the 12 steps (219 against 584), 1.8× fewer in the turning (784 against 1,391), and its first balance converges in one search of 56 iterations (P10: 136; in its inside-the-energy form it did not converge on the atlas).
- Against today's contact it is 0.74× the default's 12-step iterations (219 against 296) and 0.71× contact on the same volume surfaces (308), with a fixed pattern (26 analyses against 84 and 146). **R13c's pass mark (under half today's iterations) is still not met**, and the turning costs 2.4× the default's.
- **Today's contact on the volume surfaces is worse than on the atlas** in the turning (1,096 against 322): surfaces that start exactly touching are the worst case for unilateral contact (points switch on every iteration), on 7–9× as many points.
- **Rest gaps.** On the twelve paired interfaces 49–86 % of the area has a rest gap within 1 µm (biceps long / brachialis 73.5 %, biceps heads 86.3 %, triceps long / lateral 76.6 %); the rest are points of the first body within the 2 mm reach of the second across filler or round an edge, which keep a gap up to 2 mm. Nine of the 21 pairs have no point within reach (as in P10).
- **Pressures are still not tissue pressures.** At the end the largest pressures are 0.2–2.1 MPa with |g − g₀| up to 1.7 mm (biceps short / brachialis). The two sides of a shared surface are carried by two 8 mm lattices, which cannot move a 2 mm surface identically, and the tied normal's penalty turns the difference into force. That is the remaining error of route A (R13c 6.3) at this lattice spacing **(judgement)**; finer lattices, or an interface law whose normal stiffness reflects loose tissue rather than a penalty, would reduce it.
- **The model moved.** The elbow is 0.5–0.6° further from 20° after 12 steps and the moment is half (2.0–2.1 N·m against 3.9). The bodies differ (larger forearm muscles, the triceps insertions of section 6, the long head bound over 24.4 cm² of humerus); which of these lowers the moment was not separated this round.

## 8. Toggles

| Toggle | Where | Default | When off |
|---|---|---|---|
| `TISSUE_PATH=surfaces=volume` | `biomech_arm::tissue_surfaces::TissueSurfaces`, parsed beside the other keys in `tests/common/solver.rs` (`tissue_definition()`); used by `solver_cost.rs` and `tissue_lift.rs` | `atlas` (`TissueDefinition::atlas()`, compiled in) | **bit-exact:** the 28 state dumps of `solver_cost.rs` from this branch with no `TISSUE_PATH` and from a build of the base `5173cda5` are identical byte for byte |
| `arm_volume --filler anatomy\|atlas`, `--build atlas\|composite` | the volume tool; `[choices]` of the rules | `anatomy`, `atlas` | the committed files are those of the defaults |
| `arm_volume --voxel MM --cell MM --out DIR --labels FILE --quick` | resolutions, output | 1 mm, 2 mm, the committed files | — |
| `arm_builder --volume` | writes `tissue-volume.json` only | off | `arm_builder --check` passes: `arm.json`, `tissue.json` and every report unchanged |

New read-only accessor `CoupledTissue::interface_rest_gaps()` (biomech, 14 lines) for the rest gaps above; nothing calls it on the default path.

**Checks run.** `cargo test --workspace`: 968 passed, 7 failed, the known seven (wrist strength, elbow strength at 15°, the supraspinatus fibre length, the 2 kg curl's stray, the two chapter-table tests, `a_muscle_held_at_both_ends_pulls…`). `cargo clippy --workspace --all-targets`: clean. `cargo fmt --check`: clean. `./book/build.sh` (with the wasm32 build of `biomech`): built, source check passes. `node tools/labcheck/labcheck.mjs`: 74 laboratories, 0 failed. `arm_volume --check` and `arm_builder --volume --check` from fresh processes: the committed files are reproduced byte for byte (an earlier build was not, because the smoothing summed neighbours in a hash map's order; the lists are now sorted).

## 9. For the owner

1. **Adopt the volume's surfaces for the next tissue round?** They meet the brief (no gap, no overlap, one surface per interface, even triangles, every step scripted). What they cost and change is in sections 6 and 7: 7–9× the surface points (peak memory 1.0–1.3 GB against 0.38 GB), larger forearm muscles, the triceps insertions (below), and half the elbow moment after 12 steps (not yet explained). With them, P10's interfaces become usable (2.7× fewer iterations than on the atlas) but are not yet cheaper than half of today's contact; whether to pursue them (finer lattices, a loose-tissue normal law) is the next decision.
2. **Surface cell.** 2 mm cells were chosen so that a 4.5 mm tendon survives; `--cell 3` or a decimation that keeps junction lines would cut the points by about half or more. No decimation was written this round.
3. **Filler from anatomy or from the atlas's holes; atlas or composite build.** Both are selectable; the default is anatomy + atlas, as asked. Measured against a closing envelope, the atlas's shaft gap is already under the real filler, so the filler choice matters only at the arm's ends and in the forearm (70 against 178 cm³ of filler). Whether to treat the measured filler as a floor (pushing muscle back where the neurovascular bundles run) is open.
4. **The tendon rule** (a muscle no thicker than 3 mm radius keeps its voxels against bone, ligament or a thicker muscle) is a judgement that keeps the long head's tendon and the triceps on the olecranon; it dents the bone by the tendon's groove. Its numbers are assumed.
5. **The triceps' common tendon** should be one label, or the heads tied there; as built the medial head reaches the ulna over 0.5 cm² (today 6.8 cm²).
6. **Thin layers.** At 2 mm cells the deep fascia (0.6–0.8 mm) and skin cannot be held: on the surfaces fascia keeps 58 of 150 cm³ and skin grows from 252 to 350 cm³. The tissue builder does not use them yet; if fascia becomes a membrane body (R10a, R14g) it should be built as a sheet on the envelope's surface, not as voxels.
7. **Septa, neurovascular channels and nerves** are not separate labels: the vessel meshes (BodyParts3D FJ2268–FJ2373, CC BY 4.0) have not been downloaded (R14f 9.5).
8. **Commit size.** `arm-surfaces.json` (4.6 MB) and `tissue-volume.json` (4.8 MB) are committed so that `arm_builder --volume --check` and `TISSUE_PATH=surfaces=volume` work without rebuilding; the whole set of surfaces and the voxels are written only on request (`--out`, `--labels`).

## Sources

No new sources. Used as registered: `bodyparts3d-licence`, `bodyparts3d-2009`, `neumann2018`, `pirri2021`, `kobayashi2026`, `yamamoto2026`, `mercer2007`, `konschake2017`, `gray1918`, `gallagher2014` (and through R14f's budget `fisse2021`, `maruhashi2017`, `mahler2011`, `tubbs2009`, `iatridis2003`, `pirri2021crural`). Method references (not registered; cited for the method only): Felzenszwalb P F, Huttenlocher D P (2012), Distance transforms of sampled functions, Theory of Computing 8:415–428; Frisken S F (2022), SurfaceNets for multi-label segmentations with preservation of sharp boundaries, Journal of Computer Graphics Techniques 11(1):34–54; Taubin G (1995), A signal processing approach to fair surface design, SIGGRAPH '95:351–358.
