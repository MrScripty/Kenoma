# Research round R16: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r16-pb-footprints-annular.md` marks
"computed here" comes from `r16_arithmetic.py`. It prints each computed value beside the value the
report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs. It
uses the `arith.py` helper of `tools/research/r14/` (shared, not copied). Conventions as
`tools/research/r14/README.md`.

**How to run.** From the repository root, system Python, standard library only:

    python3 -I tools/research/r16/r16_arithmetic.py    # well under 1 s

**Inputs.** No data files. Every input is a number printed in a paper, written in the script next to
its source id and read depth; the report's Sources table gives the URLs and licences. Only numbers are
taken from the CC BY-NC-ND and closed sources (`camp2018`, `solitro2021`, `roth2021`,
`saengsirinavin2022b`, `anand2015`, `callaway1997`, `vannitamby2025`). The full texts read were kept in
the session scratchpad, never in the repository.

**Expected output:** `50 of 50 values match the report`. Key lines:

- cam bound: a fibre's length change over a 60 deg arc is at most the smaller distance of its two ends
  from the flexion axis, so `morrey1985`'s +9 mm over 60-120 deg needs both ends at least 9.0 mm from
  the axis (15.5 mm if 8 mm of it falls in 90-120 deg); the model's 4.1 mm apex allows at most 4.1 mm;
- `camp2018`'s four mean lengths fitted by a chord (residual 0.15 mm): shortest at 51 deg, 17.4 mm at
  120 deg, 18.5 mm at 140 deg, +2.3 mm from 60 to 120 deg;
- `saengsirinavin2022b`: posterior-bundle origin 2.32 mm posterior, 1.61 mm inferior and 3.35 mm deeper
  than the anterior-bundle origin (2.8 mm in the sagittal plane);
- valgus secants like for like: `roth2021` 0.38 and 0.66 N m/deg after release (1.25, 1.42 intact);
  `solitro2021` at most 0.41 N m/deg at 2 N m after the AOL cut; `anand2015` 0.76; `callaway1997`
  about 0.29;
- proximal radioulnar joint secants: 25-57 N/mm (`biewener2019`), 19-47 (`hayami2017`), 34-52
  (`edwards2018`), 49/39/25 N/mm at 1/2/3 kg (`mingo2025`);
- the ring: 51.6 mm long; modulus 34-77 MPa if it alone gave the joint's 25-57 N/mm; an oval head
  (23.95 x 21.86 mm) turned through 157 deg moves its centre 1.05 mm and changes a centred ring's path
  by 1.03 mm (2.0 %).
