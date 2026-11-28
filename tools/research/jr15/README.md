# Joint round 15: the carpus and the ulna re-seated together

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round15.md`
section 1. Standard library only; run with `python3 -I` from the worktree
root. `out_*.txt` hold the printed results.

- `joint_reseat.py --ulna-shortening 3.85 [--druj-seat MM] [--write | --check]`:
  every carpal's translation from carpus round 1's seat
  (`models/atlas/bodyparts3d/carpus_seating.json`, `adopted`) by the least
  movement that keeps the 17 joint spaces inside the three CT wrists'
  windows against the ulna shortened as the arm builder shortens it. With
  `--write` it writes `models/atlas/bodyparts3d/carpus_seating_jr15.json`,
  which the arm builder reads (`[carpus] seating` in `models/arm/spec.toml`);
  with `--check` it recomputes and compares. About four minutes.
  `--druj-seat` (a sensitivity, not adopted) also moves the ulnar head
  towards the radius, square to the ulna's line, by the same ramp.
  Output: `out_joint_reseat.txt` (17 of 17 inside; lunate-ulna 4.68 mm).
- `ulna_relation.py [--cache FILE] [--ulna-shortening MM] [--seating FILE]`:
  each CT wrist's ulna and lunate carried onto the atlas radius by carpus
  round 1's radius registration, against the atlas's, in the mean radius
  frame. About five minutes without a cache (the registrations).
  - `out_ulna_relation_jr13.txt`: joint round 13's model (1.70 mm, carpus
    round 1's seat): the lunate 3.70 mm off the CT mean relation to the
    ulnar head.
  - `out_ulna_relation_unseated.txt`: 3.85 mm with carpus round 1's seat
    (lunate-ulna 6.69 mm, 3.35 mm off).
  - `out_ulna_relation_jr15.txt`: 3.85 mm with this round's seat (4.68 mm,
    1.91 mm off).
- The variance at 3.85 mm (-0.77 mm) is read by
  `../jr13/ulna_correction.py <root> 3.85` (numpy).
- The joint spaces on the built model: `../jr13/joint_spaces_shortened.py 3.85`
  (numpy), output `out_joint_spaces_built.txt` (part 1's model).

## Part 2: one weighted fit of every measured relation (adopted)

- `ct_relations.py [--cache registrations.json]` (standard library): each CT
  wrist's carpal places, ulnar head and joint spaces on the atlas radius
  (`ct_relations.json`). `registrations.json` holds carpus round 1's
  registrations, written by `ulna_relation.py --cache`.
- `joint_fit.py --write` (numpy, `.tools/opensim-env/bin/python3`; about 90
  minutes on 8 workers): 56 relations in SDs, candidate corrections alone and
  together, chosen by AIC (`out_joint_fit.txt`, `out_joint_fit.json`).
- `write_seating.py [--check]`: writes
  `models/atlas/bodyparts3d/carpus_seating_jr15.json` from the chosen fit and
  re-measures the spaces with the closest-surface gap
  (`out_write_seating.txt`). The arm builder reads that file.
- `pq_attachments.py` (numpy): pronator quadratus's attachments against
  `zeybek2025` (`out_pq_attachments.txt`).
- `joint_reseat.py` (part 1, superseded) now writes `out_first_seat.json`.
