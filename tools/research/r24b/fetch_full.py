#!/usr/bin/env python3
"""R24b: fetch the whole-arm MULTIS in vitro CT and 3 T MRI of all nine donors, resumably, and record them.

    python3 -I tools/research/r24b/fetch_full.py <research-data dir> [--verify]

Standard library only. Owner-approved on 2026-11-28 (the lead's widened scope): for each donor CMULTIS004-1 to
CMULTIS012-1 the whole-arm CT (`CT/<id>_WA_CT.nii`) and the whole-arm 3 T MRI (`MRI/<id>_WA_MRI_T1.nii` and, where
deposited, `_WA_MRI_FS.nii`; donors 011 and 012 have no fat-saturated series). Not fetched: the `_seg_01` files
(registration fiducials only; `multis-simtk` registry note), the leg scans (WL, LL, UL).

Data: MULTIS in vitro, http://archive.simtk.org/multisgamma/ (doi 10.18735/JHE9-JH38; registry ids `multis-simtk`,
`schimmoeller2020`). Licence: CC BY 4.0, "Copyright (c) [2019], [Cleveland Clinic Foundation]", no added terms (the
SimTK download page's licence for the InVitroTissueThickness static dataset, read 2026-11-28; quoted in
`manifest.json`).

Layout: <dir>/multis-ct-full/<donor>/ and <dir>/multis-mri-full/<donor>/, each a new directory. The files are
untrusted data: this script only writes and hashes them; nothing runs from inside them.

Resumable: a file is fetched into `<name>.part` in 64 MiB HTTP range requests, continuing from the part's size; when
complete its size is checked against the server's Content-Length, its sha256 is computed and it is renamed. A file
already complete (right size) is hashed and kept. Before each donor the free space is checked (stop under 15 GB).
One file at a time. Writes `manifest.json` beside this script (URL, size, Last-Modified, sha256).

--verify: re-hash every file named in `manifest.json`, print computed against recorded, exit 1 on any mismatch.
"""
import hashlib
import json
import os
import shutil
import sys
import time
import urllib.request

BASE = "http://archive.simtk.org/multisgamma"
AGENT = "research-client"
DONORS = ["004", "005", "006", "007", "008", "009", "010", "011", "012"]
NO_FS = {"011", "012"}
CHUNK = 64 << 20
MIN_FREE = 15e9
HERE = os.path.dirname(os.path.abspath(__file__))
MANIFEST = os.path.join(HERE, "manifest.json")
TERMS = ("Copyright (c) [2019], [Cleveland Clinic Foundation] This work is available under the Creative Commons "
         "Attribution 4.0 International Public License ... You are free to: Share - copy and redistribute the material "
         "in any medium or format; Adapt - remix, transform, and build upon the material for any purpose, even "
         "commercially. ... Attribution - You must give appropriate credit, provide a link to the license, and "
         "indicate if changes were made. ... No additional restrictions. (SimTK project 1032 downloads page, licence "
         "of the InVitroTissueThickness StaticDataset http://archive.simtk.org/multisgamma/, read 2026-11-28.) "
         "archive license.txt: 'Operation MULTIS by https://simtk.org/projects/multis is licensed under a Creative "
         "Commons Attribution 4.0 International License.' Its link to the wiki's Licensing page returns 404.")


def files(donor):
    sid = f"CMULTIS{donor}-1"
    out = [("ct", f"CT/{sid}_WA_CT.nii"), ("mri", f"MRI/{sid}_WA_MRI_T1.nii")]
    if donor not in NO_FS:
        out.append(("mri", f"MRI/{sid}_WA_MRI_FS.nii"))
    return [(kind, f"{BASE}/{sid}/{path}", os.path.basename(path)) for kind, path in out]


def request(url, method="GET", first=None, last=None):
    headers = {"User-Agent": AGENT}
    if first is not None:
        headers["Range"] = f"bytes={first}-{last}"
    return urllib.request.urlopen(urllib.request.Request(url, headers=headers, method=method), timeout=600)


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(8 << 20), b""):
            h.update(block)
    return h.hexdigest()


def fetch(url, path):
    with request(url, "HEAD") as r:
        size = int(r.headers["Content-Length"])
        modified = r.headers.get("Last-Modified", "")
    if not (os.path.exists(path) and os.path.getsize(path) == size):
        part = path + ".part"
        have = os.path.getsize(part) if os.path.exists(part) else 0
        if have > size:
            raise SystemExit(f"{part}: {have} bytes, more than the server's {size}")
        with open(part, "ab") as f:
            tries = 0
            while have < size:
                last = min(have + CHUNK, size) - 1
                try:
                    with request(url, first=have, last=last) as r:
                        if r.status != 206:
                            raise OSError(f"status {r.status}")
                        data = r.read()
                except OSError as err:
                    tries += 1
                    if tries > 8:
                        raise
                    print(f"  retry {tries} at {have}: {err}", flush=True)
                    time.sleep(10 * tries)
                    continue
                if len(data) != last - have + 1:
                    raise SystemExit(f"{url}: bytes {have}-{last}: got {len(data)}")
                f.write(data)
                f.flush()
                have += len(data)
                tries = 0
        os.replace(part, path)
    if os.path.getsize(path) != size:
        raise SystemExit(f"{path}: size {os.path.getsize(path)}, server {size}")
    return {"url": url, "bytes": size, "last_modified": modified, "sha256": sha256(path)}


def verify():
    man = json.load(open(MANIFEST))
    root = sys.argv[1]
    bad = 0
    for rec in man["files"]:
        path = os.path.join(root, rec["path"])
        got = sha256(path) if os.path.exists(path) else "missing"
        ok = got == rec["sha256"] and os.path.getsize(path) == rec["bytes"]
        bad += not ok
        print(f"{rec['path']}: computed {got[:16]} recorded {rec['sha256'][:16]} {'ok' if ok else 'MISMATCH'}")
    print(f"{len(man['files']) - bad} of {len(man['files'])} match")
    return 1 if bad else 0


def main():
    if "--verify" in sys.argv:
        sys.exit(verify())
    root = sys.argv[1]
    man = json.load(open(MANIFEST)) if os.path.exists(MANIFEST) else {"files": []}
    done = {r["path"]: r for r in man["files"]}
    for donor in DONORS:
        free = shutil.disk_usage(root).free
        print(f"donor {donor}: {free / 1e9:.1f} GB free", flush=True)
        if free < MIN_FREE:
            raise SystemExit("under 15 GB free: stopped")
        for kind, url, name in files(donor):
            rel = f"multis-{kind}-full/{donor}/{name}"
            os.makedirs(os.path.join(root, os.path.dirname(rel)), exist_ok=True)
            rec = fetch(url, os.path.join(root, rel))
            rec["path"] = rel
            if rel in done and done[rel]["sha256"] != rec["sha256"]:
                raise SystemExit(f"{rel}: sha256 changed from the manifest's")
            done[rel] = rec
            print(f"  {rel} {rec['bytes']} {rec['sha256']}", flush=True)
            out = {"note": "written by fetch_full.py; paths relative to the main checkout's local/research-data/",
                   "dataset": "MULTIS in vitro, doi 10.18735/JHE9-JH38", "licence": "CC BY 4.0", "terms": TERMS,
                   "fetched": time.strftime("%Y-%m-%d"),
                   "files": [done[k] for k in sorted(done)]}
            with open(MANIFEST, "w") as f:
                json.dump(out, f, indent=1)
                f.write("\n")


if __name__ == "__main__":
    main()
