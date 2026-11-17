# Data import, 2026-11-17: elbow-flexor cross-sections, two data sets, and OpenArm 2.0

The owner supplied files in a local downloads folder. The PDFs were read in place and not copied.
The OpenArm archive was unpacked under the git-ignored `local/openarm2/` (19 GB). Only our own
scripts read it, run with `python3 -I`, and nothing from it was executed. This note records
what was taken from each file, and where it went. Values are in `reference/measurements/`; subject
records are in `reference/measurements/subjects/arm-muscle-geometry.toml`.

| Source id | What | Licence (as stated in the file) | Read | Tables |
|---|---|---|---|---|
| `kobayashi2026` | MRI cross-section profiles every 1 % of length: biceps, brachialis, brachioradialis; 21 untrained adults | CC BY 4.0 (article, first page) | abstract → **full** | `f_kobayashi2026_elbow_flexor_acsa_profiles` |
| `fukuda2024` | Template segmentation of the left upper arm, 88 men; data on request | CC BY 4.0 (article); no licence for the data | full (re-read) | `f_multi_arm_muscle_image_datasets` |
| `pallareslopez2026` | Reaching dataset: ultrasound of triceps and brachialis, motion capture, EMG; 36 adults | CC BY 4.0 (article and Figshare data) | full (re-read; was already registered) | `f_multi_arm_muscle_image_datasets` |
| `openarm_simtk` | OpenArm 2.0 ultrasound volumes and biceps segmentations | CC BY 4.0 (readme.txt) | full | `f_openarm2_subjects`, `f_openarm2_biceps_scans`, `_profiles`, `_load_change`, `_summary` |

The data request for `fukuda2024` is in `fukuda2024-data-request.md`. Nobody was contacted.

## 1. Kobayashi et al. 2026

- **Setup.** 3 T MRI, supine, arm extended and relaxed. Slices 2.5 mm thick with 2.5 mm gaps; areas
  traced on every other slice and interpolated. Profiles resampled at 1 % of length, 0 % at the
  proximal end. The biceps' two heads were traced as one.
- **Profiles are figure-only.** The mean ± SD profiles (Pre and Post, both arms) are only in
  Figure 4, which is a 300 dpi raster image with no vector data, so they were not digitised.
  The supplementary tables were not obtained.
- **Peaks read by eye from Figure 4** (marked so in every row):

  | Muscle, before training | Peak place | Peak cross-section |
  |---|---|---|
  | Biceps | about 48 % of length | about 7.2–7.3 cm², SD about 2.5 |
  | Brachialis | about 53–56 %, a plateau over 50–65 % | about 8.3 cm² |
  | Brachioradialis | about 57 % | about 5.6–5.7 cm² |

  Estimated reading error: ±3–5 % of length and ±0.3 cm².
- **After training.** Twelve weeks raised the biceps profile to about 8.6 cm² without moving its
  peak.
- **Text values.** Volume changes: biceps +22.1 % (incline) and +18.9 % (preacher); brachialis
  +17.1 / +21.1 %; brachioradialis +13.5 / +17.6 %; total +17.6 / +19.2 %. Segmentation
  repeatability: CV about 1 %. Absolute volumes are only in Figure 3 (raster) and the supplement.

## 2. Fukuda et al. 2024 and Pallarès-López et al. 2026

- **`fukuda2024`.**
  - 88 men: 22.7 ± 2.6 y, 172.0 ± 5.2 cm, 64.0 ± 9.1 kg. 3 T VIBE Dixon at 1.0 × 1.0 × 1.5 mm.
  - Templates of 24 elements, listed in the table; there is no forearm muscle.
  - Labels: tool-assisted for 87 participants, expert-refined for 20.
  - Accuracy: tool-assisted against expert Dice 78.2 ± 4.4 %. Network Dice 78.6 % (trained on
    Expert-20) and 80.7 % (trained on Tool-87); mean volume error about 16 cm³.
  - Per-element values are box plots in Figure 6, which is vector graphics and could be digitised
    later.
- **`pallareslopez2026`.**
  - 36 adults (15 men, 19 women, 2 non-binary; 26.1 ± 7.3 y; 171.6 ± 9.0 cm; 65.4 ± 10.8 kg),
    at three levels of movement expertise.
  - Transverse B-mode ultrasound of triceps and brachialis (7.5 MHz, 60 frames per second),
    with 11 tracked points: two on the humerus, one on the triceps–brachialis boundary, and four
    in each muscle.
  - Five-marker motion capture at 240 Hz, EMG and accelerometry, during slow reaching.
  - Muscle thickness at the probe (humerus to fat): 13.4 ± 4.6 mm.
  - Data at Figshare `10.6084/m9.figshare.31030252` (CC BY 4.0, about 2 GB; not downloaded).
    Code at `github.com/RogerPallares/reaching-dataset`.
  - The ultrasound is in pixel coordinates, not registered to the motion capture.

