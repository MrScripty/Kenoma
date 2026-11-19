# Joint round 9: where the forearm's axial load paths attach

Script behind `docs/plans/accurate-arm-baseline/reports/joint-round9.md`,
section 3. Data: the atlas radius and ulna (BodyParts3D 4.0, FJ3349 and
FJ3391, in the repository), moved into the seated pose of
`models/arm/elbow-seated.json`. numpy is needed (the round used
`.tools/opensim-env/bin/python3`).

- `forearm_paths.py <worktree root> [--write]` measures the bones' lengths
  along the seated forearm axis, places the interosseous membrane's central
  band (two rods) at `shiode2024`'s percentages of bone length on each bone's
  interosseous border, and the ulnar head's centre; with `--write` it writes
  `models/arm/elbow-forearm-paths.json`, which `biomech_arm::forearm_paths`
  reads.

Results (computed here): radius 234.3 mm, ulna 254.3 mm along the axis; the
proximal rod 35.2 mm long, 6.3° from the axis; the distal rod 49.9 mm, 9.3°.
The atlas mesh has about 500 vertices per bone, so the triangles are sampled
0.5 mm apart before slicing.

Not done this round (task item 5, "if time allows"): the trochlear groove's
helix on the MULTIS CT.
