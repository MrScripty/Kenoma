# Own-mesh stage 4b: evidence files

Report: `docs/plans/accurate-arm-baseline/reports/ownmesh-stage4b.md`.

- `out_test_changes_default.txt`: the workspace run with the base's model files (`0d56f2bf`: `arm.json`, `tissue.json`,
  `tissue-forearm.json` swapped in) against this branch's, both on this branch's code, measure profile
  (`tools/research/ownmesh3/compare_tests.py`).
- `out_test_changes_variant.txt`: this branch's default run against the variant's
  (`tools/research/ownmesh3/variant_tests.sh <log> --workspace`).
- `out_default_failures.txt`, `out_variant_failures.txt`: each failing test's message
  (`tools/research/ownmesh3/failure_messages.py`).
- `ablate.py`: copies an `arm.json` with a muscle's wrapping surface taken off
  (`python3 -I ablate.py <in> <out> <muscle>:<wrap index> ...`), read by the probe
  `cargo run --profile measure -p biomech_arm --example elbow_levers -- <arm.json> elbow_flexion <muscles>
  [forearm_pronation=<deg>]` for section 3's ablation table.
