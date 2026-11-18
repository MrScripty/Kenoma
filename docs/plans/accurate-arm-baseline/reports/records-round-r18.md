# Records round R18: the R14n licence clean-up, the Brown carpal licence, Pacek, and local-only hand models

2026-11-18, on `feature/accurate-arm-baseline` from f7f60017. The owner approved the four items on 2026-11-18. No model value, spec, register value or book chapter changed. Nothing was deleted from disk, and nothing was downloaded except one SimTK web page (its licence text).

## 1. The R14n licence clean-up

### 1.1 Staging trees untracked (R14n N604)

`reference/_staging/` and `models/_staging/` held 401 tracked files, although `.gitignore` already excluded both trees. They are listed in the appendix. By folder:

| Folder | Files | What |
|---|---|---|
| `models/_staging/atlas/` | 203 | BodyParts3D 4.0 surfaces (open), audit records, source pages, scripts |
| `reference/_staging/muscle-tendon/` | 60 | 59 duplicates of `reference/measurements/` tables, plus `sources.toml` |
| `reference/_staging/opensim/` | 117 | OpenSim oracle outputs, model files with their licence files, 14 licence-evidence texts |
| `reference/_staging/muscle-models/` | 9 | duplicates of `reference/muscle-models/` |
| `reference/_staging/joints/` | 7 | older joint tables, among them rows R11 moved local (camp2018) |
| `reference/_staging/arm-model/` | 5 | early arm-model tables |

- **The 14 licence-evidence texts** (SimTK licence pages, which the registry cites) moved with `git mv` to the committed `reference/opensim/licence-evidence/`. The two `licence` fields in `shoulder-girdle.toml` that point to them were updated.
- **The other 387 files** were taken out of the index with `git rm -r --cached` and stay on disk.
- **A full copy** of both trees, as they were in the main checkout, is in the git-ignored `local/staging-2026-11-18/` (`reference-_staging/`, `models-_staging/`), 53 MB. All 401 tracked files were checked byte for byte against it.
  - Merging this branch into a checkout removes the tracked staging files from that checkout's working tree, as git does with any file a commit deletes. To get them back in place, copy them from that folder, for example `cp -an local/staging-2026-11-18/reference-_staging/. reference/_staging/`.
  - The oracle profiles write into `reference/_staging/opensim/` and will regenerate what they need.
- The files remain in git history. History was not rewritten.

### 1.2 Unused transcribed rows moved local (R14n N5-N52)

`tools/data/r14n_withdraw.py` applies R14n's "move local" items. None of the 40 tables had changed since R14n's commit 5f0b1479, so its line numbers still held. Before writing anything, the script checks two things:

- every listed line still names its source;
- R14n's own classification, rerun on the committed tree at HEAD, still classes each row as "move local".

The rerun flagged 14 of the 882 rows. Text written after R14n now prints a number from each of these rows near the source id. Each row was read by hand:

| Rows | Finding | Outcome |
|---|---|---|
| vidt2012 Table 3 lines 11-13 (biceps, brachialis, brachioradialis volume: all, men, women) | printed in the volume table of `book/src/arm/shape-variation.md`, added after R14n | **kept**, marked "cited fact" |
| murray2000 Table 1 lines 2-3, Table 3 line 42; murray2002 Table 1 line 7; holzbaur2007vol Table 1 line 12; vidt2012 Table 1 lines 3, 11, 17, Table 3 line 16, Table 4 lines 6-7 | one shared two- or three-digit number. In each case the number in the text is a different quantity (a model moment arm in `spec.toml`, a standard deviation of another muscle, the number of men) | moved |

So **879 rows** from 40 sources moved, and 3 stay. The script also checked the tables' other readers:

- **Readers with row filters:**
  - ettema1998 rows: `atlas_forearm.rs` takes only forearm rotation at -30/0/30°.
  - freylaw2012 rows: `atlas_arm.rs`, `muscle_dynamics.rs`, `biomech_labs/tests/arm.rs`, and `triceps_variants.rs` (new since R14n) take only the isometric men's rows.
  - murray2000 Table 3: `muscle_anatomy.rs` takes one row.
  - gerling2013 rows: `atlas_forearm.rs` takes `h_multi_sarcomere…` by the ECRB quantity only.

  None of the moved rows pass these filters.
