#!/usr/bin/env bash
# Own-mesh stage 6: the measured tests that blockers 1-6 affect, run on the committed model ("off") or on a
# variant's files copied over the committed ones ("on"; restored from git on exit), as j28/runs.sh does.
#
#   VARIANT=mean-bones tools/research/ownmesh6/blocker_tests.sh off|on <log directory>     (from the worktree root)
#
# Build the variant first (KENOMA_VARIANTS=<name> arm_builder --variants). The variant's landmarks
# (`landmarks.json`, atlas form, written by the variant's build) replace the atlas's, so the tests that read the
# bones' landmarks (the nerves' corrected stations) read the variant's own.
set -euo pipefail
STATE="$1"
LOGS="$2"
mkdir -p "$LOGS"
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
  "$V/landmarks.json:models/atlas/bodyparts3d/landmarks.json"
)
if [ "$STATE" = on ]; then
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
    [ -f "${pair%%:*}" ] && cp "${pair%%:*}" "${pair##*:}"
  done
fi
export CARGO_INCREMENTAL=0
# The rigs with the default forearm only, as joint round J27 and own-mesh stage 5 ran them.
export FOREARM_VARIANT=9
run() {
  local name="$1" file="$2"
  shift 2
  nice -n 10 cargo test --profile measure -j 2 -p biomech_arm --no-fail-fast --test "$file" -- --include-ignored \
    --nocapture --test-threads=4 "$@" > "$LOGS/$name-$STATE.log" 2>&1 || true
  echo "$name: $(grep -c '^test .* ok$' "$LOGS/$name-$STATE.log") ok, $(grep -c '^test .* FAILED$' "$LOGS/$name-$STATE.log") failed"
}
if [ "${ONLY:-}" = biceps ]; then
  # Blocker 2 on the default (VARIANT=shaft-rims): the biceps's levers, Pinter's shape, the curls.
  run forearm atlas_forearm the_biceps forearm_rotation_moment_arms
  run levers atlas_arm elbow_moment_arms_compared_with_murray_2002 pinter
  run curl real_elbow the_real_elbow_curls
  nice -n 10 cargo test --profile measure -j 2 -p biomech_labs --no-fail-fast --test arm -- --nocapture \
    --test-threads=4 weight_curl > "$LOGS/labcurl-$STATE.log" 2>&1 || true
  echo "labcurl: $(grep -c '^test .* ok$' "$LOGS/labcurl-$STATE.log") ok, $(grep -c '^test .* FAILED$' "$LOGS/labcurl-$STATE.log") failed"
  exit 0
fi
# Blocker 1: the seat; Smithson (T4h), Kim (T5m), T1, T2; Lee, R52a.
run seating real_elbow_seating
run round3 real_elbow_round3 t1_dish_bearing_at_the_seat t2_rotation_sweep_of_the_dish
run round4 real_elbow_round4 t5_head_travel_with_the_muscles_acting the_seated_definition_carries
run round9 real_elbow_round9 t4k_radial_share_in_kahmanns_potted_rig markolf t4h_hand_loaded_share
run round17 real_elbow_round17 the_olecranon_meets_its_fossa
run real_elbow real_elbow the_joint_stays_congruent valgus_and_varus_laxity
# Blocker 2: the biceps (Schmidt, the rotation levers, Murray, continuity); blocker 4: the wrist levers.
run forearm atlas_forearm the_biceps forearm_rotation_moment_arms wrist_moment_arms fibre_lengths_compared
run levers atlas_arm elbow_moment_arms_compared_with_murray_2002 the_triceps_lines_turn_the_elbow
# Blocker 3: the triceps, the stiffness and rest.
run round19 real_elbow_round19
# Blocker 4: the forms of the wrist (ECU's path).
run carpus2 carpus_round2
# Blocker 5: the nerve.
run nerves nerves ulnar_strain_proximal the_corrected_landmarks
# Blocker 6: the MCL.
run solids ligament_solids every_contact_point
