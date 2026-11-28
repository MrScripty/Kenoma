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
  (numpy), output `out_joint_spaces_built.txt`.
