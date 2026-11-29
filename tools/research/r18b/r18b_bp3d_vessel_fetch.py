#!/usr/bin/env python3
"""Fetch the BodyParts3D release-4.0 blood-vessel meshes of the arm region (report R18b, section 2).

Archive: BodyParts3D release 4.0, IS-A tree, 99 % polygon reduction,
https://dbarchive.biosciencedbc.jp/data/bodyparts3d/20130619/isa_BP3D_4.0_obj_99.zip
(CC BY 4.0: "BodyParts3D, (c) The Database Center for Life Science licensed under CC Attribution 4.0
International"; evidence in models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md). The archive's identity is
pinned in models/atlas/bodyparts3d/manifest.json (byte length, central-directory offset, length and sha256);
this script checks all three before reading anything.

Only the members FJ2240.obj to FJ2399.obj (right side; the mirrored "M" files are skipped) are read, by HTTP
range requests, so the 143 MB archive is never downloaded. zipfile checks each member's CRC-32.

    python3 -I tools/research/r18b/r18b_bp3d_vessel_fetch.py OUT_DIR

OUT_DIR must be a new, empty directory outside the committed tree, e.g. local/research-data/bp3d-vessels/
(git-ignored). The files are untrusted data: they are only parsed as text by r18b_bp3d_vessels.py.
At the end the script prints one sha256 per file and a sha256 over the sorted list ("manifest"), which the
README records.
"""
import hashlib
import io
import json
import os
import re
import sys
import urllib.request
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
MANIFEST = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "manifest.json")
UA = {"User-Agent": "kenoma-research-fetch"}
LO, HI = 2240, 2399


class RangeFile(io.RawIOBase):
    """A seekable read-only file over HTTP range requests."""

    def __init__(self, url):
        self.url, self.pos = url, 0
        req = urllib.request.Request(url, headers={**UA, "Range": "bytes=0-0"})
        with urllib.request.urlopen(req, timeout=60) as r:
            self.size = int(r.headers["Content-Range"].rsplit("/", 1)[1])
            self.url = r.geturl()

    def seekable(self):
        return True

    def readable(self):
        return True

    def seek(self, off, whence=0):
        self.pos = off if whence == 0 else (self.pos + off if whence == 1 else self.size + off)
        return self.pos

    def tell(self):
        return self.pos

    def readinto(self, b):
        n = min(len(b), self.size - self.pos)
        if n <= 0:
            return 0
        req = urllib.request.Request(self.url, headers={**UA, "Range": f"bytes={self.pos}-{self.pos + n - 1}"})
        with urllib.request.urlopen(req, timeout=120) as r:
            d = r.read()
        b[: len(d)] = d
        self.pos += len(d)
        return len(d)


def main():
    out = sys.argv[1]
    if os.path.exists(out) and os.listdir(out):
        sys.exit(f"{out} is not empty; use a new, empty directory")
    src = json.load(open(MANIFEST))["sources"]["release4.0_isa_obj99"]
    rf = RangeFile(src["url"])
    if rf.size != src["archive_bytes"]:
        sys.exit(f"archive size {rf.size} != pinned {src['archive_bytes']}")
    rf.seek(src["central_directory_offset"])
    cd = rf.read(src["central_directory_bytes"])
    got = hashlib.sha256(cd).hexdigest()
    if got != src["central_directory_sha256"]:
        sys.exit(f"central directory sha256 {got} != pinned {src['central_directory_sha256']}")
    print("archive identity ok (size and central-directory sha256 match the manifest)")
    rf.seek(0)
    z = zipfile.ZipFile(io.BufferedReader(rf, buffer_size=1 << 16))
    pat = re.compile(r"FJ(\d{4})\.obj$")
    sel = []
    for i in z.infolist():
        m = pat.search(i.filename)
        if m and LO <= int(m.group(1)) <= HI:
            sel.append(i)
    print(f"{len(sel)} members FJ{LO}-FJ{HI}, {sum(i.file_size for i in sel) / 1e6:.2f} MB", flush=True)
    os.makedirs(out, exist_ok=True)
    lines = []
    for i in sel:
        data = z.read(i)  # CRC-32 checked by zipfile
        base = os.path.basename(i.filename)
        with open(os.path.join(out, base), "wb") as fh:
            fh.write(data)
        lines.append(f"{hashlib.sha256(data).hexdigest()}  {base}")
    lines.sort(key=lambda s: s.split("  ", 1)[1])
    for s in lines:
        print(s)
    print("manifest", hashlib.sha256("\n".join(lines).encode()).hexdigest())


if __name__ == "__main__":
    main()
