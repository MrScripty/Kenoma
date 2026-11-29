# Research round R18e: reproducible "computed here" results (the hand)

Every number that `docs/plans/accurate-arm-baseline/reports/r18e-hand.md` marks "computed here" or
**derived** comes from one of the two scripts below. Each prints its computed values beside the
values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. Both use `arith.py` (and the first also `atlas_obj.py`) from `tools/research/r14/`,
shared rather than copied. The conventions are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18e/r18e_atlas_hand.py   # about 0.1 s
    python3 -I tools/research/r18e/r18e_arithmetic.py   # well under 1 s

**Inputs.**

- `r18e_atlas_hand.py`: the committed BodyParts3D release 4.0 meshes (CC BY 4.0) of the twelve
  intrinsic hand muscle surfaces (FJ1466, FJ1469, FJ1470, FJ1481, FJ1482, FJ1483, FJ1501, FJ1509,
  FJ1510, FJ1511, FJ1514, FJ1515) and the 27 hand bones (carpals FJ3361, FJ3367, FJ3374, FJ3382,
  FJ3383, FJ3388, FJ3389, FJ3390; metacarpals FJ3350-FJ3358; phalanges FJ3193-FJ3198, FJ3292,
  FJ3303-FJ3306, FJ3322-FJ3327). `atlas_obj.py` checks each file's sha256 against
  `models/atlas/bodyparts3d/manifest.json` before reading it. Cadaver masses and volumes it compares
  with are numbers printed in papers, written in the script beside their source id.
- `r18e_arithmetic.py`: no data files. Every input is a number printed in a paper, written in the
  script next to its source id and read depth. From closed texts and from NIH author manuscripts
  without a reuse licence (`wang2014-lumbrical`, `lee2008-extensor`, `qian2014`) only numbers are
  taken. Holzbaur 2005 values are those committed in
  `reference/measurements/b_holzbaur2005_table1_muscle_parameters.csv`.

Nothing is downloaded by either script.

**Expected output.**

- `r18e_atlas_hand.py`: `81 of 81 values match the report`.
- `r18e_arithmetic.py`: `59 of 59 values match the report`.

**Key lines.**

- The atlas's intrinsic muscle surfaces enclose 20.5 cm³ in all. Against cadaver masses the
  dorsal interossei are 0.37-0.38 of the measured mass, the palmar interossei 0.22, opponens and
  abductor digiti minimi 0.45-0.52, adductor pollicis 0.69; only the lumbricals (1.57) and flexor
  pollicis brevis (1.27) are larger. The header volumes in the files agree with the enclosed
  volumes within 1 %.
- Mirakhorlo 2016's intrinsic PCSA values follow from its own formula to within 0.6 mm².
- Jacobson 1992's PCSA (through Wang 2014) is 7-27 % above mass / (density x fibre length), so its
  fibre lengths were normalised to an optimal sarcomere length before PCSA was computed.
- Kerkhof's printed percentage differences between MRI and submersion volumes do not follow from
  the printed volumes (ADP 8.0 % against 13 % printed; FPB+APB -7.3 % against +10 %).
- Derived (judgement): holding 2-10 kg asks 29-382 N of the extrinsic finger flexors and gives
  them a wrist flexion moment of 0.41-5.35 N m, for tension-to-load ratios of 1.5-3.9.
