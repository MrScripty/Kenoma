# Research round R18c: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18c-shoulder-joints.md` marks
"computed here" comes from one of the scripts below. Each prints its computed values beside the
values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything
differs. They use `arith.py`, `atlas_obj.py` and `r14m_lib.py` from `tools/research/r14/`, shared
rather than copied. The conventions are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18c/r18c_atlas_shoulder.py   # about 4 s
    python3 -I tools/research/r18c/r18c_arithmetic.py       # well under 1 s

**Inputs.**

- `r18c_atlas_shoulder.py`: committed BodyParts3D release 4.0 meshes (CC BY 4.0): `FJ3384` (right
  scapula), `FJ3368` (right humerus), `FJ3362` (right clavicle) and right ribs 2 to 8 (`FJ3336`,
  `FJ3338`, `FJ3340`, `FJ3342`, `FJ3344`, `FJ3346`, `FJ3347`), and for the atlas's own ISB thorax
  frame the manubrium `FJ3290`, xiphoid `FJ3153`, C7 `FJ3172` and T8 `FJ3174`. Their sha256 is checked against
  `models/atlas/bodyparts3d/manifest.json` by `atlas_obj.py`. It also reads the humeral head centre and
  radius from `models/atlas/bodyparts3d/landmarks.json` (builder output; if the builder's head fit
  changes, the glenoid numbers move with it).
- `r18c_arithmetic.py`: no data files. Every input is a number printed in a paper, written in the
  script beside its source id and read depth. Only numbers are taken from closed texts.

**Expected output.**

- `r18c_atlas_shoulder.py`: `40 of 40 values match the report`.
- `r18c_arithmetic.py`: `36 of 36 values match the report`.

**Choices the scripts make** (also stated in the report): the glenoid is the connected patch of
scapula vertices facing the head centre (normal within 40 degrees) and less than 5 mm outside the
head sphere, with a sensitivity sweep over 4 to 6 mm and 40 to 55 degrees; the ISB landmarks AI, TS
and AA are picked by simple extreme-point rules; angles are given both with the thorax taken as upright
(the atlas axes, the model's convention) and in the atlas's own ISB thorax frame built by the builder's
rule (`crates/arm_builder/src/borrowed.rs`), which leans 7.3 degrees back. No cartilage is drawn in the atlas, so
every distance is bone to bone.
