"""Write or check models/ct/andreassen2026/manifest.json (standard library only).

The subset of the Andreassen 2026 wrist data (CC BY 4.0, registry id `andreassen2026data`) that the research
scripts read:
the 41 4-D CT transform CSVs and the smoothed static-CT meshes of the eight carpal bones, the radius and
the ulna of the three participants (carpus round 1), and of their 19 digit bones (metacarpals and
phalanges; hand stage H2), byte for byte from the archive that tools/research/r19a/r19a_fetch.py downloads,
checks and extracts into the git-ignored local/research-data/andreassen2026/extracted/. The files themselves
are not committed (owner, 2026-11-28: third-party data that the model's code does not read stay local); the
manifest is. Every file's sha256 is also the one recorded in tools/research/r19a/r19a_inputs.py, which this
script confirms.

    python3 -I tools/research/carpus1/andreassen_manifest.py           # check (exit 1 on any difference)
    python3 -I tools/research/carpus1/andreassen_manifest.py --write   # rewrite the manifest
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
DATA = os.path.join(ROOT, "models", "ct", "andreassen2026")
sys.path.insert(0, os.path.join(HERE, "..", "r19a"))
sys.path.insert(0, os.path.join(HERE, ".."))
from r19a_inputs import SHA256  # noqa: E402
from local_root import research_data  # noqa: E402

LOCAL = os.path.join(research_data("andreassen2026"), "extracted")

BONES = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate",
         "Radius", "Ulna",
         # the digits (hand stage H2)
         "Mc1", "Mc2", "Mc3", "Mc4", "Mc5", "Fp1", "Fp2", "Fp3", "Fp4", "Fp5", "Sp2", "Sp3", "Sp4", "Sp5",
         "Tp1", "Tp2", "Tp3", "Tp4", "Tp5"]


def wanted():
    out = []
    for rel in sorted(SHA256):
        if rel.endswith(".csv"):
            out.append(rel)
        elif any(rel.endswith(f"_{b}_Ac_Smooth.stl") for b in BONES):
            out.append(rel)
    return out


def sha(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def build():
    files = []
    for rel in wanted():
        p = os.path.join(LOCAL, rel)
        if not os.path.exists(p):
            raise SystemExit(f"{p}: missing. Fetch the data once with: "
                             f"python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026")
        h = sha(p)
        if h != SHA256[rel]:
            raise SystemExit(f"{rel}: sha256 {h} differs from r19a_inputs.py")
        files.append({"file": "extracted/" + rel, "bytes": os.path.getsize(p), "sha256": h})
    return {
        "schema_version": "1.0",
        "source_id": "andreassen2026data",
        "title": "Rapid Personalized Computational Modeling of the Wrist - Data",
        "authors": "Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD",
        "year": 2026,
        "publisher": "Zenodo",
        "record": "https://zenodo.org/records/18353473",
        "concept_doi": "10.5281/zenodo.18166548",
        "licence": "CC-BY-4.0 (README 'Licensing' section, sources/README.txt; Zenodo metadata cc-by-4.0)",
        "licence_text": "sources/cc-by-4.0-legalcode.txt",
        "attribution": ("Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD. Rapid Personalized "
                        "Computational Modeling of the Wrist - Data. Zenodo, 2026, DOI 10.5281/zenodo.18166549 "
                        "(record 18353473). Licensed under CC BY 4.0. Unmodified subset."),
        "also_cite": ("Andreassen TE et al. Rapid Development of Efficient Participant-Specific Computational "
                      "Models of the Wrist. arXiv 2505.19282 (2025); published as Med Eng Phys 147 (2026), "
                      "registry id andreassen2026"),
        "archive": {"file": "Data.zip", "bytes": 37753485,
                    "sha256": "12fdde0c87ffad05193695a2c93ca15115ce5dd9377a18ae68a49d1522e56dbd"},
        "readme": {"file": "sources/README.txt", "bytes": 8230,
                   "sha256": "239111f705337e3eb5145837467a4567729215705beebd1a876251fc24a24e95"},
        "files_are_unmodified": True,
        "location": ("Not in the repository. The files are read from local/research-data/andreassen2026/extracted/ "
                     "(paths below are relative to local/research-data/andreassen2026/), which "
                     "tools/research/r19a/r19a_fetch.py fills and checks."),
        "known_data_issue": ("Participant 3's files named Trapezium and Trapezoid carry each other's names "
                             "(report r19a-carpal-kinematics.md section 2.3); the files are kept as published and "
                             "tools/research/r19a/r19a_lib.py reads them under the corrected names."),
        "frames": ("Transforms map each bone's static-CT mesh into the radius coordinate system (radius matrix the "
                   "identity): +x ulnar, +y volar, +z distal; millimetres."),
        "participants": {
            "1": {"sex": "F", "age_y": 39, "side": "right", "motion": "radial-ulnar deviation"},
            "2": {"sex": "M", "age_y": 38, "side": "right", "motion": "grip"},
            "3": {"sex": "F", "age_y": 29, "side": "right", "motion": "flexion-extension"},
        },
        "not_included": ("Raw ASCII meshes, videos and MATLAB files (in the archive; "
                         "fetch with tools/research/r19a/r19a_fetch.py). The sister model and code records "
                         "(Zenodo 18354296, 18166629) are CC BY-NC 4.0 and are not used."),
        "generated_by": "tools/research/carpus1/andreassen_manifest.py",
        "files": files,
    }


def main():
    text = json.dumps(build(), indent=1) + "\n"
    path = os.path.join(DATA, "manifest.json")
    if "--write" in sys.argv:
        with open(path, "w") as fh:
            fh.write(text)
        print(f"wrote {path}")
        return
    with open(path) as fh:
        if fh.read() != text:
            raise SystemExit("manifest.json differs from the local files; rerun with --write")
    n = len(build()["files"])
    print(f"{n} of {n} files match the manifest and r19a_inputs.py")


if __name__ == "__main__":
    main()
