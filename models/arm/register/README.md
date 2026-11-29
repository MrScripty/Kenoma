# Parameter register

For each parameter of the arm model: the value used, every candidate source in
the registry for that quantity with its value, subjects and method, how the
value was derived, and why. Decision D8 asks for one best-informed composite
model whose every parameter is derived from all of the evidence with the
reason stated; this register is where that derivation is written down. It
records the model as it is: no value here is a proposal, and a value the
evidence argues against is recorded as a finding, not changed.

`python3 tools/book/sources.py check` fails when a numeric value of
`models/arm/*spec.toml` or of `models/anthropometry/segments.toml` has no entry here, when an entry's value differs from
the spec's, when an entry names a parameter that no longer exists, and when a
candidate names an unregistered source or an unknown subject record.
`python3 tools/book/sources.py register` prints the register's size by file,
derivation and evidence, and lists every model input (a candidate marked `used`)
whose source is registered as read less than in full, or whose candidate text
says the value is second-hand; `check` prints their count without failing
(issue I41).

## Files

One file per specification (`arm.toml` for `spec.toml`, `elbow.toml`,
`ligament.toml`, `cartilage.toml`, `tissue.toml`), `anthropometry.toml` for
`models/anthropometry/segments.toml` (keys `anthropometry/segments.toml:...`),
`code.toml` for constants
in the Rust code that carry a source id, `labs.toml` for the constants of the
labs (`crates/biomech_labs/src`) that cite a source, and `gaps.toml` for the ranked list
of quantities with the weakest evidence.

`check` requires every lab constant that cites a source to be in `labs.toml`:
one whose own doc comment, the doc comment heading the run of constants it
belongs to (no blank line between them), or the doc comment of the inline
module holding it names a registered id or a year (1900-2099). Constants of
type `&str` (registry ids, file names) are exempt; constants inside functions
and `impl` blocks are not looked at. A `labs.toml` key that matches no such
constant fails too. The labs' constants are not model inputs, so `register`
lists their abstract-only and second-hand sources separately.

## Entries

```toml
[[parameter]]
key = "ligament-spec.toml:law.c1_mpa"   # file:path; an element of an array of tables by its name
value = 1.44                            # as in the spec (checked)
unit = "MPa"
quantity = "what the number is, in words"
derivation = "analogue"
how = "how the value was obtained from the candidates"
why = "one sentence on why"
evidence = "analogue only"
sensitivity = "what the simulation's results are known to depend on it, with the report that says so"  # optional

[[parameter.candidates]]
source = "ellis2006"                    # registry id
value = "C1 1.44 MPa"
subjects = "8 male cadaveric knees (Gardiner and Weiss 2003, as quoted)"
method = "model fit to tensile tests"
cohort = "ellis2006"                    # optional: a record id in reference/measurements/subjects/
used = true                             # optional: the candidate the value is taken from
note = "optional"
```

A key may contain `*`, which stands for any run of characters (brackets and
every other character are literal), when one derivation holds for every
parameter it matches, as in `spec.toml:borrowed.seth2019.*`; its value is then
not checked. Code constants are keyed `code:<path>::<NAME>`; the check only
confirms that the file names the constant, so their values are kept by hand.

`gaps.toml` lists every entry whose `evidence` is `one source`, `analogue
only` or `constructed only` (numerical settings excepted), grouped by quantity
and ranked by hand from the reports its `dependence` texts name. The check
confirms that every key it names is registered, not that it is complete: when
an entry's evidence changes, move it in or out by hand.

| `derivation` | Meaning |
|---|---|
| `direct` | One source's measured value, used as printed (or converted in unit) |
| `pooled` | Combined from several sources or several groups of one source; `how` gives the rule (mean, weighted mean, median) |
| `analogue` | Measured on another tissue, joint or species and carried over |
| `calibrated` | Set so that the model reproduces a stated measurement; `how` names it |
| `constructed` | Built from published descriptions or geometry by a rule of this project, not measured as such |
| `chosen` | A modelling choice with a reason but no measurement behind it |
| `numerical` | A discretisation or solver setting, not a property of the arm |

| `evidence` | Meaning |
|---|---|
| `several sources` | Two or more independent measurements of the quantity are in the registry |
| `one source` | One measured source (possibly second-hand) |
| `analogue only` | Only measurements of another tissue, joint or species |
| `constructed only` | No measurement; constructed or chosen |
| `not applicable` | A numerical setting |

## Findings

```toml
[[finding]]
id = "ligament-modulus"
parameters = ["ligament-spec.toml:law.c5_mpa"]
kind = "conflict"        # or "evidence argues for another value"
text = "what the sources say and by how much they differ, against their spreads"

[finding.proposal]
status = "proposal for the owner and a later modelling round; no model value is changed by it"
value = "the value the evidence best supports for the composite model"
basis = "how it was pooled or chosen: the rule, the sources and their weights, with the arithmetic"
population = "who the value represents: number, age, sex, living or cadaveric, method"
changes = "the tests and results it would change, by name"
```

Every finding carries a derivation proposal (data round 3, decision D8). A
proposal is advice to the owner and to a later modelling round, not a value
of the model: the register's `value` stays the spec's until a modelling round
changes the spec, and the proposal then becomes that entry's `how`. A
modelling round that acts on a proposal changes its `status` to say what it
did and when. Round M-A (muscles, tendons and segments, 2026-11-16) wrote
`"applied, 2026-11-16: <old> to <new>"`, `"kept, 2026-11-16: <why>"`,
`"not applied, 2026-11-16: <why>"` or `"kept by owner decision I9,
2026-11-16"`; round M-B (the elbow, 2026-11-16) wrote `applied 2026-11-16 ...`,
`kept ...`, `superseded by <decision>, 2026-11-16 ...` (overtaken by another
decision) or `open ...` (not done; the reason given). Both forms are accepted.
The proposal's other fields are left as written, as the record of what was
advised. `check` fails on a finding without a proposal, with one missing a
field, or with any other `status`.

## Gaps

```toml
[[gap]]
rank = 1
parameters = ["..."]
evidence = "one source"
dependence = "how much the results depend on it, and where that is reported"
wanted = "the measurement that would fill it"
```
