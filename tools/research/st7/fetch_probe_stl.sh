#!/usr/bin/env bash
# ST7: fetches MULTIS's probe meshes (`multis-probe-stl`) into git-ignored local/ and checks their sha256.
# They are third-party data the model's code does not read, so they are never committed; only
# tools/research/st7/probe_face.py's derived profile is.
#
#     tools/research/st7/fetch_probe_stl.sh <main checkout>/local/research-data/multis-probe-stl-st7
set -eu
dest="$1"
mkdir -p "$dest"
base="https://simtk.org/svn/multis/app/Registration/Probe%20STLS"
while read -r sum name; do
    curl -sSfL -m 300 -A "Mozilla/5.0 (research client)" -o "$dest/$name" "$base/$name"
    echo "$sum  $dest/$name" | sha256sum -c -
done <<'EOF'
1bb84be071ecca0caaf7ed6fac8d1c9651650c4d656518b46f47a161e8e0a2a1 14L5.stl
7537817c704fbf55c2f4e012fc190950cd6bcb258b0e9c7532afda215b0b36bc 9L4.stl
EOF
