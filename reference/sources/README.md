# Source registry

Every published source used by the book, the models and the reference data is
registered here once. Each `.toml` file groups related sources; together the
files form one registry, and ids must be unique across them.

One table per source. The table name is the source id used everywhere else.

| Field | Meaning |
|---|---|
| `citation` | The full citation as one string, or instead the four fields `authors`, `title`, `year`, `venue` |
| `url` | Where the source was read |
| `doi` | When one exists |
| `read` | How much of the source itself was read when it was registered: `full`, `abstract`, `registry` (bibliographic record only) or `not read` |
| `verified` | Date the details were checked |
| `licence` | The source's licence, when it states one |
| `notes` | What this project takes from the source |
| `credit_to`, `credit_for` | Optional: the organisation, project or data set thanked on the credits page, and what of theirs is used (see "How credit is given") |
| `credit` | Optional: the credit line the source asks for, in its own words |
| `credit_with` | Optional: ids of other entries; a laboratory citing one of them, or this entry, shows `credit` |
| `subject` | Optional: the subject the authors are thanked under on the credits page (`bones`, `muscle`, `tendon`, `ligament`, `fat`, `maths`), when the title would place them elsewhere |

An acceptance target, a measurement the model is judged against, must come
from a source read in `full`. A model input should also come from a source
read in full. When no full text can be had lawfully, an input may come from an
abstract or second-hand, through a later paper that quotes it. It is then
marked as such in the parameter register (`models/arm/register/`) and stays on
the gap list (`gaps.toml`) until a full text replaces it;
`python3 tools/book/sources.py register` lists every such input (decided by
the repository owner, 2026-11-16, issue I41). Other sources read in less depth
are leads: they record that a paper exists and what it is reported to contain.

Add a source only after fetching it (or its registry record) and confirming the
details. `python3 tools/book/sources.py check` rejects any chapter, lab or data
file that names an unregistered id.

A copy of a paper posted by one of its authors (on a personal or laboratory
page, or in an institutional repository) is a lawful copy and counts as the
full text: in the owner's words (2026-11-16), "Yes, we can use papers posted
by the original author." Its `licence` field says where the copy was read.

## How credit is given

The owner decided (2026-11-16) that credit is not shown everywhere: "Credits
in chapters should be unintrusive and use minimal space. Citations also count
as credits."

