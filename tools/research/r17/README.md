# Research round R17: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r17-radial-head-valgus.md` marks
"computed here" comes from one of the two scripts below. Each prints its computed values beside the
values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything
differs. Both use `arith.py` (and the first also `atlas_obj.py`) from `tools/research/r14/`, shared
rather than copied. The conventions are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r17/r17_arithmetic.py              # well under 1 s
    python3 -I tools/research/r17/r17_atlas_head_orientation.py  # about 1 s

**Inputs.**

- `r17_arithmetic.py`: no data files. Every input is a number printed in a paper, written in the
  script next to its source id and read depth. Only numbers are taken from closed and NC-ND texts
  (`deschrijver2019`, `katchky2013`, `solitro2021`, `eckstein1994` and the abstracts).
- `r17_atlas_head_orientation.py`: committed BodyParts3D release 4.0 meshes (CC BY 4.0) `FJ3349.obj`
  (radius) and `FJ3391.obj` (ulna). Their sha256 is checked against
  `models/atlas/bodyparts3d/manifest.json` by `atlas_obj.py`. It also reads
  `models/atlas/bodyparts3d/landmarks.json`.

**Expected output.**

- `r17_arithmetic.py`: `46 of 46 values match the report`.
- `r17_atlas_head_orientation.py`: `6 of 6 values match the report`.

The second script also prints two results that failed, without values for them to match:

- The atlas radius has 388 vertices, so no oval can be read from its head.
- The atlas's bicipital tuberosity cannot be located: its direction jumps by more than 200° as the
  search window moves.

**Key lines.**

- **The oval's orientation.**
  - `deschrijver2019`: 28.18 + 5.28 = 33.46°, so the long axis points at the ulna's radial notch at
    about 33° of pronation.
  - The long axis's angle from the radial styloid about the forearm axis, pooled with
    `katchky2013`: 83.8° (standard error 2.4°).
- **The oval's support towards the notch** (semi-axes 11.975 and 10.93 mm).
  - Long axis at the notch in neutral (the constructed value): 10.98 / 11.975 / 10.99 mm in
    supination / neutral / pronation.
  - Long axis at the notch at +33.5°: 11.07 / 11.67 / 11.51 mm.
- **The atlas.**
  - The styloid rule puts the long axis at the notch at a forearm rotation of −8.5° (−3.3° with
    Deschrijver's mean offset).
  - The atlas's notch lies −8.5° from the neutral plane's normal, against Deschrijver's +28.18 ±
    7.11°.
  - The notch direction moves by 161–187° (±13°) with the choice of window.
- **The play.**
  - `mingo2025`: the joint softens with load, at 49, 33 and 14 N/mm per added kilogram.
  - A head centre 1.00 mm off the rotation axis gives `baeyens2006`'s 1.96 mm of travel with no
    stretch of the ring.
  - At the model's 25.8 N/mm, stretching the ring by that much would take 51 N.
- **Valgus at 90°, anterior bundle cut** (`solitro2021`).
  - The joint reaches 7.26° at 5 N·m (corners 4.89–10.13°).
  - 1.26 N·m/° needs a 52.2 N/mm posterior bundle on an effective moment arm of 37 mm.
  - Below its 158.9 N failure load, the bundle can carry 5 N·m alone only on an arm of at least
    31 mm.
- **Eckstein's denominator.**
  - `eckstein1994` Table I: 159 / 1090 mm² = 14.6 %.
  - The model's 736 mm² notch patch is 0.675 of that one notch (a length ratio of 0.82).
