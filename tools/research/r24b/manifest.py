#!/usr/bin/env python3
"""R24b: the manifest of the MULTIS CT slabs this round fetched (`fetch_slabs.sh`).

    python3 -I tools/research/r24b/manifest.py <research-data dir> [--write]

Standard library only. For each slab file (`multis-ct-r24b-d<d>/d<d>_{elbow,wrist}.npy`, untrusted data, read only as
bytes) it records the source URL, the slices, the HTTP byte range that was fetched (vox_offset 352 + z x 512 x 512 x
2), the sha256 of those bytes (the .npy file's data block, which is exactly the fetched bytes) and of the .npy file.
Without --write it recomputes every entry of `manifest_slabs.json`, prints computed against recorded and exits 1 on
any mismatch.
"""
import hashlib
import json
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "manifest_slabs.json")
BASE = "http://archive.simtk.org/multisgamma"
SLICE = 512 * 512 * 2
VOX_OFFSET = 352
# donor: (elbow z0, wrist z0); as fetch_slabs.sh
SLABS = {"004": (550, 260), "008": (654, 276), "009": (630, 252), "010": (534, 252), "011": (686, 308),
         "012": (694, 300)}
N = {"elbow": 200, "wrist": 110}
TERMS = ("CC BY 4.0. SimTK project 1032 downloads page, licence of the InVitroTissueThickness StaticDataset "
         "(http://archive.simtk.org/multisgamma/), read 2026-11-28: 'Copyright (c) [2019], [Cleveland Clinic "
         "Foundation] This work is available under the Creative Commons Attribution 4.0 International Public License' "
         "- free to share and adapt 'for any purpose, even commercially', with attribution, 'No additional "
         "restrictions'. The archive's license.txt: 'Operation MULTIS by https://simtk.org/projects/multis is licensed "
         "under a Creative Commons Attribution 4.0 International License'; its link to the wiki's Licensing page "
         "returns 404 (2026-11-28). The archive index: 'This data is made available under a Creative Commons "
         "Attribution 4.0 International License'.")


def npy_data_offset(buf):
    if buf[:6] != b"\x93NUMPY":
        raise ValueError("not an .npy file")
    major = buf[6]
    if major == 1:
        return 10 + struct.unpack("<H", buf[8:10])[0]
    return 12 + struct.unpack("<I", buf[8:12])[0]


def entry(D, d, which):
    z0 = SLABS[d][0 if which == "elbow" else 1]
    z1 = z0 + N[which]
    rel = f"multis-ct-r24b-d{d}/d{d}_{which}.npy"
    with open(os.path.join(D, rel), "rb") as f:
        buf = f.read()
    off = npy_data_offset(buf)
    data = buf[off:]
    if len(data) != (z1 - z0) * SLICE:
        raise SystemExit(f"{rel}: {len(data)} data bytes, wanted {(z1 - z0) * SLICE}")
    return {"path": rel, "url": f"{BASE}/CMULTIS{d}-1/CT/CMULTIS{d}-1_WA_CT.nii", "slices": [z0, z1],
            "byte_range": [VOX_OFFSET + z0 * SLICE, VOX_OFFSET + z1 * SLICE - 1], "bytes": len(data),
            "sha256_range": hashlib.sha256(data).hexdigest(), "sha256_npy": hashlib.sha256(buf).hexdigest()}


def main():
    D = sys.argv[1]
    rows = [entry(D, d, w) for d in SLABS for w in ("elbow", "wrist")]
    if "--write" in sys.argv:
        with open(OUT, "w") as f:
            json.dump({"note": "written by manifest.py; paths relative to the main checkout's local/research-data/",
                       "dataset": "MULTIS in vitro CT, doi 10.18735/JHE9-JH38 (multis-simtk, schimmoeller2020)",
                       "fetched": "2026-11-28 by fetch_slabs.sh (../jr6/fetch_slices.py, one range request a slab)",
                       "terms": TERMS, "total_bytes": sum(r["bytes"] for r in rows), "files": rows}, f, indent=1)
            f.write("\n")
    rec = {r["path"]: r for r in json.load(open(OUT))["files"]}
    bad = 0
    for r in rows:
        ok = rec.get(r["path"]) == r
        bad += not ok
        print(f"{r['path']}: bytes {r['byte_range'][0]}-{r['byte_range'][1]}; computed sha256 {r['sha256_range'][:16]}, "
              f"recorded {rec.get(r['path'], {}).get('sha256_range', 'none')[:16]}: {'ok' if ok else 'MISMATCH'}")
    print(f"{len(rows) - bad} of {len(rows)} match; {sum(r['bytes'] for r in rows)} bytes")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