- **ciccotti2014 rows:** `ligament_solids.rs` reads `i_elbow_ligament_validation.csv` by a `key` column that these rows do not have.
- **Two R14 arithmetic scripts** read whole tables: `r14a_arithmetic.py` (ettema1998's triceps rows) and `r14a2_fibre_scaling.py` (Murray 2000's ten specimens). They now read the pre-cut table from `local/r14n-withdrawn-2026-11-18/` when it is present (`KENOMA_LOCAL` overrides the location). Without it, `r14a_arithmetic.py` stops with a message, and R14a2's section 2.1 no longer matches its report. With the local copy:
  - R14a2 matches 82 of 82 values;
  - R14a matches 51 of 52 values. The one mismatch, "low end of L", is in section 4 and does not read ettema1998.

What went where:

- **The rows:** in the git-ignored `reference/sources/extra-citations`, as 40 `<source>-tables` entries. Each entry keeps every withdrawn row's original line in `row`.
- **The tables as they were before the cut:** byte copies in the main checkout's `local/r14n-withdrawn-2026-11-18/`.
- **A backup of the local file before this round:** `local/r14n-withdrawn-2026-11-18/extra-citations.before`.
- **Tables left with a header only:** three tables keep only their header row. They stay as files because their subject records name them:
  - `f_hallock2020_brachioradialis_force_correlation.csv`;
  - `g_vidt2012_table1_older_adult_subjects.csv`;
  - `g_vidt2012_table4_volume_fraction_and_joint_moment.csv`.

  R14n expected a fourth, `g_vidt2012_table3`, which keeps 3 rows (above).

### 1.3 `licence_class` in the registry (R14n N605)

**Who classified the entries.** `tools/data/licence_class.py` gave all 1,893 registry entries a `licence_class`. It uses R14n's rule (section 1), with share-alike and non-commercial now separate classes. These entries were set by hand:

- the four licences R14n settled from publishers' deposits:
  - seth2019, gill2020, moromizato2016: open;
  - benoit2025: non-commercial;
- akhbari2019 (item 2);
- `simtk-hand-muscle`, whose "MIT Use Agreement" text was not read, so it is not counted as open;
- the 13 entries whose article and data differ. These also get `data_licence_class`.

**How many are in each class.** In the classification as applied:

| Class | Entries |
|---|---|
| closed | 626 |
| unknown | 770 |
| open | 318 |
| non-commercial | 175 |
| share-alike | 4 |

The hand corrections in item 2 then moved two entries, akhbari2019 and `simtk-hand-muscle`, from open to unknown, so the registry now has 316 open and 772 unknown. The row counts below were taken after that change.

**What `sources.py` now does.**
- It validates both fields.
- It uses `licence_class` to find share-alike and non-commercial rows.
- `check` adds a line that counts the rows of sources with no open licence: 2,387 rows from 578 sources, of which 2,062 are unclassified. It warns and does not fail.
- The new `sources.py licences` lists those rows by source and table.

**benoit2025.**
- Its licence is now recorded as CC BY-NC 4.0 (R14n N4).
- Its 5 rows are marked "cited fact" (N55), so the share-alike and non-commercial report has 0 unclassified rows.

**Other records.** `reference/sources/README.md` and issue I49 record the change. Still open under I49:

- marking the 1,329 non-transcribed rows (N106-N603);
- the haugstvedt2001 decision (N607);
- the ettema1998 derived ranges and the holzbaur2005 re-citation.

### 1.4 The seven DOI corrections (data-requests.md section 6)

| Where | Was | Now |
|---|---|---|
| R14k, Bogduk 1998 | 10.1016/S0268-0033(98)00097-3 | 10.1016/S0268-0033(98)00102-8 (as the registry) |
| R14h, Obropta & Newman 2015 | 10.1109/AERO.2015.7118920 | 10.1109/AERO.2015.7119176 |
| R14f, Stouthandel 2020 | 10.1007/s12565-020-00536-0 | 10.1007/s12565-020-00535-1 (as the registry) |
| R14d, Holzapfel & Gasser 2001 (two places) | 10.1016/S0045-7825(01)00179-4 | 10.1016/S0045-7825(00)00323-6 |
| R14e, Schweizer 2003 | 10.1016/S0021-9290(02)00244-1 | 10.1016/S0021-9290(02)00242-7 (as the registry) |
| registry `tubbs2009` | 10.3171/2009.3.JNS09140 | unchanged: it is right. doi.org resolves it to the article (thejns.org, J Neurosurg 111(2), p. 336), and Europe PMC gives it for PMID 19374501. Crossref's metadata for the DOI wrongly describes the p. 638 erratum, whose own DOI ends in `a`. Noted in the registry |
| R14g2 `stecco2008af` | 10.1002/ca.20595 | unchanged. It is the DOI of the BACA Winter Meeting 2007 abstract collection (Clin Anat 21:193-206). R14g2 now says the item is a conference abstract. No separate paper was found in Europe PMC |

