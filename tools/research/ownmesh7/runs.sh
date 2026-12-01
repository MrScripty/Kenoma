#!/usr/bin/env bash
# Own-mesh stage 7: the workspace's tests on the committed model or on a variant's files copied over the committed
# ones (as tools/research/j28/runs.sh does; restored from git on exit, whatever happens), then the shoulder's test
# file with its output.
#
#   tools/research/ownmesh7/runs.sh <variant or "default"> <log directory>     (from the worktree root)
#
# Build the variant first: KENOMA_VARIANTS=<variant> cargo run -p arm_builder -- --variants.
# A variant on the atlas bones (shoulder-sites) writes only arm.json; one on the mean bones (mean-bones,
# mean-bones-shoulder) writes the elbow's, the nerves' and the veins' files too; each that exists is copied.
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
nice -n 10 cargo test --profile measure -j 2 --workspace --no-fail-fast -- --test-threads=4 \
  > "$LOGS/workspace-$NAME.log" 2>&1
echo "workspace exit $? ($LOGS/workspace-$NAME.log)"
nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast --test atlas_shoulder -- \
  --nocapture --test-threads=4 > "$LOGS/shoulder-$NAME.log" 2>&1
echo "shoulder exit $? ($LOGS/shoulder-$NAME.log)"
