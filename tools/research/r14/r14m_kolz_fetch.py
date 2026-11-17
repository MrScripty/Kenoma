#!/usr/bin/env python3
"""Fetch the pose and landmark files of the Kolz 2021 shoulder data set (report R14m, section 3.2).

Data set: Kolz CW, Sulkar HS, Aliaj K, et al. (2020). "Age-related humerothoracic, scapulothoracic,
and glenohumeral kinematics during elevation and rotation motions", Zenodo record 4289456,
doi 10.5281/zenodo.4289456, licence CC BY 4.0 (registry id proposed in R14m: `kolz2021data`).
The record holds one 151 MB zip (Age_related_shoulder_kinematics.zip, md5 4742ea5714893894aa4ead388d3b437f).

Only small CSVs are needed (120 files, 1.1 MB: per subject the humerus and scapula landmark files and the
`*_SA_*_biplane.csv` and `*_Static_*_biplane.csv` pose files; the rotation trials ERaR, IRaB, IRaM are
not analysed). They are read out of the zip by HTTP range requests, so the CT meshes are
never downloaded. The files are written to OUT_DIR/<subject>/<file>, the layout the analysis expects.

    python3 -I tools/research/r14/r14m_kolz_fetch.py OUT_DIR          # fetch
    python3 -I tools/research/r14/r14m_kolz_fetch.py OUT_DIR --list   # list the zip's members only

Keep OUT_DIR outside the repository's committed tree, e.g. local/research-data/kolz2021/ (git-ignored).
At the end the script prints one sha256 per extracted file and a sha256 over the sorted list
("manifest"), which the README records.
"""
import hashlib
import io
import os
import sys
import urllib.request
import zipfile

URL = "https://zenodo.org/api/records/4289456/files/Age_related_shoulder_kinematics.zip/content"
UA = {"User-Agent": "kenoma-research-fetch"}


class RangeFile(io.RawIOBase):
    """A seekable read-only file over HTTP range requests."""

    def __init__(self, url):
        self.url, self.pos = url, 0
        req = urllib.request.Request(url, headers={**UA, "Range": "bytes=0-0"})
        with urllib.request.urlopen(req, timeout=60) as r:
            self.size = int(r.headers["Content-Range"].rsplit("/", 1)[1])
            self.url = r.geturl()  # follow the redirect once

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


def wanted(name):
    base = os.path.basename(name)
    if base.endswith("_landmarks.csv"):
        return True
    return base.endswith("_biplane.csv") and ("_SA_" in base or "_Static_" in base)


def main():
    out = sys.argv[1]
    z = zipfile.ZipFile(io.BufferedReader(RangeFile(URL), buffer_size=1 << 16))
    members = [i for i in z.infolist() if not i.is_dir()]
    if "--list" in sys.argv:
        for i in members:
            print(i.filename, i.file_size)
        return
    sel = [i for i in members if wanted(i.filename)]
    print(f"{len(sel)} files, {sum(i.file_size for i in sel) / 1e6:.1f} MB", flush=True)
    lines = []
    for i in sel:
        base = os.path.basename(i.filename)
        subj = "_".join(base.split("_")[:5])  # e.g. U35_001_F_26_R
        dest = os.path.join(out, subj, base)
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        data = z.read(i)
        with open(dest, "wb") as fh:
            fh.write(data)
        lines.append(f"{hashlib.sha256(data).hexdigest()}  {subj}/{base}")
    lines.sort(key=lambda s: s.split("  ", 1)[1])
    for s in lines:
        print(s)
    print("manifest", hashlib.sha256("\n".join(lines).encode()).hexdigest())


if __name__ == "__main__":
    main()
