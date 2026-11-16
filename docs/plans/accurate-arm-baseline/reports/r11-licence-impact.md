# R11: what removing the share-alike and non-commercial rows would cost

Analysis round, 2026-11-16, on `feature/accurate-arm-baseline` at 244ca1d4. No data was changed. The row-level change list for review is `r11-proposed-changes.csv` beside this file: one line per row, with the item number (C1, C2, …) it belongs to.

## The answer

`python3 tools/book/sources.py check` lists 847 committed rows in `reference/measurements/` and `reference/joints/` that cite 124 sources whose registry `licence` field matches its share-alike or non-commercial pattern (`RESTRICTED`, tools/book/sources.py:61); 47 are marked derived or summarised.

- **Nothing critical has to be lost.** 63 rows are model inputs and 65 are acceptance or test targets. Every one of them is a printed value with its source and locator, which the owner's rule 1 allows (reference/sources/README.md:50-55) and which the project already does for `hung2025` and `chen2014radial`. Kept as cited facts, they leave the model, the builder, the register and every test as they are.
- **The transcription problem sits in rows nothing uses.** 429 rows are transcriptions of a table or a figure (four or more rows from one table of one paper). Of these, 248 are unused and can go to the local `reference/sources/extra-citations` (a withdrawn row keeps its line in `row`, README.md:87-95) with no effect on any test or on the model. The other 181 transcribed rows are depended on (or already marked as our derivation) and stay.
- **Alternatives.** For most critical quantities no compatible (CC BY or similar) source in the registry measures the same thing; the alternatives are abstracts, closed papers or other CC BY-NC-ND papers (section 5). Where several sources measure the same quantity, three pooled replacements can be computed (C21-C23, section 7.2); none is needed for the licence and none is recommended, because each changes a model value or a test bound.

Recommended: accept the keep-as-cited-fact items (C1-C20) and the move-local items; leave the pooled options (C21-C23) unaccepted; decide C5 (haugstvedt2001, a whole digitised figure that a default test reads) explicitly.

## Outcome (2026-11-16)

The owner accepted the recommendation: "i agree with your recomendation for handling R11. Since some sources were found to have an alternatate license that does allow comercial use those ones can remain". C1-C20 and C24-C134 are kept, C135-C170 moved local, C21-C23 not taken (no value changed), and C5 (haugstvedt2001) kept because a default test reads it. A source whose licence turned out to allow commercial use stays as it is.

- **Licences settled first** (section 6, corrected): each source section 6 flags was read on the publisher's page, the article's own licence statement or the publisher's Crossref deposit, and its registry `licence` field now says what was found and where. Only hatt2023 allows commercial use (the published version is CC BY 4.0); its 5 rows (C65) are left as they are. haugstvedt2001 and lieber1997acta are under the journal owner's copyright with no open licence (Acta Orthopaedica Scandinavica before 2009), so they leave the share-alike and non-commercial report; their rows (C5, C32) are kept and marked as cited facts all the same. Every other flagged source is non-commercial. None of the 36 sources with rows to move local was found to have a licence that allows commercial use, so the move list stands as proposed.
- **Applied by `tools/data/r11_withdraw.py`**, driven by `r11-proposed-changes.csv`, whose new `outcome` column records what was done with each row: 248 rows of 36 sources (C135-C170) moved to `reference/sources/extra-citations`, one local entry `<source>-tables` per source with each row's original line in `row`; 532 kept rows marked with a note beginning "cited fact"; 62 kept rows already marked derived or summarised (more than the 47 above, because the check now also reads the `notes` column); hatt2023's 5 rows left as they are. Four "as above" fields whose row above was cut were written out. Line numbers in this report and in the change list are those of 244ca1d4, before the cut.
- **Subject records**: fisse2021, park2023-supinator, sim2014, wang2023skin and wang2025skin had rows only in the cut lines of one table; their records keep the study population with an empty `tables` list.
- **The check's report** now counts rows as derived or summarised, cited facts or unclassified, and lists only the unclassified ones. After the change: 565 rows of 116 sources, 62 derived or summarised, 503 cited facts, 0 unclassified.

## 1. How each row was classified

Extraction used the check's own rule (`restricted_rows`, tools/book/sources.py:288-307): a row counts once per restricted source in its `source_id`. Each row's printed numbers (`value_printed`, `value`, `si_value`, and for the figure table `moment_arm_orig`) were then searched for wherever its source id is named:

- the parameter register (`models/arm/register/*.toml`), parsed as TOML: a match in a candidate marked `used = true` makes the row a **model input** (for `labs.toml`, a lab constant); in any other candidate, a parameter's `how`, a finding or a gap, **register evidence**;
- the specs (`models/arm/*-spec.toml`), ±6 lines of the id (a spec match alone counts as register evidence; a model input needs a used register candidate);
- Rust code in `crates/`, ±6 lines of the id: tests and printed builder comparisons are **acceptance or test targets**, `crates/biomech_labs/src` is the labs;
- the build and validation reports (`models/arm/*report.md`), the same line as the id: also acceptance targets (the reports log the comparisons the long tests make); rows whose only dependent is a report are named in the CSV `dependents` column as `test: models/arm/…-report.md:N`;
- the book (`book/src`), the same line, and `reference/joints/attachments.md`: **book-quoted**;
- table readers, found by reading every `measurements("…")`, `table("…")` and file name in `crates/` (section 2).

