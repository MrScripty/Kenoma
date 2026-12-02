#!/usr/bin/env bash
# Own-mesh stage 8: on each state named, one after the other, the shoulder's measured tests and labs with their
# output (biomech_arm's atlas_shoulder and shoulder_sites; biomech_labs's shoulder_girdle, joint_levers, whole_arm,
# weight_curl and the elbow's quotes), then the whole workspace. A state is "default" or a built variant, whose files
# are copied over the committed ones (as tools/research/j28/runs.sh does, the variant's landmarks.json included)
# and restored from git on exit, whatever happens.
#
#   tools/research/ownmesh8/runs.sh <log directory> <state> [<state> ...]     (from the worktree root)
#
# Build the variants first: KENOMA_VARIANTS=<names> cargo run --profile measure -p arm_builder -- --variants.
set -euo pipefail
LOGS="$1"
shift
mkdir -p "$LOGS"
export CARGO_INCREMENTAL=0
targets=()
restore() {
  if [ ${#targets[@]} -gt 0 ]; then git checkout -- "${targets[@]}"; fi
  targets=()
}
trap restore EXIT
for NAME in "$@"; do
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
      "$V/landmarks.json:models/atlas/bodyparts3d/landmarks.json"
    )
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
    for pair in "${FILES[@]}"; do
      if [ -f "${pair%%:*}" ]; then cp "${pair%%:*}" "${pair##*:}"; fi
    done
  fi
  set +e
  nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast --test atlas_shoulder --test shoulder_sites \
    -- --nocapture --test-threads=4 > "$LOGS/shoulder-$NAME.log" 2>&1
  echo "$NAME shoulder exit $?"
  nice -n 10 cargo test --profile measure -j 2 -p biomech_labs --no-fail-fast --test arm_catchup --test arm_part --test arm \
    -- --nocapture --test-threads=4 shoulder_girdle joint_levers whole_arm weight_curl elbow_strength fit_to_person \
    beside_the_bodies > "$LOGS/labs-$NAME.log" 2>&1
  echo "$NAME labs exit $?"
  nice -n 10 cargo test --profile measure -j 2 --workspace --no-fail-fast -- --test-threads=4 \
    > "$LOGS/workspace-$NAME.log" 2>&1
  echo "$NAME workspace exit $? ($(grep -c '\.\.\. ok$' "$LOGS/workspace-$NAME.log") ok, $(grep -c '\.\.\. FAILED$' "$LOGS/workspace-$NAME.log") failed)"
  set -e
  restore
done
