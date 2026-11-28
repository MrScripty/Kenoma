# Hand H2g scripts

These scripts back `docs/plans/accurate-arm-baseline/reports/hand-h2g.md`. They use the standard library only. Run them from the repository root with `python3 -I`.

- **`h2g_thenar_map.py`** maps the measured lines of the thenar muscles, FPL and APL into bone frames.
  - The lines come from `mirakhorlo2016data`, CC BY 4.0, through `tools/research/r28a/out/`.
  - The frames are the first metacarpal's (base, long axis, the thumb MCP's flexion axis) and the hand's (third metacarpal).
  - Coordinates are divided by each bone's length.
  - It writes `out/h2g_lines.csv` and prints the spec's `measured` entries. With `--check models/arm/spec.toml` it exits 1 if the spec differs from it.
  - Every value is derived (n = 1).
- **`h2g_network_sweep.py`** runs `valerocuevas2007`'s interosseous-to-extensor sweep on the model's middle-finger network.
  - It reads the network's fixed shares from `models/arm/spec.toml`.
  - It prints the central-to-terminal ratio.