A row takes the first class that applies, in the order model input, test target, register evidence, book-quoted, unused; the CSV lists all of them. Numbers are matched as tokens with at least two significant digits, so rounded or unit-converted uses can be missed and coincidences found. Every model-input and test-target row, and every row of a source named anywhere outside the data, was checked by reading the cited line: 104 rows were corrected by hand (for example asik2022's forces quoted as rounded shares, cartilage_layers.rs:309; ikezu2020's posterior-bundle widths asserted at ligament_solids.rs:627 and :663-669; and false matches on another row's SD). 81 of the 124 sources are not named anywhere outside `reference/` and their subject records, so their 409 rows are unused unless a table reader takes them; only haugstvedt2001's is.

**Kind.** A row is a *table transcription* when its locator names a table or figure (panels and Roman numerals folded, so Fig. 3A-G is one figure and Table II is table 2) from which four or more rows of the same source are committed; a *single fact* when its source has at most two rows; otherwise *few numbers* (from the text or a small part of a table). The paper's own table sizes were not re-read, so 'transcription' means 'four or more rows of one table', not a proof that the whole table is copied.

**Treatment rule** (applied in the CSV): rows marked derived or summarised, single facts and few numbers: *keep* (i). Table transcriptions that something depends on: *keep as cited fact* (ii). Table transcriptions nothing depends on: *move local* (iv). *Replace with a pooled value* (iii) only as an option (C21-C23).

## 2. What reads the tables directly

Only these Rust readers take a restricted row from a table file; everything else holds its own copy of the value (spec, register, constant or printed string) and does not change if a row leaves the table.

| Reader | Table | Restricted rows it takes | If the row leaves |
|---|---|---|---|
| crates/biomech_arm/tests/atlas_forearm.rs:514 (default test, :383) | a_haugstvedt2001_fig3_forearm_rotation_moment_arms | all 23 (haugstvedt2001); printed beside the model, not asserted | the test fails reading the file |
| crates/biomech_arm/tests/atlas_forearm.rs:924-944 (default test, :894) | h_multi_sarcomere_and_latissimus_round3 | line 9, lieber1997acta 3.49 µm, by quantity string; pooled with cromie2013 (:949) and asserted (:963) | the test fails |
| crates/biomech_arm/tests/real_elbow.rs:89 `published(key)` | j_real_elbow | `valgus_gain_30/60/90/120` (lines 7-10, labott2018) at :639, printed; `failure_strain_anterior_bundle` (line 12, looney2026) at :473, asserted equal to every ligament's `failure_strain` (:479); `joint_force_per_hand_load` (line 16, varadarajan2019) at :1002, printed | the test fails |
| crates/biomech_labs/tests/joints.rs:98 | j_real_elbow | none: it reads only `valgus_intact_*` (liu2022mcl, CC BY) at :831 and :983 | — |
| crates/biomech_labs/tests/muscle_leverage.rs:1264 | joints/ligaments | line 54, beason2025 'valgus rotational stiffness at 90 deg flexion', by quantity string; source, read level and SD asserted (:1270-1272) | the test fails |
| crates/biomech_arm/tests/ligament_solids.rs:483 `validation_row` | i_elbow_ligament_validation | none: the function is never called (`let _ = validation_row;`, :571) | — |
| crates/biomech_arm/src/tissue_arm.rs:78-79 | i_elbow_body_targets | none: a doc comment naming the table | — |
| crates/arm_builder/src/report.rs:267-268 | holzbaur tables | none restricted | — |
| tools/book/sources.py:465-500 `check_subjects` | every table | needs a subject record per (table, source) named; a record whose table loses all its rows of that source still passes, a record naming a deleted table file fails (:489) | keep the table files, even if only a header is left |

## 3. Counts

Rows by dependency class and proposed treatment:

| Class | keep as cited fact | keep | move local | Rows | Sources |
|---|---|---|---|---|---|
| model input | 39 | 24 | 0 | 63 | 12 |
| test target | 48 | 17 | 0 | 65 | 15 |
| register evidence | 64 | 35 | 0 | 99 | 31 |
| book-quoted | 13 | 14 | 0 | 27 | 5 |
| unused | 0 | 345 | 248 | 593 | 117 |
| **all** | 164 | 435 | 248 | 847 | 124 |

By kind: 429 table transcription, 358 few numbers, 60 single facts; 47 rows marked derived or summarised (kept). Pooled options C21-C23 would touch 3 rows, all model inputs and all also read or asserted by a test.

Sources by the highest class of any of their rows: 12 model input, 10 test target, 19 register evidence, 1 book-quoted, 82 unused.

Treatment by source (a source can have more than one): 20 with rows to keep as cited fact, 111 with rows to keep, 36 with rows to move local; 5 sources would have no committed row left.

## 4. Summary by source

Kinds: T table transcription, F few numbers, S single fact (D: of which marked derived or summarised). Dependents: M model input, T test target, R register evidence, B book-quoted, U unused.

| Source | Licence (registry) | Rows | Kind | Dependents | Alternatives | Treatment (items) |
|---|---|---|---|---|---|---|
| anakwenze2014 | CC BY-NC-ND 3.0 | 6 | T5 F1 | R3 U3 | not needed (register evidence only; no other supinator-crest CT series registered) | keep as cited fact 3 (C12); keep 1 (C38); move local 2 (C135) |
| asik2022 | CC BY-NC 4.0 | 15 | T15 | T5 U10 | radial load share: kahmann2023 (licence not printed), smithson2021 (no open licence), france2024 and birkbeck1997 (closed, abstracts); none CC BY | keep as cited fact 5 (C1); move local 10 (C136) |
| barco2017 | CC BY-NC-ND 4.0 | 10 | T5 F5 (D4) | M3 U7 | none: the only posterior-capsule footprint measurement in the register (ligament.toml:670, :693) | keep 9 (C24); move local 1 (C137) |
| bauer2026 | CC BY-NC-ND 4.0 | 7 | F7 | T1 U6 | none for ulnar external rotation after LCL release | keep 7 (C25) |
| beason2025 | CC BY-NC-ND 4.0 | 6 | T4 F2 | M2 R1 B1 U2 | stiffness: roth2021 (also CC BY-NC-ND); liu2022mcl (CC BY) is laxity under 2 N m, a different measure; bundle length: kholinne2017 (CC BY) 21.76 mm | keep as cited fact 4 (C2); keep 2 (C39) |
| behnoush2016 | CC BY-NC 4.0 | 4 | T4 | R2 U2 | not needed (register evidence only) | keep as cited fact 2 (C13); move local 2 (C138) |
| benes2026 | CC BY-NC-ND 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C40) |
| bernholt2020 | CC BY-NC-ND 4.0 | 20 | T10 F10 | M8 R2 U10 | none read in full: jacobson2014, capo2014, saengsirinavin2022, camp2019 are abstracts with no licence stated or closed (gaps.toml:32 asks for a second 3-D series) | keep as cited fact 5 (C3); keep 10 (C26); move local 5 (C139) |
| blaker2026 | CC BY 4.0 (the article, as stated in it); its … | 13 | F13 (D11) | R4 U9 | not needed: 11 of 13 rows already marked as our arithmetic; the article is CC BY 4.0 | keep 13 (C41) |
| bois2020 | CC BY-NC-ND 4.0 | 6 | F6 | U6 | not needed (unused) | keep 6 (C42) |
| buck2010 | CC BY-NC 2.0 (Creative Commons Attribution Non… | 1 | S1 | R1 | not needed (qualitative register evidence) | keep 1 (C43) |
| caetano2018 | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C44) |
| cala2024 | CC BY-NC-ND 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C45) |
| calkins2026 | CC BY-NC-ND 4.0 (printed numbers recorded with… | 5 | F5 | M2 R1 U2 | smart2021 (CC BY) 13.9-15.5 mm at 60-80 % MVC (arm.toml:345), a different load; murata2008 (triceps; licence not stated) | keep 5 (C27) |
| calvogallego2018 | CC BY-NC-ND 4.0 (accepted manuscript in idUS, … | 20 | T18 F2 (D4) | U20 | not needed (unused) | keep 6 (C46); move local 14 (C140) |
| camp2018 | CC BY-NC-ND 4.0 | 35 | T22 F13 | M12 T2 R7 B9 U5 | footprint area: dugas2007 (abstract, 45.5 and 127.8 mm2); bundle length: kholinne2017 (CC BY, 21.76 mm, one length not the 0-90 deg curve); origin offsets and posterior-bundle lengths: none | keep as cited fact 20 (C4); keep 13 (C28); move local 2 (C141) |
| campisi2023 | CC BY-NC-ND 4.0 | 24 | T20 F4 | R5 U19 | not needed (register evidence only) | keep as cited fact 5 (C14); keep 4 (C47); move local 15 (C142) |
| campisi2024 | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C48) |
| carlson2023 | CC BY-NC 4.0 | 5 | F5 | U5 | not needed (unused) | keep 5 (C49) |
| carpentier2023 | CC BY-NC-ND 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C50) |
| challis2008 | CC BY-NC-ND (author submitted version, Loughbo… | 13 | T6 F7 | U13 | not needed (unused) | keep 7 (C51); move local 6 (C143) |
| chen2014radial | CC BY-NC-SA 3.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C52) |
| choi2023 | CC BY-NC 4.0 | 13 | T12 F1 | U13 | not needed (unused) | keep 1 (C53); move local 12 (C144) |
| dancker2017 | CC BY-NC-ND 4.0 | 6 | T5 F1 | U6 | not needed (unused) | keep 1 (C54); move local 5 (C145) |
| dasilva2025 | CC BY-NC-ND (Europe PMC record) | 14 | T14 | R6 U8 | not needed (register evidence only) | keep as cited fact 6 (C15); move local 8 (C146) |
| dehaan2011 | CC BY-NC 3.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C55) |
| drees2025 | CC BY-NC 4.0 | 2 | S2 (D1) | U2 | not needed (unused) | keep 2 (C56) |
| erickson2019 | CC BY-NC-ND 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C57) |
| fisse2021 | CC BY-NC-ND | 8 | T8 | U8 | not needed (unused) | move local 8 (C147) |
| franz2018 | CC BY-NC-ND 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C58) |
| fukai2022 | CC BY-NC-ND 4.0 | 5 | F5 | M2 T1 U2 | shimura2016 and hogan1994 (abstracts, licence not stated) | keep 5 (C29) |
| furlong2020 | CC BY-NC-ND 4.0 (accepted manuscript, Loughbor… | 2 | S2 | U2 | not needed (unused) | keep 2 (C59) |
| gabardo2024 | CC BY-NC 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C60) |
| ganokroj2022 | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C61) |
| griswold2023 | CC BY-NC-ND | 1 | S1 | U1 | not needed (unused) | keep 1 (C62) |
| gupta2023 | CC BY-NC-ND 4.0 | 2 | S2 (D1) | R1 U1 | not needed (register evidence only) | keep 2 (C63) |
| han2025 | CC BY-NC-ND 4.0 | 6 | T4 F2 | U6 | not needed (unused) | keep 2 (C64); move local 4 (C148) |
| hatt2023 | CC BY 4.0 (as printed on the published version… | 5 | F5 | U5 | not needed (unused) | keep 5 (C65); kept: licence found to be CC BY 4.0 (published version), not restricted |
| haugstvedt2001 | The PDF states 'Copyright (c) Taylor & Francis… (settled: journal owner's copyright, no open licence) | 23 | T23 | T23 | for some muscles: ettema1998 and murray1995 (copyright, licence not stated; already committed, atlas_forearm.rs:401); no open figure of all six muscles | keep as cited fact 23 (C5) |
| hoshika2024 | CC BY-NC-ND 4.0 | 2 | S2 (D1) | R1 U1 | not needed (register evidence only) | keep 2 (C66) |
| hotchkiss1989 | index record lists 'cc by-nc-nd' | 2 | S2 | U2 | not needed (unused) | keep 2 (C67) |
| huffman2023 | CC BY-NC-ND 4.0 | 1 | S1 | T1 | none for bundle strain under valgus | keep 1 (C30) |
| huijing2011 | CC BY-NC 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C68) |
| hung2025 | CC BY-NC-SA 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C69) |
| ikezu2020 | CC BY-NC-ND 4.0 | 46 | T43 F3 | M10 T4 R20 U12 | widths: none primary (only ikezu2020's own second-hand compilation); thickness: gong2025 (CC BY 4.0) 1.30 mm by ultrasound, potau2026 (CC BY-NC-ND), husarik2010 (abstract); posterior-bundle footprints: Frangiamore 2018, second-hand through ikezu2020 | keep as cited fact 34 (C6); keep 3 (C70); move local 9 (C149) |
| ivanoski2019 | CC BY-NC-ND | 2 | S2 | U2 | not needed (unused) | keep 2 (C71) |
| jang2021 | Creative Commons Attribution Non-Commercial Li… | 6 | F6 | B6 | not needed (quoted only in reference/joints/attachments.md) | keep 6 (C72) |
| jia2023 | CC BY-NC-ND 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C73) |
| joshi2014 | CC BY-NC-ND (publisher's open-access PDF) | 7 | T4 F3 | U7 | not needed (unused) | keep 3 (C74); move local 4 (C150) |
| kamei2021 | CC BY-NC-ND 4.0 | 8 | F8 | R1 U7 | not needed (register evidence only) | keep 8 (C75) |
| kato2025 | CC BY-NC-SA 4.0 | 2 | S2 (D2) | U2 | not needed (unused) | keep 2 (C76) |
| kholinne2018 | CC BY-NC-ND (Europe PMC record) | 5 | T4 F1 | R4 U1 | not needed (register evidence only) | keep as cited fact 4 (C16); keep 1 (C77) |
| kholinne2020 | CC BY-NC (per Europe PMC) | 1 | S1 | U1 | not needed (unused) | keep 1 (C78) |
| kim2020-ei | CC BY-NC 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C79) |
| kim2025elasto | CC BY-NC 4.0 | 3 | F3 (D2) | R2 U1 | not needed (register evidence only) | keep 3 (C80) |
| krogh2017 | CC BY-NC-ND 3.0 | 13 | T9 F4 | U13 | not needed (unused) | keep 4 (C81); move local 9 (C151) |
| kwak2021 | CC BY-NC-ND 4.0 | 6 | T6 | T2 U4 | arrigoni2021b (CC BY 4.0) radiocapitellar gap under gravity varus, intact; plath2023 (CC BY); neither cuts the lateral complex | keep as cited fact 2 (C7); move local 4 (C152) |
| labott2018 | CC BY-NC 4.0 | 21 | T5 F16 | T5 R1 B8 U7 | valgus gains: callaway1997 (abstract, the 90 deg value); widths are second-hand compilations | keep as cited fact 4 (C17); keep 16 (C31); move local 1 (C153) |
| lamas2023 | CC BY-NC-ND | 3 | F3 | U3 | not needed (unused) | keep 3 (C82) |
| lanzl2025 | CC BY-NC-ND 4.0 (open access, LMU institutiona… | 5 | F5 | U5 | not needed (unused) | keep 5 (C83) |
| lieber1997acta | CC BY-NC per Unpaywall for the actaorthop.org … (settled: journal owner's copyright, no open licence) | 6 | F6 | M1 R1 U4 | cromie2013 (NIH author manuscript) already pooled with it (atlas_forearm.rs:949); lieber1994 (abstract, no licence field) | keep 6 (C32) |
| looney2026 | CC BY-NC-ND 4.0 | 25 | T25 | M1 R7 U17 | andrews2001 11.96 % by strain gauge (abstract; no licence field), already j_real_elbow.csv:13; paletta2006, the primary, read as an abstract (no licence field) | keep as cited fact 8 (C8); move local 17 (C154) |
| loy2018 | CC BY-NC-ND 4.0 | 5 | T5 | R3 U2 | not needed (register evidence only) | keep as cited fact 3 (C18); move local 2 (C155) |
| lu2023-lhb | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C84) |
| mcgee2026 | CC BY-NC-ND 4.0 | 19 | T15 F4 | R4 U15 | not needed (register evidence only) | keep as cited fact 3 (C19); keep 4 (C85); move local 12 (C156) |
| michinobu2024 | CC BY-NC-ND 4.0 | 12 | F12 | U12 | not needed (unused) | keep 12 (C86) |
| miller2025 | CC BY-NC-ND (as recorded in the Europe PMC rec… | 1 | S1 | U1 | not needed (unused) | keep 1 (C87) |
| miyake2026 | CC BY-NC-ND 4.0 | 5 | F5 | R3 U2 | not needed (register evidence only) | keep 5 (C88) |
| miyamura2019 | CC BY-NC-ND 4.0 | 25 | T15 F10 | M16 R2 U7 | misir2021 (MRI, thinner: 0.51-0.72 mm; no open licence printed), miyake2026 (CC BY-NC-ND), giannicola2016 (closed abstract); none CC BY | keep as cited fact 11 (C9); keep 10 (C33); move local 4 (C157) |
| mobl-arms-model | BSD 3-Clause for non-commercial use only; comm… | 4 | F4 | U4 | not needed (unused) | keep 4 (C89) |
| mukai2020 | CC BY-NC-ND | 13 | F13 (D1) | U13 | not needed (unused) | keep 13 (C90) |
| muller2016 | CC BY-NC 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C91) |
| naghdbishi2025 | Creative Commons Attribution-Noncommercial 4.0 | 10 | T4 F6 | R1 U9 | not needed (register evidence only) | keep as cited fact 1 (C20); keep 6 (C92); move local 3 (C158) |
| nasr2024 | CC BY-NC 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C93) |
| nasu2019 | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C94) |
| nguyen2026-lhb | CC BY-NC-SA 4.0 | 3 | F3 (D3) | U3 | not needed (unused) | keep 3 (C95) |
| niannaidh2012 | CC BY-NC-ND (repository copies; not opened: hu… | 4 | F4 | U4 | not needed (unused) | keep 4 (C96) |
| noriego2023 | CC BY-NC-ND (Creative Commons Attribution-NonC… | 8 | F8 | M4 T2 R1 U1 | width: kim2002 3.3 mm (licence not stated); thickness: husarik2010 (abstract), stewart2009 (closed) | keep 8 (C34) |
| ono2024 | CC BY-NC-ND | 2 | S2 | U2 | not needed (unused) | keep 2 (C97) |
| otoshi2024 | CC BY-NC-ND 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C98) |
| otsuka2018 | CC BY-NC-ND (per Unpaywall; not read) | 3 | F3 | U3 | not needed (unused) | keep 3 (C99) |
| pain2001jab | CC BY-NC-ND (author submitted version, Loughbo… | 6 | F6 | U6 | not needed (unused) | keep 6 (C100) |
| pain2002 | CC BY-NC-ND (author submitted version, Loughbo… | 18 | T4 F14 (D1) | U18 | not needed (unused) | keep 14 (C101); move local 4 (C159) |
| pain2006 | CC BY-NC-ND (author submitted version, Loughbo… | 18 | T12 F6 (D3) | U18 | not needed (unused) | keep 9 (C102); move local 9 (C160) |
| park2023-supinator | CC BY-NC 4.0 | 5 | T5 | U5 | not needed (unused) | move local 5 (C161) |
| park2025-anconeus | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C103) |
| patra2026 | CC BY-NC 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C104) |
| peperkamp2019 | CC BY-NC 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C105) |
| pirri2022elastic | CC BY-NC-ND 4.0 | 4 | F4 | U4 | not needed (unused) | keep 4 (C106) |
| potau2026 | CC BY-NC-ND 4.0 | 16 | T14 F2 | M2 T2 R3 U9 | annular: husarik2010 1.0 mm (abstract), tan2015 1.5 mm modelled (CC BY); RCL: husarik2010 1.9 mm (abstract) | keep as cited fact 7 (C10); keep 2 (C107); move local 7 (C162) |
| ranger2023 | CC BY-NC-ND (arXiv version, per Unpaywall) | 3 | F3 | U3 | not needed (unused) | keep 3 (C108) |
| roth2021 | CC BY-NC-ND 4.0 | 20 | T20 | T11 B3 U6 | beason2025, solitro2021, huffman2023 (all CC BY-NC-ND); liu2022mcl (CC BY) laxity, another protocol; contact pressure: kahmann2023 (licence not printed; axial load) | keep as cited fact 14 (C11); move local 6 (C163) |
| ruby2021 | CC BY-NC 4.0 | 1 | S1 (D1) | R1 | not needed (register evidence only) | keep 1 (C109) |
| sakamoto2025 | CC BY-NC-ND 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C110) |
| salinas2023 | CC BY-NC 4.0 | 9 | F9 | R8 U1 | not needed (register evidence only) | keep 9 (C111) |
| santiago2022 | CC BY-NC 4.0 | 2 | S2 (D1) | U2 | not needed (unused) | keep 2 (C112) |
| sato2022swe | CC BY-NC 4.0 | 1 | S1 (D1) | U1 | not needed (unused) | keep 1 (C113) |
| sengeis2019 | CC BY-NC-ND 4.0 | 5 | T4 F1 | U5 | not needed (unused) | keep 1 (C114); move local 4 (C164) |
| shang2026 | CC BY-NC-ND 4.0 (article) | 1 | S1 | U1 | not needed (unused) | keep 1 (C115) |
| si2023 | CC BY-NC-ND 4.0 | 7 | T6 F1 (D6) | U7 | not needed (unused) | keep 7 (C116) |
| sim2014 | CC BY-NC 3.0 | 17 | T17 | U17 | not needed (unused) | move local 17 (C165) |
| smith2025 | CC BY-NC-ND (per Europe PMC record) | 1 | S1 | U1 | not needed (unused) | keep 1 (C117) |
| solitro2021 | CC BY-NC-ND 4.0 | 12 | F12 | T4 U8 | huffman2023 1.60-1.64 N m/deg (CC BY-NC-ND); none CC BY | keep 12 (C35) |
| stavinoha2020 | CC BY-NC-ND | 1 | S1 | U1 | not needed (unused) | keep 1 (C118) |
| tada2026 | CC BY-NC-ND 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C119) |
| tai2026 | CC BY-NC 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C120) |
| tamborrini2020 | CC BY-NC-ND | 1 | S1 | U1 | not needed (unused) | keep 1 (C121) |
| tribst2012 | Creative Commons Attribution Non-Commercial (v… | 2 | S2 | U2 | not needed (unused) | keep 2 (C122) |
| vandepol2016 | CC BY-NC 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C123) |
| varadarajan2019 | CC BY-NC 4.0 | 1 | S1 | T1 | meijering2023 (CC BY 4.0) 450 N for 2.3 kg, j_real_elbow.csv:15, printed by the same test | keep 1 (C36) |
| walton2015 | CC BY-NC-ND 3.0 | 9 | T5 F4 | U9 | not needed (unused) | keep 4 (C124); move local 5 (C166) |
| wang2023skin | CC BY-NC-ND 4.0 | 16 | T16 | U16 | not needed (unused) | move local 16 (C167) |
| wang2025skin | CC BY-NC-ND 4.0 | 4 | T4 | U4 | not needed (unused) | move local 4 (C168) |
| wei2022 | CC BY-NC 3.0 | 1 | S1 (D1) | R1 | not needed (register evidence only) | keep 1 (C125) |
| wilps2025 | CC BY-NC-ND 4.0 | 4 | F4 | T1 R1 U2 | arrigoni2021b (CC BY 4.0) gap under gravity varus; no other varus-angle series | keep 4 (C37) |
| wilson2006 | CC BY-NC-ND 2.5 (author manuscript in Loughbor… | 10 | T6 F4 (D3) | U10 | not needed (unused) | keep 4 (C126); move local 6 (C169) |
| xu2016 | accepted manuscript CC BY-NC-ND 4.0 (UWSpace r… | 1 | S1 | U1 | not needed (unused) | keep 1 (C127) |
| xu2022 | CC BY-NC-ND 4.0 | 12 | F12 | U12 | not needed (unused) | keep 12 (C128) |
| ye2022 | CC BY-NC-ND 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C129) |
| yeager2023 | CC BY-NC-ND 4.0 | 1 | S1 | U1 | not needed (unused) | keep 1 (C130) |
| yoshikawa2022 | CC BY-NC-ND 4.0 | 2 | S2 | R1 U1 | not needed (register evidence only) | keep 2 (C131) |
| zeybek2025 | CC BY-NC-ND 4.0 | 7 | T6 F1 | U7 | not needed (unused) | keep 1 (C132); move local 6 (C170) |
| zhang2021 | CC BY-NC-ND 4.0 | 3 | F3 | U3 | not needed (unused) | keep 3 (C133) |
| zhou2022 | CC BY-NC 4.0 | 2 | S2 | U2 | not needed (unused) | keep 2 (C134) |

## 5. Critical rows with no alternative

These model inputs and test targets have no source in the registry outside the share-alike and non-commercial group that measures the same quantity in full text. Nothing is lost under the recommended treatment, since each stays as a cited fact; this is what would be lost if the owner chose to remove the values entirely.

- **barco2017** (3 rows: i_elbow_ligament_geometry.csv:115-117). Posterior capsule's olecranon footprint (21.9 x 6.8 mm, 1.5 cm2) and its start 0.4 cm from the tip: ligament-spec.toml capsule.posterior (register ligament.toml:670, :693). Lost: the posterior capsule's attachment would be constructed.
- **bernholt2020** (8 rows: i_elbow_ligament_geometry.csv:128-129,131-132,134-136,141). Lateral collateral ligament footprints and centres (RCL 44.3 mm2; LUCL 16.6 and 13.6 mm2; origin and insertion offsets; insertion 24.4 mm below the joint line; tubercle 26.8 mm): ligament-spec.toml lcl_radial and lcl_lateral_ulnar (ligament.toml:1483-1776). Lost: the only full-text 3-D series of the lateral ligaments; the alternatives are abstracts.
- **camp2018** (14 rows: joints/ligaments.csv:3-6,8,12-16,24-27). Anterior-bundle origin offset 11.7 mm and footprint 32.3/187.6 mm2, posterior-bundle offset 5.4 mm, both bundles' lengths at 0/30/60/90 deg: elbow-spec.toml attachments (elbow.toml:354-562), ligament-spec.toml footprints (ligament.toml:885) and three lab constants (labs.toml:176-385). Lost: the length-flexion curves of both bundles; kholinne2017 (CC BY) gives one isometric length only.
- **ikezu2020** (14 rows: i_elbow_ligament_geometry.csv:2-11,16-19). Anterior- and posterior-bundle widths at three sites (3.9/4.8/6.5 and 4.4/4.7/6.9 mm), posterior-bundle thickness 1.0 mm and footprints 18.7/10.8 mm2, asserted by ligament_solids.rs:613-686. Lost: every primary width; gong2025 (CC BY) covers the anterior bundle's thickness only, by another method.
- **miyamura2019** (16 rows: joints/cartilage.csv:2-3,5-6,8-9; i_elbow_cartilage.csv:2,4-7,11-15). Cartilage thickness of every elbow surface (trochlea, capitellum, notch, dish, radial head side): cartilage-spec.toml, elbow-spec.toml and ligament-spec.toml thicknesses and two lab constants (cartilage.toml:165-246, elbow.toml:230-310, ligament.toml:326, :738, labs.toml:295, :312). Lost: the only microscopy-validated map; misir2021 (no open licence) measures by MRI and reads about a third to a half thinner.
- **noriego2023** (6 rows: i_elbow_ligament_geometry.csv:195-198,200-201). LUCL width 14.77 mm at the insertion and thickness 1.26 mm (ligament.toml:1598, :1614), asserted by ligament_solids.rs:638-669. Lost: the band's insertion width (kim2002's 3.3 mm is the midpoint).
- **potau2026** (4 rows: i_elbow_ligament_geometry.csv:48,51,143,145). Annular ligament 2.1 mm and RCL 2.5 mm thick (ligament.toml:1228, :1455). Lost: measured thicknesses (husarik2010 is an abstract; tan2015 a model value).
- **fukai2022** (3 rows: i_elbow_ligament_geometry.csv:110-111,192). Anterior and posterior capsule thickness 1.3 and 2.5 mm (ligament.toml:299, :526, :604). Lost: the only micro-CT thicknesses; the alternatives are abstracts.
- **looney2026** (1 rows: j_real_elbow.csv:12). Anterior-bundle failure strain 0.087 (elbow-spec.toml failure_strain.medial, elbow.toml:671; labs.toml:91, :108, :125), asserted by real_elbow.rs:473-480. Its primary, paletta2006, and the other value, andrews2001, are abstracts without a registry licence field.
- **beason2025** (2 rows: joints/ligaments.csv:54,56). Lab constant MEASURED_STIFFNESS 2.72 N m/deg (labs.toml:453), asserted by muscle_leverage.rs:1264-1281. Only roth2021 (also CC BY-NC-ND) measures the same joint stiffness.
- **roth2021** (11 rows: i_elbow_ligament_validation.csv:2-8,12-13,17-18). Intact and released valgus torque at 5 deg and torque-angle slope, contact area and pressures (i_elbow_ligament_validation.csv:2-18), printed by the ignored long tests ligament_solids.rs:525 and cartilage_layers.rs:535. Lost: the solid elbow's main valgus acceptance target.
- **solitro2021** (4 rows: i_elbow_ligament_geometry.csv:86; i_elbow_ligament_validation.csv:22,25,29). Force-controlled valgus stiffness 1.52 and 1.26 N m/deg and neutral zone 1.15 deg (ligament_solids.rs:548; ligament-solid-report.md:129-130).
- **huffman2023** (1 rows: j_real_elbow.csv:14). Anterior-bundle strain 8.1 % at 5 N m (ligament_solids.rs:562; book/src/joints/real-elbow.md:115).
- **bauer2026** (1 rows: i_elbow_ligament_validation.csv:32). Ulnar external rotation 6.36 deg after LCL release (ligament_solids.rs:1716).
- **kwak2021** (2 rows: i_elbow_ligament_validation.csv:41,44). Radiocapitellar widening 4 and 2 mm after cutting the lateral complex (ligament_solids.rs:776, :1720); arrigoni2021b (CC BY) gives the intact gap only.
- **asik2022** (5 rows: i_elbow_ligament_validation.csv:92,95,98,101,104). Radiocapitellar share of 100 N at 0-120 deg (cartilage_layers.rs:309, :352, :495; finding elbow.toml:888). Other shares exist (kahmann2023, smithson2021) but with no open licence printed.
- **wilps2025** (1 rows: i_multi_elbow_ligament_geometry_round3.csv:14). Varus added by abduction 0.8/0.9/1.1/1.6 deg (ligament_solids.rs:1591; ligament.toml:1735).
- **haugstvedt2001** (23 rows: a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv:2-24). Forearm-rotation moment arms of six muscles across the rotation range (atlas_forearm.rs:514); ettema1998 and murray1995 (copyright, already committed) cover some muscles at fewer angles.

