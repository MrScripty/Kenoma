# Research round R13: reproducible arithmetic

Every "computed here" result in the R13 reports, as a script that recomputes it and prints it next
to the value the report printed:

- `docs/plans/accurate-arm-baseline/reports/r13a-distal-attachments.md`
- `docs/plans/accurate-arm-baseline/reports/r13b-tissue-damping-energy.md`
- `docs/plans/accurate-arm-baseline/reports/r13c-tissue-interfaces.md`

**Where these scripts come from.** No R13 scratch script survived. The archive
`local/scratch-archive-2026-11-17/` (all folders) holds R14 and older rounds' scratch only. So each
script here is our reconstruction from the formulas and inputs the report states. Where the report
gives a number without its method, the docstring says which method we assumed.

Run from the repository root with the system Python, standard library only:

```sh
python3 -I tools/research/r13/r13a_arithmetic.py
python3 -I tools/research/r13/r13b_damping.py
python3 -I tools/research/r13/r13c_sliding.py
```

Each prints one line per value: `ok` or `MISMATCH`, the computed value and the report's value. A
value matches when it agrees to the precision the report printed: half a unit of the last digit,
unless the line sets a wider tolerance for a printed "about". Each script ends with a count. It
exits with status 1 if anything differs. `arith.py` is the shared helper, a copy of
`tools/research/r14/arith.py`.

## Inputs

| Input | Used by | sha256 |
|---|---|---|
| `reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv` (fascicle lengths, average moment arms, biceps PCSA) | r13a, r13c | `537173149d26a5e5e21dbc7432fb732d67afb26cbbf664634a4028cb95214ec9` |

The other inputs are printed measurements that the reports quote, written into the scripts and
named by source id. No data are downloaded.

## Scripts

### `r13a_arithmetic.py`

It recomputes four things:
- the projections of a pennate fibre (summary 4 and section 3);
- Murray's fascicle lengths renormalised from 2.8 to 2.7 µm (section 2.1);
- the articularis cubiti's change in length (section 3).

**Expected output:** 10 of 11 match, and the exit status is 1.

### `r13b_damping.py`

It recomputes:
- the damping conversions of section 2.2, applied to the measurements in table 2.1 and in sections 3.1 (a)–(d): Mooney, Klatt, Behling, Debernard, Mutungi, Kawai, Ker, Grega, Untaroiu, Van Loocke, Nudel and Geerligs;
- numerical against physical log decrement (sections 2 and 6.2);
- the identity σ_v : d = 2φ of section 4.1, checked numerically;
- the stage 1 Voigt η and the stage 2 Prony series (section 5);
- √1000 (section 6.2).

**Expected output:** 68 of 69 match, and the exit status is 1.

**Reconstruction choices:**
- For Van Loocke's five Prony terms, which sum to 0.5, we assumed 0.1 each. That gives the printed tan δ of 0.002. If all 0.5 sat on the 0.6 s term, it would be 0.0099.
- The four-term series is evaluated as printed. The fit that produced it was not recorded. Because its g and τ are rounded, the values at three decimals are checked to ±0.001.

### `r13c_sliding.py`

It recomputes:
- the excursion table and the slips between neighbouring muscles, from `murray2000`'s average moment arms (section 2.4, summary 2);
- G = E/3 (section 2.1);
- the hyaluronan viscosity, by Cowman's relations with water at 37 °C = 0.692 mPa·s, then the Couette shear and the force it passes (section 2.2, summary 3);
- the interface stiffness k_t, the strength τ_max and the check (section 4.4, summary 4).

The excursions use the report's rounded angles, 1.745 and 1.571 rad.

**Expected output:** 42 of 46 match, and the exit status is 1.

## Mismatches found (the reports were not changed)

| Report, place | Printed | Recomputed | Effect |
|---|---|---|---|
| R13a §2.1, triceps lateral head at 2.7 µm | 9.6 cm | **9.0 cm** (9.3 × 2.7/2.8). The report used the inverse ratio; the brachialis row beside it used 2.7/2.8 | none on the conclusion: Holzbaur's 11.4 cm still matches neither |
| R13c summary 4, linear spring over 28 mm at k_t 10⁶–10⁷ Pa/m | 26–260 kPa | **28–280 kPa** | none on the conclusion |
| R13c §2.2, viscosity ratio at 35 µg/ml | 1.07 | 1.0647 (1.06) | rounding; 0.74 mPa·s unchanged |
| R13c §2.2, η_sp at 0.35 mg/ml and 6 MDa | 6.3 (sum of rounded terms) | 6.24 | rounding; 5 mPa·s unchanged |
| R13b summary 1, amplitude kept at ζ = 0.15 | 0.38 | 0.3855 (0.39) | rounding |