- **One credits page.** The book's appendix "Credits and acknowledgements"
  (`book/src/appendix/credits.md`) is generated from this registry by
  `python3 tools/book/sources.py render`, which `book/build.sh` runs. It
  thanks every organisation, project or data set whose entry has `credit_to`
  and `credit_for`, with its `credit` line where it asks for one (BodyParts3D's
  CC BY attribution; NLM's "Courtesy of the U.S. National Library of
  Medicine"), and, by subject, the researchers named in the citations of every
  source read at least to its record. Names are read from `authors` or from
  the start of `citation`; the subject comes from the title, or from the
  registry file, or from `subject`. Nothing in `extra-citations` reaches it.
- **In chapters, the citation is the credit.** A chapter cites a source where
  it uses it and adds no licence or credit line of its own.
- **Media get one small closed block.** A laboratory that cites a source whose
  entry (or an entry naming it in `credit_with`) has a `credit` line shows that
  line in a closed "Credits" block under its sources, with a link to the
  credits page. The lines are written to `book/src/labs/credits.js` by
  `render`.
- **Data files do not repeat credit.** A table row says where its value comes
  from (`source_id`); the credit line lives in the registry entry, and, where
  a subject record needs it, once in that record.

## Sources kept only locally

Kenoma is licensed Apache-2.0. The repository owner set the rules for
material under other terms on 2026-11-16 (issues I15 and I48), in these
words: "its ok if a share alike source is cited but not copied. Share alike
data can be used as contributing data for our model/simulation, but the
original data must remain gitignored as we cant distribute a verbatim copy in
the repo as doing so would require a license change", and, of sources under
non-commercial terms, "We can cite it, but we cant distribute its data
directly. The useful info from them can be used for our model/simulation
withought duplicating the source it came from."

1. **Citing any source is fine.** A source under share-alike (CC BY-SA,
   CC BY-NC-SA) or non-commercial (CC BY-NC, CC BY-NC-ND) terms may be
   registered and cited like any other; so may Z-Anatomy, which is not
   distributed. Credit is given where a source asks for it, in the words it
   asks for (for the Visible Human Project, "Courtesy of the U.S. National
   Library of Medicine"; `nlm-vhp-terms`), on the book's credits page ("How
   credit is given" above).
2. **Derived values may contribute to the model.** A value computed from such
   a source (a mean over a data set, a unit conversion, a distance measured on
   its images) or a summary of it in this project's own words may be
   committed and used. The row that holds it says which it is: "computed by
   us" or "our arithmetic" for a derived value, "summarised" for a summary.
3. **Verbatim copies stay local.** The material itself — data files,
   transcribed tables, meshes and text — is never committed. It is kept on the
   owner's machine, git-ignored: data and meshes under `local/` (BodyParts3D
   release 3.0 is in `local/bodyparts3d-release3/`; `models/atlas/README.md`),
   and transcribed rows and their citations in
   `reference/sources/extra-citations`.
4. **Wikipedia is not cited where an academic source exists.** In the
   owner's words, "it is not accepted by acedemia and wikipedia has an
   unfortunate tendency to contain errors."
5. **OpenStax is local-only for its own reason.** Its textbooks are under
   CC BY-NC-SA, and their pages also ask that they not be used to train large
   language models or be ingested into generative AI offerings without
   OpenStax's permission. In the owner's words, "we have permission to use,
   but they are afraid of the association with AI", and this project is
   written with an AI assistant. OpenStax books may be read and compared, but
   their citations are kept only in `reference/sources/extra-citations`, and
   the book, its laboratories and this registry cite other open texts for the
   same statements.

A committed row that holds a value printed in such a source, cited with its
locator, and that is not part of a transcribed table, is a **cited fact**: its
note column (`note` or `notes`) begins "cited fact". Report R11 (2026-11-16,
`docs/plans/accurate-arm-baseline/reports/r11-licence-impact.md`) sorted the
rows: the values the model, its tests or the parameter register depend on,
and single facts or a few numbers from a source's text, were kept and marked
so; the transcribed tables that nothing used were moved to
`reference/sources/extra-citations` by `tools/data/r11_withdraw.py`.

Sources with **no open licence** (under copyright with no licence, or none
stated, which is copyright by default) follow the same rule: single facts are
committed as cited facts, derived values as derived, and whole transcribed
tables stay local. Report R14n (2026-11-17,
`docs/plans/accurate-arm-baseline/reports/r14n-closed-licence-sources.md`)
sorted their rows; the transcribed tables nothing used were moved to
`reference/sources/extra-citations` by `tools/data/r14n_withdraw.py` on
2026-11-18. Every registry entry has a `licence_class`: `open`, `share-alike`,
`non-commercial`, `closed` or `unknown` (no licence stated); an entry whose
data, code or model files are under other terms than its article also has a
`data_licence_class`. `tools/data/licence_class.py` fills the field for new
entries from their `licence` text; check its result by hand.

`python3 tools/book/sources.py check` reports, without failing, every
measurement and joint table row whose source's registered `licence` is
share-alike or non-commercial (a source whose data set alone is share-alike
says so in its `licence` field), counted as derived or summarised, cited
facts, or unclassified, and lists the unclassified ones by source and table,
so that a person can check each and mark it, or move it to the local file if
it is transcribed.

The file `reference/sources/extra-citations` is TOML with the registry's
fields and, for each source, one or more `[[<id>.supports]]` tables: the
statement it supports (`statement`), where the book, a laboratory or a data
file makes it, or made it before it was withdrawn (`cited_in`), the
registered ids now cited for it (`replacement`), the part of those sources
that supports it (`where`), and how the texts compare (`comparison`). A
withdrawn table row may keep its original line in `row`. The file has no
`.toml` suffix, so that nothing reading `reference/sources/*.toml` takes it
for part of the registry.

The file is optional. `sources.py check` passes without it; when it is present,
the check validates it with the rules above and requires each replacement to be
registered. With or without it, the check fails if a file in the repository
names an OpenStax web address, and, when the file is present, if any file
outside `docs/plans/` names an id that is defined only there.
