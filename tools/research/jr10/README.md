# Joint round 10: the forearm's paths from measured anatomy

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round10.md`.
numpy is needed (the round used `.tools/opensim-env/bin/python3`); run with
`python3 -I`.

- `forearm_paths.py <worktree root> [--write]`: rebuilds joint round 9's
  attachments (`../jr9/forearm_paths.py`) and turns each membrane rod to
  21° from the seated forearm axis (`skahen1997`), keeping its levels
  (`noda2009`'s footprint end-points); with `--write` it writes
  `models/arm/elbow-forearm-paths.json`. Prints: proximal rod 35.0 mm along
  the axis, 3.8 mm across (6.3°) → 13.4 mm (21°), 37.5 mm long; distal rod
  49.2 mm along, 8.1 mm across (9.3°) → 18.9 mm, 52.7 mm long.
- `interosseous_space.py <worktree root>`: the atlas radius-ulna least
  surface distance by level, in the reference pose (77° supination), neutral
  and 60° pronation. At the band (40-60 % of the ulna from distal) 4-11 mm.
- `ct_seat.py <labels.npz> <px_mm> <pz_mm> <overview.npy> <slab_z0> <donor> <out_csv>`:
  bone-to-bone gaps of the radiocapitellar and ulnotrochlear joints and the
  radial head's height on the ulna, on MULTIS in vitro CT (donors 005-007,
  CC BY 4.0, `multis-simtk`; jr6's segmented slabs in the main checkout's
  git-ignored `local/research-data/multis-ct/`). Donor rows as in
  `../jr7/run_jr7.sh` (005 0.333984375 570; 006 0.478515625 590; 007
  0.322265625 560; `pz` 0.6).
- `helix.py <dNNN_map.npz> ...`: the trochlear groove's helix from jr7's
  ray maps (`../jr7/ct_notch_map.py`, run with the jr7 arguments; the maps
  are not committed).

Results (computed here, 2026-11-19):

| Donor | RC least / patch bone gap | UT least / patch bone gap | RC − UT (patch) | Head top above radial notch edge | Groove floor helix | Notch ridge helix |
|---|---|---|---|---|---|---|
| 005 | 1.80 / 2.15 mm | 0.33 / 1.01 mm | +1.14 mm | −0.45 mm | +0.02 mm/100° (rms 1.04) | −1.07 (1.01) |
| 006 | 2.76 / 3.08 | 0.48 / 1.30 | +1.78 | +1.70 | +2.39 (0.34) | +0.66 (0.37) |
| 007 | 3.00 / 3.31 | 0.32 / 0.63 | +2.69 | −1.30 | +0.54 (0.97) | +0.17 (0.74) |
| Model, neutral rest (bone gap = least gap + combined cartilage) | 2.19 | 1.95 | +0.24 | – | 0 (no helix) | 0 |
