"""Copy the Andreassen 2026 digit-bone meshes into the committed subset (hand stage H2; standard library only).

The digit bones (metacarpals Mc1-Mc5, proximal phalanges Fp1-Fp5, middle phalanges Sp2-Sp5, distal phalanges
Tp1-Tp5) of the three participants are taken, byte for byte, from the archive that
tools/research/r19a/r19a_fetch.py downloads, checks and extracts into the git-ignored
local/research-data/andreassen2026/extracted/. Each file's sha256 must equal the one r19a_inputs.py records
before it is copied; nothing inside the archive is run. The copies go beside the carpal meshes in
models/ct/andreassen2026/original/ (CC BY 4.0, attribution in LICENSE-AND-ATTRIBUTION.md there); afterwards
tools/research/carpus1/andreassen_manifest.py --write records them in manifest.json.

    python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026          # once
    python3 -I tools/research/hand2/copy_digit_meshes.py local/research-data/andreassen2026   # copy
    python3 -I tools/research/carpus1/andreassen_manifest.py --write

With --check the committed copies are compared with the extraction and the recorded sha256 (with no download,
with the recorded sha256 alone); it exits 1 on any difference and writes nothing.
"""
import hashlib
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
DEST = os.path.join(ROOT, "models", "ct", "andreassen2026", "original")
sys.path.insert(0, os.path.join(HERE, "..", "r19a"))
from r19a_inputs import SHA256  # noqa: E402

DIGITS = ["Mc1", "Mc2", "Mc3", "Mc4", "Mc5", "Fp1", "Fp2", "Fp3", "Fp4", "Fp5", "Sp2", "Sp3", "Sp4", "Sp5",
          "Tp1", "Tp2", "Tp3", "Tp4", "Tp5"]


def digit_files():
    """The archive paths of the 57 digit meshes (3 participants x 19 bones), sorted."""
    out = sorted(rel for rel in SHA256 if any(rel.endswith(f"_{b}_Ac_Smooth.stl") for b in DIGITS))
    if len(out) != 3 * len(DIGITS):
        raise SystemExit(f"r19a_inputs.py lists {len(out)} digit meshes, not {3 * len(DIGITS)}")
    return out


def sha(path):
    with open(path, "rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main(argv):
    check = "--check" in argv
    args = [a for a in argv if not a.startswith("--")]
    src_root = os.path.join(args[0] if args else os.path.join(ROOT, "local", "research-data", "andreassen2026"),
                            "extracted")
    bad = 0
    for rel in digit_files():
        src = os.path.join(src_root, rel)
        dst = os.path.join(DEST, rel)
        if not os.path.realpath(dst).startswith(os.path.realpath(DEST) + os.sep):
            raise SystemExit(f"{rel}: refusing a path outside {DEST}")
        if check and not os.path.exists(src):
            # no download: the committed copy against the recorded sha256 alone
            ok = os.path.exists(dst) and sha(dst) == SHA256[rel]
            bad += not ok
            print(f"{rel}: {'ok' if ok else 'DIFFERS OR MISSING'} (against r19a_inputs.py)")
            continue
        h = sha(src)
        if h != SHA256[rel]:
            raise SystemExit(f"{rel}: sha256 {h} of the extraction differs from r19a_inputs.py")
        if check:
            ok = os.path.exists(dst) and sha(dst) == h
            bad += not ok
            print(f"{rel}: {'ok' if ok else 'DIFFERS OR MISSING'}")
            continue
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.copyfile(src, dst)
        if sha(dst) != h:
            raise SystemExit(f"{rel}: the copy's sha256 differs")
        print(f"copied {rel}")
    n = len(digit_files())
    print(f"{n - bad} of {n} digit meshes {'match' if check else 'copied and checked'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
