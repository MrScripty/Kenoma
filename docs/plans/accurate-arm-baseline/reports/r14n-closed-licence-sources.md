# R14n: registry sources with no open licence, and what the repository holds of them

Analysis round, 2026-11-17, on `feature/accurate-arm-baseline` at 5f0b1479, for issue I49. Nothing was moved, deleted or edited. No code, data, registry, book, plan, issue or ledger file was changed. No cargo was run. The scripts that produced the counts were kept outside the repository. They are described in section 1, so the counts can be reproduced.

Conventions as in R10a and R11: "computed here" marks a number this round worked out; **(judgement)** marks an opinion rather than a finding. This round reads the repository and the registry, not papers. The only external records read were licence records: Crossref licence deposits and Europe PMC metadata, both read in full, section 7. The legal points in section 3 are **(judgement)**, not legal advice. They are there so that the owner can apply the owner's own rule. They are not offered as a reading of the law.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §4, kept transcribed rows read by a test | 426 | 381 | `tools/research/r14/r14n_closed_sources.py` |
| §4, same group, register/spec/book matches | 316 | 361 (row total 742 unchanged) | `tools/research/r14/r14n_closed_sources.py` |
| ettema1998 rows | 414 | 415 | `tools/research/r14/r14n_closed_sources.py` |

## The answer

R11 dealt with share-alike (SA) and non-commercial (NC) sources. A source with **no open licence** is closed in a stricter sense: it is under ordinary copyright, all rights reserved, or its licence is unknown, and when a licence is unknown, copyright is the default. Most of the registry is in this group. Of 1,346 registry entries, 943 have no open licence by their `licence` field (314 closed, 616 unknown, 13 mixed). For comparison, 148 are SA/NC and 255 are open (CC BY, CC0, public domain, or permissive software licences).

- **What the repository holds of them is almost all table rows.** 527 of the 943 sources have 3,251 committed rows in `reference/measurements/` and `reference/joints/`. That is about four times R11's 847 rows. 89 more are named in the models, crates or book with no rows, and 327 are not named in the models, crates or book at all. No closed or unknown source supplies a mesh, figure image or PDF. The meshes and model files committed are from BodyParts3D 4.0 (CC BY 4.0), OpenSim arm26 (CC BY 3.0), OpenArm (CC BY 4.0), DAS3 (Apache-2.0) and the thoracoscapular model (CC BY 4.0). The closed `wrist.osim` was left uncommitted on purpose (`reference/_staging/opensim/models/wrist-gonzalez1997/LICENCE-STATUS-UNCLEAR.txt`). Verbatim text is limited to short quoted sentences: about 240 words of the closed paper millard2013 in `reference/muscle-models/millard2013.md`, plus one-sentence quotations in table notes.
- **Under R11's rule applied to these sources:**
  - 1,329 rows (498 sources) are single facts or a few numbers: keep them and mark each "cited fact";
  - 122 rows are already marked derived (as "computed by us" or "our arithmetic") or summarised;
  - 29 rows are already marked cited fact: haugstvedt2001's 23 and lieber1997acta's 6;
  - 742 rows (39 sources) are transcribed tables that a test, the model or the register depends on: keep them as cited facts, subject to the owner's I49 decision;
  - **882 rows (40 sources) are transcribed tables that nothing uses: move them local**, to `reference/sources/extra-citations`;
  - 147 rows belong to 3 sources whose licence turned out to be open (section 7): leave them.

  Five sources would have no committed row left: chambers2011, hallock2020, lendner2019, maruyama1991 and merrill2019.
- **Two things found on the way matter more than any single source:**
  1. `reference/_staging/` and `models/_staging/` are committed: 401 files, although `.gitignore` says they "must not be committed". They hold a duplicate of 59 measurement tables, including every closed-source table above. They also still hold rows R11 moved local, for example two camp2018 surface-area rows (CC BY-NC-ND) in `reference/_staging/joints/ligaments.csv` lines 2 and 21. Until the staging trees leave the index, moving any row local has no effect.
  2. `tools/book/sources.py`'s report decides restriction by a regular expression on free text. That cannot see closed sources, which is I49's first point. It also misses licences hidden in prose: benoit2025's field says "PMC author manuscript", but its version of record is CC BY-NC 4.0.

**Recommended:**

- (a) take the staging trees out of the index and keep the files locally (item N604);
- (b) add a `licence_class` field to the registry and widen the check's report to closed and unknown sources (N605);
- (c) mark the 1,329 rows and the 742 kept transcribed rows "cited fact";
- (d) move the 882 unused transcribed rows local, after the hand check R11 needed (R11 corrected 104 rows by hand);
- (e) for haugstvedt2001, move the 23 rows local and make their printout optional, since no assertion reads them (section 5);
- (f) replace ettema1998's 90 asserted rows by 18 derived min/max rows, and holzbaur2005's table by the BSD-licensed model file it came from (section 6).

## 1. Method

**Licence class** is read from each entry's `licence` text, in this order:

1. empty: *unknown*;
2. R11's `RESTRICTED` pattern (tools/book/sources.py:72): *restricted*;
3. text that starts "not stated", "none printed", "closed", "not open" or "no licence": *closed* if it mentions copyright, a publisher or "closed", else *unknown*;
4. CC BY without NC, CC0, Apache, MIT, BSD, MPL, GPL or public domain: *open*;
5. copyright, "all rights reserved", ©, publisher or proprietary: *closed*;
6. anything else: *unknown*.

Thirteen entries were set by hand to *mixed*, where the paper is closed but its code or data are open (hu2018, jakob2015, gibney2010, fukuda2024 and others). Two of them have rows: fukuda2024 (8, from the article) and gibney2010 (10, from its CC BY figshare supplement). Their rows are treated as closed-source rows; for gibney2010 that is conservative.

The texts "NIH author manuscript", "free in PMC" and "J-STAGE free full text" are *unknown* or *closed*. Being free to read is not a licence to copy. "Available for text mining... fair use" (the PMC BioC wording) allows mining, not redistribution.

**Rows** are every committed CSV row whose `source_id` names the source, split on `;` and `|` as `restricted_rows` does (sources.py:331). Each row was classed as derived, cited fact or unclassified by the check's own rules (`DERIVED_OR_SUMMARISED`, `CITED_FACT`). It was *transcribed* when four or more rows of one source in one file share a table or figure number in `locator`. This is R11's definition, so it means "four or more rows of one table", not proof that a whole table was copied.

**Dependents**, in order of precedence:

1. *read by test*: the table file is read by a Rust test through `measurements("…")`. For three tables the test's row filter was read, and only the rows it takes count:
   - ettema1998, 90 of 414 rows: forearm rotation at −30/0/30° for six muscles, atlas_forearm.rs:401-458;
   - freylaw2012, 10 of 120 rows: isometric, men, atlas_arm.rs:326-358, muscle_dynamics.rs:510, arm.rs:910;
   - murray2000 table 3, 1 of 46 rows: muscle_anatomy.rs:148.

   For the other 35 table files a test reads, every row counts as read, which is conservative.
2. *register*, *spec*, *test*, *lab*, *crate*, *report*, *book*: the row's printed number appears within ±6 lines of the source id in `models/arm/register/*.toml`, `models/arm/*spec.toml`, `crates/**.rs`, `models/arm/*report.md`, `book/src/**.md`, `reference/joints/attachments.md` or `reference/muscle-models/`. Numbers count only from value-type columns and must have at least two significant digits; angle, n, SD and velocity columns are excluded.
3. *unused*: neither of the above.

As in R11, this matching misses rounded or converted values and finds coincidences. The move-local list therefore needs a hand check before it is applied. Two-digit values are the main source of false "register" matches. murray2000 table 3's 40 register matches and persad2024's 23 should be the first rows checked.

**Treatment rule**, R11's:

