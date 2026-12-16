#!/usr/bin/env bash
# Tissue round T30: what runs after the still holds, one after another: the
# quick measured tests under the defaults before T30 (like for like), then
# the 12-step A/B pairs on the card (3 pairs) and on the CPU (2 pairs).
# Usage: after_holds.sh TM_BINARY SC_BINARY
set -u
tm=$1
sc=$2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
TISSUE_INSERTION=nodes "$here/tools/research/t30/measured_tests.sh" sampled off "$tm" beside pennation
"$here/tools/research/t30/pairs.sh" cuda "$sc" 3
"$here/tools/research/t30/pairs.sh" cpu "$sc" 2
