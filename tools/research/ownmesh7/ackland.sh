#!/usr/bin/env bash
# Own-mesh stage 7: Ackland's two comparisons (fixed and moving girdle) on one state, one test at a time so that
# each list it prints is its own (the copy-and-restore of shoulder.sh).
#
#   tools/research/ownmesh7/ackland.sh <variant or "default"> <log directory>     (from the worktree root)
set -euo pipefail
NAME="$1"
LOGS="$2"
mkdir -p "$LOGS"
if [ "$NAME" != default ]; then
  V=models/arm/variants/$NAME
  [ -f "$V/arm.json" ] || { echo "missing $V/arm.json: build the variant first" >&2; exit 2; }
  if ! git diff --quiet -- models/arm/arm.json; then
    echo "models/arm/arm.json has uncommitted changes; refusing to overwrite it" >&2
    exit 2
  fi
  restore() { git checkout -- models/arm/arm.json; }
  trap restore EXIT
  cp "$V/arm.json" models/arm/arm.json
fi
export CARGO_INCREMENTAL=0
set +e
for test in shoulder_moment_arms_compared_with_ackland_2008 girdle_moment_arms_compared_with_ackland_2008; do
  nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --test atlas_shoulder -- --nocapture --exact "$test" \
    > "$LOGS/ackland-$test-$NAME.log" 2>&1
  echo "$test $NAME exit $?"
done
