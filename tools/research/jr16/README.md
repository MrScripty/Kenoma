# Joint round 16: the forearm's fitted parameters on the seated distal radio-ulnar joint

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round16.md`. Run from the worktree root with
`python3 -I` (standard library) or `.tools/opensim-env/bin/python3 -I` (numpy). `out_*` hold the printed results.

- `rig_fit.py grid | once P=V,... | fit [--free P,...] [--start P=V,...] | scan`: the weighted fit of the play's
  head (and, optionally, the ring net) against every measured elbow and forearm rig, by running the tests'
  binaries (`measure` profile) through `ELBOW_VARIANT` and `FOREARM_PATHS` and reading their printed numbers.
  - `out_rig_grid.txt`: offset × lateral pose;
  - `out_rig_scan.txt`: the lateral pose at offset 1.12 mm;
  - `out_rig_fit5.txt`: the five-parameter fit on joint round 15's model;
  - `out_rig_adopted.txt`: the adopted model (`RadialPlay::jr16`).
- `druj_rotation.py [--ulna atlas|short] [--seat C,DR,DV] [--path FILE]` (standard library, about five minutes):
  the distal radio-ulnar space through the forearm's range on the seated axis.
  - `out_druj_rotation.txt`: as built, on the model's path (`out_druj_path.txt`, printed by
    `real_elbow_round14 -- --ignored --nocapture druj_path_through_rotation`);
  - `_atlas`, `_short`: the open atlas joint and the shortened ulna without the seat;
  - `_floor`: the seat the 0.38 mm floor chose.
- `ct_posture.py` (standard library): the CT ulnar heads against the model's head through the rotation
  (`out_ct_posture.txt`).
- `styloid_axes.py` (numpy): the atlas styloid's projection beyond the dome along four axes (`out_styloid_axes.txt`).
- The joint fit is `../jr15/joint_fit.py`, now with R24a's and R24b's relations (the olecranon unknown `o`, the
  styloid along the ulna's axis), the floor option and multiple starts. The **adopted** run,
  `--start in_jr15_fit.json --only 6,10,12,13 --write`, writes `../jr15/out_joint_fit.json` (its printout:
  `out_joint_fit_r24b.txt`); `../jr15/write_seating.py` then writes the seating file (`out_write_seating.txt`), and
  the arm builder holds the ulna to it (`ulna.olecranon_mm`, `forearm_paths::OLECRANON_EXTENSION`). The other runs:
  - `out_joint_fit_r24a.txt`: R24a's relations only, `--only 6,10`;
  - `out_joint_fit_floor.txt`, `.json`: `--floor 0.38 --start in_jr15_fit.json --both-starts --only 6,7,10 --write`
    (R24a's relations; the `.json` is that run's `--write` output, moved here; not adopted);
  - `out_joint_fit_floor_first.txt`: the first floor run (stiff hinge, from zero), which stalled in local minima;
  - `in_jr15_fit.json`: joint round 15's adopted `out_joint_fit.json`, the start and the comparison column.
- `olecranon_stop.py [--extension MM ...]` (standard library): where the olecranon's tip meets the humerus as the
  seated elbow extends, as drawn and extended by the builder's rule (`out_olecranon_stop.txt`).
