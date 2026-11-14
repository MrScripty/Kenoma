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

A value may be used as a model input or an acceptance target only when its
source was read in `full`. Sources read in less depth are leads: they record
that a paper exists and what it is reported to contain.

Add a source only after fetching it (or its registry record) and confirming the
details. `python3 tools/book/sources.py check` rejects any chapter, lab or data
file that names an unregistered id.
