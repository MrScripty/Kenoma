# Joint round 8: the trochlea's lateral side, the notch's width, the runs

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round8.md`.
Data: the atlas (BodyParts3D 4.0, in the repository) and the MULTIS in vitro
CT (donors 005–007, CC BY 4.0, `multis-simtk`), kept outside the repository
and read with `python3 -I` as untrusted data. numpy is needed for the CT and
atlas scripts (the round used `.tools/opensim-env/bin/python3`).

- `run_jr8.sh <python> <worktree root> <ct_dir> <out_dir>` reproduces the measurements.
- `humerus_profile.py`: the humerus's radius across the joint by angle sector,
  atlas against the MULTIS humeri, in groove radii.
- `trochlea_refit.py`: the atlas surface past the lateral crest by 1 mm and
  20°, and trial polynomial fits; shows that the trochlea is not a solid of
  revolution there.
- `atlas_ulna_width.py`: how far laterally the seated atlas ulna faces the trochlea.
- `notch_outline.py`: how the MULTIS notch narrows lateral of the groove
  (the retreats in `elbow-spec.toml [seated.lateral]`).
- `model_flank.py`: the built flank and widened outline, for checking.
- `summarise_runs.py`: one table row per log of `real_elbow_round3` + `real_elbow_round5`
  (run with `RADIAL_PLAY=r17` and an `ELBOW_VARIANT`).

Results (computed here): past the crest the atlas trochlea climbs to 13–15 mm
behind and falls to 6.2–6.7 mm in front; the flank fits it to 0.37 mm (the
old continuation: 3.95 mm). The atlas ulna reaches 0.6–0.9 groove radii
laterally; the MULTIS notches 1.03–1.35.
