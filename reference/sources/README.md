# Source registry

Every published source used by the book, the models and the reference data is
registered here once. Each `.toml` file groups related sources; together the
files form one registry, and ids must be unique across them.

One table per source. The table name is the source id used everywhere else.

| Field | Meaning |
|---|---|
| `authors`, `title`, `year`, `venue` | Bibliographic details |
| `url` | Where the source was read |
| `doi` | When one exists |
| `access` | `open`, `paywalled` or `book` |
| `verified` | Date the details were checked against the source itself or a bibliographic registry |
| `notes` | What this project takes from the source |

Add a source only after fetching it (or its registry record) and confirming the
details. `python3 tools/book/sources.py check` rejects any chapter, lab or data
file that names an unregistered id.
