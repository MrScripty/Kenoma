#!/usr/bin/env bash
# Own-mesh stage 7: the shoulder's measured tests and labs only, on the committed model or on a variant's files
# copied over the committed ones (as runs.sh does; restored from git on exit, whatever happens).
#
#   tools/research/ownmesh7/shoulder.sh <variant or "default"> <log directory>     (from the worktree root)
#
# Runs biomech_arm's atlas_shoulder and shoulder_sites test files and the shoulder labs' tests (shoulder_girdle,
# joint_levers, whole_arm) with their output, measure profile, one after the other.
set -euo pipefail
NAME="$1"
LOGS="$2"
mkdir -p "$LOGS"
if [ "$NAME" != default ]; then
  V=models/arm/variants/$NAME
  [ -f "$V/arm.json" ] || { echo "missing $V/arm.json: build the variant first" >&2; exit 2; }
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
    [ -f "$from" ] || continue
    if ! git diff --quiet -- "$to"; then
      echo "$to has uncommitted changes; refusing to overwrite it" >&2
      exit 2
    fi
    targets+=("$to")
  done
  restore() { git checkout -- "${targets[@]}"; }
  trap restore EXIT
  for pair in "${FILES[@]}"; do
    if [ -f "${pair%%:*}" ]; then cp "${pair%%:*}" "${pair##*:}"; fi
  done
fi
export CARGO_INCREMENTAL=0
set +e
nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast --test atlas_shoulder --test shoulder_sites -- \
  --nocapture --test-threads=4 > "$LOGS/shoulder-$NAME.log" 2>&1
echo "shoulder exit $? ($LOGS/shoulder-$NAME.log)"
nice -n 10 cargo test --profile measure -j 2 -p biomech_labs --no-fail-fast --test arm_catchup --test arm_part --test arm -- \
  --nocapture --test-threads=4 shoulder_girdle joint_levers whole_arm > "$LOGS/labs-$NAME.log" 2>&1
echo "labs exit $? ($LOGS/labs-$NAME.log)"