## 2. The Brown carpal database

Read on 2026-11-18 from the SimTK downloads page, https://simtk.org/frs/?group_id=1665 (the HTML of its "View License" pop-up; nothing was downloaded). The package "BrownUniversity Carpal Dataset", "Manuscript Version", 632 MB, has dataset DOI 10.18735/50S1-5A30. Its terms, verbatim:

> BrownUniversity Carpal Dataset
> Copyright (c) 2019, Brown University.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

**This is the MIT licence, word for word.** "MIT Use Agreement" is only SimTK's label for it.

- **No extra condition.** There is no registration, non-commercial or no-redistribution clause.
- **The one condition.** It is MIT's own: the copyright and permission notice must go with copies or substantial portions.
- **Citation.** The project page separately asks, "Please cite the work if you're using this database." The work to cite is Akhbari et al. 2019, `akhbari2019`. This is a request on the page and is not part of the licence.
- **Login.** SimTK may ask for a login to download. That is a condition of the site, not of the licence.

By the owner's rule, it is fine to use. Recorded in:

- the `akhbari2019` entry: `licence` text, `licence_class` unknown for its author manuscript, `data_licence_class` open;
- the datasets table of `data-requests.md`.

## 3. Pacek

R18g section 1.2 cites carpal tunnel width, depth, length and area as `pacek2010`, the transverse carpal ligament paper. These values were checked against the abstract of `pacek2010ct` in Europe PMC: 19.2 ± 1.7 mm, 8.3 ± 0.9 mm, 12.7 ± 2.5 mm and 134.9 ± 23.6 mm², in ten cadaveric silicone casts. The values are `pacek2010ct`'s.

- **The report was wrong.** R18g's three citations (the table, section 2.4 and the id list) now read `pacek2010ct`.
- **No table had the error.** No measurement table cited either id for these values.
- **Notes.** Both registry entries now say which paper the values come from.

## 4. MyoHand and ARMS

Owner's policy, recorded in the datasets section of `data-requests.md` and in the notes of `myo-sim`, `mcfarland2023` and `simtk-arms-hand`:

- they may be downloaded later as local-only check sources, git-ignored under `local/`;
- they are never included in the public dataset, and nothing copied from them is committed.

Neither was downloaded.

## Checks

- `python3 tools/book/sources.py check`: passes, 1,893 sources, 83 local entries valid.
- `cargo test -p biomech_labs --test labs every_lab_source_is_in_the_registry`: passes.
- `cargo test -p biomech_labs --test muscle_anatomy`: 9 passed.
- The tests that read the cut tables, run under `nice`:
  - `biomech_labs`: `arm` 21 passed.
  - `biomech_arm`: `atlas_arm` 5 passed; `atlas_forearm` 10 passed and 1 failed (`wrist_strength_compared_with_measurements`, the known failure listed in earlier ledger entries); `muscle_dynamics` 6 passed; `ligament_solids` 3 passed; `triceps_variants` has its only test ignored.

## Appendix: the 401 files taken out of the index

The 14 under `reference/_staging/opensim/models/licence-evidence/` were moved to `reference/opensim/licence-evidence/` and stay committed. The other 387 were untracked.

<details><summary>File list</summary>