Critical rows that do have an alternative: labott2018's valgus gains (callaway1997 abstract for 90 deg); lieber1997acta (already pooled with cromie2013); calkins2026 (smart2021, CC BY, at another load); varadarajan2019 (meijering2023, CC BY, printed by the same test); beason2025's bundle length 21.8 mm (kholinne2017, CC BY, 21.76 mm).

## 6. Licence notes

Every licence above is the registry's `licence` field as R11 read it. Points where it is unclear or missing:

- **Conflicting records.** haugstvedt2001: the PDF prints 'all rights reserved', OpenAlex lists CC BY-NC; lieber1997acta: Unpaywall CC BY-NC, the PDF 'Copyright Scandinavian University Press'; hatt2023: CC BY 4.0 on the published version, CC BY-NC-ND 3.0 AU in the repository record (if the published version governs, its 5 rows are not restricted); blaker2026: the article is CC BY 4.0, its data set CC BY-SA 4.0 (the rows are our arithmetic on the data set).
- **Not a Creative Commons licence.** mobl-arms-model: BSD 3-Clause for non-commercial use only (software).
- **From an index, not read.** hotchkiss1989 ('index record lists cc by-nc-nd'), otsuka2018 and xu2016 (per Unpaywall/UWSpace, not read), niannaidh2012, miller2025, smith2025, kholinne2020, dasilva2025, kholinne2018 (per Europe PMC or repository records).
- **No version stated.** tribst2012, jang2021, noriego2023, fisse2021, mukai2020, ivanoski2019, tamborrini2020, griswold2023, lamas2023, ono2024, joshi2014, stavinoha2020, and others recorded as plain 'CC BY-NC-ND' number (see the summary table).
- **Missing licence field** among the alternatives named here: lieber1994, paletta2006, andrews2001.

