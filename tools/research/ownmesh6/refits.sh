#!/usr/bin/env bash
# Own-mesh stage 6, blocker 1: the variant mean-bones' contact and membrane fits run again, by their committed
# scripts and in joint round J25's order, on the variant's new seat (J24's head offset, J25's re-seat).
#
#   tools/research/ownmesh6/refits.sh <tools directory>        (from the worktree root)
#
# Before: move the committed re-fits (models/imaging/multis-invitro/shape/stage3/fits/elbow-{druj,olecranon,
# forearm-paths}.json) aside and build the variant, so it carries the atlas's contacts onto the new seat
# (the builder refuses a re-fit stamped with another seat). After: tools/research/ownmesh4/collect_fits.py, then
# build the variant again and run collect_fits.py --check. The olecranon's tip region is stage 4a's (--tip-reach 2); its turn starts at +10 deg, as on this seat the
# tip's layer meets the humerus before +4 deg. SKIP_DRUJ=1 skips the distal radio-ulnar fit (already written).
set -euo pipefail
TOOLS="$1"
export KENOMA_BONES=models/arm/variants/mean-bones/fit-inputs/world
O=tools/research/ownmesh6
PY="$TOOLS/opensim-env/bin/python3"
if [ "${SKIP_DRUJ:-0}" != 1 ]; then
  nice -n 10 "$PY" -I tools/research/jr17/druj_contact.py --write > "$O/out_druj_contact_mean.txt" 2>&1
fi
nice -n 10 "$PY" -I tools/research/jr17/olecranon_contact.py --write --tip-reach 2 --scan-from 10 \
  > "$O/out_olecranon_contact_mean.txt" 2>&1
nice -n 10 "$PY" -I tools/research/jr10/forearm_paths.py . --write > "$O/out_forearm_paths_mean.txt" 2>&1
nice -n 10 "$PY" -I tools/research/jr11/forearm_restraints.py . --write > "$O/out_forearm_restraints_mean.txt" 2>&1
echo "refits done"
