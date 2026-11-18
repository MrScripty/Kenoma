# Interim vessel geometry: the BodyParts3D arm vessels, repaired

Lane G, 2026-11-18. The owner approved on 2026-11-18 that the BodyParts3D 4.0 arm vessels be repaired and
committed as interim geometry (CC BY 4.0, attributed like the committed bones and muscles), until the project
segments its own vessels from open imaging (roadmap, "Owner decisions, 2026-11-18"). The repair list is R18b's
(`reports/r18b-vessels.md`, sections 2.2 and 6, step 1).

This lane makes geometry only. The vessels are **not** labels in the arm volume and are **not** in the solver;
that is roadmap step 10 (section 6 says what it needs).

**Words used here.**
- *Watertight* (or *closed*): the surface has no hole, so it has a well-defined inside and an enclosed volume.
  Tested as: every edge is shared by exactly two triangles, traversed in opposite directions.
- *Manifold*: every edge has exactly two triangles and the triangles round each vertex form a single fan, so the
  surface never touches itself at a point or along an edge.
- *Euler characteristic*: vertices − edges + faces. It is 2 for any closed surface without handles, such as a
  capped tube.
- *Centreline*: the line along the middle of a tube. Here it joins the centres of rings of surface points at equal
  walking distance (over the surface) from one end of the tube.
- *Station*: a point on the centreline where the tube is cut by the plane perpendicular to it. The station's
  *diameter* is that of the circle with the cut's area, √(4A/π).
- *Outer* and *lumen*: an artery's outer diameter includes its two walls; the lumen is the channel inside.
  Ultrasound papers report the lumen. R18b found the atlas arteries drawn at the outer wall.

---

## Summary

1. **Fifteen vessels repaired and committed** in `models/atlas/bodyparts3d/vessels_interim/`: the axillary,
   brachial, deep brachial, radial, ulnar, common interosseous and anterior interosseous arteries; the axillary,
   medial brachial, basilic, cephalic, median cubital, radial, ulnar and median antebrachial veins. Each is one
   closed, manifold tube with Euler characteristic 2, positive volume and no crossing triangles.
2. **The damage was smaller than R18b's count suggested.** Every open edge and every extra "piece" in these 15
   files (10 in the cephalic vein, 14 in the radial vein, 7 in the medial brachial vein) is a *seam*: the atlas's
   polygon reduction wrote the same vertex twice, once for each side. Merging vertices at exactly the same position
   closes all of them. No hole needed filling, no piece needed dropping and no vertex moved. R18b counted pieces
   and open edges without merging first.
3. **One size corrected: the cephalic vein**, scaled toward its centreline by 0.662, from a median station
   diameter of 4.00 mm to 2.65 mm, the circle of the measured 5.5 mm² cross-section (`cappelletti2022`, full,
   n = 30). At the epicondyle level it is now 2.60 mm against 2.7 ± 1.4 mm measured (`mukai2020`, full, n = 20).
4. **The 18 mm "flare" R18b reported at the cephalic's upper end is not in the mesh.** It came from R18b's
   horizontal slicing, which cuts the vein lengthwise where it turns medially to the axillary vein. Cuts
   perpendicular to the centreline find a largest diameter of 5.0 mm before the correction (3.3 mm after). So
   nothing was trimmed there.
5. **The other sizes were left as the atlas has them.** Against measurements:
   - within: brachial (both ends), basilic, median cubital, anterior interosseous, the bifurcation level;
   - below by about one standard deviation: the radial and ulnar arteries 2 cm above the wrist (outer 2.65 mm
     against 3.3–3.4 ± 0.5–0.6 mm expected);
   - above: the deep brachial artery (outer 3.42 mm against 2.86 ± 0.5 mm) and its length (79 mm against a
     median of 57.6 mm, abstract only); the medial brachial vein (one tube for a pair);
   - below, from a cadaver abstract only: the axillary vein (6.75 mm against 10.4 ± 2.1 mm).
   None of these is corrected, because each is either within about one standard deviation or rests on an abstract
   or preprint, which R18b's conventions treat as a lead, not a model input. They are listed for the owner
   (section 7).
6. **Reproducible.** `tools/meshes/repair_bp3d_vessels.py` (standard-library Python) checks each input's sha256,
   writes the 15 surfaces, `manifest.json` and `centrelines.json`, and `--check` regenerates them and compares
   byte for byte. Run twice: `--check: all 17 committed files match`. About 26 s.

---

## 1. Inputs