## 3. OpenArm 2.0

### 3.1 Inventory

- **What arrived.** The archive is `OpenArm 2.0-20261117T082914Z-1-001.zip` (2.0 GB, unpacked
  17 GB).
  - It holds `readme.txt`, `seg_labels.txt`, `demographics.csv` and one zip for each of Sub3 to
    Sub11.
  - **Sub1 and Sub2 are missing.** Their absence matches part 001 of a multi-part download. Sub1 is
    the subject with the full hand-cleaned set (readme), so the other part is worth fetching.
- **Subjects.**
  - 11 in the release: 6 men and 5 women; ten aged 19–26 and one aged 85 (Sub11); all
    right-handed.
  - `demographics.csv` gives MVC (24–109 N), arm lengths and circumferences, but no height or
    mass. It is committed as `f_openarm2_subjects.csv`, with attribution.
- **Scans.**
  - Each subject has 20 scans (Sub11: 12): elbow at 0, 30, 60 and 90° (0 = full extension),
    times five loads.
  - The loads: fully supported at the wrist (`fs`), and 0, 10, 30 and 50 % of the subject's MVC
    at the wrist (`p0`, `p1`, `p3`, `p5`).
  - In this copy there are 172 volumes and 172 predicted segmentations.
- **Files.**
  - Volumes: MetaImage, zlib-compressed, 8-bit, 0.5 mm isotropic voxels.
  - Segmentations: NIfTI-1 on the same grid.
  - One volume, `sub8_0_p1`, is corrupt in the release: its header bytes are all 0xFF.
- **Coordinate frames.**
  - Each scan has its own grid in the motion-capture frame: identity direction, its own origin.
  - The arm hangs and +z is up, so +z is proximal; this was checked on the images, where the
    forearm leaves the volume at its low-z end at 90°.
  - The NIfTI qform is the same frame turned to RAS.
  - The readme says the scans were not aligned with one another.
- **Structures segmented.**
  - Humerus (label 7) and biceps brachii (label 52) only. Brachialis and brachioradialis appear in
    `seg_labels.txt` but are not segmented.
  - The predicted labels are stored scaled by 52/255; the reader rounds them back.
  - Hand-cleaned (ground-truth) segmentations exist for 4 scans: Sub3–Sub6 at 30°, fully
    supported.

### 3.2 Method (`tools/data/openarm/biceps_shape.py`, numpy only)

1. **Main body.** Keep the main body of the biceps label: the largest connected component on a
   1 mm grid, with gaps of up to about 6 mm bridged.
2. **Axis.** The principal axis of the kept voxels, pointed proximally.
3. **Sections.** Cut 1 mm slabs square to the axis; area = voxels × voxel volume ÷ slab
   thickness.
4. **Length.** The segmented length runs between the slabs at which the 5 mm moving mean first
   and last reaches 5 % of its maximum. Percent is measured from the proximal end.
5. **Thickness and width.** At each percent, the minor and major extents of the section.
6. **Flags.** A scan is flagged when:
   - its axis is more than 30° from z;
   - more than 5 % of its voxels lie outside the main body;
   - more than 5 % of its sections have gaps;
   - either end is cut off (the area at 3 % or 97 % of length is more than 0.3 of the peak).
7. **"Usable".** A scan is usable when it has none of the first three flags, a length of at
   least 150 mm and a volume of at least 60 cm³. End cut-offs are allowed.
8. **Load changes.** Each loaded scan is compared with the fully supported scan at the same angle.

### 3.3 Results

- **Network against hand segmentation**, at 30° fully supported:

  | Subject | Dice | Volume difference | Peak-area difference |
  |---|---|---|---|
  | Sub3 | 0.94 | +0.5 % | +0.3 % |
  | Sub4 | 0.94 | −0.3 % | +0.2 % |
  | Sub5 | 0.92 | −10.5 % | −8.7 % |
  | Sub6 | 0.75 | −17.3 % | −1.3 % |

  Sub3 and Sub4 may have been in the network's training set; the release does not say.
- **Quality.**
  - 92 of the 172 predicted scans are usable: 65 of the 80 for Sub3–Sub6, few for Sub7–Sub11.
    This matches the readme's warning that the predictions degrade for higher-numbered subjects.
  - 78 scans have the distal end cut off and 45 the proximal end, because the segmentation stops
    at the frame.
  - Segmented length is 217 ± 36 mm, against a biceps muscle length of 270 mm in
    `holzbaur2007vol`. The percent positions are therefore of the segmented part, not the whole
    muscle.
