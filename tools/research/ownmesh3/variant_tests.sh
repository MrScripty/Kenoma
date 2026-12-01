#!/usr/bin/env bash
# Own-mesh stage 3: run the model's tests on the staged variant `mean-bones`.
#
#   tools/research/ownmesh3/variant_tests.sh <log file> [cargo test arguments ...]      (from the worktree root)
#
# Most tests read the model's files through `include_str!` (arm.json, elbow.json, elbow-seated.json,
# ligaments.json, cartilage.json, the DRUJ, olecranon and forearm-path files, the drawn ulna, the nerves and the
# deep veins' centrelines), not through KENOMA_VARIANT. So the variant's files are copied over the committed ones,
# the tests are run (they recompile against them), and the committed files are restored from git, on exit
# whatever happens. The tissue (tissue.json) stays the committed one: tissue tests on this run mix the atlas
# tissue with the mean bones and are not valid for the variant.
#
# Build the variant first: KENOMA_VARIANTS=mean-bones cargo run --profile measure -p arm_builder -- --variants
set -euo pipefail
LOG="$1"
shift
# Joint round J28: VARIANT names another variant that writes the same files (measured-ulna); JOBS sets cargo -j.
V=models/arm/variants/${VARIANT:-mean-bones}
FILES=(
  "$V/arm.json:models/arm/arm.json"
  "$V/elbow.json:models/arm/elbow.json"
  "$V/elbow-seated.json:models/arm/elbow-seated.json"
  "$V/ligaments.json:models/arm/ligaments.json"
  "$V/cartilage.json:models/arm/cartilage.json"
  "$V/elbow-druj.json:models/arm/elbow-druj.json"
  "$V/elbow-olecranon.json:models/arm/elbow-olecranon.json"
  "$V/elbow-forearm-paths.json:models/arm/elbow-forearm-paths.json"
  "$V/bones/ulna.obj:models/arm/bones/ulna.obj"
  "$V/nerves/nerves.json:models/arm/nerves/nerves.json"
  "$V/vessels_interim/centrelines.json:models/atlas/bodyparts3d/vessels_interim/centrelines.json"
)
targets=()
for pair in "${FILES[@]}"; do
  from="${pair%%:*}"
  to="${pair##*:}"
  [ -f "$from" ] || { echo "missing $from: build the variant first" >&2; exit 2; }
  if ! git diff --quiet -- "$to"; then
    echo "$to has uncommitted changes; refusing to overwrite it" >&2
    exit 2
  fi
  targets+=("$to")
done
restore() { git checkout -- "${targets[@]}"; }
trap restore EXIT
for pair in "${FILES[@]}"; do
  cp "${pair%%:*}" "${pair##*:}"
done
set +e
CARGO_INCREMENTAL=0 nice -n 10 cargo test --profile measure -j "${JOBS:-4}" --no-fail-fast "$@" > "$LOG" 2>&1
status=$?
set -e
echo "cargo test exit $status (log $LOG)"
