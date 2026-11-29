# Subject and method records

Who and what each measurement in `reference/measurements/` and `reference/joints/`
was taken from, and how. Decision D8 of the accurate-arm plan asks every measurement to carry the
subject data a later, personalised model will need (number, age, sex, height,
mass, living or cadaveric, condition, method), with "not reported" where the
source is silent. These records hold that data. They are not used by the model
yet.

## Why a sidecar and not columns

The records are kept beside the tables, one record per study population, not
as columns of every table:

- A study's subjects belong to the study, not to a row. Four tables come from
  Murray et al. 2000 and the same ten specimens; `i_elbow_ligament_geometry`
  has 222 rows from 71 sources. As columns, the same fifteen fields would be
  copied into every row and could drift apart.
- Every table already names its source in a `source_id` column, and every tool
  already resolves a source id. A record keyed by source id and naming the
  tables it covers joins the two without touching the tables, which the Rust
  tests and the labs read with fixed column lists.
- Sex counts, age statistics and lists of method classes are nested values,
  which TOML holds and a CSV cell does not.
- `python3 tools/book/sources.py check` already reads every `source = "..."`
  in `reference/**/*.toml` against the registry, so the records' ids are
  checked with no new code.

The free-text `population` columns of sixteen tables are kept as they were;
these records are their structured counterpart.

## Files

Each `.toml` file here groups the records for a family of tables (the letter
prefix of the table names). Together they form one set, and record ids must
be unique across them. One TOML table per record; the table name is the
record id, which is the source id, or the source id with a suffix when one
source has several populations (`decostre2015-men`).

The tables of `reference/joints/` are covered too; a record names them as
`joints/<stem>` (`joints/ligaments`, `joints/cartilage`, `joints/joint_geometry`,
`joints/models`, `joints/stability`), and `joints-reference.toml` holds the
records first written for them.

`python3 tools/book/sources.py check` fails when a measurement or joint table names a
source for which no record lists that table, and when a record lacks a field
or holds a value of the wrong form. `python3 tools/book/sources.py subjects`
prints how many records hold a value, and which code, for each field.

## Fields

Every field is required. A field that holds no value holds one of four codes:

| Code | Meaning |
|---|---|
| `"not reported"` | The source was read where it would say (its methods, or the whole of a short text), and it does not say |
| `"not read"` | The part of the source that would say has not been read (for example, only the abstract was read) |
| `"not recorded"` | The part was read in an earlier round, but what it says on this field was not written down then and has not been re-read since |
| `"not applicable"` | The field does not apply (a model's chosen parameters; a definition; a textbook) |

No value is inferred. A value the source gives only for a subgroup, or that
was computed here from values the source prints (a mean of its per-specimen
table), says so in the quantity's `note`.

| Field | Form | Meaning |
|---|---|---|
| `source` | source id | The source whose rows the record covers |
| `tables` | list of table names | Every table (file stem) whose rows from `source` the record covers; empty when all of them were withdrawn to the local `reference/sources/extra-citations` (a comment above it says so) |
| `rows` | text, optional | Which of those rows, when the source has several populations |
| `provenance` | `"primary"`, or text beginning `"secondary"` | Secondary: the subject data are read in another source (`"secondary: huang2023 reporting the donors of smith2019"`) |
| `read` | `full`, `abstract`, `registry` or `not read` | How much of the text these fields were read from (the registry's depth, unless a part was read since; `basis` says) |
| `n_subjects` | whole number, short text or code | People or donors |
| `n_specimens` | whole number, short text or code | Limbs, joints, ligaments or tendons tested |
| `subject_type` | list | Any of `living`, `cadaveric fresh-frozen`, `cadaveric fresh`, `cadaveric embalmed`, `cadaveric, preservation not reported`, `cadaveric, preservation not read`, `cadaveric, preservation not recorded`, `skeletal (dry bone)`, `animal`, `model`, `compilation`, or a code |
| `age_y`, `height_m`, `body_mass_kg`, `bmi`, `body_fat_percent` | code, or `{ mean, sd, min, max }` | Each of the four keys a number or a code; optional `median`, `unit` and `note` |
| `sex` | code, or `{ male, female }` | Counts, each a whole number or a code; optional `unit` (`"donors"`, `"sides"`, `"subjects"`) and `note` |
| `side` | text or code | Right or left, as counts where given |
| `dominance` | text or code | Dominant or not, where the source says |
| `condition` | text or code | `healthy`, `athlete` (which sport), `patients` (which pathology), `donors without known joint pathology`, `allograft`, … |
| `preparation` | text or code | For cadaveric and in vitro work: preservation, thawing, dissection, potting, hydration, test temperature |
| `method_class` | list | Any of the classes below, or a code |
| `method_detail` | text | The method in a sentence or two: instrument, posture, loading, what was measured |
| `basis` | text | Where these fields were read: the registry notes, a report section, the text's methods |
| `population` | text, optional | Nationality, ethnicity or recruitment, where the source says |
| `notes` | text, optional | Anything else a reader of the rows must know |

Method classes: `tensile test, tissue strips`; `tensile test, bone-ligament-bone`;
`tensile test, tendon or muscle-tendon unit`; `joint-level cadaver test`
(laxity, kinematics or load sharing of a whole joint under applied loads);
`cadaver dissection measurement` (calliper, ruler or digitiser on dissected
specimens); `cadaver imaging`; `cadaver tendon excursion`; `cadaver muscle
architecture`; `histology`; `intraoperative measurement`; `in vivo imaging`;
`in vivo elastography`; `in vivo dynamometry`; `in vivo kinematics`;
`goniometry`; `anthropometry`; `isolated muscle or fibre experiment`;
`model fit` (values fitted or calibrated to data); `model parameters as
published`; `finite-element model`; `literature compilation`; `review`;
`textbook description`; `standard or definition`; `software source code`;
`other` (say what in `method_detail`).

## Example

```toml
[ikezu2020]
source = "ikezu2020"
tables = ["i_elbow_ligament_geometry"]
rows = "rows with read_depth full (the authors' own measurements)"
provenance = "primary"
read = "full"
n_subjects = 31
n_specimens = 56
subject_type = ["cadaveric embalmed"]
age_y = { mean = 82.0, sd = 11.0, min = "not reported", max = "not reported", note = "mean age at death" }
height_m = "not reported"
body_mass_kg = "not reported"
bmi = "not reported"
body_fat_percent = "not reported"
sex = { male = 36, female = 20, unit = "sides" }
side = "28 right, 28 left"
dominance = "not reported"
condition = "No side showed signs of previous major surgery around the upper extremity."
preparation = "Placed in 10% formalin and then dehydrated in alcohol; ... only type-I (separable) structures measured, at 90 degrees of flexion with the forearm supinated."
method_class = ["cadaver dissection measurement"]
method_detail = "Digital callipers for length, widths at three sites and mid thickness; footprints digitised with a MicroScribe."
basis = "Registry notes; methods re-read 2026-11-15 in the Europe PMC full-text XML (Cadavers paragraph)."
population = "Japanese donors to a university anatomy programme"
```

(Abridged from `elbow-ligament-geometry.toml`. The earlier studies that
ikezu2020's Table 3 compiles have their own record, `ikezu2020-compiled`, with
provenance `secondary`.)