- **Files.** The 15 release-4.0 members, from `local/research-data/bp3d-vessels/` (git-ignored), as fetched by
  `tools/research/r18b/r18b_bp3d_vessel_fetch.py`. That script checks the archive's length and central-directory
  sha256 against `models/atlas/bodyparts3d/manifest.json` and each member's CRC-32. The repair tool pins each of
  the 15 files' own sha256 (`VESSELS` in the script) and stops on any difference. The fetch was not re-run; the
  local copy's hashes match the pins and R18b's listing hash.
- **Licence.** CC BY 4.0. The files' own headers say CC BY-SA 2.1 Japan, the same stale line as the committed
  release-4.0 meshes; `models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md` reconciles it (the header points to the
  archive's licence page, which grants CC BY 4.0 since 2025-02-27). That record now has a row for
  `vessels_interim/`.
- **Subject.** The atlas vessels were hand-modelled on the TARO framework (`nagaoka2002`; `bodyparts3d-2009`):
  a Japanese man, 22 y, 172.8 cm, 65 kg. The release note warns "the data may still contain many ERRORS". The
  subject is recorded in the manifest (`source_subject`) for later personalisation.
- **Selection.** R18b section 6 step 1 (brachial, radial, ulnar, deep brachial, axillary artery and vein,
  basilic, cephalic, median cubital, medial brachial vein) plus the other trunks of its section 2.1 table (common
  and anterior interosseous arteries; radial, ulnar and median antebrachial veins). The hand and digital vessels
  and the collateral and recurrent branches (under 2 mm) are left out, as R18b section 4.3 recommends.

## 2. What was done to each file

Every output file's header and `manifest.json` (`repairs`) record the steps.

| File | Vessel | Source pieces | Vertices merged | Result | Volume (cm³) | Size |
|---|---|---|---|---|---|---|
| FJ2268 | axillary artery | 1 | 0 | already closed | 3.798 | unchanged |
| FJ2271 | brachial artery | 1 | 0 | already closed | 6.363 | unchanged |
| FJ2277 | deep brachial artery | 1 | 0 | already closed | 0.645 | unchanged |
| FJ2294 | radial artery | 1 | 0 | already closed | 1.995 | unchanged |
| FJ2310 | ulnar artery | 1 | 0 | already closed | 1.864 | unchanged |
| FJ2275 | common interosseous artery | 1 | 5 | closed by merging | 0.083 | unchanged |
| FJ2266 | anterior interosseous artery | 3 | 10 | closed by merging | 0.273 | unchanged |
| FJ2269 | axillary vein | 2 | 37 | closed by merging | 4.490 | unchanged |
| FJ2341 | medial brachial vein | 7 | 50 | closed by merging | 4.973 | unchanged |
| FJ2270 | basilic vein | 2 | 3 | closed by merging | 7.131 | unchanged |
| FJ2272 | cephalic vein | 10 | 68 | closed by merging | 7.985 → **3.522** | **scaled 0.662** |
| FJ2287 | median cubital vein | 1 | 0 | already closed | 0.704 | unchanged |
| FJ2296 | radial vein | 14 | 70 | closed by merging | 1.165 | unchanged |
| FJ2312 | ulnar vein | 1 | 3 | closed by merging | 1.591 | unchanged |
| FJ2286 | median antebrachial vein | 3 | 21 | closed by merging | 1.086 | unchanged |

- The volumes after merging equal the headers' `Volume(cm3)` to the third decimal (axillary artery 3.798 against
  3.797), so the merge changes no shape.
- **Checks on every output, after it is written and read back:** one piece; every edge shared by exactly two
  oppositely oriented triangles; every vertex a single fan; Euler characteristic 2; positive enclosed volume; no
  pair of triangles that share no vertex crossing each other (edge-through-triangle test on a 2 mm grid). All 15
  pass. A file that failed any check would stop the run: the tool does not patch holes or drop pieces silently.
- **Coordinates** are written to 4 decimals (the atlas has 3), in the atlas frame: millimetres, x toward the
  subject's left, y toward the back, z up.

**The cephalic correction.**
- Method: every vertex moves toward its nearest point on the centreline by the one factor 0.662. The vein keeps
  its course, its taper along the arm (2.0 mm at the wrist to 3.3 mm at the top after scaling) and its cross-section
  shape.
- The factor maps the median station diameter (4.00 mm, from 124 stations) to 2.65 mm.
- Why the area, not a diameter: veins are not round (`mukai2020` notes they are flattened, so its maximum
  diameter overstates the circle). `cappelletti2022` measured cross-section area, the quantity the circle matches.
