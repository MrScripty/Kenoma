# R21b: van Beesel 2025's rotator cuff data

Written 2026-11-19 on `feature/accurate-arm-baseline` at d8021c61, for the lead of round 21. It follows `shoulder-round3.md` section 2, where the cuff parts' insertion bands converge on a narrow footprint. Every number marked *computed here* comes from `tools/research/r21/r21b_cuff_footprints.py` (53 of 53 values match).

## Summary

- **Licence: open.** Zenodo record 14063538 is the only published version of concept 10.5281/zenodo.13381978; the earlier 13381979 holds no files. The licence is quoted verbatim from the API, `"rights": [{"id": "cc-by-4.0", "title": {"en": "Creative Commons Attribution 4.0 International"}, ... "url": "https://creativecommons.org/licenses/by/4.0/legalcode"}]`. The paper is CC BY 4.0 as registered.
- **Contents.**
  - MeshFiles.zip is 183,660,743 bytes: 155 entries, nine hominoid specimens, `.obj` in millimetres.
  - The one human (specimen 36: man, 81 y, fresh-frozen) has 19 meshes: five muscle volumes, scapula, three humerus copies (one per dissection layer's arm position), five scapular origin patches and **five humeral insertion patches**.
  - DataAndCode.zip (319,992 B) holds Table 2 as `Muscle_data.xlsx` and four notebooks.
- **The meshes check out.** The five scapular origin patches reproduce the paper's origin areas to the printed digit (65.674 cm² for infraspinatus, *computed here*). The humeral patches are open surfaces lying on their humerus copy: subscapularis and teres major are cut from it (0.0 mm), and the others are 0.7–1.0 mm off (median).
- **Footprints of this donor** (*computed here*):

  | Muscle | Area (mm²) | Length × width (mm) | Registered comparison |
  |---|---|---|---|
  | infraspinatus | 218 | 18.4 × 15.3 | `dugas2002` 176 ± 40, z +1.0 |
  | subscapularis | 551 | 48.9 × 16.6; 43.8 along the humerus | `gabardo2024` 37.3 ± 4.6 by 16 ± 2.2, z +1.4 / +0.3 |

- **What it means for the model.** Cut into equal-area bands as `muscle_parts.rs` does, the subscapularis footprint puts its first and last part centres **30.5 mm** apart, against **15.3 mm** in the model. The infraspinatus's two centres are 7.6 mm apart, against 7.9 mm in the model; this donor's infraspinatus footprint is short (18.4 mm, against 29–33 mm in `curtis2006` and `mochizuki2008`). So the subscapularis bands are where the meshes would help: the model's are half as wide as measured.
- **Recommendation.** Take the subscapularis (and, as a check, infraspinatus) humeral patches into the atlas humerus's frame by a rigid-plus-scale registration of the proximal humerus. Use each patch as the cuff part's insertion area in `muscle_parts.rs` in place of the tendon's far end. Commit only the transferred patch, with attribution.
- **Open questions for the owner.**
  - One donor, aged 81: use the meshes' shape but scale their length to `gabardo2024`/`curtis2006`'s means?
  - Whether to replace the atlas cuff surfaces altogether. Round 3 chose to split the atlas instead.

*Plain words.* **Footprint**: the area on bone where a tendon attaches. **Open patch**: a surface with an edge, not a closed solid. **Registration**: finding the move (and scale) that lays one bone mesh over another, so data on one can be carried to the other.

## 1. The record and its licence

- **API.** `https://zenodo.org/api/records/14063538`; the concept DOI 10.5281/zenodo.13381978 resolves to it.
  - The record (DOI 10.5281/zenodo.14063538) was created 2024-11-10, publication date 2025-01-04.
  - Creators: van Beesel J, Melillo S, Vereecke E.
  - Related identifier: "isSupplementTo" 10.1111/joa.14199.
  - `/versions` lists 14063538 (two files) and 13381979 (no files), both `cc-by-4.0`.
- **The record's own instruction** (description, verbatim): "If you use this data or code in your research, please cite the associated open-access manuscript ... and this zenodo repository."
- **Files** (md5 as Zenodo's; sha256 computed here):
  - `MeshFiles.zip`, 183,660,743 B, md5 `33d585f34d76ece5bd90cd36f7f2a237`, sha256 `1a48a1aa181694b2c42f85549c0e3323da867d3793fee3273a63215551cfc8b7`;
  - `DataAndCode.zip`, 319,992 B, md5 `50ad9dea0c54cc24c8da085c0f8c0bcb`, sha256 `4456495073a8a19485e8e09857b04f1553a34d78725a17c3067afda887467d32`.
- **Where they are.** Fetched into the git-ignored `local/research-data/vanbeesel2025/` (`.gitignore` has `/local/`). The script reads them in memory and never extracts them.

## 2. What the human specimen holds

**Specimen.** ID 36, *Homo sapiens*, male, 81 y, UZ Gent. From the paper (`vanbeesel2025`, read in full in R10b; methods re-read here through Europe PMC):

- "frozen shortly after death and stored at −20°C";
- full-body CT before dissection;
- origins and insertions "pinned on the bones" as the muscles were excised;
- surface scans (Artec) aligned to the CT bones;
- "three different humerus orientations, one for each of the three layers";
- insertion areas drawn with Maya's Quad Draw on the aligned humerus.

Side not stated in the part read; check it when registering (mirror if left).

| File (36-Homo-sapiens/) | What it is | Size |
|---|---|---|
| Scapula.obj | CT scapula | 36.0 MB |
| Humerus_subscap / _SupraInfraTerMin / _TerMaj.obj | the humerus in the arm position of each layer (whole bone, judgement from the bounding boxes) | 28.2–28.6 MB each |
| Supraspinatus, Infraspinatus, Subscapularis, TeresMinor, TeresMajor.obj | muscle volumes, closed (XROMM export) | 0.4–0.8 MB |
| *_Scapula.obj (5) | scapular origin patches | 0.6–7.9 MB |
| Supraspin_Humerus, Infraspin_Humerus, TeresMin_Humerus.obj | humeral insertion patches, aligned with Humerus_SupraInfraTerMin | 0.16–0.29 MB |
| Subscapularis_humerus.obj | aligned with Humerus_subscap | 0.37 MB |
| TeresMajor_Humerus.obj | aligned with Humerus_TerMaj | 0.19 MB |

- **Units** are millimetres: the origin areas reproduce Table 2 in cm².
- **The frame** is the specimen's CT frame, not an anatomical one.

### Checks and footprint measures (*computed here*)

| Muscle | Scapular origin (cm², = Table 2) | Humeral patch: area (mm²) | Length (mm, 1st principal) | Width (mm, 2nd) | Extent along the humerus (mm) | Distance to its humerus, median / 95th pct (mm) |
|---|---|---|---|---|---|---|
| supraspinatus | 36.68 | 425 | 33.9 | 14.4 | 11.3 | 0.7 / 1.8 |
| infraspinatus | 65.67 | 218 | 18.4 | 15.3 | 16.3 | 0.7 / 1.6 |
| teres minor | 9.06 | 318 | 23.1 | 17.7 | 22.5 | 1.0 / 2.5 |
| subscapularis | 104.53 | 551 | 48.9 | 16.6 | 43.8 | 0.0 / 0.0 |
| teres major | 9.11 | 280 | 41.2 | 7.9 | 41.1 | 0.0 / 0.0 |

- **Topology.** Every humeral patch is one open disc: Euler characteristic 1, with 192–371 boundary edges.
- **Humerus axis.** The long axis is the first principal direction of the paired humerus mesh's vertices.
- **Comparisons with registered series (z).**
  - infraspinatus area against `dugas2002`: +1.0;
  - supraspinatus area: **+4.1**. Judgement: this patch takes in the anterior tendinous half that `mochizuki2008` describes reaching toward the lesser tuberosity;
  - subscapularis extent along the humerus against `gabardo2024`: +1.4; its width: +0.3.

## 3. Use for the model's insertion bands

**Now** (`crates/arm_builder/src/muscle_parts.rs`, shoulder round 3):

- The insertion area is the atlas tendon's far end.
- It is cut into equal-area bands along the direction `across`: perpendicular to the line of pull, in the origin plane, pointing up.
- The model's part insertions are 7.9 mm apart for infraspinatus, and 7.5, 8.0 and 15.3 mm apart for subscapularis (superior to middle, middle to inferior, end to end) (*computed here*).

**The same rule on van Beesel's patches** (bands along the humerus axis; along the patch's own length gives the same within 0.3 mm; *computed here*):

| Part centres | Model | van Beesel 36 |
|---|---|---|
| infraspinatus superior–inferior | 7.9 | 7.6 |
| subscapularis superior–middle | 7.5 | 14.6 |
| subscapularis middle–inferior | 8.0 | 16.7 |
| subscapularis superior–inferior | 15.3 | **30.5** |

- **Where it helps.** The measured subscapularis footprint is about twice as tall as the model's. Its lower third is the muscular part that `gabardo2024` describes reaching down to the humeral neck.
- **Ackland's arms.** That lower band sits further from the head's centre, which is the direction Ackland's large flexion arms (10–35 mm) need (judgement; not computed: the transfer is not built).
- **Infraspinatus would not change** with this donor. Its measured footprints elsewhere are 29–33 mm long (`curtis2006`, `mochizuki2008`, abstracts), so this donor is short there.

**Build steps (proposed).**

1. In a script outside the data folder, register `Humerus_subscap.obj` (and `Humerus_SupraInfraTerMin.obj`) to the atlas humerus FJ3368. Use the proximal third only, rigid plus one uniform scale, ICP from a landmark start: head centre, the tuberosities and the shaft axis.
2. Carry `Subscapularis_humerus.obj` and `Infraspin_Humerus.obj` across with the same transform. Project their vertices onto FJ3368 and check the median gap, as here (≤ 1 mm).
3. Optionally scale the patch's length along the humerus to `gabardo2024`'s 37.3 mm (×0.85), the owner's choice.
4. Commit the transferred patches as small `.obj` or a point list, with a provenance note crediting van Beesel, Melillo and Vereecke (2025) and the Zenodo record (CC BY 4.0 requires attribution and a note of changes).
5. In `muscle_parts.rs`, let a cuff part's insertion area come from the patch in place of the tendon's far end. Re-run the round-3 checks: Ackland's signs and the middle subscapularis's 0.37 corner.

The muscle volumes and scapular patches are also usable: a second origin shape, and a subscapularis volume of 109.2 cm³ (Table 2, as registered).

## 4. Open alternatives (already registered)

| Id | Subjects | Footprint data | Licence / read |
|---|---|---|---|
| `gabardo2024` | 12 shoulders, 6 Thiel cadavers (4 F, 2 M) | subscapularis 37.3 ± 4.6 × 16 ± 2.2 mm, tapering distally; upper part tendinous, lower muscular | CC BY-NC 4.0, full |
| `curtis2006` | 20 fresh-frozen | maximum length × width: subscapularis 40 × 20, infraspinatus 29 × 19, supraspinatus 23 × 16, teres minor 29 × 21 mm | closed, abstract |
| `dugas2002` | 20 fresh-frozen, digitiser | supraspinatus 1.55 ± 0.66, infraspinatus 1.76 ± 0.40 cm² | closed, abstract |
| `mochizuki2008` | 26 of 113 shoulders | supraspinatus 6.9 × 12.6, infraspinatus 10.2 × 32.7 mm | closed, abstract |

None of these gives a shape, only sizes. So van Beesel's patch, possibly scaled to these means, is the only open shape found.

## 5. Proposed CSV rows

`reference/measurements/` (new file `g_vanbeesel2025_humeral_footprints.csv`, *computed here*):

```
muscle,area_mm2,length_mm,width_mm,extent_along_humerus_mm,population,method,locator,source_id
supraspinatus,425,33.9,14.4,11.3,"one fresh-frozen male, 81 y (specimen 36)","insertion pinned at dissection, surface-scanned, drawn on the CT humerus (Maya Quad Draw); area and principal extents of the patch computed here",MeshFiles.zip 36-Homo-sapiens/Supraspin_Humerus.obj,vanbeesel2025
infraspinatus,218,18.4,15.3,16.3,(as above),(as above),.../Infraspin_Humerus.obj,vanbeesel2025
teres minor,318,23.1,17.7,22.5,(as above),(as above),.../TeresMin_Humerus.obj,vanbeesel2025
subscapularis,551,48.9,16.6,43.8,(as above),(as above),.../Subscapularis_humerus.obj,vanbeesel2025
teres major,280,41.2,7.9,41.1,(as above),(as above),.../TeresMajor_Humerus.obj,vanbeesel2025
```

## 6. Book, lab, Lean (brief)

- **Book.** One paragraph in the cuff section: a footprint's height sets how far apart the parts' lines of pull are, and so whether the lower subscapularis can flex the arm.
- **Lab.** Toggle the insertion band height and watch the parts' moment arms. Trivial compute.
- **Lean.** Nothing worth proving; the band cut is tested.

## Sources

| Proposed id | Citation | URL / DOI | Licence | Read |
|---|---|---|---|---|
| `vanbeesel2025` (registered) | van Beesel J, Melillo S, Vereecke E (2025). J Anat 246(5):709–723. | 10.1111/joa.14199 | CC BY 4.0 | full (methods re-read) |
| `vanbeesel2025-zenodo` | van Beesel J, Melillo S, Vereecke E (2025). 3D Reconstruction of Shoulder Muscles in Hominoid Primates: Correlating Scapular Attachment Areas with Muscle Volume [data set]. Zenodo. | 10.5281/zenodo.14063538 (concept 10.5281/zenodo.13381978) | CC BY 4.0 | full (file list; human meshes and Table 2 read) |
| `gabardo2024`, `curtis2006`, `dugas2002`, `mochizuki2008` (registered) | as registered | as registered | as registered | as registered |
| `ackland2008` (registered) | as registered | as registered | closed | as registered |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Curtis et al. 2006; Dugas et al. 2002; Mochizuki et al. 2008 (full texts) | as registered | footprint shapes (figures), SDs of length and width, sex split | library |
| Ackland et al. 2008, sub-region boundaries | 10.1111/j.1469-7580.2008.00965.x (open, PMC2644775) | how Ackland divided subscapularis and infraspinatus, so the bands can match his parts | no access needed: a reading task for the next round |
