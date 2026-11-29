# Muscle refit round: brachialis's layer at the elbow on MRI

Scripts behind `docs/plans/accurate-arm-baseline/reports/muscle-refit-round.md` section 2.

- `brachialis_mri.py` (numpy only; `python3 -I tools/research/refit/brachialis_mri.py <multis-mri dir> <out dir>`):
  the thickness of brachialis in front of the humerus at the elbow's joint line, on the 3 T T1 and
  fat-saturated MRI of MULTIS in vitro donors 005-007 (CC BY 4.0, `multis-simtk`, `schimmoeller2020`;
  elbow slabs of 45 axial slices, 0.469 mm in plane, 3 mm pitch, whole arm straight in a neutral
  fixture). The round read the slabs from the main checkout's git-ignored
  `local/research-data/multis-mri/` (`<donor>_{T1,FS}_elbow.npy` with their `.z.npy` slice lists);
  they are untrusted data, so run with `-I`. The script imports `../jr6/ctutil.py` (PNG writing,
  labels, morphology).
  - Method: tissue modes from the histograms; the humerus's marrow labelled in 3-D from a seed in the
    slab's top slice; the condyle's front-back depth is greatest at the flexion axis's level (a
    parabola through the three deepest slices); rays from the axis forward over the middle half of the
    condyle's width find the bone's front, the gap (cartilage and capsule) and the first run of muscle
    (T1 and FS both at muscle levels) of at least 2 mm, ended by a non-muscle run of `GAP_MM` (0.5 mm
    by default; a fascia).
  - Writes `brachialis_mri_slices.csv` (every slice), `brachialis_mri_summary.csv` (at the axis level,
    interpolated) and a check image per donor (`d005_axis.png`: T1 at the axis level, the
    bone's front in blue, the muscle's back and front in green and red, the axis point in yellow). The
    image is an MRI slice, so it is not committed (owner, 2026-11-28: no MRI, CT or X-ray images in the
    repository): donor 005's is kept in `local/research-data/multis-mri-refit/d005_axis.png` (sha256
    `887d7a35c3d694a4883e2830e4135725768e74e9c9232bf988756016e72ca5d1`), and a rerun writes its images
    beside the tables in the output directory it is given: move them to `local/` before committing.
  - Results (computed here): donor 005, brachialis 7.8 mm thick (7.0-8.5 mm for `GAP_MM` 0.3-1.0), 1.5
    mm in front of the cortex, its middle 15.8 mm in front of the axis. Donor 006: no plane between
    brachialis and the muscle in front of it, a run of 15-22 mm (an upper bound; not used). Donor 007:
    the marrow rule did not reach the condyle (its shaft marrow is not fat-suppressed and the T1-only
    labels stop above the joint), so its numbers are not a measurement (not used).
- The strength comparisons and the specific tension's refit are Rust:
  `crates/biomech_arm/tests/strength_refit.rs` (`ARM_JSON=<file>` for another build,
  `STRENGTH_RULE=full` for the rule before this round). The four stages of the report's table are
  `ARM_JSON=<a41a02f0's arm.json> STRENGTH_RULE=full`, `STRENGTH_RULE=full` on the levers-only build
  (commit `3f76e60d`), the rules on that build, and the committed model.