- **Where the largest cross-section is.**
  - Over the usable scans it falls at a median 46 % of segmented length (interquartile range
    31–62 %; mean 47 ± 20 %).
  - This agrees with `hallock2018` (46 %, one subject, OpenArm 1.0) and with `kobayashi2026`
    (about 48 %, MRI).
  - Single scans scatter widely.
- **Size** (usable scans, all angles and loads):

  | Measure | OpenArm 2.0 | Comparison |
  |---|---|---|
  | Peak cross-section | 10.6 ± 1.9 cm² | about 45 % above Kobayashi's MRI 7.2 cm²; `hallock2018` implies about 10.9 cm² (5.9 cm² was 54 % of the unloaded area) |
  | Volume of the segmented part | 138 ± 34 cm³ | `holzbaur2007vol` biceps 143.7 ± 68.7 cm³ |
  | Thickness at the peak (minor extent) | 31.9 ± 3.9 mm | |
  | Width at the peak (major extent) | 57.1 ± 6.8 mm | |

  The freehand-ultrasound sections therefore run larger than the MRI ones.
- **By angle, fully supported.** Mean peak area over the usable scans at 0, 30, 60 and 90° was
  9.6, 11.3, 9.8 and 10.5 cm², with 4–6 scans each (`f_openarm2_biceps_summary.csv`). No trend
  with angle stands out of the scatter.
- **Under load** (`f_openarm2_biceps_load_change.csv`; pairs in which both scans are usable):

  | Change from fully supported | p0 (n 13) | p1 (n 16) | p3 (n 16) | p5 (n 11) |
  |---|---|---|---|---|
  | Volume (truly 0) | +8 ± 18 % | −2 ± 21 % | −3 ± 19 % | +0 ± 23 % |
  | Peak cross-section | +6 ± 11 % | +3 ± 20 % | +6 ± 19 % | +5 ± 18 % |
  | Thickness at the peak | +1.3 ± 4.2 mm | +0.7 ± 6.9 mm | +1.0 ± 5.1 mm | −0.9 ± 4.7 mm |
  | Width at the peak | +2.3 ± 5.3 mm | +0.4 ± 6.0 mm | +0.6 ± 8.0 mm | −0.7 ± 9.8 mm |
  | Largest local increase in area | +5.2 ± 3.4 cm² | +5.0 ± 2.4 cm² | +5.2 ± 2.6 cm² | +4.4 ± 2.7 cm² |
  | Largest local decrease in area | −4.0 ± 2.1 cm² | −5.9 ± 3.3 cm² | −5.6 ± 2.5 cm² | −5.8 ± 2.5 cm² |

  Against load (fraction of MVC), over the 56 usable pairs:
  - the change in peak area has a slope of +1.5 ± 13 % per 100 % MVC;
  - thickness −3.3 ± 4.0 mm and width −4.7 ± 5.3 mm per 100 % MVC.

  None is distinguishable from zero.
- **Reading (judgement).**
  - The biceps volume should not change with load. It scatters by 12–17 % (CV) between scans of
    one subject, from segmentation and frame coverage. That is the noise floor of these numbers.
  - At that floor, the predicted segmentations show no change of cross-section, thickness or
    width with load.
  - The local profile changes are about ±5 cm² in both directions. They are the size of the
    largest change `hallock2018` reported (5.9 cm², 54 % of the unloaded area, about 63 % of
    length, with 954 g at the wrist), which came from one subject with hand-cleaned
    segmentation.
  - So the Hallock figure cannot be confirmed or refuted from OpenArm 2.0's predicted
    segmentations. It should be treated as one subject's result, within the scatter of the
    method.
  - For R12d's "shape under contraction" metric, OpenArm 2.0 as released supports the sign and
    order of magnitude only loosely. Before load-dependent pass marks are set, it needs:
    - the hand-cleaned Sub1 set (the missing part of the archive);
    - or a registration of each loaded scan to its fully supported one (same subject, same
      angle) and a re-segmentation.

### 3.4 Reproduce

```sh
PY=.tools/opensim-env/bin/python3        # any Python 3 with numpy
$PY -I tools/data/openarm/biceps_shape.py inventory local/openarm2/extracted
$PY -I tools/data/openarm/biceps_shape.py scans local/openarm2/extracted --jobs 8   # about 4 min
$PY -I tools/data/openarm/biceps_shape.py changes                                  # from the committed tables
```

## 4. Correction: `kneifl2023-darus`

The owner, 2026-11-17: the DaRUS set is not an original source. It is a simulated data set:
forward-simulation results on a geometry modelled after the Visible Human Male. It may be used to
compare simulations, not as anatomical data.

- The registry entry now says so.
- R10b, R12d and the R12 synthesis called it a second, independent geometry or a second subject.
  Each keeps its text and carries a correction note.
