#!/bin/bash
# Carpus round 6: fetch the Brown carpal database (akhbari2019, moore2007; MIT licence, "Copyright (c) 2019,
# Brown University.") into the git-ignored local/research-data/brown-carpal-db/, check it against MANIFEST.md
# and extract the two folders the derivation reads (_Database, Kin_Database).
#
#     bash tools/research/cr6/fetch_brown.sh
#
# The file is the authors' openly indexed copy on SimTK's archive (no login); SimTK's own download page for the
# project (https://simtk.org/frs/?group_id=1665) asks for one. Nothing here is committed: only the derived table
# out_pisiform_kinematics.json is (pisiform_kinematics.py).
set -euo pipefail
URL="http://archive.simtk.org/bardiya/ManuscriptVersion_Carpal_Dataset.7z"
SHA256="4657748b89718ac3d010a56f61ce9497c48c1f96c6b9c38c86a93c648cf83b0a"
HERE="$(cd "$(dirname "$0")" && pwd)"
LOCAL="$(python3 -I -c "import sys; sys.path.insert(0, '$HERE/..'); from local_root import research_data; print(research_data('brown-carpal-db'))")"
mkdir -p "$LOCAL/extracted"
ARCHIVE="$LOCAL/ManuscriptVersion_Carpal_Dataset.7z"
if [ ! -f "$ARCHIVE" ]; then
  curl --fail --location --output "$ARCHIVE.part" "$URL"
  mv "$ARCHIVE.part" "$ARCHIVE"
fi
echo "$SHA256  $ARCHIVE" | sha256sum --check
# 7-Zip refuses absolute paths and, with -spe off, keeps the archive's own top folder.
7z x -y -o"$LOCAL/extracted" "$ARCHIVE" \
  'ManuscriptVersion_Carpal_Dataset/_Database' 'ManuscriptVersion_Carpal_Dataset/Kin_Database' > /dev/null
echo "extracted into $LOCAL/extracted"
