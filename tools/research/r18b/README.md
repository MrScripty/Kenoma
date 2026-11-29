# Research round R18b: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18b-vessels.md` marks "computed here" comes
from one of the scripts below. Each prints its computed values beside the values the report printed
(`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs. They use `arith.py`
from `tools/research/r14/`, which is shared rather than copied. The conventions are those of
`tools/research/r14/README.md`.

**How to run.** Run from the repository root with the system Python and the standard library only:

    python3 -I tools/research/r18b/r18b_bp3d_vessel_fetch.py local/research-data/bp3d-vessels   # once; network
    python3 -I tools/research/r18b/r18b_bp3d_vessels.py      # about 1 s
    python3 -I tools/research/r18b/r18b_arithmetic.py        # well under 1 s

## Inputs

**`r18b_bp3d_vessel_fetch.py`** downloads the BodyParts3D release-4.0 members `FJ2240.obj` to
`FJ2399.obj`. This is 137 files and 17.18 MB, read by HTTP range requests from
`https://dbarchive.biosciencedbc.jp/data/bodyparts3d/20130619/isa_BP3D_4.0_obj_99.zip`.

- **Licence.** CC BY 4.0: "BodyParts3D, © The Database Center for Life Science licensed under CC
  Attribution 4.0 International". The evidence is in `models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`.
  The files' own header lines still say CC BY-SA 2.1 Japan. That is the same mismatch the committed meshes
  have, and that record resolves it.
- **Checks before reading.** Before reading any member, the script checks the archive against
  `models/atlas/bodyparts3d/manifest.json`:
  - the byte length, 142,903,898;
  - the central-directory sha256, `edde15c7…cd96b`.
- **Checks per member.** `zipfile` checks each member's CRC-32.
- **Where the files go.** They are written to a new, empty, git-ignored directory. They are not committed.
  They are untrusted data, parsed only as text.
- **Listing hash.** The sorted listing of `sha256  name` lines hashes to
  `b35afe8dc53e21b7b563e8ec9398633705ec7f9d358e2ac9ec35435e852c3664`.
  - The fetch script prints this as `manifest`.
  - `r18b_bp3d_vessels.py` refuses to run on any other set of bytes.

**`r18b_bp3d_vessels.py`** reads two inputs:

- those files, by default from `local/research-data/bp3d-vessels/`;
- the committed `models/atlas/bodyparts3d/landmarks.json`, for the epicondyles, the trochlea and
  capitellum centres, the radial head centre and the styloids.

**`r18b_arithmetic.py`** reads no data files.

- Every input is a number printed in a paper, written in the script next to its source id and read depth.
  Only numbers are taken from closed sources.
- Two committed model numbers are used:
  - the labelled volume's tissue volumes (`models/arm/volume/volume-report.md`: the deep-fascia envelope
    2194.8 cm³, deep fascia 150.53, subcutaneous fat 845.79, skin 251.74);
  - the atlas vessel volumes and the elbow chord printed by `r18b_bp3d_vessels.py`.

## Expected output

- `r18b_bp3d_vessels.py`: `55 of 55 values match the report`.
- `r18b_arithmetic.py`: `68 of 68 values match the report`.

## Key lines

**`r18b_bp3d_vessels.py`**

- **The census.**
  - 83 right-side vessel files lie in FJ2262–FJ2373.
  - 64 belong to the arm. The other 19 are trunk or shoulder-girdle branches: cervical, scapular,
    thoraco-acromial and thoracodorsal.
  - Of the 64: 39 arteries (21.6 cm³) and 25 veins (32.4 cm³).
  - Only 14 of the 64 are closed 2-manifolds. The brachial, radial and ulnar arteries, the axillary
    artery and the median cubital vein are among them.
- **Equivalent tube diameter and length**, from d = 4V/A and L = A²/(4πV):

  | Vessel | d (mm) | L (mm) |
  |---|---|---|
  | Brachial artery | 5.6 | 262 |
  | Radial artery | 3.1 | 261 |
  | Ulnar artery | 3.1 | 242 |
  | Basilic vein | 4.5 | 449 |
  | Cephalic vein | 4.1 | 618 |

- **Brachial bifurcation.** It lies 31.3 mm below the epicondyle midpoint and 8.8 mm below the radial
  head centre.
- **Chords across the elbow.** Measured from 50 mm above to 50 mm below the elbow axis, by rotating the
  distal point about the trochlea–capitellum axis:
  - brachial to ulnar: 102.0 mm at 0°, 56.6 mm at 90°, 11.9 mm at 145° (−88 %);
  - cephalic: −71 %;
  - basilic: −55 %.
  - At full extension, dL/dθ is −11.1 mm/rad for brachial to ulnar and −19.7 mm/rad for brachial to
    radial.

**`r18b_arithmetic.py`**

- **Hydrostatic gradient.** 0.77 mmHg per cm.
- **Hoop stress at 120/80 mmHg.** Brachial 62 kPa; radial 65 kPa.
- **Bend loads on the brachial artery.** 0.22 N on a 90° bend and 0.30 N on a 145° bend.
- **Blood in the arm.** 213–294 ml, or 224–309 g. Raising the arm shifts 101–139 g of it, which is 2.9–4.0 %
  of the arm's mass.
- **Grip hyperaemia.** It adds 34 g to the forearm, which is 1.4 % of the elbow's gravity torque.
- **GOH check.** The femoral-artery GOH set (`jadidi2021`, 25-year-old woman) gives a distensibility of
  35 ×10⁻³/kPa at mean pressure.
  - The distal brachial (about 15 ×10⁻³/kPa) needs k₂ ≈ 17.7.
  - The radial (4.2 ×10⁻³/kPa) needs k₂ ≈ 340. No passive fit reaches that, so tone and tethering have to
    supply the difference.
