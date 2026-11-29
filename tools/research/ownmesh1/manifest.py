#!/usr/bin/env python3
"""Own-mesh stage 1: the manifest of outputs, with sha256 (standard library only).

    python3 -I tools/research/ownmesh1/manifest.py <research-data dir> [--write]

Without --write it re-hashes every file the committed manifest lists (the inputs, the git-ignored label maps and
the committed meshes and tables) and exits 1 on a mismatch or a missing file; missing local files (labels, CT) are
reported separately so that a checkout without the data can still check the committed outputs.
The label maps are also pinned by the sha256 of their raw voxels (`seg.json`), because gzip headers may differ
between nibabel versions while the labels do not.
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
MAN = os.path.join(HERE, "manifest.json")
DONORS = ("004", "005", "006", "007", "008", "009", "010", "011", "012")
MESHES = "models/imaging/multis-invitro/bones"
TABLES = ("ownmesh1_donors.csv", "ownmesh1_summary.csv", "ownmesh1_quality.csv", "out_tables.txt")


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def build(D):
    inputs = json.load(open(os.path.join(HERE, "..", "r24b", "manifest.json")))
    ct = [f for f in inputs["files"] if f["path"].startswith("multis-ct-full/")]
    out = {"note": "written by manifest.py; local paths relative to the main checkout's local/research-data/, "
                   "committed paths relative to the repository root",
           "dataset": inputs["dataset"], "licence": inputs["licence"],
           "credit": "MULTIS in vitro (Reference Models for Multi-Layer Tissue Structures), Cleveland Clinic "
                     "Foundation, A. Erdemir and colleagues, simtk.org/projects/multis (`multis-simtk`, "
                     "`schimmoeller2020`); CC BY 4.0. Derived bone labels and meshes: Kenoma own-mesh stage 1 "
                     "(tools/research/ownmesh1/), changes: segmented, meshed, smoothed and resampled. MULTIS was "
                     "conducted by the Cleveland Clinic Foundation under award W81XWH-15-1-0232 of the U.S. Army "
                     "Medical Research and Materiel Command; its views, opinions and findings are its authors' and not "
                     "an official Department of Defense or Army position.",
           "inputs": [{"path": f["path"], "sha256": f["sha256"], "bytes": f["bytes"]} for f in ct],
           "labels": [], "meshes": [], "tables": []}
    for d in DONORS:
        p = os.path.join(D, "ownmesh1", f"d{d}", "labels.nii.gz")
        seg = json.load(open(os.path.join(D, "ownmesh1", f"d{d}", "seg.json")))
        out["labels"].append({"path": f"ownmesh1/d{d}/labels.nii.gz", "sha256": sha(p), "bytes": os.path.getsize(p),
                              "voxels_sha256": seg["labels_sha256_raw"], "committed": False})
        for b in ("humerus", "ulna", "radius"):
            rel = f"{MESHES}/d{d}_{b}.ply"
            out["meshes"].append({"path": rel, "sha256": sha(os.path.join(ROOT, rel)),
                                  "bytes": os.path.getsize(os.path.join(ROOT, rel)), "committed": True})
    for t in TABLES:
        rel = f"tools/research/ownmesh1/{t}"
        out["tables"].append({"path": rel, "sha256": sha(os.path.join(ROOT, rel)), "committed": True})
    return out


def main():
    D = sys.argv[1]
    if "--write" in sys.argv:
        with open(MAN, "w") as fh:
            json.dump(build(D), fh, indent=1)
            fh.write("\n")
        return
    man = json.load(open(MAN))
    bad, missing, ok = [], [], 0
    for group, base in (("inputs", D), ("labels", D), ("meshes", ROOT), ("tables", ROOT)):
        for f in man[group]:
            p = os.path.join(base, f["path"])
            if not os.path.exists(p):
                (bad if f.get("committed") else missing).append(f["path"])
                continue
            if sha(p) != f["sha256"]:
                bad.append(f["path"])
            else:
                ok += 1
    print(f"{ok} match; {len(missing)} local files missing; {len(bad)} mismatched or missing committed: {bad}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
