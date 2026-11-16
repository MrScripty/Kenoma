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

## Sources kept only locally

OpenStax prints on its textbook pages a request that its books not be used to
train large language models or be ingested into generative AI offerings without
its permission. In the owner's words, "we have permission to use, but they are
afraid of the association with AI", and this project is written with an AI
assistant. The
repository owner decided (2026-11-16, issue I15) that OpenStax books may still
be read and compared, but that their citations are kept only on the owner's
machine, in the git-ignored file `reference/sources/extra-citations`, and that
the book, its laboratories and this registry cite other open texts for the same
statements.

The same file holds what is taken from share-alike material. Kenoma is
licensed Apache-2.0, and material under CC BY-SA or CC BY-NC-SA terms, or
values computed from such a data set, would oblige the work built on it to
carry the same licence. In the owner's words (2026-11-16): "like openstax, we
should add citations to the gitignored citation file since we cant relicense
kenoma as sharalike cc". So a value taken or computed from a share-alike
source is recorded only in `extra-citations`, under its own id, with where it
was used and what replaces it. The committed file cites instead a number the
source prints under terms that allow it (an article under CC BY whose data set
is CC BY-SA is registered for the article alone), or says that the value is
held locally from a share-alike source. A share-alike source may still be
registered and cited for a statement in this project's own words or for a
fact read from it, with nothing copied; `sources.py check` lists the
measurement rows that cite such a source, by the registry's `licence` field,
without failing, so that each can be reviewed.

That file is TOML with the fields above, and for each source one or more
`[[<id>.supports]]` tables: the statement it supports (`statement`), where the
book, a laboratory or a data file makes it, or made it before the value was
withdrawn (`cited_in`), the registered ids now cited for it
(`replacement`), the part of those sources that supports it (`where`), and how
the texts compare (`comparison`). It has no `.toml` suffix, so that nothing
reading `reference/sources/*.toml` takes it for part of the registry.

The file is optional. `sources.py check` passes without it; when it is present,
the check validates it with the rules above and requires each replacement to be
registered. With or without it, the check fails if a file in the repository
names an OpenStax web address, and, when the file is present, if any file
outside `docs/plans/` names an id that is defined only there.