```text
models/_staging/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md
models/_staging/atlas/bodyparts3d/audit/archive_identity.json
models/_staging/atlas/bodyparts3d/audit/component_census.json
models/_staging/atlas/bodyparts3d/audit/full_archive_verification.json
models/_staging/atlas/bodyparts3d/audit/index_download_log.json
models/_staging/atlas/bodyparts3d/audit/interpenetration_release4.0_isa_obj99_summary.json
models/_staging/atlas/bodyparts3d/audit/isa_archive_entries.json
models/_staging/atlas/bodyparts3d/audit/isa_zip_central_directory.bin
models/_staging/atlas/bodyparts3d/audit/isa_zip_end_record.bin
models/_staging/atlas/bodyparts3d/audit/license_document_download_log.json
models/_staging/atlas/bodyparts3d/audit/license_document_pins.json
models/_staging/atlas/bodyparts3d/audit/older_release_archive_identity.json
models/_staging/atlas/bodyparts3d/audit/older_release_document_pins.json
models/_staging/atlas/bodyparts3d/audit/older_release_index_download_log.json
models/_staging/atlas/bodyparts3d/audit/partof_archive_entries.json
models/_staging/atlas/bodyparts3d/audit/partof_zip_central_directory.bin
models/_staging/atlas/bodyparts3d/audit/partof_zip_end_record.bin
models/_staging/atlas/bodyparts3d/audit/quality_details.json
models/_staging/atlas/bodyparts3d/audit/release4.0_isa_obj99_download_log.json
models/_staging/atlas/bodyparts3d/audit/release4.0_isa_obj99_failures.json
models/_staging/atlas/bodyparts3d/audit/release4.0_isa_obj99_members.json
models/_staging/atlas/bodyparts3d/audit/release4_reference_headers.json
models/_staging/atlas/bodyparts3d/audit/release4_reference_headers_download_log.json
models/_staging/atlas/bodyparts3d/audit/source_document_pins.json
models/_staging/atlas/bodyparts3d/interpenetration_release4.0_isa_obj99.csv
models/_staging/atlas/bodyparts3d/joint_gaps.json
models/_staging/atlas/bodyparts3d/landmarks.json
models/_staging/atlas/bodyparts3d/manifest.json
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1446.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1447.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1456.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1459.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1460.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1464.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1466.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1467.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1468.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1469.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1470.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1471.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1472.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1473.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1474.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1475.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1476.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1477.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1478.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1479.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1480.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1481.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1482.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1483.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1484.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1485.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1486.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1487.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1488.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1489.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1490.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1491.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1492.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1493.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1494.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1495.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1496.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1497.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1498.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1499.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1500.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1501.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1502.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1503.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1504.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1505.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1506.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1507.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1508.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1509.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1510.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1511.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1512.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1513.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1514.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1515.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1516.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1517.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1518.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1520.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1521.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1532.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1536.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1537.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1554.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3153.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3154.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3155.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3156.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3158.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3160.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3161.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3163.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3164.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3166.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3167.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3169.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3170.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3171.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3172.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3173.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3174.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3175.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3176.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3177.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3178.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3193.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3194.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3196.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3197.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3198.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3290.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3292.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3303.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3304.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3306.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3322.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3323.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3325.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3326.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3327.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3330.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3331.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3332.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3333.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3334.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3335.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3336.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3337.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3338.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3339.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3340.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3341.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3342.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3343.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3344.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3345.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3346.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3347.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3348.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3349.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3350.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3352.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3354.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3356.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3358.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3361.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3362.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3367.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3368.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3374.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3382.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3383.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3384.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3388.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3389.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3390.obj
models/_staging/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj
models/_staging/atlas/bodyparts3d/quality.csv
models/_staging/atlas/bodyparts3d/selection.json
models/_staging/atlas/bodyparts3d/sources/README_e.html
models/_staging/atlas/bodyparts3d/sources/archive_description_page.html
models/_staging/atlas/bodyparts3d/sources/archive_download_page.html
models/_staging/atlas/bodyparts3d/sources/archive_license_page.html
models/_staging/atlas/bodyparts3d/sources/archive_license_page_ja.html
models/_staging/atlas/bodyparts3d/sources/archive_terms_of_use_en.pdf
models/_staging/atlas/bodyparts3d/sources/archive_update_page.html
models/_staging/atlas/bodyparts3d/sources/cc-by-4.0-legalcode.txt
models/_staging/atlas/bodyparts3d/sources/cc-by-sa-2.1-jp-deed-en.html
models/_staging/atlas/bodyparts3d/sources/coordinate_system.png
models/_staging/atlas/bodyparts3d/sources/isa_element_parts.txt
models/_staging/atlas/bodyparts3d/sources/isa_inclusion_relation_list.txt
models/_staging/atlas/bodyparts3d/sources/isa_parts_list_e.txt
models/_staging/atlas/bodyparts3d/sources/original_site_download_page_ja.html
models/_staging/atlas/bodyparts3d/sources/original_site_license_page_ja.html
models/_staging/atlas/bodyparts3d/sources/partof_element_parts.txt
models/_staging/atlas/bodyparts3d/sources/partof_inclusion_relation_list.txt
models/_staging/atlas/bodyparts3d/sources/partof_parts_list_e.txt
models/_staging/atlas/bodyparts3d/sources/release_4.0_e.html
models/_staging/atlas/scripts/analyze_overlap.py
models/_staging/atlas/scripts/analyze_quality.py
models/_staging/atlas/scripts/bp3d_common.py
models/_staging/atlas/scripts/build_manifest.py
models/_staging/atlas/scripts/compare_releases.py
models/_staging/atlas/scripts/fetch_elements.py
models/_staging/atlas/scripts/fetch_indexes.py
models/_staging/atlas/scripts/fetch_license_documents.py
models/_staging/atlas/scripts/fetch_reference_headers.py
models/_staging/atlas/scripts/fetch_release3_indexes.py
models/_staging/atlas/scripts/joint_gaps.py
models/_staging/atlas/scripts/landmarks.py
models/_staging/atlas/scripts/make_report_tables.py
models/_staging/atlas/scripts/mesh_tools.py
models/_staging/atlas/scripts/selection.py
models/_staging/atlas/scripts/verify_full_archive.py
reference/_staging/arm-model/axes.csv
reference/_staging/arm-model/latissimus.csv
reference/_staging/arm-model/rom.csv
reference/_staging/arm-model/sarcomere_lengths.csv
reference/_staging/arm-model/sources.toml
reference/_staging/joints/attachments.md
reference/_staging/joints/cartilage.csv
reference/_staging/joints/joint_geometry.csv
reference/_staging/joints/ligaments.csv
reference/_staging/joints/models.csv
reference/_staging/joints/sources.toml
reference/_staging/joints/stability.csv
reference/_staging/muscle-models/checkpoints.csv
reference/_staging/muscle-models/compute_checkpoints.py
reference/_staging/muscle-models/constants.toml
reference/_staging/muscle-models/crosscheck_opensim.py
reference/_staging/muscle-models/crosscheck_opensim_output.txt
reference/_staging/muscle-models/degroote2016.md
reference/_staging/muscle-models/millard2013.md
reference/_staging/muscle-models/sources.toml
reference/_staging/muscle-models/thelen2003.md
reference/_staging/muscle-tendon/a_ackland2008_table1_shoulder_moment_arm_extrema.csv
reference/_staging/muscle-tendon/a_murray1995_table1_specimens.csv
reference/_staging/muscle-tendon/a_murray1995_table2_moment_arm_variation.csv
reference/_staging/muscle-tendon/a_murray1995_table3_biceps_supination_moment_arm.csv
reference/_staging/muscle-tendon/a_murray1995_table4_literature_peak_ranges.csv
reference/_staging/muscle-tendon/a_murray1995_text_values.csv
reference/_staging/muscle-tendon/a_murray2000_table1_specimens.csv
reference/_staging/muscle-tendon/a_murray2000_table2_elbow_muscle_summary.csv
reference/_staging/muscle-tendon/a_murray2000_text_values.csv
reference/_staging/muscle-tendon/a_murray2002_scaling_relations.csv
reference/_staging/muscle-tendon/a_murray2002_table1_bone_dimensions.csv
reference/_staging/muscle-tendon/a_murray2002_table2_moment_arm_vs_bone_dimension_correlations.csv
reference/_staging/muscle-tendon/a_murray2002_table3_peak_moment_arms.csv
reference/_staging/muscle-tendon/a_murray2002_text_values.csv
reference/_staging/muscle-tendon/b_buchanan1995_table1_compiled_pcsa_moment_arms.csv
reference/_staging/muscle-tendon/b_holzbaur2005_table1_muscle_parameters.csv
reference/_staging/muscle-tendon/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv
reference/_staging/muscle-tendon/b_murray2000_table3_published_architecture.csv
reference/_staging/muscle-tendon/b_saul2015_table3_muscle_parameters.csv
reference/_staging/muscle-tendon/b_specific_tension_used_by_models.csv
reference/_staging/muscle-tendon/c_buchanan1995_text_values.csv
reference/_staging/muscle-tendon/c_decostre2015_table1_wrist_torque_by_age_sex.csv
reference/_staging/muscle-tendon/c_delp1996_wrist_isometric_moments.csv
reference/_staging/muscle-tendon/c_freylaw2012_table1_subjects.csv
reference/_staging/muscle-tendon/c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv
reference/_staging/muscle-tendon/c_holzbaur2007mom_table1_max_isometric_moments.csv
reference/_staging/muscle-tendon/c_holzbaur2007mom_text_values.csv
reference/_staging/muscle-tendon/c_vidt2012_text_values.csv
reference/_staging/muscle-tendon/d_multi_tendon_failure.csv
reference/_staging/muscle-tendon/d_multi_tendon_properties.csv
reference/_staging/muscle-tendon/d_smart2021_table1_distal_biceps_tendon.csv
reference/_staging/muscle-tendon/d_smart2021_text_elongation_force.csv
reference/_staging/muscle-tendon/d_ward2006_table1_digital_flexor_tendons.csv
reference/_staging/muscle-tendon/e_multi_activation_time_constants.csv
reference/_staging/muscle-tendon/e_multi_force_velocity_parameters.csv
reference/_staging/muscle-tendon/e_multi_specific_tension.csv
reference/_staging/muscle-tendon/e_persad2021_gracilis_passive.csv
reference/_staging/muscle-tendon/e_thelen2003_model_parameters.csv
reference/_staging/muscle-tendon/e_thelen2003_table3_twitch_times.csv
reference/_staging/muscle-tendon/f_hallock2018_biceps_csa_deformation.csv
reference/_staging/muscle-tendon/f_hallock2020_brachioradialis_force_correlation.csv
reference/_staging/muscle-tendon/f_herbert1995_brachialis_pennation.csv
reference/_staging/muscle-tendon/f_hodges2003_ultrasound_sensitivity.csv
reference/_staging/muscle-tendon/f_nelson2016_fascicle_length_vs_elbow.csv
reference/_staging/muscle-tendon/f_pappas2002_biceps_shortening.csv
reference/_staging/muscle-tendon/f_pappas2002_subjects_architecture.csv
reference/_staging/muscle-tendon/f_rudroff2008_elbow_flexor_thickness_fatigue.csv
reference/_staging/muscle-tendon/g_clauser1969_arm_segment_ratios.csv
reference/_staging/muscle-tendon/g_clauser1969_tables24_25_cadaver_study_comparison.csv
reference/_staging/muscle-tendon/g_decostre2015_wrist_torque_regressions.csv
reference/_staging/muscle-tendon/g_deleva1996_table4_arm_segments.csv
reference/_staging/muscle-tendon/g_deleva1996_tables1_2_arm_landmarks.csv
reference/_staging/muscle-tendon/g_duarte_winter_dempster_arm_segments.csv
reference/_staging/muscle-tendon/g_holzbaur2007vol_table1_subjects.csv
reference/_staging/muscle-tendon/g_holzbaur2007vol_text_scaling_values.csv
reference/_staging/muscle-tendon/g_saul2015_table1_model_segment_inertia.csv
reference/_staging/muscle-tendon/g_vidt2012_table1_older_adult_subjects.csv
reference/_staging/muscle-tendon/g_vidt2012_table3_older_adult_muscle_volumes.csv
reference/_staging/muscle-tendon/g_vidt2012_table4_volume_fraction_and_joint_moment.csv
reference/_staging/muscle-tendon/sources.toml
reference/_staging/opensim/.gitignore
reference/_staging/opensim/arm26-nowrap/a_geometry_elbow_sweep.csv
reference/_staging/opensim/arm26-nowrap/a_geometry_shoulder_sweep.csv
reference/_staging/opensim/arm26-nowrap/c_isometric_degroote2016_compliant_tendon.csv
reference/_staging/opensim/arm26-nowrap/c_isometric_degroote2016_rigid_tendon.csv
reference/_staging/opensim/arm26-nowrap/d_max_isometric_moment_degroote2016_compliant_tendon.csv
reference/_staging/opensim/arm26-nowrap/d_max_isometric_moment_degroote2016_compliant_tendon_by_muscle.csv
reference/_staging/opensim/arm26-nowrap/d_max_isometric_moment_degroote2016_rigid_tendon.csv
reference/_staging/opensim/arm26-nowrap/d_max_isometric_moment_degroote2016_rigid_tendon_by_muscle.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f0_no_muscle_force_elbow.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f1_no_muscle_force_two_dof.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f2_rigid_tendon_constant_activation.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f3_rigid_tendon_activation_dynamics.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f4_compliant_tendon.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f5_compliant_tendon_two_dof.csv
reference/_staging/opensim/arm26-nowrap/f_forward_f6_compliant_tendon_load_2kg.csv
reference/_staging/opensim/arm26-nowrap/g_model_facts.json
reference/_staging/opensim/arm26-nowrap/metadata.json
reference/_staging/opensim/arm26-nowrap/models/DERIVED.txt
reference/_staging/opensim/arm26-nowrap/models/arm26_nowrap_degroote2016.osim
reference/_staging/opensim/arm26/a_geometry_elbow_sweep.csv
reference/_staging/opensim/arm26/a_geometry_shoulder_sweep.csv
reference/_staging/opensim/arm26/b_curves_degroote2016_active_force_length.csv
reference/_staging/opensim/arm26/b_curves_degroote2016_force_velocity.csv
reference/_staging/opensim/arm26/b_curves_degroote2016_passive_force_length.csv
reference/_staging/opensim/arm26/b_curves_degroote2016_tendon_force_strain.csv
reference/_staging/opensim/arm26/b_curves_millard2012_active_force_length.csv
reference/_staging/opensim/arm26/b_curves_millard2012_force_velocity.csv
reference/_staging/opensim/arm26/b_curves_millard2012_passive_force_length.csv
reference/_staging/opensim/arm26/b_curves_millard2012_tendon_force_strain.csv
reference/_staging/opensim/arm26/b_curves_thelen2003_active_force_length.csv
reference/_staging/opensim/arm26/b_curves_thelen2003_force_velocity.csv
reference/_staging/opensim/arm26/b_curves_thelen2003_passive_force_length.csv
reference/_staging/opensim/arm26/b_curves_thelen2003_tendon_force_strain.csv
reference/_staging/opensim/arm26/c_isometric_degroote2016_compliant_tendon.csv
reference/_staging/opensim/arm26/c_isometric_degroote2016_rigid_tendon.csv
reference/_staging/opensim/arm26/c_isometric_millard2012_compliant_tendon.csv
reference/_staging/opensim/arm26/c_isometric_millard2012_rigid_tendon.csv
reference/_staging/opensim/arm26/c_isometric_thelen2003_compliant_tendon.csv
reference/_staging/opensim/arm26/c_isometric_thelen2003_rigid_tendon_assembled.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_degroote2016_compliant_tendon.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_degroote2016_compliant_tendon_by_muscle.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_degroote2016_rigid_tendon.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_degroote2016_rigid_tendon_by_muscle.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_millard2012_compliant_tendon.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_millard2012_compliant_tendon_by_muscle.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_millard2012_rigid_tendon.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_millard2012_rigid_tendon_by_muscle.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_thelen2003_compliant_tendon.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_thelen2003_compliant_tendon_by_muscle.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_thelen2003_rigid_tendon_assembled.csv
reference/_staging/opensim/arm26/d_max_isometric_moment_thelen2003_rigid_tendon_assembled_by_muscle.csv
reference/_staging/opensim/arm26/e_activation_dynamics_degroote2016.csv
reference/_staging/opensim/arm26/e_activation_dynamics_millard2012.csv
reference/_staging/opensim/arm26/e_activation_dynamics_thelen2003.csv
reference/_staging/opensim/arm26/f_forward_f0_rigid_body_pendulum.csv
reference/_staging/opensim/arm26/f_forward_f1_passive_minimum_activation.csv
reference/_staging/opensim/arm26/f_forward_f2_flexors_0p15.csv
reference/_staging/opensim/arm26/f_forward_f3_flexors_0p3_exits_range.csv
reference/_staging/opensim/arm26/f_forward_f4_flexors_0p3_load_2kg.csv
reference/_staging/opensim/arm26/f_forward_f5_cocontraction_0p5_0p3.csv
reference/_staging/opensim/arm26/f_forward_f6_two_dof_shoulder_free.csv
reference/_staging/opensim/arm26/g_model_facts.json
reference/_staging/opensim/arm26/metadata.json
reference/_staging/opensim/arm26/models/DERIVED.txt
reference/_staging/opensim/arm26/models/arm26_degroote2016.osim
reference/_staging/opensim/arm26/models/arm26_millard2012.osim
reference/_staging/opensim/das3/a_geometry_axial_rotation_sweep.csv
reference/_staging/opensim/das3/a_geometry_elbow_sweep.csv
reference/_staging/opensim/das3/a_geometry_forearm_rotation_sweep.csv
reference/_staging/opensim/das3/a_geometry_shoulder_elevation_sweep.csv
reference/_staging/opensim/das3/c_isometric_schutte1993_compliant_tendon.csv
reference/_staging/opensim/das3/d_max_isometric_moment_schutte1993_compliant_tendon.csv
reference/_staging/opensim/das3/d_max_isometric_moment_schutte1993_compliant_tendon_by_muscle.csv
reference/_staging/opensim/das3/g_model_facts.json
reference/_staging/opensim/das3/metadata.json
reference/_staging/opensim/models/das3/LICENSE
reference/_staging/opensim/models/das3/SHA256SUMS
reference/_staging/opensim/models/das3/SOURCE.txt
reference/_staging/opensim/models/das3/UPSTREAM_README.md
reference/_staging/opensim/models/das3/das3.osim
reference/_staging/opensim/models/licence-evidence/INDEX.txt
reference/_staging/opensim/models/licence-evidence/SHA256SUMS
reference/_staging/opensim/models/licence-evidence/arms-hand-wrist_mcfarland2023_simtk.txt
reference/_staging/opensim/models/licence-evidence/das3_simtk.txt
reference/_staging/opensim/models/licence-evidence/dsem_cwru_simtk.txt
reference/_staging/opensim/models/licence-evidence/finger-muscles_lee2015_simtk.txt
reference/_staging/opensim/models/licence-evidence/holzbaur2005_stanford-va-upper-limb_simtk.txt
reference/_staging/opensim/models/licence-evidence/mobl-arms_saul2015_simtk.txt
reference/_staging/opensim/models/licence-evidence/rmr-solver_belli2023_LICENSE_data.txt
reference/_staging/opensim/models/licence-evidence/scapulothoracic_seth2016_simtk.txt
reference/_staging/opensim/models/licence-evidence/thoracoscapular_seth2019_simtk.txt
reference/_staging/opensim/models/licence-evidence/wrist-model_gonzalez1997_simtk.txt
reference/_staging/opensim/models/licence-evidence/wrist-salvage_simtk.txt
reference/_staging/opensim/models/licence-evidence/wu-shoulder_2016_simtk.txt
reference/_staging/opensim/models/thoracoscapular-seth2019/CC-BY-4.0-legalcode.txt
reference/_staging/opensim/models/thoracoscapular-seth2019/LICENSE-simtk-CC-BY-4.0-use-agreement.txt
reference/_staging/opensim/models/thoracoscapular-seth2019/SHA256SUMS
reference/_staging/opensim/models/thoracoscapular-seth2019/SOURCE.txt
reference/_staging/opensim/models/thoracoscapular-seth2019/ThoracoscapularShoulderModel.osim
reference/_staging/opensim/models/thoracoscapular-seth2019/opensim-core-LICENSE.txt
reference/_staging/opensim/models/thoracoscapular-seth2019/opensim-core-NOTICE.txt
reference/_staging/opensim/models/wrist-gonzalez1997/LICENCE-STATUS-UNCLEAR.txt
reference/_staging/opensim/models/wrist-gonzalez1997/SHA256SUMS
reference/_staging/opensim/models/wrist-gonzalez1997/SOURCE.txt
reference/_staging/opensim/thoracoscapular-seth2019/a_geometry_axial_rotation_sweep.csv
reference/_staging/opensim/thoracoscapular-seth2019/a_geometry_elbow_sweep.csv
reference/_staging/opensim/thoracoscapular-seth2019/a_geometry_forearm_rotation_sweep.csv
reference/_staging/opensim/thoracoscapular-seth2019/a_geometry_shoulder_elevation_sweep.csv
reference/_staging/opensim/thoracoscapular-seth2019/c_isometric_millard2012_compliant_tendon.csv
reference/_staging/opensim/thoracoscapular-seth2019/c_isometric_millard2012_rigid_tendon.csv
reference/_staging/opensim/thoracoscapular-seth2019/d_max_isometric_moment_millard2012_compliant_tendon.csv
reference/_staging/opensim/thoracoscapular-seth2019/d_max_isometric_moment_millard2012_compliant_tendon_by_muscle.csv
reference/_staging/opensim/thoracoscapular-seth2019/d_max_isometric_moment_millard2012_rigid_tendon.csv
reference/_staging/opensim/thoracoscapular-seth2019/d_max_isometric_moment_millard2012_rigid_tendon_by_muscle.csv
reference/_staging/opensim/thoracoscapular-seth2019/g_model_facts.json
reference/_staging/opensim/thoracoscapular-seth2019/metadata.json
```

</details>