- derived, summarised or already a cited fact: keep;
- not transcribed: keep and mark cited fact;
- transcribed and depended on: keep as cited fact (owner's decision, as for C5);
- transcribed and unused: move local.

## 2. The registry by licence class (computed here)

| Class | Entries | With rows | Rows | Named outside the registry, no rows | Not named outside the registry and subject records |
|---|---|---|---|---|---|
| open | 255 | — | — | — | — |
| restricted (SA/NC, R11) | 148 | — | 565 after R11 | — | — |
| closed | 314 | 155 | | | |
| unknown | 616 | 370 | | | |
| mixed | 13 | 2 | | | |
| **closed + unknown + mixed** | **943** | **527** | **3,251** | **89** | **327** |

243 of the 943 are also named in the committed staging trees (section 8).

The *unknown* group is not a separate legal category **(judgement)**. Copyright arises without registration, so a paper with no stated licence is closed until shown otherwise. Few of them are likely to be open: 16 of the 370 with rows are in journals that are often open access, and the four that decide a kept or moved table were checked (section 7). The rest should be treated as closed.

## 3. What use is allowed **(judgement)**

The owner's rule (reference/sources/README.md:69-127) was written for SA/NC sources:

- cite anything;
- commit derived values and summaries;
- keep verbatim data, transcribed tables, meshes and text local.

It applies to closed sources with at least the same force. An SA/NC licence grants rights, with conditions. A closed source grants none, so what the project may do rests only on what copyright does not cover:

- **Single facts, cited.** A measured value is a fact. In the US, facts are not protected (Feist, 1991; 17 U.S.C. §102(b) excludes ideas, methods and discoveries). Elsewhere, single values extracted with citation are generally treated the same way. This is what "cited fact" marks.
- **Derived values.** Ranges, means, fits and unit conversions computed by us are our own work, built on facts.
- **Whole tables and whole figures.** The selection and arrangement of a table can be protected. In the EU and the UK a collection can also carry the database right, which protects the extraction of a substantial part (Directive 96/9/EC, Art. 7). A whole table, or every point of a figure, is the case the owner's rule calls "distributing others' tables". The owner's line, keep single facts and not whole tables, is the prudent one. The same line is used here.
- **Equations and models.** A model's equations are a method, and transcribing them is not copying the paper's expression. The sentences around them are expression. Short attributed quotations fall under the quotation exceptions (Berne Convention Art. 10(1)), but the owner's rule keeps text local all the same.
- **Digitised curves.** Points read off a plot are measurements of a figure. Each point is a fact. All the points of a figure together are the figure's content, the haugstvedt2001 case.

Freely readable copies (PMC author manuscripts, J-STAGE scans, PDFs on authors' sites) are lawful to read and count as the full text (README.md:37-40). They do not change what may be committed.

## 4. Counts by treatment (computed here)

| Treatment | Rows | Sources | Of which read by a test | Register/spec/book match | Unused |
|---|---|---|---|---|---|
| keep, mark cited fact (not transcribed) | 1,329 | 498 | 210 | 246 | 873 |
| keep as cited fact (transcribed, depended on) | 742 | 39 | 426 | 316 | 0 |
| move local (transcribed, unused) | 882 | 40 | 0 | 0 | 882 |
| keep (already derived or summarised) | 122 | 33 | 3 | 31 | 88 |
| keep (already marked cited fact) | 29 | 2 | 23 | 3 | 3 |
| no change (licence found open) | 147 | 3 | 38 | 28 | 81 |
| **all** | **3,251** | 527 | | | |

A source can have rows under more than one treatment. In the last column of section 5, "mark" means keep and mark cited fact.

Four table files would be left with a header only: `f_hallock2020_brachioradialis_force_correlation.csv` and the three `g_vidt2012_*` tables. They should stay as header-only files, as R11 found, because `check_subjects` fails on a subject record that names a deleted file (sources.py:465-500). Alternatively, the subject records can be edited to drop them.

## 5. haugstvedt2001: the figure a default test reads (I49's second point)

The case:

- **What is committed.** 23 points read from Fig. 3a-g: six muscles (two heads of pronator quadratus) at up to five forearm angles, each ±0.5 mm. That is the whole figure's mean curves. The file is `a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv`. R11 kept it (C5) and marked it cited fact.
- **What reads it.** Only `forearm_rotation_moment_arms_compared_with_measurements`, a default test, at atlas_forearm.rs:514-547. It loops over the rows and **prints** model and figure side by side. It asserts nothing on them; every assertion in that test uses ettema1998, murray1995 or a hard-coded FCR range. If the file is removed, the test fails only because `measurements()` returns an error.
- **What else holds its numbers.** The registry note, rendered into `book/src/appendix/sources.md:2757`, already summarises the figure in our own words: about ten approximate means, at neutral and at the extremes. Those are summarised facts.
- **What else measures the same thing.** ettema1998 measures it at three angles in three arms (closed, asserted) and murray1995 the biceps and pronator teres peaks (closed). No open source covers all six muscles (R11, section 4).

Options:

| Option | Committed | Test change | Loss |
|---|---|---|---|
| A. Keep as now (C5) | 23 points, marked cited fact | none | none; departs from the owner's "single facts, not tables" |
| B. Move local, make the printout optional | none in the table; the registry's summary stays | read the file with a fallback: print when the local copy exists, skip otherwise | a printed comparison in fresh checkouts; no assertion |
| C. Reduce to cited facts | e.g. each muscle's value at neutral and its extreme, about 12 rows | none, but fewer points are printed | half the figure, which is still most of its information |
| D. Replace by derived values | e.g. each muscle's sign change and peak angle, "computed by us" | the printout changes to the derived quantities | the curves' shape between those points |

**Recommended: B (judgement).** The 23 points are a whole figure; the owner's rule says such material stays local. Nothing asserted depends on them. The registry note keeps the summary in our words. Option C keeps most of the figure while calling it facts, which does not meet the rule's purpose.

I49 asks for "every committed row from a restricted or unlicensed source marked derived, summarised or cited fact". Option B meets that by removal, A by the existing mark.

## 6. The large transcribed tables that tests read

These are the cases where the owner's choice matters most. A test reads them, so the R11 rule keeps them, but each is a large part of a closed table.

| Source | Table | Rows | What the test takes | Proposal |
|---|---|---|---|---|
| ettema1998 (Elsevier, all rights reserved) | Table 2, pp. 208-209: 3 specimens × 23 segments × elbow and forearm sweeps | 414 | 90 rows, reduced at once to each muscle's min and max over three specimens at three angles (atlas_forearm.rs:426-457) | Move 297 local (N15). Replace the 90 by 18 derived rows, "computed by us: range of three specimens", which is exactly what the test uses; the test then reads `low`/`high` directly. The other 27 kept rows match ranges printed in spec.toml:24 and :348-360 and the register; those ranges are already our summaries, so the 27 rows can also go once checked. |
| freylaw2012 (Human Kinetics) | Tables 4-5: torque by angle and velocity, men and women | 120 | 10 isometric men's rows (mean, SD) | Move 89 local (N16). Keep the 10 asserted rows as cited facts (a tenth of the table, the part used). The other 21 kept rows matched register/spec numbers and need a hand check. |
| holzbaur2005 (BMES) | Table 1: model parameters of 50 actuators | 50 | read by six tests and the builder report | Re-cite. The same values are in the model file distributed under BSD 3-Clause (`stanford-va-upper-limb-model`, shoulder-girdle.toml:43). Re-sourcing the rows to that entry, with holzbaur2005 kept as the paper they describe, makes the table an open source's data. |
| ackland2008 (Anatomical Society/Wiley) | Table 1: max and min moment arms of 15 parts in 2 motions | 54 | all 54, asserted (atlas_shoulder.rs:179) | Keep as cited fact (owner's decision), or derive: the test needs each part's extremes and their angles, which is the table itself. No open alternative is registered. Asking the authors or publisher for permission is the clean fix (Access needed). |
| gonzalez1997 (Elsevier) | Fig. 3 (34 points, a re-plot of Loren 1996 and Brand 1993) and Table 1 (30 model values) | 64 | all read; only the signs of points over 8 mm are asserted from Fig. 3 | Keep as cited fact, or replace Fig. 3's points by the signs and magnitudes the test asserts (derived). Table 1 is model values; the model file's licence is unclear (LICENCE-STATUS-UNCLEAR.txt). |
| holzbaur2007vol, holzbaur2007mom (Elsevier) | Table 2 volumes (33), Table 1 moments of five men (16) | 49 | asserted by labs and atlas tests | Keep as cited fact. Each row is a used model input or target. |
| murray2000 (Elsevier) | Table 3: a compilation of other studies' architecture (46) | 46 | 1 row by test; 40 register matches (to be checked) | Keep the checked rows, move the rest. The compiled rows are second-hand values, and the primaries should be cited where they are used. |

## 7. Licences settled in this round

Each was read from the publisher's Crossref licence deposit (api.crossref.org/works/{doi}, field `license`) or from Europe PMC's `license` field (core search by PMCID), on 2026-11-17.

| Source | Registry field now | Found | Effect |
|---|---|---|---|
| seth2019 | empty | CC BY 4.0, version of record (Crossref; Frontiers in Neurorobotics) | open: 113 rows need no marking; record the licence (N1) |
| gill2020 | empty | CC BY 4.0, version of record (Crossref; BMC Musculoskeletal Disorders) | open: 12 rows (N2) |
| moromizato2016 | empty | CC BY (Europe PMC, PMC5045662; J Physiol Anthropol, BMC). No Crossref deposit | open: 22 rows (N3) |
| benoit2025 | "PMC author manuscript; 'This file is available for text mining…'" | CC BY-NC 4.0, version of record (Elsevier's Crossref deposit; also Europe PMC 'cc by-nc') | joins R11's restricted set; its 5 rows (Table 1, register-matched) are kept and marked (N4, N55) |
| lendner2019, misir2021, ciccotti2014 (SAGE) | not stated / © | Crossref: SAGE text-and-data-mining licence only; Europe PMC: none | closed, as recorded |
| koh2017, trappe2003, jones2006, gerling2013, stevens2014, venturelli2015 (Wiley) | various | Crossref: Wiley terms and conditions only | closed |
| persad2024, terzini2017, ludewig2009, freylaw2012, saul2015, mathewson2014, ward2006cuff, gallagher2014 | various | no licence deposited; Europe PMC none ("isOpenAccess N", except gallagher2014's free access) | closed |
| maruyama1991, ae1992, okada1996, murata2008, nagaoka2002 (J-STAGE) | not stated / empty | no licence deposited (nagaoka2002's Crossref call failed) | unknown: J-STAGE's own pages must be read; until then closed |

**Still to settle**, where the answer would change a treatment:

- **clauser1969.** A US Air Force technical report, AMRL-TR-69-70, on NTRS. If it is a work of US government employees it is public domain (17 U.S.C. §105), and its 45 transcribed rows could all stay. Two of its authors are believed to have been contractors, so the report's distribution statement and authorship must be read.
- **The five J-STAGE papers**, 117 rows. Some J-STAGE journals publish under CC BY. Each article page states its terms.

## 8. Committed staging copies

`.gitignore` lines 32-36 ignore `/models/_staging/` and `/reference/_staging/` ("what is kept has been promoted to models/ and reference/; the rest … must not be committed"). Both trees are tracked all the same: 401 files, tracked since at least 8376233f (2026-11-13). An ignore rule does not untrack files that are already tracked.

- `reference/_staging/muscle-tendon/` holds 60 CSVs. 59 are byte-identical to files in `reference/measurements/`, including every murray1995/2000/2002, holzbaur, freylaw2012, vidt2012, clauser1969 and deleva1996 table above.
- `reference/_staging/joints/` holds older versions of the five joint tables. These still contain rows R11 moved local (camp2018: `ligaments.csv` lines 2 and 21, the anterior and posterior bundle surface areas). They also hold the full 35-row camp2018, 16-row labott2018 and 9-row miyamura2019 sets.
- `reference/_staging/muscle-models/` duplicates `reference/muscle-models/`, including millard2013.md.
- `models/_staging/atlas/` duplicates the BodyParts3D 4.0 surfaces (open) and their audit and scripts.
- `reference/_staging/opensim/` holds simulation outputs from open models, plus licence-evidence texts copied from SimTK pages (26 KB). They are open and should be kept wherever the licences are cited.

Why the check never flagged them: `tools/book/sources.py` skips any path containing `_staging` (lines 268, 693 and 701).

What outside the staging trees points into them:

- The oracle profiles `tools/oracles/profiles/{das3,thoracoscapular_seth2019,wrist_gonzalez1997}.json` use `reference/_staging/opensim/…` as their model and output directories. These are local working directories, so a fresh clone simply regenerates them.
- The registry's `licence` fields for `stanford-va-upper-limb-model` and `mobl-arms-model` (shoulder-girdle.toml:43, :53) cite the licence texts in `reference/_staging/opensim/models/licence-evidence/`.

**Proposed (N604):**

1. Move `reference/_staging/opensim/models/licence-evidence/` (14 small files of licence terms) to a committed home such as `reference/opensim/licence-evidence/`, and update the two registry fields.
2. Then `git rm -r --cached reference/_staging models/_staging` in one commit, keeping the files on disk.

The staging trees remain in git history. Rewriting history is a separate decision for the owner and is not proposed here.

## 9. Text

- `reference/muscle-models/millard2013.md`: 77 "Quote:" lines, about 240 words in all, of single sentences from the paper (ASME copyright). Each quote introduces an equation or states a default, and each is cited by page. `thelen2003.md` quotes the OpenSim source (Apache-2.0) and five short sentences of hill1938-paper (Royal Society, no licence stated). `degroote2016.md` quotes a CC BY paper.
- Table notes: one-sentence quotes from papers in `notes` columns, for example the definition quoted in `b_holzbaur2005_average_moment_arm_definition.csv`, and haugstvedt2001's "A negative torque value simply represents…".

**Proposed (N606):** paraphrase the millard2013 and hill1938 quotes in our own words, keeping the page locators. This is low priority **(judgement)**: these are short attributed quotations made for checking an implementation, which quotation exceptions are written for. Paraphrasing removes the question at little cost. Table-note quotes can be paraphrased when their rows are next edited.

Nothing in `book/src` reproduces a figure or a long passage from a closed source. Its only images are vendored fonts. Its numbers are cited facts.

## 10. Proposed check change (N605)

1. Add an optional field `licence_class` to every registry entry, with values `open`, `share-alike`, `non-commercial`, `closed` and `unknown`. Where the article and its data differ, add a second value for the data. Fill it from this report's classification, then by hand where the free text is ambiguous. The 13 mixed entries and the 16 "often open" journals come first.
2. `sources.py check` reports rows from every class except `open`. Its counts and lists are the same as R11's: derived or summarised, cited fact, unclassified. Like today's report, it warns and does not fail.
3. Optionally, warn on a source with four or more unclassified rows sharing one locator table or figure: a likely transcription.

## 11. Proposed CSV rows for subject metadata

None. This round adds no measurement. Every row discussed already has its subject record in `reference/measurements/subjects/`.

## Change list

One line per item. Items N1-N4 record licences. N5-N52 move rows local. N53-N103 keep transcribed rows as cited facts. N104-N105 are the two sources already marked. N106-N603 mark one source's non-transcribed rows (its tables and lines are in `table`). N604-N607 are the repository-level items.

`lines` are CSV line numbers at 5f0b1479, header = line 1. `dependents` counts rows by class (section 1); "read by test" means the file is read by a Rust test. Notes are given where the treatment has an alternative.

```csv
item,action,source_id,licence_class,table,lines,rows,dependents,note
N1,record licence,seth2019,open (found),reference/sources,,,,"CC BY 4.0 (Crossref licence deposit, version of record; Frontiers in Neurorobotics)"
N2,record licence,gill2020,open (found),reference/sources,,,,"CC BY 4.0 (Crossref licence deposit, version of record; BMC Musculoskeletal Disorders)"
N3,record licence,moromizato2016,open (found),reference/sources,,,,"CC BY (Europe PMC record PMC5045662; Journal of Physiological Anthropology, BMC)"
N4,record licence,benoit2025,restricted (found),reference/sources,,,,"CC BY-NC 4.0 (Elsevier's Crossref licence deposit, version of record)"
N5,move local,ae1992,unknown,measurements/g_multi_segment_inertia_round3.csv,"12,17-20,22-23,25-30",13,unused:13,
N6,move local,blemker-delp-2005,closed,measurements/i_elbow_fe_muscle_models.csv,13-16,4,unused:4,
N7,move local,blemker2005,closed,measurements/i_elbow_fe_muscle_models.csv,"2-4,6",4,unused:4,
N8,move local,buchanan1995,unknown,measurements/b_buchanan1995_table1_compiled_pcsa_moment_arms.csv,9-12,4,unused:4,
N9,move local,chambers2010,unknown,measurements/g_multi_segment_inertia_round3.csv,"62-80,82-83,86-87,89,91-92,94-125",58,unused:58,
N10,move local,chambers2011,unknown,measurements/g_multi_segment_inertia_round3.csv,126-189,64,unused:64,
N11,move local,ciccotti2014,closed,measurements/i_elbow_ligament_validation.csv,48-53,6,unused:6,
N12,move local,clauser1969,unknown,measurements/g_clauser1969_tables24_25_cadaver_study_comparison.csv,"2-9,13-16,19-21,25-32,36-41,43,45-46",32,unused:32,
N13,move local,deleva1996,closed,measurements/g_deleva1996_tables1_2_arm_landmarks.csv,2-17,16,unused:16,
N14,move local,eby2015,closed,measurements/f_multi_muscle_tendon_elastography_round3.csv,3-8,6,unused:6,
N15,move local,ettema1998,closed,measurements/a_ettema1998_table2_elbow_forearm_moment_arms.csv,"2-36,38-45,47-59,61-65,67-85,87-91,93-110,112,114-131,133-146,148-157,159-176,178-180,183,185-192,194-203,205,209-213,216-218,227-236,239-241,251-259,262-264,273-282,285-287,296-305,308-310,319-322,324-328,331-333,342,345-351,354-356,365-374,377-379,389-397,400-402,411,414-415",297,unused:297,"rows no default test filters for and no register/spec value matched; the register's ranges (30-90, 57-176, 10.5-37.4 mm) stay as summaries"
N16,move local,freylaw2012,closed,measurements/c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv,"7-8,10-22,24-34,36-38,40,42,44-45,47-48,50-61,67-68,70-74,76,78-83,85-88,91-92,94-96,98-107,109,111,114-116,118-121",89,unused:89,isokinetic rows and women's isometric rows; no default test reads them
N17,move local,gerling2013,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv,"30-32,36",4,unused:4,
N18,move local,hallock2020,unknown,measurements/f_hallock2020_brachioradialis_force_correlation.csv,2-6,5,unused:5,
N19,move local,holzbaur2005,closed,measurements/b_holzbaur2005_average_moment_arm_definition.csv,"2,4-7",5,unused:5,
N20,move local,holzbaur2007vol,closed,measurements/g_holzbaur2007vol_table1_subjects.csv,12,1,unused:1,
N21,move local,koh2017,unknown,measurements/g_multi_arm_fat_distribution_r9b.csv,81-84,4,unused:4,
N22,move local,lendner2019,unknown,measurements/h_joint_range_of_motion.csv,78-81,4,unused:4,
N23,move local,ludewig2009,closed,measurements/h_shoulder_rhythm_measured.csv,"2-15,18-24,27-32,34-38",32,unused:32,
N24,move local,maruyama1991,unknown,measurements/g_multi_arm_subcutaneous_fat_r9.csv,31-62,32,unused:32,
N25,move local,matrangola2008,unknown,measurements/k_multi_fat_mechanical_effects_r9.csv,2-7,6,unused:6,
N26,move local,merrill2019,unknown,measurements/g_multi_segment_inertia_round3.csv,190-201,12,unused:12,
N27,move local,misir2021,closed,measurements/i_elbow_cartilage_thickness_in_vivo.csv,"4-5,8,12,15,17,19",7,unused:7,
N28,move local,murata2008,unknown,measurements/i_elbow_in_vivo_leverage_thickness_passive.csv,15-17,3,unused:3,
N29,move local,murray1995,closed,measurements/a_murray1995_table1_specimens.csv,"2,4",2,unused:2,
N30,move local,murray1995,closed,measurements/a_murray1995_table2_moment_arm_variation.csv,"5,10,13,15",4,unused:4,
N31,move local,murray1995,closed,measurements/a_murray1995_table3_biceps_supination_moment_arm.csv,"2-5,7",5,unused:5,
N32,move local,murray1995,closed,measurements/a_murray1995_table4_literature_peak_ranges.csv,"3,5",2,unused:2,
N33,move local,murray2000,closed,measurements/a_murray2000_table1_specimens.csv,"2-3,9",3,unused:3,
N34,move local,murray2000,closed,measurements/b_murray2000_table3_published_architecture.csv,"42,47",2,unused:2,
N35,move local,murray2002,closed,measurements/a_murray2002_table1_bone_dimensions.csv,"4-5,7-11",7,unused:7,
N36,move local,murray2002,closed,measurements/a_murray2002_table2_moment_arm_vs_bone_dimension_correlations.csv,"2,4,8,12,14,16-17,19-20,24-25",11,unused:11,
N37,move local,nagaoka2002,unknown,measurements/g_multi_segment_inertia_round3.csv,239-268,30,unused:30,
N38,move local,okada1996,unknown,measurements/g_multi_segment_inertia_round3.csv,"42,48-51,53-55,57-60",12,unused:12,
N39,move local,persad2024,closed,measurements/e_multi_specific_tension_by_method_round3.csv,"8-10,12-13,17,27,29-30,34,36,38,40",13,unused:13,
N40,move local,saul2015,closed,measurements/b_saul2015_table3_muscle_parameters.csv,"37,40",2,unused:2,
N41,move local,saul2015,closed,measurements/g_saul2015_table1_model_segment_inertia.csv,"2-3,7",3,unused:3,
N42,move local,sengeh2016,closed,measurements/k_multi_fat_in_models_r9.csv,50-53,4,unused:4,
N43,move local,sommer2013fat,closed,measurements/k_multi_adipose_mechanics_r9b.csv,3-6,4,unused:4,
N44,move local,terzini2017,closed,joints/models.csv,"35,37-41,49",7,unused:7,
N45,move local,thelen2003,closed,measurements/e_thelen2003_table3_twitch_times.csv,"4,9",2,unused:2,
N46,move local,trappe2003,unknown,measurements/e_multi_specific_tension_by_method_round3.csv,72-73,2,unused:2,
N47,move local,untaroiu2005,unknown,measurements/i_elbow_ligament_material.csv,40-41,2,unused:2,
N48,move local,vidt2012,closed,measurements/g_vidt2012_table1_older_adult_subjects.csv,2-22,21,unused:21,
N49,move local,vidt2012,closed,measurements/g_vidt2012_table3_older_adult_muscle_volumes.csv,2-24,23,unused:23,
N50,move local,vidt2012,closed,measurements/g_vidt2012_table4_volume_fraction_and_joint_moment.csv,2-7,6,unused:6,
N51,move local,ward2006cuff,unknown,measurements/b_ward2006cuff_table3_previous_cuff_architecture.csv,"5,8-9",3,unused:3,
N52,move local,webb2014,closed,measurements/i_elbow_fe_muscle_models.csv,17-20,4,unused:4,
N53,"keep as cited fact (transcribed, depended on)",ackland2008,closed,measurements/a_ackland2008_table1_shoulder_moment_arm_extrema.csv,2-55,54,read by test:54,all 54 rows of table 1 asserted by atlas_shoulder.rs:179; the largest closed-source table a default test asserts after ettema1998
N54,"keep as cited fact (transcribed, depended on)",ae1992,unknown,measurements/g_multi_segment_inertia_round3.csv,"2-11,13-16,21,24,31",17,register:17,
N55,"keep as cited fact (transcribed, depended on)",benoit2025,restricted (found),measurements/f_benoit2025_table1_forearm_thumb_fascicle_lengths.csv,2-6,5,register:5,licence found CC BY-NC 4.0: falls under R11's rule; keep and mark
N56,"keep as cited fact (transcribed, depended on)",blemker2005,closed,measurements/i_elbow_fe_muscle_models.csv,5,1,register:1,
N57,"keep as cited fact (transcribed, depended on)",bottlang2000,unknown,measurements/h_joint_axes_and_frames.csv,24-28,5,read by test:5,
N58,"keep as cited fact (transcribed, depended on)",buchanan1995,unknown,measurements/b_buchanan1995_table1_compiled_pcsa_moment_arms.csv,2-8,7,register:6 book:1,
N59,"keep as cited fact (transcribed, depended on)",chambers2010,unknown,measurements/g_multi_segment_inertia_round3.csv,"81,84-85,88,90,93",6,register:6,
N60,"keep as cited fact (transcribed, depended on)",clauser1969,unknown,measurements/g_clauser1969_tables24_25_cadaver_study_comparison.csv,"10-12,17-18,22-24,33-35,42,44",13,register:8 spec:4 report:1,
N61,"keep as cited fact (transcribed, depended on)",crisco2011,unknown,measurements/h_joint_range_of_motion.csv,73-76,4,register:4,
N62,"keep as cited fact (transcribed, depended on)",delp1996,closed,measurements/c_delp1996_wrist_isometric_moments.csv,6-11,6,read by test:6,
N63,"keep as cited fact (transcribed, depended on)",eby2015,closed,measurements/f_multi_muscle_tendon_elastography_round3.csv,"2,9",2,register:2,
N64,"keep as cited fact (transcribed, depended on)",ettema1998,closed,measurements/a_ettema1998_table2_elbow_forearm_moment_arms.csv,"37,46,60,66,86,92,111,113,132,147,158,177,181-182,184,193,204,206-208,214-215,219-226,237-238,242-250,260-261,265-272,283-284,288-295,306-307,311-318,323,329-330,334-341,343-344,352-353,357-364,375-376,380-388,398-399,403-410,412-413",117,read by test:90 spec:20 register:6 book:1,"90 rows asserted by atlas_forearm.rs:401-458 (three specimens at -30/0/30 deg); alternative: 18 derived rows 'computed by us' (min and max of three specimens per muscle and angle), which is all the test uses"
N65,"keep as cited fact (transcribed, depended on)",freylaw2012,closed,measurements/c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv,"2-6,9,23,35,39,41,43,46,49,62-66,69,75,77,84,89-90,93,97,108,110,112-113,117",31,register:13 read by test:10 spec:7 book:1,"10 isometric men's rows asserted by atlas_arm.rs:326 and read by muscle_dynamics.rs:510, arm.rs:910; others match register/spec values (check by hand)"
N66,"keep as cited fact (transcribed, depended on)",gerling2013,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv,34,1,register:1,
N67,"keep as cited fact (transcribed, depended on)",gonzalez1997,closed,measurements/a_gonzalez1997_fig3_experimental_wrist_moment_arms.csv,2-35,34,read by test:34,"fig. 3 is itself a re-plot of Loren 1996 and Brand 1993; table 1 is model values; both read whole by atlas_forearm.rs:355,556"
N68,"keep as cited fact (transcribed, depended on)",gonzalez1997,closed,measurements/b_gonzalez1997_table1_model_wrist_moment_arms.csv,2-31,30,read by test:30,"fig. 3 is itself a re-plot of Loren 1996 and Brand 1993; table 1 is model values; both read whole by atlas_forearm.rs:355,556"
N69,"keep as cited fact (transcribed, depended on)",holzbaur2005,closed,measurements/b_holzbaur2005_table1_muscle_parameters.csv,2-51,50,read by test:50,the same parameters are in the BSD-3-Clause model file (stanford-va-upper-limb-model); re-cite that entry and the table is no longer from a closed source
N70,"keep as cited fact (transcribed, depended on)",holzbaur2007mom,closed,measurements/c_holzbaur2007mom_table1_max_isometric_moments.csv,2-17,16,read by test:16,
N71,"keep as cited fact (transcribed, depended on)",holzbaur2007vol,closed,measurements/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv,2-34,33,read by test:33,
N72,"keep as cited fact (transcribed, depended on)",holzbaur2007vol,closed,measurements/g_holzbaur2007vol_table1_subjects.csv,"2-11,13-17",15,register:14 book:1,
N73,"keep as cited fact (transcribed, depended on)",jones2006,closed,measurements/e_multi_muscle_dynamics_human_round3.csv,"2-3,5",3,read by test:3,
N74,"keep as cited fact (transcribed, depended on)",ludewig2009,closed,measurements/h_shoulder_rhythm_measured.csv,"16-17,25-26,33,40",6,register:6,
N75,"keep as cited fact (transcribed, depended on)",mathewson2014,closed,measurements/b_mathewson2014_table1_human_rotator_cuff_architecture.csv,2-5,4,register:4,
N76,"keep as cited fact (transcribed, depended on)",misir2021,closed,measurements/i_elbow_cartilage_thickness_in_vivo.csv,"3,6-7,9-11,13-14,16,18,20-21",12,register:12,
N77,"keep as cited fact (transcribed, depended on)",murata2008,unknown,measurements/i_elbow_in_vivo_leverage_thickness_passive.csv,18,1,register:1,
N78,"keep as cited fact (transcribed, depended on)",murray1995,closed,measurements/a_murray1995_table1_specimens.csv,"3,5-7",4,spec:3 register:1,
N79,"keep as cited fact (transcribed, depended on)",murray1995,closed,measurements/a_murray1995_table2_moment_arm_variation.csv,"2-4,6-9,11-12,14,16",11,register:9 spec:2,
N80,"keep as cited fact (transcribed, depended on)",murray1995,closed,measurements/a_murray1995_table3_biceps_supination_moment_arm.csv,6,1,spec:1,
N81,"keep as cited fact (transcribed, depended on)",murray1995,closed,measurements/a_murray1995_table4_literature_peak_ranges.csv,"2,4,6",3,spec:3,
N82,"keep as cited fact (transcribed, depended on)",murray2000,closed,measurements/a_murray2000_table1_specimens.csv,"4-8,10-11",7,register:5 book:1 lab:1,table 3 is Murray's compilation of other studies; muscle_anatomy.rs:148 reads one row; 40 register matches need a hand check
N83,"keep as cited fact (transcribed, depended on)",murray2000,closed,measurements/a_murray2000_table2_elbow_muscle_summary.csv,2-13,12,read by test:12,table 3 is Murray's compilation of other studies; muscle_anatomy.rs:148 reads one row; 40 register matches need a hand check
N84,"keep as cited fact (transcribed, depended on)",murray2000,closed,measurements/b_murray2000_table3_published_architecture.csv,"2-41,43-46",44,register:40 book:3 read by test:1,table 3 is Murray's compilation of other studies; muscle_anatomy.rs:148 reads one row; 40 register matches need a hand check
N85,"keep as cited fact (transcribed, depended on)",murray2002,closed,measurements/a_murray2002_table1_bone_dimensions.csv,"2-3,6",3,book:3,
N86,"keep as cited fact (transcribed, depended on)",murray2002,closed,measurements/a_murray2002_table2_moment_arm_vs_bone_dimension_correlations.csv,"3,5-7,9-11,13,15,18,21-23",13,register:9 book:3 spec:1,
N87,"keep as cited fact (transcribed, depended on)",murray2002,closed,measurements/a_murray2002_table3_peak_moment_arms.csv,2-7,6,read by test:6,
N88,"keep as cited fact (transcribed, depended on)",okada1996,unknown,measurements/g_multi_segment_inertia_round3.csv,"32-41,43-47,52,56,61",18,register:18,
N89,"keep as cited fact (transcribed, depended on)",pappas2002,closed,measurements/f_pappas2002_biceps_shortening.csv,2-5,4,read by test:4,
N90,"keep as cited fact (transcribed, depended on)",persad2024,closed,measurements/e_multi_specific_tension_by_method_round3.csv,"5-7,11,15-16,18-26,28,31-33,35,37,39",22,register:21 spec:1,
N91,"keep as cited fact (transcribed, depended on)",saul2015,closed,measurements/b_saul2015_table3_muscle_parameters.csv,"2-36,38-39,41-51",48,register:47 report:1,
N92,"keep as cited fact (transcribed, depended on)",saul2015,closed,measurements/g_saul2015_table1_model_segment_inertia.csv,"4-6,8",4,register:4,
N93,"keep as cited fact (transcribed, depended on)",seo2008,closed,measurements/c_seo2008_wrist_strength_by_sex_and_grip.csv,6-15,10,read by test:10,
N94,"keep as cited fact (transcribed, depended on)",stevens2014,closed,measurements/f_stevens2014_table1_anconeus_architecture.csv,2-6,5,read by test:5,
N95,"keep as cited fact (transcribed, depended on)",terzini2017,closed,joints/models.csv,"34,36,42-48",9,register:9,
N96,"keep as cited fact (transcribed, depended on)",thelen2003,closed,measurements/e_thelen2003_table3_twitch_times.csv,"2-3,5-8,10-13",10,register:5 book:5,
N97,"keep as cited fact (transcribed, depended on)",trappe2003,unknown,measurements/e_multi_specific_tension_by_method_round3.csv,70-71,2,register:2,
N98,"keep as cited fact (transcribed, depended on)",untaroiu2005,unknown,measurements/i_elbow_ligament_material.csv,34-39,6,register:6,
N99,"keep as cited fact (transcribed, depended on)",venturelli2015,unknown,measurements/e_multi_specific_tension_by_method_round3.csv,63-68,6,register:6,
N100,"keep as cited fact (transcribed, depended on)",ward2006,closed,measurements/d_ward2006_table1_digital_flexor_tendons.csv,2-9,8,read by test:8,
N101,"keep as cited fact (transcribed, depended on)",ward2006cuff,unknown,measurements/b_ward2006cuff_table1_rotator_cuff_architecture.csv,2-5,4,register:4,
N102,"keep as cited fact (transcribed, depended on)",ward2006cuff,unknown,measurements/b_ward2006cuff_table3_previous_cuff_architecture.csv,"2-4,6-7",5,register:4 spec:1,
N103,"keep as cited fact (transcribed, depended on)",ward2006cuff,unknown,measurements/h_sarcomere_lengths_in_situ.csv,18-21,4,read by test:4,
N104,keep (already marked cited fact),haugstvedt2001,closed,measurements/a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv,2-24,23,read by test:23,"I49 decision: printed only, not asserted (atlas_forearm.rs:514-547); recommended: move local and make the print optional"
N105,keep (already marked cited fact),lieber1997acta,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv,9-14,6,register:3 unused:3,
N106,"keep, mark cited fact",aagaard2001,unknown,measurements/e_multi_specific_tension_by_method_round3.csv:53-56,,4,register:3 unused:1,
N107,"keep, mark cited fact",abdennour2014,closed,measurements/k_multi_adipose_mechanics_r9b.csv:68,,1,unused:1,
N108,"keep, mark cited fact",ablove2006,closed,measurements/i_multi_elbow_muscle_footprints_round3.csv:4-5,,2,register:1 unused:1,
N109,"keep, mark cited fact",abuhijleh2006,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:24-25,,2,unused:2,
N110,"keep, mark cited fact",ackland2011,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv:52,,1,unused:1,
N111,"keep, mark cited fact",adkins2021pnas,unknown,"measurements/h_multi_sarcomere_and_latissimus_round3.csv:15-16,18-20",,5,unused:3 register:2,
N112,"keep, mark cited fact",agache1980,unknown,measurements/k_multi_skin_r10a.csv:13,,1,unused:1,
N113,"keep, mark cited fact",akagi2009,closed,measurements/e_multi_specific_tension_by_method_round3.csv:93,,1,register:1,
N114,"keep, mark cited fact",akagi2010,unknown,measurements/f_multi_muscle_shape_r10b.csv:25,,1,unused:1,
N115,"keep, mark cited fact",akagi2011,unknown,measurements/f_multi_muscle_shape_r10b.csv:24,,1,unused:1,
N116,"keep, mark cited fact",akagi2012,unknown,measurements/i_elbow_body_targets.csv:11; measurements/i_elbow_in_vivo_leverage_thickness_passive.csv:6,,2,unused:2,
N117,"keep, mark cited fact",akagi2014,unknown,measurements/i_elbow_in_vivo_leverage_thickness_passive.csv:7,,1,unused:1,
N118,"keep, mark cited fact",akagi2015,unknown,measurements/f_multi_muscle_shape_r10b.csv:15,,1,unused:1,
N119,"keep, mark cited fact",aldirini2016,closed,measurements/k_multi_fat_in_models_r9.csv:94,,1,unused:1,
N120,"keep, mark cited fact",alkhouli2013,closed,measurements/k_multi_adipose_mechanics_r9.csv:25-27,,3,unused:3,
N121,"keep, mark cited fact",an1984,unknown,joints/joint_geometry.csv:17,,1,unused:1,
N122,"keep, mark cited fact",anderson2015,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:15,,1,unused:1,
N123,"keep, mark cited fact",andrews2001,unknown,measurements/j_real_elbow.csv:13,,1,unused:1,
N124,"keep, mark cited fact",archambault2023,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:15,,1,unused:1,
N125,"keep, mark cited fact",armstrong2004,unknown,measurements/i_elbow_ligament_geometry.csv:66; measurements/i_elbow_ligament_validation.csv:96,,2,register:2,
N126,"keep, mark cited fact",arnaout2022,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:27-31,,5,unused:5,
N127,"keep, mark cited fact",arrigoni2021,closed,measurements/i_multi_elbow_ligament_geometry_round3.csv:19,,1,unused:1,
N128,"keep, mark cited fact",atanda2016,unknown,measurements/i_elbow_ligament_geometry.csv:48,,1,unused:1,
N129,"keep, mark cited fact",athwal2007,unknown,"measurements/i_elbow_attachment_footprints.csv:16,18-21; measurements/i_elbow_body_targets.csv:26-27",,7,unused:7,
N130,"keep, mark cited fact",azizi2009biax,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:48-49,,2,unused:2,
N131,"keep, mark cited fact",balaban2023,unknown,measurements/i_elbow_attachment_footprints.csv:49-51,,3,unused:3,
N132,"keep, mark cited fact",barnes2018,closed,measurements/i_elbow_ligament_geometry.csv:140-144,,5,register:4 unused:1,
N133,"keep, mark cited fact",bei2004,unknown,joints/cartilage.csv:31-32,,2,unused:1 book:1,
N134,"keep, mark cited fact",benes2022,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:70-73,,4,unused:4,
N135,"keep, mark cited fact",bennett1986,unknown,measurements/d_multi_tendon_failure.csv:9; measurements/d_multi_tendon_properties.csv:16-18,,4,read by test:3 unused:1,
N136,"keep, mark cited fact",bhatia2021,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:6,,1,unused:1,
N137,"keep, mark cited fact",bigliani1992,unknown,joints/ligaments.csv:133-135,,3,unused:3,
N138,"keep, mark cited fact",biltz2020,unknown,measurements/k_multi_fat_mechanical_effects_r9.csv:35,,1,unused:1,
N139,"keep, mark cited fact",binabdrazak2020,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:22,,1,unused:1,
N140,"keep, mark cited fact",birkbeck1997,closed,measurements/i_elbow_joint_space_and_load_share.csv:10,,1,register:1,
N141,"keep, mark cited fact",blache2017,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:29,,1,unused:1,
N142,"keep, mark cited fact",blasi2019,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:5-8,,4,unused:4,
N143,"keep, mark cited fact",blemker-delp-2005,closed,measurements/i_elbow_fe_muscle_models.csv:8-12,,5,unused:5,
N144,"keep, mark cited fact",blemker2005,closed,measurements/i_elbow_fe_muscle_models.csv:7,,1,unused:1,
N145,"keep, mark cited fact",boardman1996,unknown,joints/ligaments.csv:141-142,,2,unused:2,
N146,"keep, mark cited fact",bogduk1998,unknown,measurements/h_latissimus_dorsi_seth2019.csv:33-34,,2,read by test:2,
N147,"keep, mark cited fact",boileau1997,unknown,measurements/h_joint_axes_and_frames.csv:65,,1,read by test:1,
N148,"keep, mark cited fact",bonifasilista2005,closed,measurements/i_elbow_ligament_material.csv:44,,1,unused:1,
N149,"keep, mark cited fact",bottinelli1996,unknown,measurements/e_multi_force_velocity_parameters.csv:8,,1,register:1,
N150,"keep, mark cited fact",bottlang2000,unknown,"joints/joint_geometry.csv:11; joints/stability.csv:26; measurements/h_joint_axes_and_frames.csv:21-23,29",,6,read by test:4 book:2,
N151,"keep, mark cited fact",boyle2023,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:87-88,,2,unused:2,
N152,"keep, mark cited fact",bozkurt2005,unknown,joints/ligaments.csv:152,,1,unused:1,
N153,"keep, mark cited fact",braman2009,unknown,measurements/h_shoulder_rhythm_measured.csv:169-173,,5,unused:5,
N154,"keep, mark cited fact",buchanan1995,unknown,measurements/b_specific_tension_used_by_models.csv:5-6; measurements/c_buchanan1995_text_values.csv:2-16; measurements/e_multi_specific_tension.csv:2-5,,21,read by test:17 register:2 unused:2,
N155,"keep, mark cited fact",buford2012,closed,measurements/i_elbow_fe_ligament_models.csv:104,,1,unused:1,
N156,"keep, mark cited fact",bunata2007,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:73,,1,unused:1,
N157,"keep, mark cited fact",burkholder2001,unknown,measurements/h_sarcomere_lengths_in_situ.csv:35,,1,read by test:1,
N158,"keep, mark cited fact",cage1995,unknown,"measurements/i_elbow_attachment_footprints.csv:11,13; measurements/i_elbow_body_targets.csv:23,25",,4,register:2 unused:2,
N159,"keep, mark cited fact",callaway1997,unknown,"joints/stability.csv:9-10,12; measurements/j_real_elbow.csv:6",,4,book:4,
N160,"keep, mark cited fact",camp2019,unknown,joints/ligaments.csv:45-50,,6,unused:5 register:1,
N161,"keep, mark cited fact",capo2014,closed,measurements/i_multi_elbow_ligament_geometry_round3.csv:49-51,,3,register:3,
N162,"keep, mark cited fact",cardoso2012,closed,measurements/k_multi_adipose_mechanics_r9.csv:45,,1,unused:1,
N163,"keep, mark cited fact",carey2000,unknown,joints/cartilage.csv:37; joints/ligaments.csv:160,,2,unused:2,
N164,"keep, mark cited fact",cdc-normal-rom,unknown,measurements/h_joint_range_of_motion.csv:29-34,,6,unused:6,
N165,"keep, mark cited fact",chahla2018,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:10-15,,6,unused:6,
N166,"keep, mark cited fact",chang1999,unknown,measurements/h_sarcomere_lengths_in_situ.csv:36-38,,3,read by test:3,
N167,"keep, mark cited fact",chen1987,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:10,,1,unused:1,
N168,"keep, mark cited fact",cheng2000,closed,measurements/g_multi_segment_inertia_round3.csv:270,,1,register:1,
N169,"keep, mark cited fact",cho2011,unknown,"measurements/i_elbow_attachment_footprints.csv:31-35,39; measurements/i_elbow_body_targets.csv:26-27",,8,unused:8,
N170,"keep, mark cited fact",choi2016,unknown,measurements/k_multi_fat_mechanical_effects_r9.csv:36,,1,unused:1,
N171,"keep, mark cited fact",chung1986,unknown,measurements/h_joint_range_of_motion.csv:69-72,,4,register:4,
N172,"keep, mark cited fact",ciccotti2009,unknown,measurements/i_elbow_ligament_geometry.csv:68,,1,unused:1,
N173,"keep, mark cited fact",ciccotti2014,closed,measurements/i_elbow_ligament_geometry.csv:46,,1,register:1,
N174,"keep, mark cited fact",clauser1969,unknown,measurements/g_clauser1969_arm_segment_ratios.csv:2-15; measurements/g_multi_arm_fat_composition_r9.csv:63; measurements/g_multi_arm_subcutaneous_fat_r9.csv:79-80,,17,unused:10 register:7,
N175,"keep, mark cited fact",cohen2007,closed,measurements/i_elbow_ligament_material.csv:80,,1,unused:1,
N176,"keep, mark cited fact",cohen2008,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:63-64,,2,unused:2,
N177,"keep, mark cited fact",comley2010,closed,measurements/k_multi_adipose_mechanics_r9b.csv:35-39,,5,unused:5,
N178,"keep, mark cited fact",comley2012,closed,measurements/k_multi_adipose_mechanics_r9b.csv:25-34,,10,unused:10,
N179,"keep, mark cited fact",crisco2011,unknown,measurements/h_joint_axes_and_frames.csv:56; measurements/h_joint_range_of_motion.csv:77,,2,read by test:1 unused:1,
N180,"keep, mark cited fact",cromie2013,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv:2-8,,7,unused:4 register:2 spec:1,
N181,"keep, mark cited fact",curtis2006,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:36,,1,unused:1,
N182,"keep, mark cited fact",cutti2005,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:27,,1,unused:1,
N183,"keep, mark cited fact",cutti2006,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:28,,1,unused:1,
N184,"keep, mark cited fact",dantona2003,unknown,measurements/e_multi_specific_tension_by_method_round3.csv:74-77,,4,unused:3 register:1,
N185,"keep, mark cited fact",davidson1995,unknown,measurements/i_elbow_ligament_geometry.csv:91,,1,unused:1,
N186,"keep, mark cited fact",deland1987,unknown,measurements/h_joint_axes_and_frames.csv:35,,1,read by test:1,
N187,"keep, mark cited fact",deleva1996,closed,measurements/g_deleva1996_tables1_2_arm_landmarks.csv:18-19,,2,unused:2,
N188,"keep, mark cited fact",delp1996,closed,"measurements/c_delp1996_wrist_isometric_moments.csv:2-5,12-14",,7,read by test:7,
N189,"keep, mark cited fact",dhaher2010,unknown,"measurements/i_elbow_cartilage.csv:34; measurements/i_elbow_ligament_material.csv:50,54-55",,4,unused:4,
N190,"keep, mark cited fact",dharma2021,closed,measurements/k_multi_adipose_mechanics_r9b.csv:71-72,,2,unused:2,
N191,"keep, mark cited fact",diridollou2000,unknown,measurements/k_multi_skin_r10a.csv:5-6,,2,unused:2,
N192,"keep, mark cited fact",dirim2008,unknown,measurements/i_elbow_attachment_footprints.csv:40,,1,unused:1,
N193,"keep, mark cited fact",draghi2012,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:5,,1,unused:1,
N194,"keep, mark cited fact",dragisic2025,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:74-80; measurements/k_multi_aponeuroses_origins_r10a.csv:31-33,,10,unused:10,
N195,"keep, mark cited fact",duck2003,unknown,measurements/h_joint_axes_and_frames.csv:32,,1,read by test:1,
N196,"keep, mark cited fact",dugas2002,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:37,,1,unused:1,
N197,"keep, mark cited fact",dugas2007,unknown,joints/ligaments.csv:35-37,,3,register:2 unused:1,
N198,"keep, mark cited fact",dumas2017,closed,measurements/g_multi_wobbling_mass_r9.csv:37; measurements/k_multi_fat_in_models_r9.csv:95-96,,3,unused:3,
N199,"keep, mark cited fact",dunning2001,unknown,joints/stability.csv:22,,1,unused:1,
N200,"keep, mark cited fact",eames2007,unknown,measurements/i_elbow_attachment_footprints.csv:38,,1,unused:1,
N201,"keep, mark cited fact",eby2015,closed,measurements/f_multi_muscle_tendon_elastography_round3.csv:10,,1,register:1,
N202,"keep, mark cited fact",eckstein1995,unknown,joints/joint_geometry.csv:31,,1,unused:1,
N203,"keep, mark cited fact",edwards2018,unknown,measurements/i_elbow_ligament_geometry.csv:113; measurements/i_multi_elbow_ligament_geometry_round3.csv:25-28,,5,register:3 unused:2,
N204,"keep, mark cited fact",elkins2011,unknown,measurements/i_elbow_ligament_material.csv:78,,1,unused:1,
N205,"keep, mark cited fact",ellis2006,closed,measurements/i_elbow_ligament_material.csv:28-32,,5,register:5,
N206,"keep, mark cited fact",eng2014,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:44,,1,unused:1,
N207,"keep, mark cited fact",eng2018,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:50,,1,unused:1,
N208,"keep, mark cited fact",ericson2003,unknown,joints/joint_geometry.csv:12; measurements/h_joint_axes_and_frames.csv:30-31,,3,read by test:2 unused:1,
N209,"keep, mark cited fact",erskine2009,closed,measurements/e_multi_specific_tension_by_method_round3.csv:79-80,,2,register:1 unused:1,
N210,"keep, mark cited fact",erskine2011,unknown,measurements/e_multi_specific_tension_by_method_round3.csv:81,,1,register:1,
N211,"keep, mark cited fact",escoffier1989,unknown,measurements/k_multi_skin_r10a.csv:14,,1,unused:1,
N212,"keep, mark cited fact",ettema1998,closed,measurements/i_elbow_body_targets.csv:3,,1,unused:1,
N213,"keep, mark cited fact",fan2019,unknown,measurements/h_multi_forearm_wrist_ranges_round3.csv:19-24,,6,unused:6,
N214,"keep, mark cited fact",farrow2011,unknown,"measurements/i_elbow_ligament_geometry.csv:61-62,64",,3,unused:3,
N215,"keep, mark cited fact",fede2018,unknown,measurements/k_multi_skin_fascia_mechanics_r9.csv:23,,1,unused:1,
N216,"keep, mark cited fact",ferreira2017,closed,measurements/i_elbow_ligament_validation.csv:95,,1,unused:1,
N217,"keep, mark cited fact",festenschrier2018,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:39,,1,unused:1,
N218,"keep, mark cited fact",filius2014,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:38,,1,unused:1,
N219,"keep, mark cited fact",fisk2007thesis,closed,joints/models.csv:57,,1,unused:1,
N220,"keep, mark cited fact",fisk2009,unknown,joints/models.csv:29,,1,unused:1,
N221,"keep, mark cited fact",floris1998,unknown,joints/stability.csv:13-15,,3,unused:3,
N222,"keep, mark cited fact",flynn2011,closed,measurements/k_multi_skin_fascia_mechanics_r9.csv:7,,1,unused:1,
N223,"keep, mark cited fact",flynn2011b,closed,measurements/k_multi_skin_fascia_mechanics_r9.csv:8,,1,unused:1,
N224,"keep, mark cited fact",fogg2009,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:93,,1,unused:1,
N225,"keep, mark cited fact",forster1999,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:26,,1,unused:1,
N226,"keep, mark cited fact",forthman2008,unknown,measurements/i_elbow_attachment_footprints.csv:25-27; measurements/i_elbow_body_targets.csv:26,,4,unused:4,
N227,"keep, mark cited fact",france2024,closed,measurements/i_elbow_joint_space_and_load_share.csv:13,,1,register:1,
N228,"keep, mark cited fact",frangiamore2018,unknown,joints/ligaments.csv:146,,1,register:1,
N229,"keep, mark cited fact",freylaw2012,closed,measurements/c_freylaw2012_table1_subjects.csv:2-3,,2,read by test:2,
N230,"keep, mark cited fact",friden1998,unknown,"measurements/h_sarcomere_lengths_in_situ.csv:14,33",,2,read by test:2,
N231,"keep, mark cited fact",friden2001-br,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:26,,1,unused:1,
N232,"keep, mark cited fact",fujita1995,closed,measurements/i_elbow_ligament_geometry.csv:204,,1,unused:1,
N233,"keep, mark cited fact",fukuda2024,mixed,measurements/f_multi_arm_muscle_image_datasets.csv:2-9,,8,unused:8,
N234,"keep, mark cited fact",fukunaga2001,unknown,measurements/e_multi_specific_tension_by_method_round3.csv:94-95,,2,register:1 unused:1,
N235,"keep, mark cited fact",fung2009,unknown,measurements/b_multi_fibre_arrangement_r10b.csv:62-64,,3,unused:3,
N236,"keep, mark cited fact",fuss1991,unknown,joints/ligaments.csv:147,,1,unused:1,
N237,"keep, mark cited fact",gabriel2004,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:21,,1,unused:1,
N238,"keep, mark cited fact",gallagher2014,unknown,measurements/g_multi_arm_fat_distribution_r9b.csv:56-57,,2,unused:2,
N239,"keep, mark cited fact",gallay1993,unknown,measurements/i_elbow_ligament_geometry.csv:111,,1,unused:1,
N240,"keep, mark cited fact",gao2008,unknown,measurements/k_multi_muscle_sliding_r10a.csv:11-12,,2,unused:2,
N241,"keep, mark cited fact",garner2001,unknown,measurements/h_latissimus_dorsi_seth2019.csv:36,,1,read by test:1,
N242,"keep, mark cited fact",gedailovich2023,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:31,,1,unused:1,
N243,"keep, mark cited fact",geerligs2010,closed,measurements/k_multi_adipose_mechanics_r9.csv:2-10; measurements/k_multi_skin_fascia_mechanics_r9.csv:9,,10,unused:9 crate:1,
N244,"keep, mark cited fact",gefen2007,closed,measurements/k_multi_adipose_mechanics_r9.csv:28-30,,3,unused:3,
N245,"keep, mark cited fact",gerling2013,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv:37-38,,2,unused:1 register:1,
N246,"keep, mark cited fact",giannicola2016,closed,measurements/i_elbow_cartilage_thickness_in_vivo.csv:2,,1,register:1,
N247,"keep, mark cited fact",giannicola2017,unknown,joints/cartilage.csv:34; joints/joint_geometry.csv:24,,2,unused:2,
N248,"keep, mark cited fact",gibney2010,mixed,measurements/g_multi_arm_subcutaneous_fat_r9.csv:67-76,,10,unused:10,
N249,"keep, mark cited fact",gillies2011,unknown,measurements/k_multi_muscle_sliding_r10a.csv:2-4,,3,unused:3,
N250,"keep, mark cited fact",gilliver2009,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:62,,1,read by test:1,
N251,"keep, mark cited fact",gittoes2006,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:31,,1,unused:1,
N252,"keep, mark cited fact",gittoes2006jab,closed,measurements/k_multi_fat_in_models_r9.csv:97,,1,unused:1,
N253,"keep, mark cited fact",goel1982,unknown,joints/joint_geometry.csv:30,,1,unused:1,
N254,"keep, mark cited fact",gokhin2012,closed,measurements/e_multi_muscle_dynamics_human_round3.csv:41-44,,4,read by test:4,
N255,"keep, mark cited fact",gollapudi2009,unknown,measurements/h_sarcomere_lengths_in_situ.csv:34,,1,read by test:1,
N256,"keep, mark cited fact",goodpaster2001,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:32-34,,3,unused:3,
N257,"keep, mark cited fact",goren2010,closed,measurements/i_multi_elbow_ligament_geometry_round3.csv:6-8,,3,register:2 unused:1,
N258,"keep, mark cited fact",graham2026,closed,measurements/i_multi_elbow_ligament_geometry_round3.csv:9,,1,unused:1,
N259,"keep, mark cited fact",graichen2000,unknown,joints/cartilage.csv:11,,1,unused:1,
N260,"keep, mark cited fact",greenbaum1999,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:19; measurements/k_multi_aponeuroses_origins_r10a.csv:28,,2,unused:2,
N261,"keep, mark cited fact",hackl2016,unknown,joints/ligaments.csv:150,,1,unused:1,
N262,"keep, mark cited fact",hallock2018,closed,measurements/f_hallock2018_biceps_csa_deformation.csv:2,,1,read by test (ignored test only):1,
N263,"keep, mark cited fact",hamming2012,unknown,measurements/k_multi_fat_mechanical_effects_r9.csv:18-26,,9,unused:9,
N264,"keep, mark cited fact",handling2010,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:15; measurements/i_multi_arm_muscle_footprints_r10b.csv:31,,2,unused:2,
N265,"keep, mark cited fact",hannouche1999,closed,measurements/i_elbow_ligament_geometry.csv:190,,1,unused:1,
N266,"keep, mark cited fact",hauraix2015,unknown,measurements/e_multi_force_velocity_parameters.csv:7,,1,unused:1,
N267,"keep, mark cited fact",hendriks2006,unknown,measurements/k_multi_skin_r10a.csv:8,,1,unused:1,
N268,"keep, mark cited fact",henninger2019,unknown,measurements/i_elbow_ligament_material.csv:62-65,,4,unused:2 register:2,
N269,"keep, mark cited fact",herbert1995,unknown,measurements/f_herbert1995_brachialis_pennation.csv:2-3,,2,register:2,
N270,"keep, mark cited fact",herlin2015,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:26,,1,unused:1,
N271,"keep, mark cited fact",heroux2021,unknown,measurements/k_multi_muscle_sliding_r10a.csv:27,,1,unused:1,
N272,"keep, mark cited fact",hertel2002,unknown,measurements/h_joint_axes_and_frames.csv:62,,1,read by test:1,
N273,"keep, mark cited fact",hewitt2001,closed,measurements/i_elbow_ligament_material.csv:76-77,,2,register:1 unused:1,
N274,"keep, mark cited fact",hodges2003,unknown,measurements/f_hodges2003_ultrasound_sensitivity.csv:2-3,,2,test:2,
N275,"keep, mark cited fact",hoffmann2020,closed,measurements/i_elbow_fe_muscle_models.csv:48-49,,2,unused:2,
N276,"keep, mark cited fact",hogan1994,unknown,measurements/i_elbow_ligament_geometry.csv:107; measurements/i_elbow_ligament_material.csv:79,,2,unused:2,
N277,"keep, mark cited fact",hollister1994,unknown,measurements/h_joint_axes_and_frames.csv:44,,1,read by test:1,
N278,"keep, mark cited fact",holzbaur2005,closed,"measurements/b_holzbaur2005_average_moment_arm_definition.csv:3,8-11; measurements/b_specific_tension_used_by_models.csv:2-3; measurements/h_shoulder_rhythm_models.csv:20-21",,9,unused:7 read by test:2,
N279,"keep, mark cited fact",holzbaur2007mom,closed,measurements/c_holzbaur2007mom_text_values.csv:2-15,,14,register:5 book:5 unused:4,
N280,"keep, mark cited fact",holzbaur2007vol,closed,measurements/g_holzbaur2007vol_text_scaling_values.csv:2-21,,20,register:9 unused:8 book:2 spec:1,
N281,"keep, mark cited fact",hotchkiss1987,unknown,joints/stability.csv:17,,1,book:1,
N282,"keep, mark cited fact",huang2005,unknown,joints/cartilage.csv:19-23; measurements/i_multi_cartilage_ligament_moduli_round3.csv:5-6,,7,unused:6 register:1,
N283,"keep, mark cited fact",huang2013,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:10,,1,unused:1,
N284,"keep, mark cited fact",husarik2010,unknown,"measurements/i_elbow_ligament_geometry.csv:50-51,170-172",,5,register:5,
N285,"keep, mark cited fact",hutchinson2008,unknown,measurements/i_elbow_attachment_footprints.csv:28-30; measurements/i_elbow_body_targets.csv:26,,4,unused:4,
N286,"keep, mark cited fact",hwang2004,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:94,,1,unused:1,
N287,"keep, mark cited fact",hwang2018,closed,measurements/i_elbow_joint_space_and_load_share.csv:14,,1,unused:1,
N288,"keep, mark cited fact",iannotti1992,unknown,measurements/h_joint_axes_and_frames.csv:61,,1,read by test:1,
N289,"keep, mark cited fact",idler2006,unknown,measurements/d_multi_tendon_failure.csv:4-5; measurements/d_multi_tendon_properties.csv:29,,3,unused:2 read by test:1,
N290,"keep, mark cited fact",ilayperuma2016,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:27,,1,unused:1,
N291,"keep, mark cited fact",imatani1999,closed,measurements/i_elbow_ligament_geometry.csv:188,,1,unused:1,
N292,"keep, mark cited fact",ivanov2026,unknown,measurements/f_multi_muscle_tendon_elastography_round3.csv:26,,1,register:1,
N293,"keep, mark cited fact",iwamoto2006,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:42,,1,unused:1,
N294,"keep, mark cited fact",jackson2016,unknown,measurements/i_elbow_ligament_geometry.csv:69,,1,unused:1,
N295,"keep, mark cited fact",jacobson2014,unknown,measurements/i_multi_elbow_ligament_geometry_round3.csv:46-48,,3,unused:2 register:1,
N296,"keep, mark cited fact",jarrett2012,unknown,measurements/i_elbow_attachment_footprints.csv:36-37,,2,unused:2,
N297,"keep, mark cited fact",jenkins2021,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:32,,1,unused:1,
N298,"keep, mark cited fact",jones2015,unknown,joints/cartilage.csv:24-25,,2,unused:2,
N299,"keep, mark cited fact",jordan2019,closed,measurements/i_elbow_ligament_material.csv:15-16,,2,register:2,
N300,"keep, mark cited fact",jordan2022,closed,measurements/i_elbow_ligament_material.csv:12-14,,3,unused:2 register:1,
N301,"keep, mark cited fact",joshi2024,unknown,measurements/b_multi_fibre_arrangement_r10b.csv:68,,1,unused:1,
N302,"keep, mark cited fact",juliar2020,closed,"measurements/k_multi_adipose_mechanics_r9b.csv:55,57",,2,unused:2,
N303,"keep, mark cited fact",kacena-merrell2026,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:65-69,,5,unused:5,
N304,"keep, mark cited fact",kahmann2023,unknown,measurements/i_elbow_fe_ligament_models.csv:89,,1,register:1,
N305,"keep, mark cited fact",kamineni2004,unknown,measurements/i_elbow_ligament_geometry.csv:70,,1,unused:1,
N306,"keep, mark cited fact",kamineni2024,closed,measurements/i_elbow_attachment_footprints.csv:70-74,,5,unused:5,
N307,"keep, mark cited fact",keenan2009,unknown,measurements/i_elbow_cartilage.csv:27-29,,3,unused:2 register:1,
N308,"keep, mark cited fact",keener2010,unknown,measurements/i_elbow_attachment_footprints.csv:53-58; measurements/i_elbow_body_targets.csv:31,,7,unused:7,
N309,"keep, mark cited fact",ker1981,unknown,measurements/d_multi_tendon_properties.csv:15,,1,read by test:1,
N310,"keep, mark cited fact",kholinne2021,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:19,,1,unused:1,
N311,"keep, mark cited fact",kim2002,unknown,"measurements/i_elbow_ligament_geometry.csv:134-139,205",,7,register:6 unused:1,
N312,"keep, mark cited fact",kim2007-ssp,unknown,measurements/b_multi_fibre_arrangement_r10b.csv:61,,1,unused:1,
N313,"keep, mark cited fact",kimata2019,unknown,measurements/i_elbow_ligament_geometry.csv:71,,1,unused:1,
N314,"keep, mark cited fact",kimmiller2016,unknown,joints/joint_geometry.csv:29; joints/models.csv:59,,2,book:2,
N315,"keep, mark cited fact",king2001,unknown,joints/joint_geometry.csv:21,,1,unused:1,
N316,"keep, mark cited fact",klein1999,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:43,,1,unused:1,
N317,"keep, mark cited fact",klein2001,closed,measurements/e_multi_specific_tension_by_method_round3.csv:91-92,,2,register:1 unused:1,
N318,"keep, mark cited fact",klein2007,closed,measurements/d_multi_tendon_failure.csv:3,,1,book:1,
N319,"keep, mark cited fact",kleinbreteler1999,unknown,measurements/h_latissimus_dorsi_seth2019.csv:35; measurements/h_sarcomere_lengths_in_situ.csv:39,,2,read by test:2,
N320,"keep, mark cited fact",klepps2004,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:42,,1,unused:1,
N321,"keep, mark cited fact",knaus2022,closed,measurements/i_elbow_fe_muscle_models.csv:24-25,,2,unused:2,
N322,"keep, mark cited fact",kobayashi2023,unknown,measurements/f_multi_muscle_tendon_elastography_round3.csv:20,,1,register:1,
N323,"keep, mark cited fact",koh2006,unknown,"measurements/i_elbow_attachment_footprints.csv:85,87",,2,register:2,
N324,"keep, mark cited fact",koh2017,unknown,measurements/g_multi_arm_fat_distribution_r9b.csv:85-86,,2,unused:2,
N325,"keep, mark cited fact",kreulen2003,unknown,measurements/k_multi_muscle_sliding_r10a.csv:15,,1,unused:1,
N326,"keep, mark cited fact",kuechle1997,closed,measurements/h_multi_sarcomere_and_latissimus_round3.csv:53,,1,unused:1,
N327,"keep, mark cited fact",kusins2016,unknown,joints/models.csv:32,,1,unused:1,
N328,"keep, mark cited fact",lancerotto2011,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:21-23,,3,unused:3,
N329,"keep, mark cited fact",landa2009,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:13,,1,unused:1,
N330,"keep, mark cited fact",langenderfer2004,unknown,measurements/h_sarcomere_lengths_in_situ.csv:40,,1,read by test:1,
N331,"keep, mark cited fact",langohr2015,closed,measurements/i_elbow_fe_ligament_models.csv:90,,1,unused:1,
N332,"keep, mark cited fact",lanting2013,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:9,,1,unused:1,
N333,"keep, mark cited fact",larsson1993,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:61; measurements/e_multi_specific_tension_by_method_round3.csv:96-97,,3,unused:2 read by test:1,
N334,"keep, mark cited fact",laurent2007,unknown,measurements/k_multi_skin_r10a.csv:4,,1,unused:1,
N335,"keep, mark cited fact",lee2008,closed,measurements/i_elbow_ligament_validation.csv:99,,1,unused:1,
N336,"keep, mark cited fact",lee2015-pa,unknown,measurements/b_multi_fibre_arrangement_r10b.csv:67,,1,unused:1,
N337,"keep, mark cited fact",lee2016mra,closed,measurements/i_elbow_joint_space_and_load_share.csv:2-3,,2,register:2,
N338,"keep, mark cited fact",leijnse2008,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:62,,1,unused:1,
N339,"keep, mark cited fact",leitner2017,unknown,measurements/g_multi_arm_fat_distribution_r9b.csv:99-101,,3,unused:3,
N340,"keep, mark cited fact",levasseur2022,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:47; measurements/k_multi_aponeuroses_origins_r10a.csv:14,,2,unused:2,
N341,"keep, mark cited fact",levin2004,closed,measurements/i_elbow_ligament_validation.csv:98,,1,unused:1,
N342,"keep, mark cited fact",lieber1994,unknown,"measurements/h_sarcomere_lengths_in_situ.csv:2-6,27-30",,9,read by test:9,
N343,"keep, mark cited fact",lieber1996fcu,unknown,measurements/h_sarcomere_lengths_in_situ.csv:12-13,,2,read by test:2,
N344,"keep, mark cited fact",lieber1997fcu,unknown,measurements/h_sarcomere_lengths_in_situ.csv:10-11,,2,read by test:2,
N345,"keep, mark cited fact",lieber1997jeb,unknown,measurements/h_sarcomere_lengths_in_situ.csv:7-8,,2,read by test:2,
N346,"keep, mark cited fact",lieber2003,unknown,measurements/k_multi_muscle_sliding_r10a.csv:5,,1,unused:1,
N347,"keep, mark cited fact",lieber2005br,unknown,measurements/h_sarcomere_lengths_in_situ.csv:15-16,,2,read by test:2,
N348,"keep, mark cited fact",lieber2025,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:55-57,,3,read by test:3,
N349,"keep, mark cited fact",linderganz2007,closed,measurements/k_multi_fat_in_models_r9.csv:92-93,,2,unused:2,
N350,"keep, mark cited fact",ljung1999,unknown,measurements/h_sarcomere_lengths_in_situ.csv:9,,1,read by test:1,
N351,"keep, mark cited fact",london1981,unknown,joints/joint_geometry.csv:13; measurements/h_joint_axes_and_frames.csv:19,,2,unused:1 read by test:1,
N352,"keep, mark cited fact",loren1995,unknown,measurements/d_multi_tendon_properties.csv:12-13; measurements/e_multi_specific_tension.csv:15,,3,read by test:2 register:1,
N353,"keep, mark cited fact",ludewig2009,closed,"measurements/h_shoulder_rhythm_measured.csv:39,41-52",,13,unused:13,
N354,"keep, mark cited fact",luhmann2022,unknown,"measurements/i_elbow_ligament_geometry.csv:81,100; measurements/i_elbow_ligament_material.csv:21",,3,unused:3,
N355,"keep, mark cited fact",lujan2007,closed,measurements/i_elbow_ligament_material.csv:56-57,,2,register:1 spec:1,
N356,"keep, mark cited fact",luo2024,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:25,,1,unused:1,
N357,"keep, mark cited fact",maas2019,unknown,measurements/k_multi_muscle_sliding_r10a.csv:23,,1,unused:1,
N358,"keep, mark cited fact",maganaris1999,unknown,measurements/d_multi_tendon_properties.csv:2-4,,3,read by test:3,
N359,"keep, mark cited fact",maganaris2001,unknown,measurements/e_multi_specific_tension.csv:6-9,,4,unused:4,
N360,"keep, mark cited fact",maganaris2002,unknown,measurements/d_multi_tendon_properties.csv:5-7,,3,read by test:3,
N361,"keep, mark cited fact",magnusson2001,unknown,measurements/d_multi_tendon_properties.csv:8-9,,2,read by test:2,
N362,"keep, mark cited fact",magnusson2003,unknown,measurements/d_multi_tendon_properties.csv:10-11,,2,read by test:2,
N363,"keep, mark cited fact",malone2015,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:23,,1,unused:1,
N364,"keep, mark cited fact",manson2000,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:20,,1,unused:1,
N365,"keep, mark cited fact",marfelljones1984,closed,"measurements/g_multi_arm_fat_composition_r9.csv:34,41,48,55,57-62; measurements/g_multi_arm_subcutaneous_fat_r9.csv:86-87",,12,unused:12,
N366,"keep, mark cited fact",markman1987,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:30,,1,unused:1,
N367,"keep, mark cited fact",markolf1998,unknown,joints/joint_geometry.csv:26-27,,2,unused:2,
N368,"keep, mark cited fact",markolf2000,closed,measurements/i_elbow_joint_space_and_load_share.csv:4-6,,3,register:2 unused:1,
N369,"keep, mark cited fact",martin1958,unknown,"measurements/i_elbow_ligament_geometry.csv:145,147-151",,6,unused:6,
N370,"keep, mark cited fact",martin1994,closed,measurements/k_multi_adipose_mechanics_r9.csv:44,,1,unused:1,
N371,"keep, mark cited fact",masters2022,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:30,,1,unused:1,
N372,"keep, mark cited fact",mathers2016,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:34,,1,unused:1,
N373,"keep, mark cited fact",matrangola2008,unknown,measurements/k_multi_fat_mechanical_effects_r9.csv:8-9,,2,unused:2,
N374,"keep, mark cited fact",matsuki2010,unknown,measurements/h_joint_axes_and_frames.csv:46,,1,read by test:1,
N375,"keep, mark cited fact",matsuura2021,closed,measurements/i_elbow_ligament_validation.csv:94,,1,register:1,
N376,"keep, mark cited fact",matsuzawa2021,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:81,,1,unused:1,
N377,"keep, mark cited fact",mazzocca2007,unknown,measurements/i_elbow_attachment_footprints.csv:22-24,,3,unused:3,
N378,"keep, mark cited fact",mcclure2001,unknown,measurements/h_shoulder_rhythm_measured.csv:165-168,,4,unused:4,
N379,"keep, mark cited fact",mcginley2004,closed,measurements/i_elbow_ligament_geometry.csv:198-199,,2,unused:2,
N380,"keep, mark cited fact",mcgough1996,unknown,measurements/d_multi_tendon_failure.csv:2; measurements/d_multi_tendon_properties.csv:19-22,,5,read by test:4 unused:1,
N381,"keep, mark cited fact",mercer2007,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:13,,1,unused:1,
N382,"keep, mark cited fact",merz1997,closed,measurements/i_elbow_fe_ligament_models.csv:103,,1,unused:1,
N383,"keep, mark cited fact",meskers1998,unknown,measurements/h_joint_axes_and_frames.csv:59,,1,read by test:1,
N384,"keep, mark cited fact",meyer2011,unknown,measurements/k_multi_muscle_sliding_r10a.csv:6,,1,unused:1,
N385,"keep, mark cited fact",millard2013,closed,measurements/e_multi_activation_time_constants.csv:4-7; measurements/e_multi_force_velocity_parameters.csv:4-6,,7,register:5 unused:2,
N386,"keep, mark cited fact",miyake2012,unknown,measurements/i_elbow_ligament_geometry.csv:65,,1,unused:1,
N387,"keep, mark cited fact",mizukoshi2021,closed,measurements/k_multi_adipose_mechanics_r9b.csv:70,,1,unused:1,
N388,"keep, mark cited fact",mochizuki2008,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:38,,1,unused:1,
N389,"keep, mark cited fact",moore2010,unknown,measurements/i_elbow_ligament_material.csv:66-71,,6,register:5 unused:1,
N390,"keep, mark cited fact",mordhorst2015,closed,measurements/k_multi_fat_in_models_r9.csv:62-64,,3,unused:3,
N391,"keep, mark cited fact",morgan2006,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:41,,1,unused:1,
N392,"keep, mark cited fact",moritomo2007,unknown,joints/ligaments.csv:149,,1,unused:1,
N393,"keep, mark cited fact",moritomo2009,unknown,joints/ligaments.csv:130,,1,unused:1,
N394,"keep, mark cited fact",morrey1976,unknown,joints/joint_geometry.csv:14; measurements/h_joint_axes_and_frames.csv:20,,2,unused:1 read by test:1,
N395,"keep, mark cited fact",morrey1983,unknown,joints/stability.csv:2-7,,6,book:5 unused:1,
N396,"keep, mark cited fact",morrey1985,unknown,"joints/ligaments.csv:42-44,148",,4,unused:3 book:1,
N397,"keep, mark cited fact",morrey1988,unknown,joints/joint_geometry.csv:28,,1,unused:1,
N398,"keep, mark cited fact",morrey1991,unknown,joints/stability.csv:18,,1,unused:1,
N399,"keep, mark cited fact",morse2005,closed,measurements/e_multi_specific_tension_by_method_round3.csv:88,,1,unused:1,
N400,"keep, mark cited fact",morse2008,closed,measurements/e_multi_specific_tension_by_method_round3.csv:89-90,,2,register:2,
N401,"keep, mark cited fact",murata2008,unknown,"measurements/i_elbow_body_targets.csv:19,32",,2,unused:2,
N402,"keep, mark cited fact",murray1995,closed,measurements/a_murray1995_text_values.csv:2-30,,29,unused:20 spec:4 register:4 book:1,
N403,"keep, mark cited fact",murray2000,closed,"measurements/a_murray2000_text_values.csv:2-23; measurements/b_specific_tension_used_by_models.csv:7; measurements/i_elbow_body_targets.csv:2,4-8,12,18",,31,read by test:23 unused:8,
N404,"keep, mark cited fact",murray2002,closed,"measurements/a_murray2002_scaling_relations.csv:2-18; measurements/a_murray2002_text_values.csv:2-12; measurements/i_elbow_body_targets.csv:2,4-8,13-15",,37,unused:34 book:1 register:1 spec:1,
N405,"keep, mark cited fact",murray2006,unknown,measurements/h_sarcomere_lengths_in_situ.csv:17,,1,read by test:1,
N406,"keep, mark cited fact",nagaoka2002,unknown,measurements/g_multi_segment_inertia_round3.csv:233-238,,6,register:4 unused:2,
N407,"keep, mark cited fact",nakajima2004,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:27,,1,unused:1,
N408,"keep, mark cited fact",nakamura1999,unknown,measurements/h_joint_axes_and_frames.csv:47,,1,read by test:1,
N409,"keep, mark cited fact",nakamura1999b,closed,measurements/i_elbow_ligament_geometry.csv:200,,1,unused:1,
N410,"keep, mark cited fact",nakamura2000,closed,measurements/i_elbow_ligament_geometry.csv:201,,1,unused:1,
N411,"keep, mark cited fact",narici1992,closed,measurements/e_multi_specific_tension_by_method_round3.csv:82-84,,3,unused:3,
N412,"keep, mark cited fact",nash2004,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:33,,1,unused:1,
N413,"keep, mark cited fact",nazarian2003,unknown,measurements/i_elbow_ligament_geometry.csv:47,,1,register:1,
N414,"keep, mark cited fact",nelson2016,closed,measurements/f_nelson2016_fascicle_length_vs_elbow.csv:2-5; measurements/i_elbow_body_targets.csv:18,,5,read by test:4 unused:1,
N415,"keep, mark cited fact",neu2001,unknown,measurements/h_joint_axes_and_frames.csv:53-54,,2,read by test:2,
N416,"keep, mark cited fact",nielsen1999,unknown,measurements/i_elbow_ligament_geometry.csv:112; measurements/i_elbow_ligament_material.csv:81,,2,unused:2,
N417,"keep, mark cited fact",nikooyan2011,unknown,"measurements/h_joint_axes_and_frames.csv:36-37,48-49; measurements/h_sarcomere_lengths_in_situ.csv:32",,5,read by test:5,
N418,"keep, mark cited fact",nimura2014,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:70-72; measurements/k_multi_aponeuroses_origins_r10a.csv:27,,4,unused:4,
N419,"keep, mark cited fact",noda2009,unknown,joints/ligaments.csv:125-129,,5,unused:5,
N420,"keep, mark cited fact",nordez2009,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:64,,1,read by test:1,
N421,"keep, mark cited fact",nowalk1991,unknown,joints/ligaments.csv:163,,1,unused:1,
N422,"keep, mark cited fact",obrien1990,unknown,joints/ligaments.csv:158,,1,unused:1,
N423,"keep, mark cited fact",obrien2010,unknown,measurements/e_multi_specific_tension.csv:10-13,,4,register:4,
N424,"keep, mark cited fact",ochi1999,unknown,measurements/i_elbow_ligament_geometry.csv:67,,1,unused:1,
N425,"keep, mark cited fact",ocran2025,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:16,,1,unused:1,
N426,"keep, mark cited fact",odriscoll1990,unknown,measurements/i_elbow_ligament_geometry.csv:108-109,,2,register:2,
N427,"keep, mark cited fact",odriscoll1992,unknown,measurements/i_elbow_ligament_geometry.csv:82,,1,unused:1,
N428,"keep, mark cited fact",ofuchi2001,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:11,,1,unused:1,
N429,"keep, mark cited fact",olsen1996,unknown,joints/ligaments.csv:151; joints/stability.csv:19-20,,3,unused:3,
N430,"keep, mark cited fact",ortizmiguel2021,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:15,,1,unused:1,
N431,"keep, mark cited fact",osamura2007,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:36-37,,2,unused:2,
N432,"keep, mark cited fact",otoshi2014,unknown,measurements/i_elbow_ligament_geometry.csv:90,,1,unused:1,
N433,"keep, mark cited fact",otte2002,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:52,,1,unused:1,
N434,"keep, mark cited fact",pacek2010,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:18,,1,unused:1,
N435,"keep, mark cited fact",palmer1985,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:41,,1,unused:1,
N436,"keep, mark cited fact",pan2019,unknown,"measurements/i_elbow_fe_ligament_models.csv:79-81,83-88",,9,unused:8 register:1,
N437,"keep, mark cited fact",pappas2002,closed,measurements/f_pappas2002_biceps_shortening.csv:6-8; measurements/f_pappas2002_subjects_architecture.csv:2; measurements/i_elbow_body_targets.csv:21-22,,6,read by test:3 unused:2 book:1,
N438,"keep, mark cited fact",paraskevas2004,unknown,measurements/h_joint_axes_and_frames.csv:40-41,,2,read by test:2,
N439,"keep, mark cited fact",park2019,closed,measurements/i_multi_elbow_muscle_footprints_round3.csv:2-3,,2,register:1 unused:1,
N440,"keep, mark cited fact",pereira2013,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:47,,1,unused:1,
N441,"keep, mark cited fact",persad2021,unknown,measurements/e_persad2021_gracilis_passive.csv:2-5,,4,register:2 unused:2,
N442,"keep, mark cited fact",persad2024,closed,"measurements/e_multi_specific_tension_by_method_round3.csv:2-4,14",,4,register:2 unused:2,
N443,"keep, mark cited fact",petre2011,unknown,measurements/d_multi_tendon_failure.csv:6,,1,unused:1,
N444,"keep, mark cited fact",pfaeffle1996,unknown,joints/ligaments.csv:119-123,,5,unused:5,
N445,"keep, mark cited fact",pfaeffle2000,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:5,,1,unused:1,
N446,"keep, mark cited fact",pfaeffle2005,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:3,,1,unused:1,
N447,"keep, mark cited fact",pfaeffle2006,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:4,,1,unused:1,
N448,"keep, mark cited fact",pfaeffle2006model,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:28,,1,unused:1,
N449,"keep, mark cited fact",poppen-walker-1976,unknown,measurements/h_shoulder_rhythm_measured.csv:174-175,,2,unused:2,
N450,"keep, mark cited fact",potu2016,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:39-41,,3,unused:3,
N451,"keep, mark cited fact",powell1984,closed,measurements/e_multi_specific_tension_by_method_round3.csv:98-99,,2,register:2,
N452,"keep, mark cited fact",prantil2012,unknown,"measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:19-22,35",,5,unused:5,
N453,"keep, mark cited fact",quapp1998,closed,measurements/i_elbow_ligament_material.csv:22-26,,5,unused:3 register:2,
N454,"keep, mark cited fact",querleux2002,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:34,,1,unused:1,
N455,"keep, mark cited fact",rabinowitz1994,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:8,,1,unused:1,
N456,"keep, mark cited fact",rahemi2015,closed,measurements/k_multi_fat_in_models_r9.csv:59-61,,3,unused:3,
N457,"keep, mark cited fact",rahman2016jor,unknown,joints/models.csv:28,,1,unused:1,
N458,"keep, mark cited fact",rahman2016mep,unknown,joints/models.csv:27,,1,unused:1,
N459,"keep, mark cited fact",rausch2019,unknown,measurements/i_elbow_ligament_geometry.csv:59-60,,2,register:1 unused:1,
N460,"keep, mark cited fact",ravichandiran2009,unknown,measurements/b_multi_fibre_arrangement_r10b.csv:65,,1,unused:1,
N461,"keep, mark cited fact",ravichandiran2012,unknown,measurements/b_multi_fibre_arrangement_r10b.csv:66,,1,unused:1,
N462,"keep, mark cited fact",reeves2004,closed,measurements/e_multi_specific_tension_by_method_round3.csv:85-87,,3,register:2 unused:1,
N463,"keep, mark cited fact",regan1991,unknown,joints/ligaments.csv:38-41,,4,unused:3 register:1,
N464,"keep, mark cited fact",rehorn-blemker-2010,closed,measurements/i_elbow_fe_muscle_models.csv:22-23,,2,unused:2,
N465,"keep, mark cited fact",reichel2013,unknown,joints/ligaments.csv:156,,1,unused:1,
N466,"keep, mark cited fact",rein2020,closed,measurements/i_elbow_ligament_geometry.csv:203,,1,unused:1,
N467,"keep, mark cited fact",reinhardt2016,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:49,,1,unused:1,
N468,"keep, mark cited fact",renani2017,unknown,joints/models.csv:31,,1,unused:1,
N469,"keep, mark cited fact",reynolds2024,closed,measurements/i_elbow_ligament_material.csv:20,,1,unused:1,
N470,"keep, mark cited fact",rispoli2009,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:40,,1,unused:1,
N471,"keep, mark cited fact",robertson2000,unknown,measurements/h_joint_axes_and_frames.csv:64,,1,read by test:1,
N472,"keep, mark cited fact",rohrle2017,unknown,measurements/i_elbow_fe_muscle_models.csv:40,,1,unused:1,
N473,"keep, mark cited fact",ross2020,unknown,measurements/k_multi_fat_mechanical_effects_r9.csv:50,,1,unused:1,
N474,"keep, mark cited fact",rudolph2019,unknown,measurements/k_multi_fat_layers_attachment_r9b.csv:35-37,,3,unused:3,
N475,"keep, mark cited fact",rudroff2008,unknown,measurements/f_rudroff2008_elbow_flexor_thickness_fatigue.csv:2-3,,2,read by test (ignored test only):2,
N476,"keep, mark cited fact",ryan2019,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:45,,1,unused:1,
N477,"keep, mark cited fact",ryu1991,unknown,measurements/h_joint_range_of_motion.csv:82-85,,4,unused:2 register:2,
N478,"keep, mark cited fact",sabo2011,unknown,joints/joint_geometry.csv:22-23,,2,unused:1 book:1,
N479,"keep, mark cited fact",saengsirinavin2022,closed,measurements/i_elbow_ligament_geometry.csv:186,,1,unused:1,
N480,"keep, mark cited fact",safran2005,unknown,joints/stability.csv:25,,1,book:1,
N481,"keep, mark cited fact",sakoma2011,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:90-91,,2,unused:2,
N482,"keep, mark cited fact",sanal2009b,closed,measurements/i_elbow_ligament_geometry.csv:192,,1,unused:1,
N483,"keep, mark cited fact",sanchez2015,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:7-14; measurements/h_multi_sarcomere_and_latissimus_round3.csv:26-28,,11,read by test:8 unused:2 register:1,
N484,"keep, mark cited fact",sarosi2026,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:32-38,,7,unused:7,
N485,"keep, mark cited fact",sasso2016,closed,measurements/k_multi_adipose_mechanics_r9b.csv:69,,1,unused:1,
N486,"keep, mark cited fact",saul2015,closed,measurements/b_specific_tension_used_by_models.csv:4; measurements/h_shoulder_rhythm_models.csv:26-28; measurements/k_multi_fat_in_models_r9.csv:86-88,,7,register:5 read by test:1 unused:1,
N487,"keep, mark cited fact",savelberg1992,unknown,joints/ligaments.csv:162,,1,unused:1,
N488,"keep, mark cited fact",schenck1994,unknown,joints/cartilage.csv:35,,1,unused:1,
N489,"keep, mark cited fact",schleich2017,unknown,joints/cartilage.csv:26-27,,2,unused:2,
N490,"keep, mark cited fact",schuind1991,unknown,joints/ligaments.csv:131-132,,2,unused:2,
N491,"keep, mark cited fact",segain2024,unknown,measurements/k_multi_fat_in_models_r9.csv:89-91,,3,unused:3,
N492,"keep, mark cited fact",seiler1995,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:7-8,,2,unused:2,
N493,"keep, mark cited fact",seki2002,unknown,joints/stability.csv:21; measurements/i_elbow_ligament_geometry.csv:191,,2,unused:2,
N494,"keep, mark cited fact",sendur2019,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:25-26,,2,unused:2,
N495,"keep, mark cited fact",sengeh2016,closed,measurements/k_multi_fat_in_models_r9.csv:54-55,,2,unused:2,
N496,"keep, mark cited fact",seo2008,closed,measurements/c_seo2008_wrist_strength_by_sex_and_grip.csv:2-5,,4,read by test:4,
N497,"keep, mark cited fact",sharifikia2018,closed,measurements/i_elbow_fe_ligament_models.csv:91,,1,unused:1,
N498,"keep, mark cited fact",shen2012,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:16-17,,2,unused:2,
N499,"keep, mark cited fact",shepard2001jbjs,closed,measurements/i_elbow_joint_space_and_load_share.csv:7-8,,2,register:2,
N500,"keep, mark cited fact",shepard2001jor,closed,measurements/i_elbow_joint_space_and_load_share.csv:9,,1,register:1,
N501,"keep, mark cited fact",shepherd1997,closed,measurements/i_elbow_cartilage.csv:30,,1,register:1,
N502,"keep, mark cited fact",shi2008,closed,measurements/i_elbow_in_vivo_leverage_thickness_passive.csv:8-9,,2,unused:2,
N503,"keep, mark cited fact",shiba1988,unknown,joints/joint_geometry.csv:18,,1,unused:1,
N504,"keep, mark cited fact",shimizu2020,closed,measurements/i_multi_elbow_ligament_geometry_round3.csv:52,,1,register:1,
N505,"keep, mark cited fact",shimura2016,unknown,measurements/i_elbow_ligament_geometry.csv:95,,1,register:1,
N506,"keep, mark cited fact",shirato2017,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:30,,1,unused:1,
N507,"keep, mark cited fact",shukla2016,unknown,measurements/i_elbow_ligament_geometry.csv:79,,1,unused:1,
N508,"keep, mark cited fact",siebert2014,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:42,,1,unused:1,
N509,"keep, mark cited fact",siebert2016,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:43,,1,unused:1,
N510,"keep, mark cited fact",skaf1999,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:2-4,,3,unused:3,
N511,"keep, mark cited fact",skahen1997,unknown,joints/ligaments.csv:124,,1,unused:1,
N512,"keep, mark cited fact",smart2018a,unknown,measurements/d_multi_tendon_properties.csv:23-24,,2,read by test:2,
N513,"keep, mark cited fact",smart2018b,unknown,measurements/d_multi_tendon_properties.csv:25,,1,read by test:1,
N514,"keep, mark cited fact",smeulders2005,unknown,measurements/k_multi_muscle_sliding_r10a.csv:17,,1,unused:1,
N515,"keep, mark cited fact",smith2008,unknown,joints/ligaments.csv:159,,1,unused:1,
N516,"keep, mark cited fact",smith2019,closed,measurements/i_elbow_ligament_material.csv:2-5,,4,register:4,
N517,"keep, mark cited fact",smithson2021,closed,measurements/i_elbow_joint_space_and_load_share.csv:11-12,,2,register:1 unused:1,
N518,"keep, mark cited fact",snoeck2021,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:9-12,,4,unused:4,
N519,"keep, mark cited fact",sojbjerg1987,unknown,joints/stability.csv:16,,1,unused:1,
N520,"keep, mark cited fact",sommer1980,unknown,measurements/h_joint_axes_and_frames.csv:55,,1,read by test:1,
N521,"keep, mark cited fact",sommer2013fat,closed,measurements/k_multi_adipose_mechanics_r9b.csv:8-18,,11,unused:11,
N522,"keep, mark cited fact",soslowsky1994,unknown,joints/ligaments.csv:161,,1,unused:1,
N523,"keep, mark cited fact",spinner1970,unknown,measurements/i_elbow_ligament_geometry.csv:166-169,,4,unused:4,
N524,"keep, mark cited fact",spratley2009thesis,closed,joints/models.csv:58,,1,unused:1,
N525,"keep, mark cited fact",spratley2011,unknown,joints/models.csv:60; joints/stability.csv:30,,2,unused:2,
N526,"keep, mark cited fact",sprenger2015thesis,closed,measurements/i_elbow_body_targets.csv:12; measurements/i_elbow_fe_muscle_models.csv:27-39,,14,unused:13 register:1,
N527,"keep, mark cited fact",springer1998,unknown,joints/cartilage.csv:12-13,,2,unused:2,
N528,"keep, mark cited fact",srinivasan2007,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:63,,1,read by test:1,
N529,"keep, mark cited fact",stecco2007ins,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:13,,1,unused:1,
N530,"keep, mark cited fact",stecco2008exp,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:12,,1,unused:1,
N531,"keep, mark cited fact",stecco2008hist,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:9,,1,unused:1,
N532,"keep, mark cited fact",stecco2009,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:10-11,,2,unused:2,
N533,"keep, mark cited fact",stecco2009pl,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:14,,1,unused:1,
N534,"keep, mark cited fact",stecco2014,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:41,,1,unused:1,
N535,"keep, mark cited fact",stewart2009,closed,measurements/i_elbow_ligament_geometry.csv:173-174,,2,register:2,
N536,"keep, mark cited fact",stokdijk1999,unknown,measurements/h_joint_axes_and_frames.csv:33-34,,2,read by test:2,
N537,"keep, mark cited fact",stokdijk2000,unknown,measurements/h_joint_axes_and_frames.csv:60,,1,read by test:1,
N538,"keep, mark cited fact",stutzig2019,closed,measurements/k_multi_fat_mechanical_effects_r9.csv:44,,1,unused:1,
N539,"keep, mark cited fact",stylianou2021,unknown,joints/cartilage.csv:36; joints/models.csv:53-56,,5,unused:5,
N540,"keep, mark cited fact",sugisaki2010,unknown,"measurements/i_elbow_body_targets.csv:9-10,18; measurements/i_elbow_in_vivo_leverage_thickness_passive.csv:2-4",,6,unused:6,
N541,"keep, mark cited fact",sugisaki2015,unknown,measurements/i_elbow_in_vivo_leverage_thickness_passive.csv:5,,1,unused:1,
N542,"keep, mark cited fact",sun2021acta,closed,measurements/k_multi_adipose_mechanics_r9b.csv:73,,1,unused:1,
N543,"keep, mark cited fact",szmit2020,closed,measurements/i_elbow_fe_ligament_models.csv:59-67,,9,unused:6 register:3,
N544,"keep, mark cited fact",tagliafico2013,closed,measurements/i_elbow_attachment_footprints.csv:14-15,,2,unused:2,
N545,"keep, mark cited fact",takatori2002,closed,measurements/i_elbow_fe_ligament_models.csv:102,,1,unused:1,
N546,"keep, mark cited fact",takigawa2005,closed,measurements/i_elbow_ligament_geometry.csv:187; measurements/i_elbow_ligament_validation.csv:97,,2,register:2,
N547,"keep, mark cited fact",taleisnik1984,unknown,measurements/k_multi_bursae_fat_pads_retinacula_r10a.csv:40,,1,unused:1,
N548,"keep, mark cited fact",tay2010,unknown,joints/joint_geometry.csv:19; measurements/h_joint_axes_and_frames.csv:45,,2,unused:1 read by test:1,
N549,"keep, mark cited fact",teran2005,unknown,measurements/i_elbow_fe_muscle_models.csv:26,,1,unused:1,
N550,"keep, mark cited fact",terzini2017,closed,"joints/cartilage.csv:39; joints/models.csv:33,50-51",,4,unused:3 register:1,
N551,"keep, mark cited fact",tharakan2016,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:52,,1,unused:1,
N552,"keep, mark cited fact",thelen2003,closed,measurements/d_multi_tendon_properties.csv:30; measurements/e_multi_activation_time_constants.csv:2-3; measurements/e_multi_force_velocity_parameters.csv:2-3; measurements/e_thelen2003_model_parameters.csv:2-3,,7,register:5 read by test:1 book:1,
N553,"keep, mark cited fact",thomas2000,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:46,,1,unused:1,
N554,"keep, mark cited fact",tian2012,unknown,measurements/k_multi_muscle_sliding_r10a.csv:26,,1,unused:1,
N555,"keep, mark cited fact",ticker1996,unknown,joints/ligaments.csv:136-140,,5,unused:5,
N556,"keep, mark cited fact",timmerman1994,unknown,measurements/i_elbow_ligament_geometry.csv:80,,1,unused:1,
N557,"keep, mark cited fact",tirrell2013,unknown,measurements/d_multi_muscle_tendon_junctions_r10b.csv:23-25,,3,unused:2 register:1,
N558,"keep, mark cited fact",tomaino2003,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:6,,1,unused:1,
N559,"keep, mark cited fact",tubbs2006,closed,joints/ligaments.csv:153-154; joints/stability.csv:29; measurements/i_elbow_ligament_geometry.csv:160-165,,9,unused:9,
N560,"keep, mark cited fact",tubbs2007,unknown,joints/ligaments.csv:155,,1,unused:1,
N561,"keep, mark cited fact",tubbs2009,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:19-21,,3,unused:3,
N562,"keep, mark cited fact",tuoheti2005,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:9,,1,unused:1,
N563,"keep, mark cited fact",vangsness1994,unknown,measurements/i_multi_arm_muscle_footprints_r10b.csv:8,,1,unused:1,
N564,"keep, mark cited fact",vanroy2005,unknown,joints/joint_geometry.csv:15-16; measurements/h_joint_axes_and_frames.csv:38-39,,4,unused:2 read by test:2,
N565,"keep, mark cited fact",veeger1997,unknown,"measurements/h_joint_axes_and_frames.csv:50-51,58",,3,read by test:3,
N566,"keep, mark cited fact",veeger2000,unknown,measurements/h_joint_axes_and_frames.csv:57,,1,read by test:1,
N567,"keep, mark cited fact",venturelli2015,unknown,"measurements/e_multi_specific_tension_by_method_round3.csv:57-62,69",,7,register:7,
N568,"keep, mark cited fact",vidt2012,closed,measurements/c_vidt2012_text_values.csv:2-11,,10,unused:10,
N569,"keep, mark cited fact",voycheck2010,closed,measurements/i_elbow_ligament_material.csv:72-75,,4,unused:2 register:2,
N570,"keep, mark cited fact",wakahara2012,unknown,measurements/f_multi_muscle_shape_r10b.csv:18,,1,unused:1,
N571,"keep, mark cited fact",wakahara2013,unknown,measurements/f_multi_muscle_shape_r10b.csv:19,,1,unused:1,
N572,"keep, mark cited fact",wang2021,closed,measurements/i_elbow_fe_ligament_models.csv:68,,1,unused:1,
N573,"keep, mark cited fact",wang2023,closed,measurements/i_elbow_fe_ligament_models.csv:69-70,,2,unused:2,
N574,"keep, mark cited fact",wang2025,unknown,measurements/e_multi_muscle_dynamics_human_round3.csv:60,,1,read by test:1,
N575,"keep, mark cited fact",ward2006,closed,measurements/d_multi_tendon_properties.csv:14; measurements/e_multi_specific_tension.csv:14,,2,read by test:1 register:1,
N576,"keep, mark cited fact",ward2006cuff,unknown,"measurements/h_joint_axes_and_frames.csv:63; measurements/h_sarcomere_lengths_in_situ.csv:22-26,31",,7,read by test:7,
N577,"keep, mark cited fact",ward2009,unknown,measurements/h_multi_sarcomere_and_latissimus_round3.csv:49-51,,3,register:3,
N578,"keep, mark cited fact",watanabe2005,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:16,,1,unused:1,
N579,"keep, mark cited fact",webb2014,closed,measurements/i_elbow_fe_muscle_models.csv:21,,1,unused:1,
N580,"keep, mark cited fact",weber2009,closed,measurements/i_multi_elbow_muscle_footprints_round3.csv:6-7,,2,register:1 unused:1,
N581,"keep, mark cited fact",wegmann2015,closed,measurements/i_elbow_ligament_geometry.csv:189,,1,unused:1,
N582,"keep, mark cited fact",wegmann2019,closed,measurements/i_multi_elbow_ligament_geometry_round3.csv:41-45,,5,register:4 unused:1,
N583,"keep, mark cited fact",weiss2002,closed,measurements/i_elbow_ligament_material.csv:42-43,,2,register:1 unused:1,
N584,"keep, mark cited fact",wiegner1986,unknown,joints/joint_geometry.csv:33; measurements/i_elbow_body_targets.csv:16-19; measurements/i_elbow_in_vivo_leverage_thickness_passive.csv:12-13,,7,unused:7,
N585,"keep, mark cited fact",willing2013,unknown,joints/models.csv:30,,1,unused:1,
N586,"keep, mark cited fact",windisch2006,unknown,measurements/i_elbow_attachment_footprints.csv:60,,1,unused:1,
N587,"keep, mark cited fact",won2011,unknown,measurements/k_multi_deep_fascia_septa_r10a.csv:24,,1,unused:1,
N588,"keep, mark cited fact",wu-isb-upper-limb-2005,unknown,measurements/h_joint_axes_and_frames.csv:2-18,,17,read by test:17,
N589,"keep, mark cited fact",xu2014,unknown,measurements/h_shoulder_rhythm_measured.csv:176,,1,unused:1,
N590,"keep, mark cited fact",xu2017,unknown,measurements/g_multi_wobbling_mass_r9.csv:40,,1,unused:1,
N591,"keep, mark cited fact",yaman2013,unknown,measurements/k_multi_muscle_sliding_r10a.csv:25,,1,unused:1,
N592,"keep, mark cited fact",yamazaki2024,unknown,measurements/k_multi_interosseous_membrane_r10a.csv:18,,1,unused:1,
N593,"keep, mark cited fact",yeh2010,unknown,measurements/i_elbow_attachment_footprints.csv:61,,1,unused:1,
N594,"keep, mark cited fact",yeung2015,unknown,joints/cartilage.csv:33,,1,unused:1,
N595,"keep, mark cited fact",yilmaz2005,unknown,measurements/h_joint_axes_and_frames.csv:42,,1,read by test:1,
N596,"keep, mark cited fact",yoshida2017,unknown,measurements/i_elbow_ligament_geometry.csv:53-58,,6,unused:6,
N597,"keep, mark cited fact",youm1978,unknown,measurements/h_joint_axes_and_frames.csv:52,,1,read by test:1,
N598,"keep, mark cited fact",yuasa1987,unknown,measurements/g_multi_arm_subcutaneous_fat_r9.csv:85,,1,unused:1,
N599,"keep, mark cited fact",zahouani2009,unknown,measurements/k_multi_skin_r10a.csv:7,,1,unused:1,
N600,"keep, mark cited fact",zampagni2008,unknown,measurements/h_joint_axes_and_frames.csv:43,,1,read by test:1,
N601,"keep, mark cited fact",zhong2008,unknown,measurements/f_multi_muscle_shape_r10b.csv:20-22,,3,unused:3,
N602,"keep, mark cited fact",zoner2010,unknown,measurements/k_multi_aponeuroses_origins_r10a.csv:29,,1,unused:1,
N603,"keep, mark cited fact",zwerus2019,unknown,measurements/h_multi_forearm_wrist_ranges_round3.csv:16-18,,3,register:2 unused:1,
N604,remove staging trees from the index,—,—,reference/_staging; models/_staging,,401 files,"duplicates of 59 measurement tables, joint tables holding rows R11 moved local (camp2018 ligaments.csv:2,21)","first move the licence-evidence texts the registry cites (section 8), then git rm -r --cached, keeping files on disk"
N605,extend the licence report,—,—,tools/book/sources.py; reference/sources/*.toml,,,,"add licence_class; report closed and unknown sources as restricted ones are (section 10)"
N606,paraphrase quoted text,millard2013; hill1938-paper,closed; unknown,reference/muscle-models/millard2013.md; thelen2003.md (and the _staging copies),,77 + 5 quotes,,"low priority; keep page locators"
N607,owner decision (I49),haugstvedt2001,closed,measurements/a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv,2-24,23,read by test:23 (printed only),"recommended option B: move local; atlas_forearm.rs:514 reads it if present (section 5)"
```

## Access needed

| Citation | DOI/URL | What it would give | Who to ask |
|---|---|---|---|
| Ackland DC, Pak P, Richardson M, Pandy MG (2008), J Anat 213:383-390 (ackland2008) | 10.1111/j.1469-7580.2008.00965.x | permission to commit Table 1's 54 rows, which a default test asserts | Wiley permissions / the corresponding author |
| Ettema GJ, Styles G, Kippers V (1998), J Biomech (ettema1998) | registry entry | only if the owner prefers to keep the raw rows over the derived ranges (section 6) | Elsevier permissions |
| Clauser CE, McConville JT, Young JW (1969), AMRL-TR-69-70 (clauser1969) | ntrs.nasa.gov/citations/19700027497 | authorship and distribution statement: public domain would keep all 62 rows | read the NTRS record and the report's DD Form 1473; no one to ask |
| J-STAGE articles maruyama1991, ae1992, okada1996, nagaoka2002, murata2008 | DOIs in the registry | each article page's licence; any CC BY would keep 117 rows | read the J-STAGE pages; no one to ask |

## Sources

Registry sources are named by id throughout and not repeated. The ones below are not sources of model values. They are cited only for section 3's **(judgement)** and were not read in this round; they are cited from prior knowledge as the authoritative texts, and the owner should take advice before relying on them.

| Proposed id | Citation | URL/DOI | Licence | Read depth |
|---|---|---|---|---|
| feist1991 | Feist Publications, Inc. v. Rural Telephone Service Co., 499 U.S. 340 (1991), US Supreme Court | https://supreme.justia.com/cases/federal/us/499/340/ | US government work (public domain) | not read in this round |
| usc17-102-105 | 17 U.S.C. §102(b) (ideas, methods, discoveries excluded) and §105 (works of the US Government) | https://www.law.cornell.edu/uscode/text/17 | public domain | not read in this round |
| eu-dir-96-9 | Directive 96/9/EC of the European Parliament and of the Council of 11 March 1996 on the legal protection of databases, OJ L 77, 27.3.1996, Art. 7 | https://eur-lex.europa.eu/eli/dir/1996/9/oj | EU legal text, reuse permitted | not read in this round |
| berne1979 | Berne Convention for the Protection of Literary and Artistic Works (Paris Act 1971, amended 1979), Art. 10(1) | https://www.wipo.int/treaties/en/ip/berne/ | treaty text | not read in this round |

Licence records read in this round, in full: the Crossref REST API (`api.crossref.org/works/{doi}`) for the 26 DOIs in section 7, and the Europe PMC REST search (`resultType=core`) for 11 PMCIDs.

## Book, laboratories and Lean

1. **Book sections.** One short appendix note, "How this book uses closed sources", beside the credits page. It would teach the principle the project follows: measured values are cited as facts, whole tables stay with their publishers, and derived values (ranges, means, fits) are the project's own. Prerequisites already in the book: the credits appendix and the sources appendix. No chapter needs to change.
2. **Laboratories.** None. A licence is not something a reader can explore in a laboratory.
3. **Lean.** Nothing here can honestly be proved. The classification is a data check. It should be tested instead, by `sources.py check` itself: every row from a non-open source has a class, and no committed file names an id defined only locally.
