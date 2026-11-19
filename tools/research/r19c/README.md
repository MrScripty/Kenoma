# Research round R19c: reproducible "computed here" results (activation during strength tests)

Every number that `docs/plans/accurate-arm-baseline/reports/r19c-strength-test-activation.md` marks
"computed here" or **derived** comes from `r19c_activation.py`. It prints each computed value beside
the value the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. It uses `arith.py` from `tools/research/r14/`, shared rather than copied, and
follows the conventions of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r19c/r19c_activation.py   # well under 1 s

**Inputs.** No data files and nothing downloaded. Every input is a number written in the script
beside its source:

- the model's ulnar-deviation moments by muscle at the neutral wrist, from
  `reports/line-model-round2-wrist.md` section 1 (sha256 of the report read:
  `1dbaf77a86285fcac8f99b06fb5c14e3a30b2c9b07274c4c490ffbb13b106b19`). That round computed them
  with a scratch diagnostic that was not committed, so they are inputs here, not recomputed;
- the model's elbow moments scaled to `freylaw2012`'s men, from `models/arm/build-report.md`
  (sha256 `649163690ef7c4034dbaa41b890fee9d9653592bd8a3124ae9cd4a85814ea553`);
- printed numbers from `delp1996`, `seo2008`, `freylaw2012`, `arney2025`, `kohn2018` (full reads)
  and `bazzucchi2006` (abstract; a lead only), and values read off a box plot of `rezende2023`
  (bioRxiv, CC BY-ND 4.0; about +/- 3 % of MVC). From closed texts and author manuscripts without a
  reuse licence (`delp1996`, `seo2008`) only numbers are taken.

**Expected output.** `27 of 27 values match the report`.

**Key lines.**

- Ulnar deviation at the neutral wrist: 16.81 N·m as the strength rule stands (+3.5 SD from
  `delp1996`'s neutral mean 9.1, using the peak's SD 2.2); 12.22 N·m with the finger muscles at rest
  (+1.4 SD); 13.35 N·m with the proposed central activations (finger flexors 0.30, extensors 0.15;
  +1.9 SD); 14.73 N·m at the high end (0.65, 0.36; +2.6 SD).
- `seo2008`: wrist flexion strength 1.34 times as great with maximal grip as with minimal grip;
  extension 0.91 times.
- Elbow, illustrative: with voluntary activation 0.96 and triceps at 0.10 during flexion, the model's
  flexion at 15 degrees falls from 1.99 to 2.35 SD below `freylaw2012`'s men, and at 90 degrees from
  +0.63 to +0.07 SD. A specific tension refitted under such a rule rises by about 1.11.

**What a later round should compute with the model itself.** The proposed rule needs the model's
moment by muscle in each study's posture (a diagnostic like line-model round 2's, committed this
time). The wrist flexion, extension and radial deviation figures, and every antagonist moment, are
not computed here because the per-muscle moments are not in any committed report.
