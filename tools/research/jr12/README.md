# Joint round 12: ulnar variance

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round12.md`
section 3. numpy is needed (the round used `.tools/opensim-env/bin/python3`);
run with `python3 -I`. `out/` holds the printed results.

- `variance_sensitivity.py <worktree root>`: joint round 11's constructed
  ulnar-variance rule (`../jr11/druj_relation.py`) re-run on the three
  Andreassen 2026 CT wrists and the seated atlas with the styloid cut at
  4/6/8 mm and the notch's rim reach at 6/8/10 mm. The atlas reads +4.06 to
  +5.02 mm, 4.95-6.53 mm more ulna-positive than the wrists' mean.
- `multis_ulnar_variance.py <wrist.npy> <px_mm> <donor> [<forearm6.npy>]`:
  the same rule on MULTIS in vitro CT (CC BY 4.0, `multis-simtk`). Every
  slice over the distal forearm was fetched into the main checkout's
  git-ignored `local/research-data/multis-ct-jr12/` with
  `../jr6/fetch_slices.py http://archive.simtk.org/multisgamma/CMULTIS<d>-1/CT/CMULTIS<d>-1_WA_CT.nii d<d>_wrist.npy <z0> <z1> 1`,
  z ranges 240-345 (005), 275-385 (006), 265-370 (007); px 0.333984375,
  0.478515625, 0.322265625 mm. `UV_HU` sets the threshold (300) and
  `UV_DEBUG` prints the tracks. **Its readings are not usable** (see
  `out/`): the slab is too short for 005, 006's dome was not found, and
  007 swings from -4.3 to -7.8 mm with the threshold.
- `wrist_view.py <wrist.npy> <px_mm> <out.png>`: a 6 mm thick
  maximum-intensity reslice through both bones, for checking by eye.
