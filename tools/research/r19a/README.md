# Research round R19a: carpal kinematics, reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r19a-carpal-kinematics.md` marks "computed
here" comes from one of the scripts below. Each prints its computed values beside the values the report
printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs. Conventions as
`tools/research/r14/README.md`; `arith.py` and `atlas_obj.py` come from `tools/research/r14/`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026              # once; ~38 MB
    python3 -I tools/research/r19a/r19a_carpal_kinematics.py local/research-data/andreassen2026  # ~2 s
    python3 -I tools/research/r19a/r19a_atlas_carpus.py local/research-data/andreassen2026       # ~4 min
    python3 -I tools/research/r19a/r19a_arithmetic.py                                            # <1 s

**Local copy (since 2026-11-28).** From carpus round 1 (2026-11-18) to 2026-11-28 the subset the scripts read
was committed under `models/ct/andreassen2026/original/`. Under the owner's rule that third-party data the
model's code does not read stay out of the repository, only its licence, attribution and manifest remain there.
Run any analysis script with no data directory and it reads `local/research-data/andreassen2026/` (found from
a worktree too, or `$KENOMA_LOCAL`; same sha256 checks), and stops with the fetch command if the files are
missing; a directory given on the command line still wins.

## Data

Open data set, not committed (download to the git-ignored `local/research-data/andreassen2026/`):

- Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD (2026). *Rapid Personalized
  Computational Modeling of the Wrist - Data*. Zenodo record 18353473 (concept DOI 10.5281/zenodo.18166548).
  Licence **CC BY 4.0**: read on 2026-11-18 in the record's metadata and in the "Licensing" section of its
  README.txt ("This work is provided under a Creative Commons Attribution 4.0 International"). Registry id
  `andreassen2026data`.
- `README.txt` 8,230 bytes, sha256 `239111f705337e3eb5145837467a4567729215705beebd1a876251fc24a24e95`
  (md5 `72482288a1f50010edb68402547226a4`).
- `Data.zip` 37,753,485 bytes, sha256 `12fdde0c87ffad05193695a2c93ca15115ce5dd9377a18ae68a49d1522e56dbd`
  (md5 `e18295462f00b1331d7ac9fe38da978a`).
- `r19a_fetch.py` downloads both, checks them, and extracts only the 41 kinematics CSVs and the 87 smoothed
  binary STL meshes (refusing absolute or `..` member names). Nothing in the archive is run. It prints one
  sha256 per extracted file; they are recorded in `r19a_inputs.py`, and both analysis scripts check every file
  against it before reading. Manifest hash over the sorted list:
  `41e9800041c174e9180eddd3c9dd9dab182e576cbe19e54d28e17ce7d5789b25`.
- The sister records with the finite-element models (Zenodo 18354296) and the code (18166629) are
  **CC BY-NC 4.0** and were not downloaded.

Committed inputs: the BodyParts3D 4.0 meshes (CC BY 4.0), checked by `atlas_obj.py` against
`models/atlas/bodyparts3d/manifest.json`.

**One correction to the data.** Participant 3's files named "Trapezium" and "Trapezoid" carry each other's
names (positions and volumes, report section 2.3). `r19a_lib.FILE_NAME` reads them under the corrected names,
for both the meshes and the transforms.

## Scripts

| Script | Report numbers |
|---|---|
| `r19a_fetch.py` | the data, section 1 and this README |
| `r19a_lib.py`, `r19a_inputs.py` | shared reader (sha256 checks), rotations, helical axes, fits, mesh measures |
| `r19a_carpal_kinematics.py` (frozen values in `r19a_expected_kinematics.py`) | sections 2–4: frames, data quality, wrist ranges, coupling fits, row shares, within-row motion, helical axes, wrist-centre scatter, translations, proximity patches, grip prediction |
| `r19a_atlas_carpus.py` (frozen values in `r19a_expected_atlas.py`) | section 5: sizes, shape residuals, radius-based frame transfer, the atlas carpus' posture, joint gaps |
| `r19a_arithmetic.py` | section 4.1 literature composites |

The two analysis scripts were run once with `--emit`, which writes the `r19a_expected_*.py` tables from the
computed values at the precision the report prints; every later run compares against those tables.

**Expected output.**

- `r19a_carpal_kinematics.py`: `322 of 322 values match the report`.
- `r19a_atlas_carpus.py`: `452 of 452 values match the report`.
- `r19a_arithmetic.py`: `42 of 42 values match the report`.

**Limits.** The meshes are the authors' smoothed (remeshed) versions; volumes and gaps differ from the raw
ASCII meshes by small amounts not quantified here. Proximity patches are bone-to-bone (the data have no
cartilage). Registrations are iterative (trimmed ICP) and deterministic for these inputs.
