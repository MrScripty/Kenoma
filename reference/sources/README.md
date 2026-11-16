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
