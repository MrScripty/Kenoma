#!/usr/bin/env bash
# Joint round J28: the measured checks with the staged measured ulna off (the committed model) and on (the variant
# measured-ulna's files copied over the committed ones, as tools/research/ownmesh3/variant_tests.sh does; restored
# from git on exit, whatever happens).
#
#   tools/research/j28/runs.sh off|on <log directory>        (from the worktree root)
#
# Each state runs, one after the other: the workspace's tests (measure profile, --no-fail-fast, 4 test threads),
# then the joint suites' ignored rigs with the default forearm only (FOREARM_VARIANT=9, as J27 ran them) and the
# carrying angle. Build the variant first: KENOMA_VARIANTS=measured-ulna arm_builder --variants.
# Own-mesh stage 5: VARIANT names another variant that writes the same files (mean-bones); measured-ulna by default.
# Own-mesh stage 6: the variant's own landmarks (the atlas file's form) stand in for the atlas's too.
set -euo pipefail
STATE="$1"
LOGS="$2"
mkdir -p "$LOGS"
V=models/arm/variants/${VARIANT:-measured-ulna}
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
if [ "$STATE" = on ]; then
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
fi
export CARGO_INCREMENTAL=0
set +e
nice -n 10 cargo test --profile measure -j 2 --workspace --no-fail-fast -- --test-threads=4 \
  > "$LOGS/workspace-$STATE.log" 2>&1
echo "workspace exit $? ($LOGS/workspace-$STATE.log)"
FOREARM_VARIANT=9 nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast \
  --test real_elbow_round3 --test real_elbow_round4 --test real_elbow_round5 --test real_elbow_round8 \
  --test real_elbow_round9 --test real_elbow_round14 --test real_elbow_round17 --test real_elbow_round18 \
  --test real_elbow_round19 --test atlas_forearm -- --include-ignored --nocapture --test-threads=4 \
  > "$LOGS/rigs-$STATE.log" 2>&1
echo "rigs exit $? ($LOGS/rigs-$STATE.log)"
nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast --test real_elbow_seating -- \
  --include-ignored --nocapture --test-threads=4 carrying_angle_against_van_roy \
  contact_area_and_radial_share_against_smithson_and_kahmann ulnar_diaphysis flexion_axis_against \
  forearm_axis_against capitellum_centre radiocapitellar_gap \
  > "$LOGS/seating-$STATE.log" 2>&1
echo "seating exit $? ($LOGS/seating-$STATE.log)"
nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast --test atlas_arm -- \
  --nocapture --test-threads=4 elbow_moment_arms_compared_with_murray_2002 \
  the_triceps_lines_turn_the_elbow_as_murrays_ten_arms_do \
  > "$LOGS/levers-$STATE.log" 2>&1
echo "levers exit $? ($LOGS/levers-$STATE.log)"
