# Joint round 17: the distal radio-ulnar joint's contact, the olecranon's stop, the forearm axis re-fitted

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round17.md`. Run from the worktree root with
`.tools/opensim-env/bin/python3 -I` (numpy) or `python3 -I` (`rigs.py`, standard library). `out_*` hold the printed
results.

- `geometry.py`, `druj_frame.py`, `olecranon_frame.py`: the model's bones in the seated elbow's reference pose (the
  model's own ulna, `models/arm/bones/ulna.obj`; the atlas radius and humerus, sha256-checked), dense surface samples,
  the forearm axis and the sigmoid notch's frame, and the olecranon turned about the trochlea's axis.
- `druj_space.py`: the rigid turn's distal radio-ulnar bone space, a check of the frames against joint round 16's
  `druj_rotation.py`.
- `druj_contact.py [--write] [--head-layer MM]` (about 4 minutes): the notch's patch and the ulnar head's seat, the
  layers and the derived clearance; `--write` writes `models/arm/elbow-druj.json` (`out_druj_contact.txt`).
- `druj_axis.py [--grid] [--fit]`: the forearm axis's distal point against `matsuki2010`'s offset and translation and
  the rigid turn's spread; on the adopted model `out_druj_axis_adopted.txt`. The grid that chose the axis was run on
  joint round 16's model (section 2 of the report quotes it).
- `olecranon_contact.py [--write]` (about 8 minutes): the olecranon's tip sphere and the fossa's patch; `--write`
  writes `models/arm/elbow-olecranon.json` (`out_olecranon_contact.txt`).
- `rigs.py [contact|lax|PATHS]`: joint round 16's rig readings with the forearm's paths given
  (`out_rigs_base.txt`: joint round 16's model; `out_rigs_contact.txt`: the contact on its axis, no clearance;
  `out_rigs_contact_clear149.txt`: a 1.49 mm clearance; `out_rigs_axis.txt` / `_axis_contact.txt`: the re-fitted axis
  without and with the contact, before the olecranon's stop; `out_rigs_final.txt`: the adopted model). Build the
  rigs' tests first (`../jr16/rig_fit.py`'s docstring).
- `out_rig_grid.txt`: `../jr16/rig_fit.py grid` on the re-fitted model with both contacts, from which the play's pose
  (`RadialPlay::jr17`, -25 deg) was chosen with a scan at -17.5, -20, -22.5 and -25 deg (`rig_fit.py once
  offset=1.12,lateral_at=A`).

Order to reproduce: change `models/arm/elbow-spec.toml`, run `cargo run -p arm_builder`, then `druj_contact.py
--write` and `olecranon_contact.py --write` (both read `models/arm/elbow-seated.json`), then build the tests.
