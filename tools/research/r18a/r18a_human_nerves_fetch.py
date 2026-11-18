#!/usr/bin/env python3
"""Fetch the AnatomicMaps "human-nerves" point annotations (report R18a, section 2).

Source: University of Auckland / NIH SPARC MAP-Core, GitHub repository AnatomicMaps/human-nerves,
pinned to commit 4e64bd1baeec806f9a3bd532c88dabacfab27f5a (2024-11-27), licence Apache-2.0
(the repository's LICENSE file, also fetched and checked here). The annotations are start, waypoint
and end points of named nerves placed by hand on a 3-D whole-body model from textbook descriptions
(Gray's Anatomy, Last's Anatomy, Netter plates, as listed in M2.6_3D_whole-body.csv).

    python3 -I tools/research/r18a/r18a_human_nerves_fetch.py OUT_DIR

OUT_DIR should be local/research-data/human-nerves/ (git-ignored). The files are untrusted data and
are only parsed as JSON/CSV text by r18a_human_nerves_atlas.py. Each file's sha256 is checked
against the value below; the script exits 1 on any difference.
"""
import hashlib
import os
import sys
import urllib.request

COMMIT = "4e64bd1baeec806f9a3bd532c88dabacfab27f5a"
BASE = f"https://raw.githubusercontent.com/AnatomicMaps/human-nerves/{COMMIT}/"
FILES = {
    "LICENSE": "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4",
    "README.md": "007ff2698fffea952c2ba2e6e22cb44abf72a4b5c417d4d394ef3cbfe049a428",
    "M2.6_3D_whole-body.csv": "a22f94e80e405918051e9043c85495d8b6ce1bb94d4b78887e208b346241fa19",
    "nerve_point_annotations.json": "3664fcc55d7988d06d47285d9509c50065805822b212ca4d1cc33b776b9300e0",
}


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    bad = 0
    for name, want in FILES.items():
        req = urllib.request.Request(BASE + name, headers={"User-Agent": "kenoma-research-fetch"})
        with urllib.request.urlopen(req, timeout=60) as r:
            data = r.read()
        got = hashlib.sha256(data).hexdigest()
        with open(os.path.join(out, name), "wb") as fh:
            fh.write(data)
        ok = got == want
        bad += not ok
        print(f"{'ok      ' if ok else 'MISMATCH'} {name}: {len(data)} bytes, sha256 {got}")
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    main()
