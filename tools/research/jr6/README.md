# Joint round 6: the trochlear notch's arc

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round6.md` section 2.

- `jr6_atlas_notch.py` (standard library; `python3 -I tools/research/jr6/jr6_atlas_notch.py .`):
  the atlas ulna (BodyParts3D 4.0, FJ3391) in the seated pose of
  `models/arm/elbow-seated.json`, binned by angle about the fitted trochlear
  axis, without the builder's 6.5 mm reach cut. Its facing surface ends at
  −111.7° (olecranon) and +80.3° (coronoid): 192°, the same as the model's
  191° notch, so the reach cut does not shorten it.
- `run_multis.sh <python-with-numpy> <new empty data dir> <out csv> [png dir]`:
  the bony notch arc of MULTIS in vitro donors 005–007 (CC BY 4.0,
  `multis-simtk`, `schimmoeller2020`). It fetches only the elbow slab (200
  axial slices) and every 24th slice of each whole-arm CT by HTTP range
  requests (`fetch_slices.py`, `nifti_header.py`), thresholds the bone
  (`segment_elbow.py`), fits the flexion axis to the humerus and casts rays
  from it in 1 mm sections (`measure_notch.py`, `ctutil.py`);
  `summarise_notch.py` writes `multis_notch_summary.csv` from
  `multis_notch_sections.csv`. `overview.py` and `slab_views.py` draw check
  images. The data are untrusted: keep them in their own directory (the
  round used the main checkout's `local/research-data/multis-ct/`, 377 MB,
  git-ignored) and run with `-I`.

Results (computed here): groove arcs 166°, 178° and 196° (mean 180 ± 15°),
bony, tip reach 6 mm; with 8 mm the same within 3°.