- Why no wall was added: ultrasound sees the lumen, and no cephalic wall thickness was found (R18b 3.2). A vein
  wall is thin, so the error is small, but the surface is the lumen. *(judgement)*
- The upper-arm value of 3.1 mm (`araujo2009`, conference abstract) and the cadaver lumen of 1.8 mm (`kiray2013`)
  bracket the result; neither was used to set it.

**Not done from R18b's list, and why.**
- *Trim the overlaps at the brachial bifurcation.* Not done. The child vessels' ends lie 1–3 mm inside their
  parent's tube (section 4). Each surface is a separate closed tube, so the overlap is what makes their union
  continuous; trimming would open a seam that would have to be closed again, and gains nothing for a volume
  labelling, which takes the union. The junctions are recorded instead.
- *Rescale the brachial lumen to `holder2021` by sex and age.* Not done. The atlas brachial is within the
  measured range for its subject (a 22-year-old man: `holder2021` 50th percentile lumen 3.80 mm, outer about
  4.6 mm; atlas 4.08 mm 10 mm above the bifurcation, see section 3). Sex and age scaling is personalisation, which
  the data policy says to record but not build yet.
- *Add a mirrored second vena comitans.* Not done. Its spacing and size are unmeasured (R18b: "a judgement until
  measured"). The single medial brachial, radial and ulnar veins stay as the atlas has them.

## 3. Check against measurements

The comparison is in `manifest.json` (`comparison_with_measurements`) and printed by the tool. Arteries are
compared at the outer wall: lumen plus two walls, with the brachial wall 0.40 mm (`bjarnegard2010` IMT, abstract)
and the radial wall 0.28 mm (`laurent1994` IMT, abstract; used for the ulnar and deep brachial too, a judgement).
The wrist is the mean height of the two styloid tips; the elbow is the epicondyle midpoint
(`models/atlas/bodyparts3d/landmarks.json`). "Measured" is healthy living adults unless stated.

### 3.1 Diameters

| Site | Model | Measured | Source (read) | Verdict |
|---|---|---|---|---|
| Brachial artery, top 20 mm (outer) | 6.84 mm | 5.5 mm lumen, young, + walls = 6.3 mm | `bjarnegard2010` (abstract) | within ± 0.8 mm (band is a judgement) |
| Brachial artery 10 mm above its end (outer) | 4.08 mm | lumen 3.6 ± 0.6 mm 1 cm above the bifurcation (n 304) + walls = 4.4 ± 0.6; male 20 y 50th percentile lumen 3.80 mm | `zhang2025`, `holder2021` (full) | **within** |
| Radial artery 2 cm above the wrist (outer) | 2.65 mm | lumen 2.8 ± 0.6 mm (n 304) + walls = 3.36 mm | `zhang2025` (full) | **below** by 0.7 mm (1.2 SD) |
| Ulnar artery 2 cm above the wrist (outer) | 2.65 mm | lumen 2.7 ± 0.5 mm (n 304) + walls = 3.26 mm | `zhang2025` (full) | **below** by 0.6 mm (1.2 SD) |
| Deep brachial artery, first 10 mm (outer) | 3.42 mm | 2.3 ± 0.5 mm (n 28, ultrasound) + walls = 2.86 mm; origin 2.86 mm (1.74–4.22), cadaver | `vandepol2016` (full); `przybycien2025` (abstract) | **above** by 0.6 mm (1.1 SD); within the cadaver range |
| Anterior interosseous artery, median of stations | 1.44 mm (0.66–2.24) | 1.59 ± 0.05 proximal, 1.30 ± 0.07 distal (CT angiography) | `kodaira2026` (abstract) | within (lead only); the atlas tapers further, to 0.7 mm |
| Axillary vein, top 20 mm | 6.75 mm | 10.4 ± 2.1 mm proximal, cadaver | `ibis2026` (abstract) | **below** by 1.7 SD (lead only) |
| Basilic vein 2–4 cm above the medial epicondyle | 4.80 mm | 5.1 ± 1.3 mm (96 veins); 4.6 mm from 16.9 mm² | `mahler2011`, `cappelletti2022` (full) | **within** |
| Cephalic vein, median of stations (corrected) | 2.67 mm (1.99–3.31) | 2.65 mm from 5.5 mm²; upper arm 3.1 mm; cadaver lumen 1.8 mm | `cappelletti2022` (full); `araujo2009` (conf-abs); `kiray2013` (full) | set to the target |
| Cephalic vein at the epicondyle level (corrected) | 2.60 mm | maximum 2.7 ± 1.4 mm at the elbow (n 20) | `mukai2020` (full) | **within** |
| Median cubital vein, median of stations | 3.48 mm | maximum 4.4 ± 1.1 mm at the elbow (n 20; flattened) | `mukai2020` (full) | **within** |
| Medial brachial vein, median of stations | 5.29 mm (3.56–6.47) | about 2.8 mm each, a pair; as one circle 3.96 mm | R14f lead (preprint) | **above** (lead only) |
| Radial, ulnar, median antebrachial veins | 2.56, 2.99, 2.37 mm | not found | R18b 1.2 | nothing to compare |
| Common interosseous, axillary arteries | 2.59, 6.43 mm | not found | R18b 1.1 | nothing to compare |

**Taper.** Every atlas vessel is a smoothly, almost linearly tapering tube (stations every 5 mm in
`centrelines.json`): the radial artery from 3.7 mm at its origin to 2.4 mm at the wrist, the ulnar from 3.7 to
2.5 mm, the brachial from 6.8 to 4.0 mm. So the radial and ulnar match R18b's whole-tube equivalent diameter
(3.1 mm, "matches") but are thin at the wrist, where the measurements were taken. A taper correction (keep the
origin, open the distal end) would be the change if the owner wants it; a single scale would make the origin too
thick.

### 3.2 Branching levels

| Level | Model | Measured | Source (read) | Verdict |
|---|---|---|---|---|
| Brachial artery end (bifurcation) below the epicondyle midpoint | 30.8 mm | radial origin 35.2 ± 9.4 mm below the intercondylar line (120 limbs) | `haladaj2018` (full) | **within** |
| Radial artery top below the epicondyle midpoint | 27.8 mm | same | `haladaj2018` (full) | **within** (the meshes overlap by 3 mm, section 4) |
| Common interosseous origin below the radial head centre | 30.5 mm | "just below the radial tuberosity" | textbook (R18b 1.1) | not measured |
| Deep brachial origin below the humeral head centre | 131.1 mm | not found | R18b 1.1 | not measured |
| Posterior interosseous artery emergence | absent | 6.6 ± 1.0 cm below the lateral epicondyle | `ai2025` (full) | **missing structure** |

The centreline end gives 30.8 mm; R18b's 31.3 mm used the mesh's lowest vertex. Both are within half a standard
deviation.

### 3.3 Lengths (centreline)

| Vessel | Model | Measured | Source (read) | Verdict |
|---|---|---|---|---|
| Deep brachial artery | 79.1 mm | median 57.6 mm (25 cadavers) | `przybycien2025` (abstract) | **longer** by 22 mm; no spread given; abstract only |
| Common interosseous artery | 14.5 mm | about 1 cm | textbook only | not measured |
| Axillary, brachial, radial, ulnar arteries | 120.9, 268.3, 260.8, 242.3 mm | not found | R18b 1.1 | nothing to compare |

The deep brachial in the atlas runs on as one tube where the artery divides into the middle and radial collateral
arteries, which may explain part of its extra length *(judgement)*.

## 4. Junctions and overlaps

**Junctions** (`manifest.json`, `junctions`). For each centreline end, the nearest vessel of the same kind and
the gap to its tube (negative: the end lies inside it). An end within 3 mm is counted as joining.

| Joins | Gap (mm) |
|---|---|
| brachial ← axillary artery (both ends meet) | −2.9 and −2.3 |
| deep brachial → brachial | −2.5 |
| radial → brachial; ulnar → brachial | −1.5; −1.0 |
| common interosseous → ulnar; anterior interosseous → common interosseous | −1.1; −0.7 |
| basilic → axillary vein; medial brachial → basilic at the axillary vein | −2.8; −0.8 |
| cephalic → axillary vein | −2.1 |
| median cubital: basilic above, cephalic below | −0.04; +0.24 |
| radial vein → medial brachial vein; ulnar vein → radial vein | −1.3; +0.06 |
| median antebrachial → basilic | −1.3 |

The arterial tree is connected from the axillary artery to the interosseous arteries, and the venous tree from
the forearm veins to the axillary vein. Free ends: the axillary artery's and vein's upper ends (they continue as
the subclavian vessels, not included), the deep brachial's lower end (the collaterals), and the forearm vessels'
wrist ends (the hand arches, not included).

**Overlaps between different vessels** (`manifest.json`, `overlaps`: the share of a surface's vertices inside
another's tube, approximated as its centreline plus the local station radius). Most are at the junctions above.
Two are along a course, not at a junction:
- the **ulnar vein runs through the ulnar artery** from z 818 to 1024 mm (about 10 % of each surface lies inside
  the other): the atlas drew the single vena comitans overlapping its artery;
- the **medial brachial vein overlaps the brachial artery** from z 1020 to 1061 mm (about 5 %).

In the body the veins lie beside the artery inside one sheath, so this is an atlas error. It does not matter for
these surfaces as files; it matters when they become labels (section 6).

## 5. Files

`models/atlas/bodyparts3d/vessels_interim/`:
- `FJxxxx_<vessel>.obj`: 15 surfaces, 2.7 MB in all;
- `manifest.json`: per file the atlas id, FMA concept id, name, kind, source and output sha256, source and result
  counts, the repairs, volume, area, equivalent diameter and length, centreline length; the cephalic's correction;
  the source subject; junctions, overlaps and the comparison table;
- `centrelines.json`: each surface's centreline (a point every 2 mm) and its stations (every 5 mm: arc length,
  point and diameter).

Attribution: "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0
International", in every file's header and the manifest, with the licence link, the source member and its sha256,
the list of changes, and a statement that the files are not under the repository's Apache-2.0 licence and come
without warranty (CC BY 4.0 section 3(a)).

**How to regenerate.** From the repository root (from a worktree, point `KENOMA_LOCAL` at the main checkout's
`local/`):

    python3 -I tools/research/r18b/r18b_bp3d_vessel_fetch.py local/research-data/bp3d-vessels   # once; network
    python3 -I tools/meshes/repair_bp3d_vessels.py            # writes vessels_interim/
    python3 -I tools/meshes/repair_bp3d_vessels.py --check    # regenerates and compares byte for byte

## 6. What roadmap step 10 needs

Step 10 makes nerves and vessels "passive tethered bodies in the filler", then adds pressure loads and blood mass.
For the vessels, it needs:

1. **A reader.** `crates/arm_volume/src/sources.rs` reads atlas surfaces only from `original/release4.0_isa_obj99/`.
   It needs a source for `vessels_interim/`, with the same atlas-to-model registration.
2. **A voxel size that can see them.** The volume is built at 1.0 mm voxels (`models/arm/volume/volume-rules.toml`).
   The anterior interosseous artery (0.7–2.2 mm) and the distal radial vein (1.7 mm) would be one or two voxels
   across. Either a finer grid near vessels or labelling from the centrelines (`centrelines.json`: a tube of the
   station radius) is needed.
3. **Claim rules.** Each vessel's kind in the claim order (`volume-rules.toml`): vessels sit inside the filler,
   and where an atlas vessel overlaps an atlas muscle, a rule (and a report of how much is claimed) is needed. The
   vessel–vessel overlaps of section 4 need a rule too (artery before vein is the natural one *(judgement)*); the
   ulnar vein and medial brachial vein would otherwise be partly erased.
4. **R14f's neurovascular channel** placed along these centrelines instead of from area budgets (R18b section 6,
   step 1), with the channel law of R18b step 2.
