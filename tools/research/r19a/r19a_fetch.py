#!/usr/bin/env python3
"""Fetch and unpack the Andreassen 2026 wrist 4DCT data (report R19a).

Data set: Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD (2026). "Rapid Personalized
Computational Modeling of the Wrist - Data", Zenodo record 18353473 (concept doi 10.5281/zenodo.18166548),
licence CC BY 4.0 (README.txt "Licensing" section and the record's metadata, both read 2026-11-18).
Registry id proposed in R18d: `andreassen2026data`. The sister records with the models (18354296) and the
code (18166629) are CC BY-NC 4.0 and are NOT fetched.

    python3 -I tools/research/r19a/r19a_fetch.py OUT_DIR

OUT_DIR must be a new or existing directory outside the committed tree, e.g.
local/research-data/andreassen2026/ (git-ignored). The script

1. downloads README.txt and Data.zip (37,753,485 bytes) unless already present, and checks both against the
   md5 the Zenodo record lists and the sha256 recorded below;
2. extracts only the kinematics CSVs and the smoothed (binary) STL meshes into OUT_DIR/extracted/, refusing
   any member whose name is absolute or contains "..";
3. prints one sha256 per extracted file and a manifest hash over the sorted list.

Nothing inside the archive is executed. The .mat, .mp4 and raw ASCII STL members are not extracted.
"""
import hashlib
import os
import sys
import urllib.request
import zipfile

BASE = "https://zenodo.org/records/18353473/files/"
FILES = {
    "README.txt": ("72482288a1f50010edb68402547226a4",
                   "239111f705337e3eb5145837467a4567729215705beebd1a876251fc24a24e95"),
    "Data.zip": ("e18295462f00b1331d7ac9fe38da978a",
                 "12fdde0c87ffad05193695a2c93ca15115ce5dd9377a18ae68a49d1522e56dbd"),
}
UA = {"User-Agent": "kenoma-research-fetch"}


def digest(path):
    md5, sha = hashlib.md5(), hashlib.sha256()
    with open(path, "rb") as fh:
        for block in iter(lambda: fh.read(1 << 20), b""):
            md5.update(block)
            sha.update(block)
    return md5.hexdigest(), sha.hexdigest()


def wanted(name):
    if "/Kinematics/" in name and name.endswith(".csv"):
        return True
    return "/Geometries/Smoothed/" in name and name.endswith("_Smooth.stl")


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for name, (md5, sha) in FILES.items():
        dest = os.path.join(out, name)
        if not os.path.exists(dest):
            req = urllib.request.Request(BASE + name + "?download=1", headers=UA)
            with urllib.request.urlopen(req, timeout=600) as r, open(dest, "wb") as fh:
                while True:
                    block = r.read(1 << 20)
                    if not block:
                        break
                    fh.write(block)
        got = digest(dest)
        if got != (md5, sha):
            raise SystemExit(f"{dest}: md5/sha256 {got} differ from {md5}/{sha}")
        print(f"ok {name} sha256 {sha}")
    z = zipfile.ZipFile(os.path.join(out, "Data.zip"))
    lines = []
    root = os.path.realpath(os.path.join(out, "extracted"))
    for info in z.infolist():
        n = info.filename
        if info.is_dir() or not wanted(n):
            continue
        if n.startswith("/") or ".." in n.split("/") or "\\" in n:
            raise SystemExit(f"unsafe member name {n!r}")
        dest = os.path.realpath(os.path.join(root, n))
        if not dest.startswith(root + os.sep):
            raise SystemExit(f"unsafe member name {n!r}")
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        data = z.read(info)
        with open(dest, "wb") as fh:
            fh.write(data)
        lines.append(f"{hashlib.sha256(data).hexdigest()}  {n}")
    lines.sort(key=lambda s: s.split("  ", 1)[1])
    for s in lines:
        print(s)
    m = hashlib.sha256("\n".join(lines).encode()).hexdigest()
    print(f"{len(lines)} files extracted; manifest {m}")


if __name__ == "__main__":
    main()
