# Joint round 11: the radius's distal restraints and the forearm's spacing

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round11.md`.
numpy is needed (the round used `.tools/opensim-env/bin/python3`); run with
`python3 -I`. `out/` holds this round's printed results (small text and CSV).

- `forearm_restraints.py <worktree root> [--write]`: the proximal oblique
  cord, the dorsal oblique accessory cord and the distal oblique bundle at
  `noda2009`'s attachment centres on the seated atlas bones; with `--write`
  it adds them as `restraints` to `models/arm/elbow-forearm-paths.json`.
  Prints: 21.4 mm at 23.5°, 17.2 mm at 22.6°, 19.7 mm at 34.7° from the
  forearm axis, each ulnar end 16-20 mm towards the elbow of its radial end.
- `ct_forearm.py <forearm.npy> <overview.npy> <labels.npz> <px> <pz> <slab_z0> <donor> <out.csv>`:
  the interosseous space along the forearm on MULTIS in vitro CT (donors
  005-007, CC BY 4.0, `multis-simtk`). The forearm slices (every 6th, 3.6 mm
  apart) were fetched into the main checkout's git-ignored
  `local/research-data/multis-ct-jr11/` with
  `../jr6/fetch_slices.py http://archive.simtk.org/multisgamma/CMULTIS<d>-1/CT/CMULTIS<d>-1_WA_CT.nii d<d>_forearm6.npy <z0> <z1> 6`,
  z ranges 150-660 (005), 150-680 (006, 007); the overview and labels are
  jr6's (`../jr6/run_multis.sh`). Donor rows: 005 0.333984375 570; 006
  0.478515625 590; 007 0.322265625 560; `pz` 0.6.
- `ct_atlas_compare.py <worktree root> <donor csv> ...`: the atlas forearm
  measured the same way at each rotation, and each donor beside the atlas at
  the rotation whose rotation proxy matches (`out/atlas_compare.txt`).
- `druj_relation.py <worktree root>`: the distal radio-ulnar relation (DRUJ
  least gap, ulnar variance as a bone-surface offset) on the Andreassen 2026
  CT surfaces and on the atlas (`out/druj_relation.txt`).
