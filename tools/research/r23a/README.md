# Research round R23a: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r23a-nerve-tethering.md` marks
"computed here" comes from one of the scripts below. Each prints its computed values beside the
values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. They use `arith.py` from `tools/research/r14/`, shared rather than copied.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r23a/r23a_arithmetic.py     # under a second
    python3 -I tools/research/r23a/r23a_nerve_bed.py      # about a minute

| File | What it does |
|---|---|
| `nerve_bed.py` | The model of section 3: a nerve line in one dimension along its bed, with R18a's composite law, ties at its root and fingertip, the bed lengthening over the span either side of each held cylinder (radius x turn, as round 1), and an elastic-plastic bed shear (limit f per unit length, slip delta to the limit), solved incrementally along the path. f = 0 reproduces round 1. |
| `r23a_nerve_bed.py` | Section 3: round 1 reproduced; the living and cadaver bed conditions against the failing and passing targets; the fitted windows; sensitivity to delta, to where the bed acts and to the ulnar nerve's distance from the axis. |
| `r23a_arithmetic.py` | Sections 1, 4, 5: bed resistances per unit length from `smit2004`, `kleinrensink1995` and the SSCT of R18g; Theeuwes' per-arm table re-computed; the radial division's series on one axis and pooled; pressure units. |

**Inputs.** Committed files only, each sha256-checked by the script that reads it:
`models/arm/nerves/nerves.json`, `models/arm/arm.json`, `models/atlas/bodyparts3d/landmarks.json`.
Paper values are typed into the scripts with their source id and read depth; only numbers are
taken from closed or non-commercial texts. No data set is downloaded.