5. **For the arteries as rods** (R18b step 3): the centrelines here are the rest geometry; the junction table gives
   the tree; the tethers (collateral and recurrent arteries, the posterior interosseous crossing) are not in this
   set and must be added as points.
6. **Missing structures** still missing: the posterior interosseous artery, the second vena comitans of each pair,
   perforators, the profunda brachii veins, nerves and lymphatics.

## 7. Decisions for the owner

1. **Radial and ulnar distal calibre.** About 0.6–0.7 mm (1.2 SD) thin at the wrist, from a full-read study of 304
   adults. Correct the taper now, or leave until the project's own segmentation?
2. **Deep brachial artery.** 0.6 mm thick and 22 mm long against one full-read ultrasound study (n 28) and one
   cadaver abstract. Leave, or shorten at the collateral division?
3. **Axillary vein.** 6.75 mm against 10.4 ± 2.1 mm from one cadaver abstract. A living measurement would be
   needed before changing it (vein calibre depends on posture and pressure: R18b 4.2).
4. **The single venae comitantes** and their overlap with their arteries. Keep one vein per artery until measured,
   or add a mirrored second at a judged spacing (R18b's own suggestion)?

## 8. Book sentences

None changed. No chapter describes the vessel geometry yet.

## Sources

All by registry id; no new sources. `bodyparts3d-2009`, `bodyparts3d-licence`, `nagaoka2002` (atlas);
`cappelletti2022`, `mukai2020`, `araujo2009`, `kiray2013`, `mahler2011` (veins); `zhang2025`, `holder2021`,
`bjarnegard2010`, `laurent1994`, `vandepol2016`, `przybycien2025`, `kodaira2026`, `haladaj2018`, `ai2025`,
`ibis2026` (arteries and levels).
