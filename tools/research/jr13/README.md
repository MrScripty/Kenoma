# Joint round 13: which bone carries the atlas's ulnar variance

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round13.md`
section 1. numpy is needed (the round used `.tools/opensim-env/bin/python3`);
run with `python3 -I`. `out_*.txt` hold the printed results.

- `forearm_lengths.py <worktree root>`: the atlas radius and ulna's Martin
  maximum lengths and ratio, the seated levels along the forearm axis
  (radial head against the coronoid), and joint round 11's variance rule
  read along each radius's own distal-shaft axis for the atlas and the three
  Andreassen 2026 CT wrists (+2.69 against -0.58 / -0.86 / -0.87 mm), with
  the ulna's central dome against its most distal point.
- `ulna_correction.py <worktree root> [<mm>]`: the arm builder's shortening
  rule (`crates/arm_builder/src/ulna_length.rs`); without `<mm>` it finds
  the shortening that reaches the CT mean (3.88 mm), with it the readings
  at that shortening (1.70 mm: +1.08 mm).
- `joint_spaces_shortened.py [<mm>]`: carpus round 2's 17 joint spaces on
  the built model with the ulna shortened by `<mm>` (default 3.88): at
  3.88 the lunate-ulna space opens to 6.72 mm (window 2.04-4.71); at 1.70 all
  17 are inside (4.67 mm).
- `../carpus1/carpus_reseat.py --ulna-shortening 3.88 --write` re-seats the
  carpus against the shortened ulna (run here on a scratch copy, then
  reverted): 7 of 17 spaces stay outside (`out_reseat_shortened_3.88.txt`).
