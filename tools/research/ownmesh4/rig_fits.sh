#!/usr/bin/env bash
# Own-mesh stage 4a: joint round 16's rig fit (`../jr16/rig_fit.py`) on the variant mean-bones.
#
#   tools/research/ownmesh4/rig_fits.sh <output file> [rig_fit.py arguments, default: grid]     (from the worktree root)
#
# The rigs' tests read the model's files through `include_str!`, so, as `../ownmesh3/variant_tests.sh` does, the
# variant's files are copied over the committed ones, the three rig tests' binaries are built (the measure profile
# with the tissue's threads, as rig_fit.py's docstring builds them), and the committed files are restored from git
# whatever happens. rig_fit.py then runs those binaries (the newest of each name); do not rebuild them while it runs.
#
# Build the variant first: KENOMA_VARIANTS=mean-bones cargo run --profile measure -p arm_builder -- --variants
set -euo pipefail
OUT="$1"
shift
V=models/arm/variants/mean-bones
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
CARGO_INCREMENTAL=0 nice -n 10 cargo test --profile measure -j 4 --features biomech/parallel -p biomech_arm \
  --test real_elbow_round3 --test real_elbow_round4 --test real_elbow_round9 --no-run
restore
trap - EXIT
if [ "$#" -eq 0 ]; then set -- grid; fi
RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-4}" python3 -I tools/research/jr16/rig_fit.py "$@" > "$OUT" 2>&1
echo "rig_fit.py $* done (output $OUT)"
