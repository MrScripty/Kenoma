# Research round R15: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r15-radial-head-dish.md` marks "computed
here" comes from one of the two scripts below. Each prints the computed value beside the value the
report printed, one line per value (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs (the `arith.py` helper of `tools/research/r14/`, shared, not copied). Conventions as
`tools/research/r14/README.md`.

**How to run.** From the repository root, system Python, standard library only:

    python3 -I tools/research/r15/r15_dish_axis.py      # about 1 s
    python3 -I tools/research/r15/r15_incongruity.py    # about 2 s

Both import `arith.py`, `atlas_obj.py` and `r14m_lib.py` from `tools/research/r14/`.

## `r15_dish_axis.py` (report section 2)

Where the seated radial head's dish must face, the atlas radius's own neck and shaft axes, the
sensitivity of the bearing point to the dish's tilt and to forearm rotation, and candidate tilts built
from published angles.

Inputs (committed):

| File | sha256 |
|---|---|
| `models/arm/elbow-seated.json` (builder output) | `3f7c12849b726f82266a0d7789e50a8a6d1596a51c513ee99c49af6b04e819b3` |
| `models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3349.obj` (radius; CC BY 4.0) | `0f824e639b13ea02959734a0d9bd8d7ca67d0b51f531a138d769e1d3b22e0c98` (checked against the manifest) |

`elbow-seated.json` is a builder output: if the builder is rerun the script prints a note, and the
numbers move with it. Published angles used as inputs are written in the script with their source ids.

Expected: `23 of 23 values match the report`. Key lines: capitellum centre 3.26 mm off the forearm axis
(2.09 mm posterior, 2.50 mm lateral); dish axis 16.0 deg (10.4 posterior, 12.4 lateral); atlas neck
axis 8.3 deg from the forearm axis; neck-shaft angle 15.7 deg; dish to neck 15.2 deg; a 2 deg tilt
error moves the bearing point to 40.7 deg (rim at 39.7); a 10 deg forearm turn to 49.4 deg; best
published composite 3.9 deg from the fitted axis; rim-line tilts 6.6 deg (`luenam2021`) and 4.2 deg
(`kadel2020`); combined head inclination 9.8 deg (`swieszkowski2001`); a 12.3 mm dish 2.03 mm deep has
a 6.77 mm rim radius and a 33.4 deg half-angle (the seated dish is 2.84 mm deep).

## `r15_incongruity.py` (report section 4)

A sagittal-arc notch with Eckstein's measured joint-space map (`eckstein1993`, `eckstein1994`, read in
full from the LMU open-access copies: https://epub.ub.uni-muenchen.de/7856/ and
https://epub.ub.uni-muenchen.de/7939/; PDFs not kept in the repository; sha256 of the copies read
`33723c7deca9a138a90e6b186b448d96a0cb09b155affe184b1715ce2045165f` and
`b4e6e1730f22e1e13eae13a87da24c2e8ff895bf831d20d7fe3f11fa7d7c0be2`) on the model's elastic
foundation (12.86 MPa over 1.87 mm). No data files: the papers' printed numbers are in the docstring.
The gap shape is ours (constructed), its magnitudes measured.

Expected: `6 of 6 values match the report`. Key lines: contact 13.7 % at 10 N, 193 mm^2 at 80 N,
65.3 % at 1280 N; the depth's centre first touches at about 1070 N; peak pressure at 640 N 3.86 MPa
incongruent against 1.80 MPa for the same notch made congruent.