**Settled, 2026-11-16** (from the publisher's page, the article's licence statement or, where the publisher's page answered HTTP 403, the licence the publisher deposited with Crossref; each recorded in the registry `licence` field with where it was read):

| Source | Licence found | Read at | Commercial use | Outcome |
|---|---|---|---|---|
| haugstvedt2001 | journal owner's copyright, no open licence (volume 72, 2001; Creative Commons only from June 2009) | actaorthop.org/actao/article/view/20120 | no | kept (C5), rows marked cited fact; leaves the share-alike/non-commercial report |
| lieber1997acta | journal owner's copyright, no open licence (volume 68, 1997) | actaorthop.org/actao/article/view/20758 | no | kept (C32), rows marked cited fact; leaves the report |
| hatt2023 | CC BY 4.0 (published version governs; the repository record is superseded) | the published PDF; Crossref, version of record | yes | kept: licence found to be CC BY 4.0, rows left as they are |
| blaker2026 | article CC BY 4.0; data set CC BY-SA 4.0 | Crossref (article); Harvard Dataverse API (data set) | data set: share-alike | kept (C41); 11 rows derived, 2 from the article's text marked cited fact |
| mobl-arms-model | BSD 3-Clause for non-commercial use only | SimTK release page | no | kept (C89), marked cited fact |
| hotchkiss1989 | CC BY-NC-ND 4.0 per Crossref (Europe PMC: subscription) | Crossref | no | kept (C67), marked |
| otsuka2018 | CC BY-NC-ND 4.0 | Crossref, version of record | no | kept (C99), marked |
| xu2016 | CC BY-NC-ND 4.0 (version of record and manuscript) | Crossref; UWSpace record | no | kept (C127), marked |
| niannaidh2012 | publisher's version closed; accepted manuscript CC BY-NC-ND 3.0 Ireland | Crossref; UCD repository OAI record | no | kept (C96), marked |
| miller2025 | CC BY-NC-ND 4.0 | Crossref, version of record | no | kept (C87), marked |
| smith2025 | CC BY-NC-ND 4.0 | the publisher's PDF (PMC open-data copy) | no | kept (C117), marked |
| kholinne2020 | CC BY-NC 4.0 | Crossref | no | kept (C78), marked |
| dasilva2025 | CC BY-NC-ND 4.0 | the publisher's PDF (PMC open-data copy) | no | C15 kept and marked; C146 moved local |
| kholinne2018 | CC BY-NC-ND 4.0 | the publisher's PDF (PMC open-data copy) | no | kept (C16, C77), marked |
| tribst2012 | CC BY-NC, no version in the article (SciELO now shows 4.0) | Europe PMC XML; SciELO | no | kept (C122), marked |
| jang2021 | CC BY-NC 4.0 | Europe PMC XML | no | kept (C72), marked |
| noriego2023 | CC BY-NC-ND 4.0 | Crossref, version of record | no | kept (C34), marked |
| fisse2021 | CC BY-NC-ND 4.0 | the published PDF (Bochum repository) | no | moved local (C147) |
| mukai2020 | CC BY-NC-ND 4.0 | Europe PMC XML | no | kept (C90), marked |
| ivanoski2019, tamborrini2020 | CC BY-NC-ND (4.0 by the journal's policy) | the publisher's PDFs; jultrason.pl instructions for authors | no | kept (C71, C121), marked |
| griswold2023, lamas2023 | CC BY-NC-ND 4.0 | Europe PMC XML | no | kept (C62, C82), marked |
| ono2024 | CC BY-NC-ND 4.0 | J-STAGE article page | no | kept (C97), marked |
| joshi2014 | CC BY-NC-ND 4.0 by the journal's policy; the PDF prints only 'Copyright 2014 Via Medica' | Via Medica PDF and editorial policies | no | C74 kept and marked; C150 moved local |
| stavinoha2020 | CC BY-NC-ND 4.0 (DOI 10.1177/2325967120S00264 added) | Europe PMC XML; Crossref | no | kept (C118), marked |

'Marked' means the row's note now begins "cited fact". The sources recorded as plain 'CC BY-NC-ND' without being named above were not re-read; no source with rows to move local was found to allow commercial use.

## 7. Change list

Each item is one source under one action; accept or reject by number. The rows of every item, with their dependents, are in `r11-proposed-changes.csv` (column `item`). Critical items (with a model input or test target) come first in each section.

### 7.1 Keep as cited fact (treatment ii)

The rows listed stay committed as they are; the rest of the same source's transcribed table is in the move-local item of that source. Effect on tests and model: none.

**Applied, 2026-11-16:** all twenty items kept, each row's note now beginning "cited fact"; C5 kept by the owner's decision.

- **C1** asik2022 — keep as cited fact, 5 rows (5 test target); i_elbow_ligament_validation.csv:92,95,98,101,104.
  - line 92 (i_elbow_ligament_validation): force through radiocapitellar joint = 54.56; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:309; register: models/arm/register/elbow.toml:888 — printed, ignored long test (also :352, :495); 55 % in finding radial-share-clearance and :928
  - line 95 (i_elbow_ligament_validation): force through radiocapitellar joint = 69.13; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:309 — printed, ignored long test (also :352, :495)
  - line 98 (i_elbow_ligament_validation): force through radiocapitellar joint = 63.15; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:309 — printed, ignored long test (also :352, :495)
  - line 101 (i_elbow_ligament_validation): force through radiocapitellar joint = 44.22; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:309 — printed, ignored long test (also :352, :495)
  - line 104 (i_elbow_ligament_validation): force through radiocapitellar joint = 38.40; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:309 — printed, ignored long test (also :352, :495)
- **C2** beason2025 — keep as cited fact, 4 rows (1 register evidence, 2 model input, 1 book-quoted); joints/ligaments.csv:53-56.
  - line 54 (joints/ligaments): valgus rotational stiffness at 90 deg flexion [UCL (anterior bundle, whole-joint valgus test)] = 2.72; model input; model: models/arm/register/labs.toml:453; test: crates/biomech_labs/tests/muscle_leverage.rs:1264; register: models/arm/register/elbow.toml:719, models/arm/register/labs.toml:444, models/arm/register/ligament.toml:950, models/arm/register/ligament.toml:1798, models/arm/register/ligament.toml:1882; book: crates/biomech_labs/src/labs/muscle/ligament_restraint.rs:461, book/src/muscle/ligaments.md:135 — read by quantity string; source, read level and SD 0.48 asserted (:1270-1272)
  - line 56 (joints/ligaments): length: mean; medial-side; lateral-side [UCL (anterior bundle)] = 21.8; 27.6; 20.6; model input; model: models/arm/register/labs.toml:402; book: crates/biomech_labs/src/labs/muscle/ligament_restraint.rs:461, book/src/muscle/ligaments.md:17, reference/joints/attachments.md:77
- **C3** bernholt2020 — keep as cited fact, 5 rows (4 model input, 1 register evidence); i_elbow_ligament_geometry.csv:128-132.
  - line 128 (i_elbow_ligament_geometry): humeral footprint area [RCL] = 44.3; model input; model: models/arm/register/ligament.toml:1483, models/arm/ligament-spec.toml:236, models/arm/ligament-spec.toml:245, models/arm/ligament-spec.toml:246; test: models/arm/ligament-solid-report.md:1497
  - line 129 (i_elbow_ligament_geometry): humeral footprint centre to lateral epicondyle: total; anterior; distal; lateral [RCL] = 9.2; 6.6; 5.6; -1.6; model input; model: models/arm/register/ligament.toml:1534, models/arm/ligament-spec.toml:236; test: crates/arm_builder/src/ligaments.rs:1983, models/arm/ligament-build-report.md:17; register: models/arm/register/gaps.toml:27, models/arm/register/ligament.toml:1870, models/arm/register/ligament.toml:1906
  - line 131 (i_elbow_ligament_geometry): humeral footprint area [LUCL] = 16.6; model input; model: models/arm/register/ligament.toml:1647, models/arm/ligament-spec.toml:284; test: models/arm/ligament-solid-report.md:1498
  - line 132 (i_elbow_ligament_geometry): humeral footprint centre to lateral epicondyle: total; anterior; distal; lateral [LUCL] = 13.2; 7.1; 9.8; -2.4; model input; model: models/arm/register/ligament.toml:1714, models/arm/register/ligament.toml:1776, models/arm/ligament-spec.toml:271, models/arm/ligament-spec.toml:275; test: crates/arm_builder/src/ligaments.rs:1996, models/arm/ligament-build-report.md:20; register: models/arm/register/elbow.toml:589, models/arm/register/gaps.toml:27, models/arm/register/ligament.toml:1870
- **C4** camp2018 — keep as cited fact, 20 rows (10 model input, 1 test target, 6 book-quoted, 3 register evidence); joints/ligaments.csv:3-4,12-20,22-30.
  - line 3 (joints/ligaments): humeral origin footprint area [MCL anterior bundle (AB)] = 32.3; model input; model: models/arm/register/elbow.toml:423, models/arm/register/ligament.toml:885, models/arm/elbow-spec.toml:114, models/arm/elbow-spec.toml:119, models/arm/ligament-spec.toml:135, models/arm/ligament-spec.toml:136; test: models/arm/ligament-solid-report.md:41; register: models/arm/register/ligament.toml:870, models/arm/register/ligament.toml:1858; book: book/src/joints/ligaments-3d.md:53, reference/joints/attachments.md:55, reference/joints/attachments.md:57
  - line 4 (joints/ligaments): ulnar insertion footprint area [MCL anterior bundle (AB)] = 187.6; model input; model: models/arm/register/ligament.toml:885, models/arm/ligament-spec.toml:135, models/arm/ligament-spec.toml:136; test: models/arm/ligament-solid-report.md:41; register: models/arm/register/ligament.toml:870, models/arm/register/ligament.toml:1858; book: reference/joints/attachments.md:64
  - line 12 (joints/ligaments): origin-centre to apparent-insertion-centre distance at 0 deg flexion [MCL anterior bundle (AB)] = 20.3; model input; model: models/arm/register/elbow.toml:465, models/arm/register/labs.toml:193, models/arm/register/labs.toml:385, models/arm/elbow-spec.toml:119, models/arm/elbow-spec.toml:125; test: crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1492; book: book/src/joints/ligaments-3d.md:49, book/src/muscle/ligaments.md:17, reference/joints/attachments.md:76
  - line 13 (joints/ligaments): origin-centre to apparent-insertion-centre distance at 30 deg flexion [MCL anterior bundle (AB)] = 21.3; model input; model: models/arm/register/elbow.toml:465, models/arm/register/labs.toml:193, models/arm/register/labs.toml:385, models/arm/elbow-spec.toml:119, models/arm/elbow-spec.toml:125; book: book/src/joints/ligaments-3d.md:49, reference/joints/attachments.md:76
  - line 14 (joints/ligaments): origin-centre to apparent-insertion-centre distance at 60 deg flexion [MCL anterior bundle (AB)] = 22.3; model input; model: models/arm/register/elbow.toml:465, models/arm/register/labs.toml:193, models/arm/register/labs.toml:385, models/arm/elbow-spec.toml:119, models/arm/elbow-spec.toml:125; book: book/src/joints/ligaments-3d.md:49, reference/joints/attachments.md:76
  - line 15 (joints/ligaments): origin-centre to apparent-insertion-centre distance at 90 deg flexion [MCL anterior bundle (AB)] = 22.6; model input; model: models/arm/register/elbow.toml:465, models/arm/register/labs.toml:193, models/arm/register/labs.toml:385, models/arm/elbow-spec.toml:119, models/arm/elbow-spec.toml:125; test: crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1492; book: book/src/joints/ligaments-3d.md:49, book/src/muscle/ligaments.md:17, reference/joints/attachments.md:76
  - line 16 (joints/ligaments): origin-centre to insertion-geometric-centroid distance at 0 deg flexion [MCL anterior bundle (AB)] = 27.2; test target; test: models/arm/ligament-solid-report.md:1492; register: models/arm/register/ligament.toml:870; book: reference/joints/attachments.md:76
  - line 24 (joints/ligaments): origin-centre to insertion-centre distance at 0 deg flexion [MCL posterior bundle (PB)] = 16.4; model input; model: models/arm/register/elbow.toml:562, models/arm/register/labs.toml:210, models/arm/elbow-spec.toml:131; test: crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1496; book: book/src/joints/ligaments-3d.md:55, book/src/muscle/ligaments.md:17, reference/joints/attachments.md:100, reference/joints/attachments.md:102
  - line 25 (joints/ligaments): origin-centre to insertion-centre distance at 30 deg flexion [MCL posterior bundle (PB)] = 15.5; model input; model: models/arm/register/elbow.toml:562, models/arm/register/labs.toml:210, models/arm/elbow-spec.toml:131; test: models/arm/ligament-solid-report.md:1496; book: book/src/joints/ligaments-3d.md:55, reference/joints/attachments.md:100, reference/joints/attachments.md:102
  - line 26 (joints/ligaments): origin-centre to insertion-centre distance at 60 deg flexion [MCL posterior bundle (PB)] = 15.0; model input; model: models/arm/register/elbow.toml:562, models/arm/register/labs.toml:210, models/arm/elbow-spec.toml:131; test: crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1496; book: book/src/joints/ligaments-3d.md:55, book/src/muscle/ligaments.md:17, reference/joints/attachments.md:100, reference/joints/attachments.md:102
  - line 27 (joints/ligaments): origin-centre to insertion-centre distance at 90 deg flexion [MCL posterior bundle (PB)] = 16.0; model input; model: models/arm/register/elbow.toml:562, models/arm/register/labs.toml:210, models/arm/elbow-spec.toml:131, models/arm/ligament-spec.toml:135, models/arm/ligament-spec.toml:136; register: models/arm/register/ligament.toml:870, models/arm/register/ligament.toml:1834, models/arm/register/ligament.toml:1858; book: book/src/joints/ligaments-3d.md:55, reference/joints/attachments.md:100, reference/joints/attachments.md:102
- **C5** haugstvedt2001 — keep as cited fact, 23 rows (23 test target); a_haugstvedt2001_fig3_forearm_rotation_moment_arms.csv:2-24.
  - all 23 rows: moment arms of biceps, supinator, extensor and flexor carpi ulnaris, pronator quadratus (two heads) and pronator teres read from Fig. 3 at several rotation angles; test target, read whole by crates/biomech_arm/tests/atlas_forearm.rs:514 and printed beside the model (no assertion).
  - **Owner decision.** The whole of Fig. 3, read point by point. README rule 2 counts 'a distance measured on its images' as a derived value, and these are values read from the figure with a stated read uncertainty; but the 23 rows reproduce the figure's data. Keeping them leaves the test as it is. Moving them local needs atlas_forearm.rs:514 to skip the comparison when the file is absent (a test change), and the table's subject record (reference/measurements/subjects/muscle-tendon-and-body.toml:124) to keep the table file or drop the table name.
- **C6** ikezu2020 — keep as cited fact, 34 rows (4 test target, 10 model input, 20 register evidence); i_elbow_ligament_geometry.csv:2-11,13,16-19,28-40,42-47.
  - line 2 (i_elbow_ligament_geometry): length, midpoint of origin to midpoint of insertion [MCL anterior bundle] = 21.8; test target; test: crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1492; register: models/arm/register/elbow.toml:471
  - line 3 (i_elbow_ligament_geometry): width at proximal site (humeral attachment) [MCL anterior bundle] = 3.9; model input; model: models/arm/register/ligament.toml:807, models/arm/ligament-spec.toml:129, models/arm/ligament-spec.toml:132, models/arm/ligament-spec.toml:136; test: crates/biomech_arm/tests/ligament_solids.rs:621, crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, crates/biomech_arm/tests/ligament_solids.rs:675, models/arm/ligament-solid-report.md:1488; register: models/arm/register/ligament.toml:1858 — asserted widths/thickness (:663-669); section bound 5.9-13.1 mm2 from 4.8 and 1.9 (:686)
  - line 4 (i_elbow_ligament_geometry): width at intermediate site [MCL anterior bundle] = 4.8; model input; model: models/arm/register/ligament.toml:807, models/arm/ligament-spec.toml:129, models/arm/ligament-spec.toml:132, models/arm/ligament-spec.toml:136; test: crates/biomech_arm/tests/ligament_solids.rs:621, crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, crates/biomech_arm/tests/ligament_solids.rs:675, models/arm/ligament-solid-report.md:1488; register: models/arm/register/ligament.toml:1858 — asserted widths/thickness (:663-669); section bound 5.9-13.1 mm2 from 4.8 and 1.9 (:686)
  - line 5 (i_elbow_ligament_geometry): width at distal site (ulnar attachment) [MCL anterior bundle] = 6.5; model input; model: models/arm/register/ligament.toml:807, models/arm/ligament-spec.toml:129, models/arm/ligament-spec.toml:132, models/arm/ligament-spec.toml:136; test: crates/biomech_arm/tests/ligament_solids.rs:621, crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1488; register: models/arm/register/ligament.toml:870, models/arm/register/ligament.toml:1858 — asserted widths/thickness (:663-669); section bound 5.9-13.1 mm2 from 4.8 and 1.9 (:686)
  - line 6 (i_elbow_ligament_geometry): thickness at intermediate site [MCL anterior bundle] = 1.9; model input; model: models/arm/register/ligament.toml:828, models/arm/ligament-spec.toml:129, models/arm/ligament-spec.toml:132, models/arm/ligament-spec.toml:136, models/arm/ligament-spec.toml:195; test: crates/biomech_arm/tests/ligament_solids.rs:621, crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, crates/biomech_arm/tests/ligament_solids.rs:675, models/arm/ligament-solid-report.md:37, models/arm/ligament-solid-report.md:1489; register: models/arm/register/ligament.toml:819, models/arm/register/ligament.toml:1846 — asserted widths/thickness (:663-669); section bound 5.9-13.1 mm2 from 4.8 and 1.9 (:686)
  - line 7 (i_elbow_ligament_geometry): length, midpoint of origin to midpoint of insertion [MCL posterior bundle] = 12.6; test target; test: crates/biomech_arm/tests/ligament_solids.rs:620, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1496; register: models/arm/register/elbow.toml:568
  - line 8 (i_elbow_ligament_geometry): width at proximal site [MCL posterior bundle] = 4.4; model input; model: models/arm/register/ligament.toml:1058, models/arm/ligament-spec.toml:159, models/arm/ligament-spec.toml:162, models/arm/ligament-spec.toml:165; test: crates/biomech_arm/tests/ligament_solids.rs:627, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1494; register: models/arm/register/ligament.toml:1846 — asserted: built widths/thickness equal the published ones (:663-669)
  - line 9 (i_elbow_ligament_geometry): width at intermediate site [MCL posterior bundle] = 4.7; model input; model: models/arm/register/ligament.toml:1058, models/arm/ligament-spec.toml:159, models/arm/ligament-spec.toml:162, models/arm/ligament-spec.toml:165; test: crates/biomech_arm/tests/ligament_solids.rs:627, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1494; register: models/arm/register/ligament.toml:813 — asserted: built widths/thickness equal the published ones (:663-669)
  - line 10 (i_elbow_ligament_geometry): width at distal site (ulnar attachment) [MCL posterior bundle] = 6.9; model input; model: models/arm/register/ligament.toml:1058, models/arm/ligament-spec.toml:159, models/arm/ligament-spec.toml:162, models/arm/ligament-spec.toml:165; test: crates/biomech_arm/tests/ligament_solids.rs:627, crates/biomech_arm/tests/ligament_solids.rs:626, models/arm/ligament-solid-report.md:1494 — asserted: built widths/thickness equal the published ones (:663-669)
  - line 11 (i_elbow_ligament_geometry): thickness at intermediate site [MCL posterior bundle] = 1.0; model input; model: models/arm/register/ligament.toml:1079; test: crates/biomech_arm/tests/ligament_solids.rs:627 — asserted: built widths/thickness equal the published ones (:663-669); used candidate 1.0 (SD 0.3) mm
  - line 16 (i_elbow_ligament_geometry): humeral footprint area [MCL anterior bundle] = 24.8; test target; test: models/arm/ligament-solid-report.md:41, models/arm/ligament-solid-report.md:1491; register: models/arm/register/elbow.toml:429, models/arm/register/ligament.toml:870, models/arm/register/ligament.toml:880, models/arm/register/ligament.toml:1858, models/arm/ligament-spec.toml:132, models/arm/ligament-spec.toml:136
  - line 17 (i_elbow_ligament_geometry): ulnar footprint area [MCL anterior bundle] = 79.9; test target; test: models/arm/ligament-solid-report.md:41, models/arm/ligament-solid-report.md:1491; register: models/arm/register/ligament.toml:870, models/arm/register/ligament.toml:880, models/arm/register/ligament.toml:1858, models/arm/ligament-spec.toml:132, models/arm/ligament-spec.toml:136
  - line 18 (i_elbow_ligament_geometry): humeral footprint area [MCL posterior bundle] = 18.7; model input; model: models/arm/register/ligament.toml:1112, models/arm/ligament-spec.toml:159, models/arm/ligament-spec.toml:162, models/arm/ligament-spec.toml:165
  - line 19 (i_elbow_ligament_geometry): ulnar footprint area [MCL posterior bundle] = 10.8; model input; model: models/arm/register/ligament.toml:1112, models/arm/ligament-spec.toml:159, models/arm/ligament-spec.toml:162, models/arm/ligament-spec.toml:165
- **C7** kwak2021 — keep as cited fact, 2 rows (2 test target); i_elbow_ligament_validation.csv:41,44.
  - line 41 (i_elbow_ligament_validation): increase in radiocapitellar joint space vs intact = 4; test target; test: crates/biomech_arm/tests/ligament_solids.rs:776 — printed proxy in ignored long tests (also :1720)
  - line 44 (i_elbow_ligament_validation): increase in radiocapitellar joint space vs intact = 2; test target; test: crates/biomech_arm/tests/ligament_solids.rs:776 — printed proxy in ignored long tests (also :1720)
- **C8** looney2026 — keep as cited fact, 8 rows (7 register evidence, 1 model input); i_elbow_ucl_native_joint_tests.csv:16,20-21,25,32-33,36; j_real_elbow.csv:12.
  - line 12 (j_real_elbow): strain of the native anterior bundle at its greatest valgus moment = 0.087; model input; model: models/arm/register/elbow.toml:671, models/arm/register/labs.toml:91, models/arm/register/labs.toml:108, models/arm/register/labs.toml:125, models/arm/elbow-spec.toml:169; test: crates/biomech_arm/tests/real_elbow.rs:473; book: book/src/joints/ligaments-3d.md:85 — read by key; asserted equal to every ligament's failure_strain
- **C9** miyamura2019 — keep as cited fact, 11 rows (10 model input, 1 register evidence); i_elbow_cartilage.csv:2,4-8,11-15.
  - line 2 (i_elbow_cartilage): thickness median (IQR) and range of specimen means [capitellum cartilage (elbow)] = 1.08 (0.98, 1.22); model input; model: models/arm/register/cartilage.toml:165, models/arm/register/elbow.toml:281, models/arm/register/labs.toml:312, models/arm/elbow-spec.toml:82, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44; test: models/arm/ligament-solid-report.md:845; register: models/arm/register/cartilage.toml:259; book: crates/biomech_labs/src/labs/joints/surface_fit.rs:334, book/src/joints/contact.md:66, book/src/joints/what-a-joint-is.md:20, book/src/joints/surfaces.md:152
  - line 4 (i_elbow_cartilage): thickness median (IQR) and range of specimen means [trochlea cartilage (elbow)] = 0.89 (0.83, 1.10); model input; model: models/arm/register/elbow.toml:230
  - line 5 (i_elbow_cartilage): thickness median (IQR) and range [distal humerus cartilage (elbow) - capitellum anterior zone] = 1.05 (0.88, 1.13); model input; model: models/arm/register/cartilage.toml:195, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44
  - line 6 (i_elbow_cartilage): thickness median (IQR) and range [distal humerus cartilage (elbow) - capitellum inferior zone] = 1.23 (1.14, 1.36); model input; model: models/arm/register/cartilage.toml:195, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44; register: models/arm/register/cartilage.toml:259
  - line 7 (i_elbow_cartilage): thickness median (IQR) and range [distal humerus cartilage (elbow) - capitellum posterior zone] = 0.67 (0.48, 0.79); model input; model: models/arm/register/cartilage.toml:165, models/arm/register/cartilage.toml:195, models/arm/register/cartilage.toml:246, models/arm/register/elbow.toml:310, models/arm/register/ligament.toml:738, models/arm/cartilage-spec.toml:41 ...; register: models/arm/register/cartilage.toml:259
  - line 11 (i_elbow_cartilage): thickness median (IQR) and range [distal humerus cartilage (elbow) - trochlea anterior zone] = 0.87 (0.81, 1.01); model input; model: models/arm/register/cartilage.toml:165, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44; test: models/arm/ligament-solid-report.md:845
  - line 12 (i_elbow_cartilage): thickness median (IQR) and range [distal humerus cartilage (elbow) - trochlea inferior zone] = 1.08 (0.94, 1.30); model input; model: models/arm/register/cartilage.toml:165, models/arm/register/elbow.toml:281, models/arm/register/labs.toml:312, models/arm/elbow-spec.toml:82, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44 ...; test: models/arm/ligament-solid-report.md:845; register: models/arm/register/cartilage.toml:259; book: crates/biomech_labs/src/labs/joints/surface_fit.rs:334, book/src/joints/contact.md:66, book/src/joints/what-a-joint-is.md:20, book/src/joints/surfaces.md:152
  - line 13 (i_elbow_cartilage): thickness median (IQR) and range [distal humerus cartilage (elbow) - trochlea posterior zone] = 0.79 (0.70, 0.95); model input; model: models/arm/register/cartilage.toml:165, models/arm/register/cartilage.toml:195, models/arm/register/cartilage.toml:246, models/arm/register/elbow.toml:310, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44; register: models/arm/register/cartilage.toml:259
  - line 14 (i_elbow_cartilage): thickness median: deepest; 25%; 50%; 75%; rim circumference [radial head dish cartilage (elbow)] = 0.75; 0.76; 0.79; 0.90; 1.15; model input; model: models/arm/register/cartilage.toml:165, models/arm/register/cartilage.toml:195, models/arm/register/cartilage.toml:246, models/arm/register/elbow.toml:310, models/arm/cartilage-spec.toml:41, models/arm/cartilage-spec.toml:44; register: models/arm/register/cartilage.toml:259
  - line 15 (i_elbow_cartilage): thickness median: levels 1 (proximal) to 5 (distal) [radial head side (PRUJ) cartilage (elbow)] = 1.06; 0.74; 0.51; 0.44; 0.28; model input; model: models/arm/register/ligament.toml:326, models/arm/ligament-spec.toml:40, models/arm/ligament-spec.toml:113; register: models/arm/register/cartilage.toml:259, models/arm/register/ligament.toml:713, models/arm/register/ligament.toml:1894
- **C10** potau2026 — keep as cited fact, 7 rows (2 test target, 3 register evidence, 2 model input); i_elbow_ligament_geometry.csv:48-51,143,145,147.
  - line 48 (i_elbow_ligament_geometry): thickness at central region, measured after removal [MCL anterior bundle (UCLA)] = 3.3; test target; test: models/arm/ligament-solid-report.md:1489; register: models/arm/register/ligament.toml:819, models/arm/register/ligament.toml:834, models/arm/register/ligament.toml:1446, models/arm/register/ligament.toml:1846, models/arm/ligament-spec.toml:133, models/arm/ligament-spec.toml:194 ...
  - line 51 (i_elbow_ligament_geometry): excised ligament mass (per specimen) [MCL anterior bundle (UCLA)] = 0.69, 0.47, 0.48, 0.52, 0.58, 0.64; test target; test: models/arm/ligament-solid-report.md:1493; register: models/arm/register/ligament.toml:1446, models/arm/register/ligament.toml:1846, models/arm/ligament-spec.toml:194, models/arm/ligament-spec.toml:195
  - line 143 (i_elbow_ligament_geometry): thickness at central region (caliper, after removal) [RCL] = 2.5; model input; model: models/arm/register/ligament.toml:1455, models/arm/ligament-spec.toml:133, models/arm/ligament-spec.toml:242; test: models/arm/ligament-solid-report.md:38, models/arm/ligament-solid-report.md:1489, models/arm/ligament-solid-report.md:1497; register: models/arm/register/ligament.toml:819, models/arm/register/ligament.toml:1446
  - line 145 (i_elbow_ligament_geometry): thickness at central region (caliper, after removal) [annular ligament] = 2.1; model input; model: models/arm/register/ligament.toml:1228, models/arm/ligament-spec.toml:133, models/arm/ligament-spec.toml:163, models/arm/ligament-spec.toml:194, models/arm/ligament-spec.toml:195; test: models/arm/ligament-solid-report.md:39, models/arm/ligament-solid-report.md:1499; register: models/arm/register/ligament.toml:1085, models/arm/register/ligament.toml:1219, models/arm/register/ligament.toml:1446, models/arm/register/ligament.toml:1846
- **C11** roth2021 — keep as cited fact, 14 rows (11 test target, 3 book-quoted); i_elbow_ligament_validation.csv:2-8,12-14,16-18,21.
  - line 2 (i_elbow_ligament_validation): valgus torque at 5 deg = 6.23; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, crates/biomech_arm/tests/cartilage_layers.rs:535, models/arm/ligament-solid-report.md:125, models/arm/ligament-solid-report.md:540, models/arm/ligament-solid-report.md:609, models/arm/ligament-solid-report.md:950 ...
  - line 3 (i_elbow_ligament_validation): slope of linear region of torque-angle curve = 2.29; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, models/arm/ligament-solid-report.md:126, models/arm/ligament-solid-report.md:610, models/arm/ligament-solid-report.md:951, models/arm/ligament-solid-report.md:1301, models/arm/ligament-solid-report.md:1562; register: models/arm/register/ligament.toml:958, models/arm/register/ligament.toml:1798, models/arm/register/ligament.toml:1882; book: book/src/joints/real-elbow.md:84
  - line 4 (i_elbow_ligament_validation): contact area = 68; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:535; book: book/src/joints/real-elbow.md:125 — 68 SD 38 mm2 printed; ignored long test
  - line 5 (i_elbow_ligament_validation): mean contact pressure = 0.75; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:505, crates/biomech_arm/tests/cartilage_layers.rs:535, models/arm/ligament-solid-report.md:156, models/arm/ligament-solid-report.md:538, models/arm/ligament-solid-report.md:916
  - line 6 (i_elbow_ligament_validation): peak contact pressure = 1.59; test target; test: crates/biomech_arm/tests/cartilage_layers.rs:505, crates/biomech_arm/tests/cartilage_layers.rs:535, models/arm/ligament-solid-report.md:156, models/arm/ligament-solid-report.md:538, models/arm/ligament-solid-report.md:635; book: book/src/joints/real-elbow.md:125
  - line 7 (i_elbow_ligament_validation): valgus torque at 5 deg = 1.90; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, models/arm/ligament-solid-report.md:127, models/arm/ligament-solid-report.md:440, models/arm/ligament-solid-report.md:543, models/arm/ligament-solid-report.md:611, models/arm/ligament-solid-report.md:952 ...
  - line 8 (i_elbow_ligament_validation): slope of linear region of torque-angle curve = 0.91; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, models/arm/ligament-solid-report.md:128, models/arm/ligament-solid-report.md:441, models/arm/ligament-solid-report.md:612, models/arm/ligament-solid-report.md:953, models/arm/ligament-solid-report.md:1301 ...
  - line 12 (i_elbow_ligament_validation): valgus torque at 5 deg = 7.11; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, crates/biomech_arm/tests/cartilage_layers.rs:535, models/arm/ligament-solid-report.md:125, models/arm/ligament-solid-report.md:540, models/arm/ligament-solid-report.md:609, models/arm/ligament-solid-report.md:950 ...
  - line 13 (i_elbow_ligament_validation): slope of linear region of torque-angle curve = 2.16; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, models/arm/ligament-solid-report.md:126, models/arm/ligament-solid-report.md:610, models/arm/ligament-solid-report.md:951, models/arm/ligament-solid-report.md:1301, models/arm/ligament-solid-report.md:1562; register: models/arm/register/ligament.toml:958, models/arm/register/ligament.toml:1798, models/arm/register/ligament.toml:1882; book: book/src/joints/real-elbow.md:84
  - line 17 (i_elbow_ligament_validation): valgus torque at 5 deg = 3.31; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, models/arm/ligament-solid-report.md:127, models/arm/ligament-solid-report.md:440, models/arm/ligament-solid-report.md:543, models/arm/ligament-solid-report.md:611, models/arm/ligament-solid-report.md:952 ...
  - line 18 (i_elbow_ligament_validation): slope of linear region of torque-angle curve = 1.24; test target; test: crates/biomech_arm/tests/ligament_solids.rs:525, models/arm/ligament-solid-report.md:128, models/arm/ligament-solid-report.md:441, models/arm/ligament-solid-report.md:612, models/arm/ligament-solid-report.md:953, models/arm/ligament-solid-report.md:1303 ...
- **C12** anakwenze2014 — keep as cited fact, 3 rows (3 register evidence); i_multi_elbow_ligament_geometry_round3.csv:2,4,6.
- **C13** behnoush2016 — keep as cited fact, 2 rows (2 register evidence); h_multi_forearm_wrist_ranges_round3.csv:14-15.
- **C14** campisi2023 — keep as cited fact, 5 rows (5 register evidence); b_multi_fibre_arrangement_r10b.csv:24,28,32,36,40.
- **C15** dasilva2025 — keep as cited fact, 6 rows (6 register evidence); i_elbow_ucl_native_joint_tests.csv:2,6-7,9,13-14.
- **C16** kholinne2018 — keep as cited fact, 4 rows (4 register evidence); i_elbow_ligament_fibre_length_change.csv:2-5.
- **C17** labott2018 — keep as cited fact, 4 rows (1 register evidence, 3 book-quoted); joints/ligaments.csv:69,71,73-74.
- **C18** loy2018 — keep as cited fact, 3 rows (3 register evidence); i_multi_cartilage_ligament_moduli_round3.csv:2-3,5.
- **C19** mcgee2026 — keep as cited fact, 3 rows (3 register evidence); b_multi_fibre_arrangement_r10b.csv:6,9,12.
- **C20** naghdbishi2025 — keep as cited fact, 1 rows (1 register evidence); i_elbow_fe_ligament_models.csv:36.

### 7.2 Replace with a pooled value (treatment iii, options)

**Not accepted (owner, 2026-11-16):** no value changed.

n-weighted mean m = Σ nᵢxᵢ / N; combined SD = √[(Σ(nᵢ−1)sᵢ² + Σnᵢ(xᵢ−m)²)/(N−1)]. None is needed for the licence: each source row can stay as a cited fact. Each would change a model value or a lab constant and a test.

- **C21** valgus stiffness of the intact elbow at 90 deg (lab constant MEASURED_STIFFNESS, crates/biomech_labs/src/labs/muscle/ligament_restraint.rs:40) (row reference/joints/ligaments.csv:54). Not recommended.
  - beason2025 (joints/ligaments.csv:54; 20 elbows of men 19-40 y): 2.72 (SD 0.48), n 20
  - roth2021 reconstruction group, intact (i_elbow_ligament_validation.csv:3; 10 elbows, 41 y): 2.29 (SD 0.57), n 10
  - roth2021 repair group, intact (i_elbow_ligament_validation.csv:13; 10 elbows, 41 y): 2.16 (SD 0.88), n 10
  - m = (20×2.72 + 10×2.29 + 10×2.16) / 40 = 98.9 / 40 = **2.473 N m/deg**; within-group Σ(n−1)s² = 14.27, between-group Σn(x−m)² = 2.535, combined SD = √(16.81/39) = 0.656.
  - Difference from the current 2.72 (SD 0.48): -0.248 N m/deg (-9.1 %).
  - Caveat: both sources are CC BY-NC-ND, so pooling does not remove the dependence, it only makes the value our derivation; protocols differ (beason2025 a failure test, roth2021 cycled 0-5 deg).
  - Effect: lab plot series and constant change; crates/biomech_labs/tests/muscle_leverage.rs:1264-1281 asserts source_id beason2025, SD 0.48 and a 4.6 cm lever within 0.48 of the mean: needs a derived row and new bounds; book/src/muscle/ligaments.md:135 quotes 2.72.
- **C22** strain of the anterior bundle at failure (elbow-spec.toml failure_strain.medial; three lab FAILURE_STRAIN constants) (row reference/measurements/j_real_elbow.csv:12). Not recommended.
  - looney2026 Table 3, quoting Paletta 2006 (j_real_elbow.csv:12; markers, 10 elbows): 0.087 (SD 0.042), n 10
  - andrews2001, abstract (j_real_elbow.csv:13; strain gauge, 5 elbows; licence field missing in the registry): 0.1196 (SD 0.0651), n 5
  - m = (10×0.087 + 5×0.1196) / 15 = 1.468 / 15 = **0.09787 strain**; within-group Σ(n−1)s² = 0.03283, between-group Σn(x−m)² = 0.003543, combined SD = √(0.03637/14) = 0.051.
  - Difference from the current 0.087 (SD 0.042): +0.0109 strain (+12.5 %).
  - Caveat: different methods (optical markers at the greatest moment against a strain gauge at failure); andrews2001 read as an abstract only.
  - Effect: elbow-spec.toml failure_strain.medial and labs.toml FAILURE_STRAIN entries change; crates/biomech_arm/tests/real_elbow.rs:473-480 asserts each ligament's failure_strain equals the j_real_elbow row, so the row read must become the derived one; every 'per cent of failure' printout changes.
- **C23** in situ thickness of the anterior bundle (ligament-spec.toml structures[mcl_anterior_bundle].thickness_mm) (row reference/measurements/i_elbow_ligament_geometry.csv:6). Not recommended.
  - ikezu2020 Table 3 (i_elbow_ligament_geometry.csv:6; calliper in situ, 44 embalmed bundles, 82 y): 1.9 (SD 0.4), n 44
  - gong2025, CC BY 4.0 (i_elbow_ligament_geometry.csv:56; B-mode ultrasound at the trochlear apex, 13 living adults 18-40 y): 1.3 (SD 0.26), n 13
  - m = (44×1.9 + 13×1.3) / 57 = 100.5 / 57 = **1.763 mm**; within-group Σ(n−1)s² = 7.691, between-group Σn(x−m)² = 3.613, combined SD = √(11.3/56) = 0.449.
  - Difference from the current 1.9 (SD 0.4): -0.137 mm (-7.2 %).
  - Caveat: different methods and sites (calliper at the intermediate site against ultrasound of the superficial ligament at the trochlear apex); register finding thickness-by-method chose the in situ calliper value.
  - Effect: ligament-spec.toml thickness and the solid ligament rebuild (models/arm/ligaments.json); crates/biomech_arm/tests/ligament_solids.rs:621 and the asserted thickness (:669) change; the section bound 5.9-13.1 mm2 (:686) still holds at 4.8 x 1.76 = 8.4 mm2; calibrated fibre factor and every ligament-solid-report result move.

Already a pooled derivation in the model, for comparison: the ECRB sarcomere length at the neutral wrist, (13 × 3.49 + 7 × 3.255) / 20 = 3.408 µm from lieber1997acta and the midpoint of cromie2013's 2.93 and 3.58 µm (atlas_forearm.rs:947-963; spec.toml:259).

### 7.3 Keep (treatment i)

Single facts, a few numbers from the text, or rows already marked derived or summarised. No change.

**Applied, 2026-11-16:** kept; each row not already marked derived or summarised now has a note beginning "cited fact", except hatt2023's (C65), whose licence was found to be CC BY 4.0 and which were left as they are. Borderline, for the owner's attention: sources with ten or more numbers from their text, which are individually facts but together close to a transcription of the results: bernholt2020, blaker2026, camp2018, labott2018, michinobu2024, miyamura2019, mukai2020, pain2002, solitro2021, xu2022.

| Item | Source | Rows | Classes | Lines |
|---|---|---|---|---|
| C24 | barco2017 | 9 | 6 unused, 3 model input | i_elbow_ligament_geometry.csv:114-117; k_multi_aponeuroses_origins_r10a.csv:21-23,25-26 |
| C25 | bauer2026 | 7 | 1 test target, 6 unused | i_elbow_ligament_validation.csv:32-38 |
| C26 | bernholt2020 | 10 | 5 unused, 4 model input, 1 register evidence | i_elbow_attachment_footprints.csv:87; i_elbow_ligament_geometry.csv:134-142 |
| C27 | calkins2026 | 5 | 2 model input, 2 unused, 1 register evidence | d_arm_tendon_strain_at_peak_force.csv:2-6 |
| C28 | camp2018 | 13 | 1 test target, 2 model input, 3 book-quoted, 4 register evidence, 3 unused | joints/ligaments.csv:5-11,31-36 |
| C29 | fukai2022 | 5 | 2 model input, 1 test target, 2 unused | i_elbow_ligament_geometry.csv:110-111,192-194 |
| C30 | huffman2023 | 1 | 1 test target | j_real_elbow.csv:14 |
| C31 | labott2018 | 16 | 5 test target, 5 book-quoted, 6 unused | joints/ligaments.csv:72,75-80; joints/stability.csv:8,11,23-24; j_real_elbow.csv:7-11 |
| C32 | lieber1997acta | 6 | 1 model input, 1 register evidence, 4 unused | h_multi_sarcomere_and_latissimus_round3.csv:9-14 |
| C33 | miyamura2019 | 10 | 3 unused, 6 model input, 1 register evidence | joints/cartilage.csv:2-10; i_elbow_cartilage.csv:17 |
| C34 | noriego2023 | 8 | 2 test target, 4 model input, 1 register evidence, 1 unused | i_elbow_ligament_geometry.csv:195-202 |
| C35 | solitro2021 | 12 | 4 test target, 8 unused | i_elbow_ligament_geometry.csv:86-87; i_elbow_ligament_validation.csv:22-31 |
| C36 | varadarajan2019 | 1 | 1 test target | j_real_elbow.csv:16 |
| C37 | wilps2025 | 4 | 2 unused, 1 register evidence, 1 test target | i_multi_elbow_ligament_geometry_round3.csv:12-15 |
| C38 | anakwenze2014 | 1 | 1 unused | i_multi_elbow_ligament_geometry_round3.csv:7 |
| C39 | beason2025 | 2 | 2 unused | joints/ligaments.csv:57-58 |
| C40 | benes2026 | 4 | 4 unused | i_multi_arm_muscle_footprints_r10b.csv:98-101 |
| C41 | blaker2026 | 13 | 9 unused, 4 register evidence | d_multi_muscle_tendon_junctions_r10b.csv:85-97 |
| C42 | bois2020 | 6 | 6 unused | i_multi_arm_muscle_footprints_r10b.csv:48-53 |
| C43 | buck2010 | 1 | 1 register evidence | i_multi_elbow_ligament_geometry_round3.csv:55 |
| C44 | caetano2018 | 3 | 3 unused | i_elbow_attachment_footprints.csv:45-46; i_elbow_body_targets.csv:33 |
| C45 | cala2024 | 1 | 1 unused | k_multi_fat_layers_attachment_r9b.csv:31 |
| C46 | calvogallego2018 | 6 | 6 unused | k_multi_adipose_mechanics_r9b.csv:20,27-28,36-38 |
| C47 | campisi2023 | 4 | 4 unused | b_multi_fibre_arrangement_r10b.csv:2,23,44; i_multi_arm_muscle_footprints_r10b.csv:87 |
| C48 | campisi2024 | 3 | 3 unused | b_multi_fibre_arrangement_r10b.csv:3,45; i_multi_arm_muscle_footprints_r10b.csv:88 |
| C49 | carlson2023 | 5 | 5 unused | joints/cartilage.csv:14-18 |
| C50 | carpentier2023 | 2 | 2 unused | g_multi_arm_fat_distribution_r9b.csv:101-102 |
| C51 | challis2008 | 7 | 7 unused | g_multi_wobbling_mass_r9.csv:32-38 |
| C52 | chen2014radial | 2 | 2 unused | k_multi_neurovascular_r10a.csv:10-11 |
| C53 | choi2023 | 1 | 1 unused | k_multi_fat_layers_attachment_r9b.csv:72 |
| C54 | dancker2017 | 1 | 1 unused | i_multi_arm_muscle_footprints_r10b.csv:61 |
| C55 | dehaan2011 | 1 | 1 unused | i_elbow_ligament_validation.csv:113 |
| C56 | drees2025 | 2 | 2 unused | k_multi_deep_fascia_septa_r10a.csv:50-51 |
| C57 | erickson2019 | 4 | 4 unused | i_elbow_ligament_geometry.csv:75; i_elbow_ligament_validation.csv:110-112 |
| C58 | franz2018 | 4 | 4 unused | g_multi_arm_fat_distribution_r9b.csv:75-78 |
| C59 | furlong2020 | 2 | 2 unused | g_multi_wobbling_mass_r9.csv:48-49 |
| C60 | gabardo2024 | 3 | 3 unused | i_multi_arm_muscle_footprints_r10b.csv:33-35 |
| C61 | ganokroj2022 | 3 | 3 unused | d_multi_muscle_tendon_junctions_r10b.csv:16; i_multi_arm_muscle_footprints_r10b.csv:54-55 |
| C62 | griswold2023 | 1 | 1 unused | joints/joint_geometry.csv:9 |
| C63 | gupta2023 | 2 | 1 register evidence, 1 unused | i_multi_cartilage_ligament_moduli_round3.csv:9-10 |
| C64 | han2025 | 2 | 2 unused | g_multi_arm_fat_distribution_r9b.csv:83-84 |
| C65 | hatt2023 | 5 | 5 unused | k_multi_adipose_mechanics_r9b.csv:72-76 |
| C66 | hoshika2024 | 2 | 1 register evidence, 1 unused | f_multi_muscle_tendon_elastography_round3.csv:23-24 |
| C67 | hotchkiss1989 | 2 | 2 unused | joints/ligaments.csv:121; joints/stability.csv:31 |
| C68 | huijing2011 | 1 | 1 unused | k_multi_muscle_sliding_r10a.csv:24 |
| C69 | hung2025 | 1 | 1 unused | d_multi_muscle_tendon_junctions_r10b.csv:28 |
| C70 | ikezu2020 | 3 | 3 unused | i_elbow_ligament_geometry.csv:23-25 |
| C71 | ivanoski2019 | 2 | 2 unused | k_multi_bursae_fat_pads_retinacula_r10a.csv:11-12 |
| C72 | jang2021 | 6 | 6 book-quoted | joints/joint_geometry.csv:20; joints/ligaments.csv:111-115 |
| C73 | jia2023 | 4 | 4 unused | k_multi_fat_in_models_r9.csv:36-39 |
| C74 | joshi2014 | 3 | 3 unused | i_elbow_attachment_footprints.csv:47-48; k_multi_aponeuroses_origins_r10a.csv:6 |
| C75 | kamei2021 | 8 | 7 unused, 1 register evidence | i_elbow_fe_ligament_models.csv:47-53; i_elbow_ligament_validation.csv:64 |
| C76 | kato2025 | 2 | 2 unused | k_multi_bursae_fat_pads_retinacula_r10a.csv:14-15 |
| C77 | kholinne2018 | 1 | 1 unused | i_elbow_ligament_fibre_length_change.csv:6 |
| C78 | kholinne2020 | 1 | 1 unused | k_multi_interosseous_membrane_r10a.csv:24 |
| C79 | kim2020-ei | 1 | 1 unused | d_multi_muscle_tendon_junctions_r10b.csv:58 |
| C80 | kim2025elasto | 3 | 2 register evidence, 1 unused | f_multi_muscle_tendon_elastography_round3.csv:29-31 |
| C81 | krogh2017 | 4 | 4 unused | d_multi_muscle_tendon_junctions_r10b.csv:26-27; k_multi_aponeuroses_origins_r10a.csv:31-32 |
| C82 | lamas2023 | 3 | 3 unused | joints/ligaments.csv:119-120; joints/stability.csv:32 |
| C83 | lanzl2025 | 5 | 5 unused | k_multi_adipose_mechanics_r9.csv:11-15 |
| C84 | lu2023-lhb | 3 | 3 unused | i_multi_arm_muscle_footprints_r10b.csv:5-7 |
| C85 | mcgee2026 | 4 | 3 unused, 1 register evidence | b_multi_fibre_arrangement_r10b.csv:4-5,21-22 |
| C86 | michinobu2024 | 12 | 12 unused | i_elbow_ligament_validation.csv:45-56 |
| C87 | miller2025 | 1 | 1 unused | i_elbow_attachment_footprints.csv:52 |
| C88 | miyake2026 | 5 | 3 register evidence, 2 unused | i_elbow_cartilage.csv:18-21; i_elbow_ligament_material.csv:83 |
| C89 | mobl-arms-model | 4 | 4 unused | h_shoulder_rhythm_models.csv:22-25 |
| C90 | mukai2020 | 13 | 13 unused | k_multi_neurovascular_r10a.csv:25-37 |
| C91 | muller2016 | 3 | 3 unused | g_multi_arm_subcutaneous_fat_r9.csv:68-70 |
| C92 | naghdbishi2025 | 6 | 6 unused | joints/models.csv:54; i_elbow_fe_ligament_models.csv:34-35,38-40 |
| C93 | nasr2024 | 4 | 4 unused | d_multi_muscle_tendon_junctions_r10b.csv:14; i_multi_arm_muscle_footprints_r10b.csv:24-26 |
| C94 | nasu2019 | 3 | 3 unused | i_multi_arm_muscle_footprints_r10b.csv:28-30 |
| C95 | nguyen2026-lhb | 3 | 3 unused | i_multi_arm_muscle_footprints_r10b.csv:2-4 |
| C96 | niannaidh2012 | 4 | 4 unused | k_multi_skin_r10a.csv:25-28 |
| C97 | ono2024 | 2 | 2 unused | i_elbow_ligament_geometry.csv:219; k_multi_interosseous_membrane_r10a.csv:27 |
| C98 | otoshi2024 | 1 | 1 unused | k_multi_aponeuroses_origins_r10a.csv:42 |
| C99 | otsuka2018 | 3 | 3 unused | k_multi_deep_fascia_septa_r10a.csv:38-40 |
| C100 | pain2001jab | 6 | 6 unused | g_multi_wobbling_mass_r9.csv:20-25 |
| C101 | pain2002 | 14 | 14 unused | g_multi_wobbling_mass_r9.csv:2-5,10-19 |
| C102 | pain2006 | 9 | 9 unused | g_multi_wobbling_mass_r9.csv:45-47; k_multi_fat_in_models_r9.csv:40,42,44,46-48 |
| C103 | park2025-anconeus | 3 | 3 unused | i_multi_arm_muscle_footprints_r10b.csv:102-104 |
| C104 | patra2026 | 4 | 4 unused | k_multi_deep_fascia_septa_r10a.csv:26-29 |
| C105 | peperkamp2019 | 2 | 2 unused | k_multi_skin_r10a.csv:18-19 |
| C106 | pirri2022elastic | 4 | 4 unused | k_multi_fat_layers_attachment_r9b.csv:45-48 |
| C107 | potau2026 | 2 | 2 unused | i_elbow_ligament_geometry.csv:55,150 |
| C108 | ranger2023 | 3 | 3 unused | k_multi_fat_in_models_r9.csv:65-67 |
| C109 | ruby2021 | 1 | 1 register evidence | f_multi_muscle_tendon_elastography_round3.csv:27 |
| C110 | sakamoto2025 | 2 | 2 unused | k_multi_fat_layers_attachment_r9b.csv:28-29 |
| C111 | salinas2023 | 9 | 8 register evidence, 1 unused | i_elbow_cartilage.csv:22-30 |
| C112 | santiago2022 | 2 | 2 unused | k_multi_skin_fascia_mechanics_r9.csv:2-3 |
| C113 | sato2022swe | 1 | 1 unused | k_multi_adipose_mechanics_r9b.csv:78 |
| C114 | sengeis2019 | 1 | 1 unused | g_multi_arm_subcutaneous_fat_r9.csv:67 |
| C115 | shang2026 | 1 | 1 unused | k_multi_interosseous_membrane_r10a.csv:29 |
| C116 | si2023 | 7 | 7 unused | k_multi_fat_layers_attachment_r9b.csv:38-44 |
| C117 | smith2025 | 1 | 1 unused | i_elbow_ligament_geometry.csv:61 |
| C118 | stavinoha2020 | 1 | 1 unused | i_elbow_ligament_geometry.csv:210 |
| C119 | tada2026 | 1 | 1 unused | i_elbow_ligament_geometry.csv:211 |
| C120 | tai2026 | 2 | 2 unused | g_multi_arm_subcutaneous_fat_r9.csv:98-99 |
| C121 | tamborrini2020 | 1 | 1 unused | k_multi_bursae_fat_pads_retinacula_r10a.csv:9 |
| C122 | tribst2012 | 2 | 2 unused | i_elbow_ligament_geometry.csv:104-105 |
| C123 | vandepol2016 | 2 | 2 unused | k_multi_neurovascular_r10a.csv:17-18 |
| C124 | walton2015 | 4 | 4 unused | d_multi_muscle_tendon_junctions_r10b.csv:59,65-67 |
| C125 | wei2022 | 1 | 1 register evidence | f_multi_muscle_tendon_elastography_round3.csv:19 |
| C126 | wilson2006 | 4 | 4 unused | k_multi_fat_in_models_r9.csv:49-51,58 |
| C127 | xu2016 | 1 | 1 unused | h_shoulder_rhythm_measured.csv:177 |
| C128 | xu2022 | 12 | 12 unused | joints/models.csv:64; i_elbow_fe_ligament_models.csv:23-33 |
| C129 | ye2022 | 2 | 2 unused | k_multi_fat_layers_attachment_r9b.csv:86-87 |
| C130 | yeager2023 | 1 | 1 unused | d_multi_muscle_tendon_junctions_r10b.csv:48 |
| C131 | yoshikawa2022 | 2 | 1 unused, 1 register evidence | i_elbow_ligament_material.csv:18-19 |
| C132 | zeybek2025 | 1 | 1 unused | i_multi_arm_muscle_footprints_r10b.csv:92 |
| C133 | zhang2021 | 3 | 3 unused | k_multi_interosseous_membrane_r10a.csv:12-14 |
| C134 | zhou2022 | 2 | 2 unused | d_multi_muscle_tendon_junctions_r10b.csv:56-57 |

### 7.4 Move local (treatment iv)

Unused rows of transcribed tables: withdraw each to `reference/sources/extra-citations` with its original line in `row` (README.md:87-95). Effect on tests and model: none; `sources.py check` reports fewer rows. Table files keep their header so the subject records that name them still pass (sources.py:489).

**Applied, 2026-11-16:** all 36 items, 248 rows, by `tools/data/r11_withdraw.py`; no source here was found to have a licence that allows commercial use.

| Item | Source | Rows | Lines |
|---|---|---|---|
| C135 | anakwenze2014 | 2 | i_multi_elbow_ligament_geometry_round3.csv:3,5 |
| C136 | asik2022 | 10 | i_elbow_ligament_validation.csv:93-94,96-97,99-100,102-103,105-106 |
| C137 | barco2017 | 1 | k_multi_aponeuroses_origins_r10a.csv:24 |
| C138 | behnoush2016 | 2 | h_multi_forearm_wrist_ranges_round3.csv:16-17 |
| C139 | bernholt2020 | 5 | i_elbow_attachment_footprints.csv:84-86,88; i_elbow_ligament_geometry.csv:133 |
| C140 | calvogallego2018 | 14 | k_multi_adipose_mechanics_r9b.csv:19,21-26,29-35 |
| C141 | camp2018 | 2 | joints/ligaments.csv:2,21 |
| C142 | campisi2023 | 15 | b_multi_fibre_arrangement_r10b.csv:25-27,29-31,33-35,37-39,41-43 |
| C143 | challis2008 | 6 | g_multi_wobbling_mass_r9.csv:26-31 |
| C144 | choi2023 | 12 | k_multi_fat_layers_attachment_r9b.csv:60-71 |
| C145 | dancker2017 | 5 | i_multi_arm_muscle_footprints_r10b.csv:56-60 |
| C146 | dasilva2025 | 8 | i_elbow_ucl_native_joint_tests.csv:3-5,8,10-12,15 |
| C147 | fisse2021 | 8 | k_multi_neurovascular_r10a.csv:2-9 |
| C148 | han2025 | 4 | g_multi_arm_fat_distribution_r9b.csv:79-82 |
| C149 | ikezu2020 | 9 | i_elbow_ligament_geometry.csv:12,14-15,20-22,26-27,41 |
| C150 | joshi2014 | 4 | k_multi_aponeuroses_origins_r10a.csv:2-5 |
| C151 | krogh2017 | 9 | d_multi_muscle_tendon_junctions_r10b.csv:20-25; k_multi_aponeuroses_origins_r10a.csv:28-30 |
| C152 | kwak2021 | 4 | i_elbow_ligament_validation.csv:39-40,42-43 |
| C153 | labott2018 | 1 | joints/ligaments.csv:70 |
| C154 | looney2026 | 17 | i_elbow_ucl_native_joint_tests.csv:17-19,22-24,26-31,34-35,37-39 |
| C155 | loy2018 | 2 | i_multi_cartilage_ligament_moduli_round3.csv:4,6 |
| C156 | mcgee2026 | 12 | b_multi_fibre_arrangement_r10b.csv:7-8,10-11,13-20 |
| C157 | miyamura2019 | 4 | i_elbow_cartilage.csv:3,9-10,16 |
| C158 | naghdbishi2025 | 3 | joints/models.csv:52-53; i_elbow_fe_ligament_models.csv:37 |
| C159 | pain2002 | 4 | g_multi_wobbling_mass_r9.csv:6-9 |
| C160 | pain2006 | 9 | g_multi_wobbling_mass_r9.csv:39-44; k_multi_fat_in_models_r9.csv:41,43,45 |
| C161 | park2023-supinator | 5 | f_multi_muscle_shape_r10b.csv:2-6 |
| C162 | potau2026 | 7 | i_elbow_ligament_geometry.csv:52-54,144,146,148-149 |
| C163 | roth2021 | 6 | i_elbow_ligament_validation.csv:9-11,15,19-20 |
| C164 | sengeis2019 | 4 | g_multi_arm_subcutaneous_fat_r9.csv:63-66 |
| C165 | sim2014 | 17 | g_multi_arm_subcutaneous_fat_r9.csv:71-87 |
| C166 | walton2015 | 5 | d_multi_muscle_tendon_junctions_r10b.csv:60-64 |
| C167 | wang2023skin | 16 | k_multi_skin_r10a.csv:2-17 |
| C168 | wang2025skin | 4 | k_multi_skin_fascia_mechanics_r9.csv:4-7 |
| C169 | wilson2006 | 6 | k_multi_fat_in_models_r9.csv:52-57 |
| C170 | zeybek2025 | 6 | i_multi_arm_muscle_footprints_r10b.csv:91,93-97 |

## 8. Effect on the tests and the model

With C1-C20 and the move-local items accepted and C21-C23 rejected: no spec value, register entry, builder output, lab constant or test changes; every test reader in section 2 still finds its row. The book and `reference/joints/attachments.md` keep their quotations, each of which cites its source (attachments.md:53-114 quotes most of camp2018's Tables 1 and 3 as prose; it is a reference note, not a data file, but the owner may want it summarised in the same pass). If C5 is moved local, one default test needs a skip.

## 9. Work

- Withdraw the move-local rows: a script that reads `r11-proposed-changes.csv`, cuts the listed lines from 25 table files and appends them, with their citation, to the local extra-citations: about 2 hours with review.
- Mark the kept rows so the check can tell a cited fact from a transcription (its `DERIVED_OR_SUMMARISED` pattern, sources.py:62-63, knows only derived and summarised): a 'single fact' marker in the note column and the pattern extended, about 1 hour.
- Run `sources.py check` and the default test suite on the owner's machine (no cargo here): about 1 hour.
- C5 either way: under 1 hour (a skip in atlas_forearm.rs:514 and the subject record) if moved.
- Each pooled option, if accepted: 2-4 hours (derived row, spec and register entries, test bounds, a rebuild of the affected model files and the long validation runs for C22 and C23).
- Total for the recommendation: about one working day.
