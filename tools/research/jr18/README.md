# Joint round 18: the DRUJ seat against its cartilage, the anterior capsule, pronator quadratus

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round18.md`. Run from the worktree root with
`.tools/opensim-env/bin/python3 -I` (numpy). Data read from the main checkout's git-ignored `local/research-data/`
are untrusted and only read as arrays or bytes. `out_*` hold the printed results.

- `ct_gaps.py [RAW_DIR]`: the three Andreassen CT wrists' bone-to-bone space fields (distal radio-ulnar, radio-lunate,
  radio-scaphoid) on the committed smoothed meshes and, with `RAW_DIR` (the zip's `Data/.../Raw/` files extracted to
  `local/research-data/jr18-andreassen-raw/`), the raw ones: least space, area quantiles, where the closest point
  lies (`out_ct_gaps.txt`). Seconds.
- `multis_gaps.py <research-data> [DONOR ...]`: the nine MULTIS cadaver arms' joint spaces read along intensity
  profiles at 200, 300 and 400 HU and each profile's half-maximum, on R24b's slabs and cached watershed regions
  (`out_multis_gaps.txt`). About 30 minutes.
- `druj_seat.py`: the DRUJ seat relations for `../jr15/joint_fit.py --druj-seat [--druj-relations K,...]`
  (matsuki2010's offset and translation, the spread through the range, the least bone space against the cartilage);
  run alone it prints the built model's readings.
  - `out_joint_fit_druj_all4.txt`: `--druj-seat --start <the built out_joint_fit.json> --only 12,14` (all four);
  - `out_joint_fit_druj_offset_seat.txt`, `out_joint_fit_druj_offset_spread_seat.txt`: `--only 14` with those
    relations. None adopted (report section 1.4).
- `out_druj_contact.txt`: `../jr17/druj_contact.py --write`, the clearance re-derived (the layers meet at their
  closest through the range: 2.23 mm).
- `out_rigs_capsule.txt`, `out_rigs_final.txt`: `../jr17/rigs.py contact` with the anterior capsule in the default
  elbow, before and after the contact's re-derived clearance.
- `out_real_elbow_round17.txt`: `real_elbow_round17 -- --include-ignored --nocapture` on the final model (the DRUJ's
  load under one rotator, pronator quadratus included).
- `pq_two_heads_attempt.diff`: the pronator quadratus two-head build that was measured and not adopted (report
  section 3).
