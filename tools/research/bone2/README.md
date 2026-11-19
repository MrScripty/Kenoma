# Bone round 2: cortical wall thickness of the humerus, ulna and radius on the MULTIS CT

Scripts behind `docs/plans/accurate-arm-baseline/reports/bone-round2.md` section 2. Standard
library only, run with `python3 -I`.

**Data.** MULTIS in vitro (Reference Models for Multi-Layer Tissue Structures), donors
CMULTIS004-1 to 012-1: the right arm of nine fresh-frozen donors (4 F, 5 M, 39–65 y), one
whole-arm CT each (`CT/CMULTIS<d>-1_WA_CT.nii`, about 600 MB, 0.31–0.56 mm pixels, 0.6 mm
slices). CC BY 4.0, http://archive.simtk.org/multisgamma/ (doi 10.18735/JHE9-JH38); registry
ids `multis-simtk`, `schimmoeller2020`. Credit: MULTIS on SimTK, A. Erdemir and colleagues.
Each donor's age, sex, height and mass come from its `Configuration/CMULTIS<d>-1.xml` and are
written beside every measured row.

Downloads are untrusted data: keep them in a directory of their own (the round used the main
checkout's git-ignored `local/research-data/bone2-ct/`, 700 MB; it can be deleted and
re-fetched), parse them only as numbers (the XML by pattern, not by an XML parser), and run
with `-I`.

**How to run.**

    tools/research/bone2/run.sh <new empty data dir> [png dir]   # about 10 min, 700 MB fetched
    python3 -I tools/research/bone2/selftest.py                  # the method on synthetic tubes

`run.sh` fetches every 8th axial slice (4.8 mm apart) of each donor by HTTP range requests
(`fetch_donor.py`), measures the walls (`walls.py`) and summarises them (`summarise.py`). It
rewrites `multis_walls_sections.csv` (one row per bone section, 1,242 rows) and
`multis_walls_summary.csv` (per bone and position: mean, SD, lowest and highest donor, n; then
each donor's means with its metadata). With the same data the two files come out byte for
byte the same.

**Method** (`walls.py`'s docstring has the details).

1. Each slice is thresholded at 300 HU; pieces with a marrow hole are *rings* (shafts).
2. The humerus is the longest run of slices with one large ring; the ulna and radius are
   followed from the middle of the longest run with two rings, each to the ring nearest its
   last centre; the ulna is the larger of the two at the elbow end.
3. The bones' ends were **picked by eye** on `strip.py`'s slice strips (the `ENDS` table in
   `run.sh`): the olecranon's tip, the radial head's rim, the trochlea, and at the wrist the
   radius's articular rim and the ulnar styloid. Each is the last slice holding that bone, so
   an end is known to about half a slice step (±2.4 mm, 1 % of a forearm bone). The automatic
   ends `walls.py` prints fail where bones touch at the joints. The humerus is potted
   proximally in this set, so it is measured from its distal end in millimetres.
4. The tilt of each bone against the slices (2–20°) is fitted to its centres over the shaft,
   and every distance is corrected for it.
5. Along 72 rays from each section's centre the wall is the full width at half maximum of the
   cortical peak, between the soft tissue outside and the marrow inside. Two summaries per
   section: the rays' perimeter-weighted mean (`wall_mm`), and the **model-equivalent wall**
   `t_eq` that gives the measured cortical area on the measured outline by the model's own rule
   `A_c = P t − π t²` (`t_eq_mm`). The model uses `t_eq`: rays cross a non-round wall
   obliquely and read it thick (the self-test shows the same on ellipses).

**Self-test** (`selftest.py`): synthetic elliptical tubes at the CT's pixel sizes, tilted up to
15°, blurred by 0.6–1.2 mm: `t_eq` recovers 3.0 and 4.0 mm walls within 0.03 mm and a 2.0 mm
wall within 0.11 mm; a 1.5 mm wall reads 1.61 mm. The scanner's own blur is not stated by
MULTIS (judgement: 0.6–1.2 mm, typical of clinical CT).

**Results** (computed here; `multis_walls_summary.csv`).

| Bone, region | Model-equivalent wall, mean ± SD (lowest–highest donor), n = 9 |
|---|---|
| Ulna, 20–80 % of length | 2.94 ± 0.49 mm (2.20–3.67) |
| Radius, 20–80 % | 2.92 ± 0.51 mm (2.07–3.76) |
| Ulna by tenth, 0.2–0.3 … 0.7–0.8 | 3.25, 3.16, 3.00, 2.88, 2.81, 2.51 mm |
| Radius by tenth | 2.91, 2.93, 2.93, 3.07, 3.04, 2.62 mm |
| Humerus, 60–200 mm from its distal end | 3.86 ± 0.84 mm (2.46–5.07) |

**Files.**

| File | What it does |
|---|---|
| `fetch_donor.py` | the NIfTI header, every n-th slice by range request, and the donor's demographics |
| `walls.py` | segmentation, tracking, tilt, the walls; an optional check image per donor |
| `strip.py` | a strip of slices round a point, to pick ends by eye |
| `summarise.py` | per-donor and across-donor summaries |
| `selftest.py` | the method on synthetic tubes |
| `run.sh` | all of it, with the picked ends |
