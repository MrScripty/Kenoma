# BodyParts3D — licence and attribution

This file records the licence evidence for every mesh under `original/` and for anything derived from those meshes. It is a provenance record, not legal advice. Evidence was fetched on 2026-11-14 (UTC) and every document named here is pinned by URL and SHA-256 in `audit/`.

**Release 4.0 only.** The model uses release 4.0, under CC BY 4.0, and nothing else. Release 3.0 is kept only locally for comparison and is never distributed. In the repository owner's words (2026-11-16, issue I48): "We should move from bodyparts3d 3.0 to 4.0 since it has a better license and drop the 3.0 data from the repo, including rewriting the commit history. We can store it local as gitignored for comparison until we decide the data from 3.0 has no value." The release-3.0 meshes, documents and archive directories were removed from the branch's history and are kept, git-ignored, under `local/bodyparts3d-release3/` at the paths they had in the repository (`models/atlas/README.md`, "Release 4.0 only").

**What this repository stores.** Only release 4.0: the 145 meshes under `original/release4.0_isa_obj99/`, the 18 adapted vessel meshes under `vessels_interim/` (verdict table), and under `sources/` the part lists distributed inside the release-4.0 directory together with the CC BY 4.0 legal code. The same directory's README, release note and coordinate-system figure were committed until 2026-11-28; under the owner's rule that saved third-party pages stay out of the repository they are now kept in the git-ignored `local/research-data/bodyparts3d-4.0-documents/`, pinned by sha256 in `audit/source_document_pins.json` and fetched again by `scripts/fetch_indexes.py`. The release-3.0 meshes and the paths `original/release3.0_obj95/` and `sources/release3/` named below are **not** in the repository (they are in the local copy), and neither are the archive's web pages, its terms of use or the original site's pages: those were read as evidence, are quoted where they matter, and are identified by the URLs and hashes in `audit/license_document_pins.json` and `audit/older_release_document_pins.json`.

## Verdict

| Material | Licence relied on | May modified or derived meshes be redistributed in an Apache-2.0 repository with attribution? |
|---|---|---|
| Release 4.0 meshes (`original/release4.0_isa_obj99/`, 145 files; the five lumbar vertebrae, the sacrum and the right hip bone are from the archive as republished in November 2026, `audit/isa_archive_republished_2026-11.json`) | CC BY 4.0, granted on the archive's licence page (updated 2025-02-27) and repeated in the release-4.0 README | **Yes**, as third-party data that stays under CC BY 4.0 and carries the attribution below. The Apache-2.0 licence covers the project's own code, not these files. |
| Interim arm vessels (`vessels_interim/`, 15 adapted release-4.0 files, FJ2266–FJ2341, added 2026-11-18 on the owner's approval of that day; and 3 tubes generated along the adapted arteries' centrelines, `VC_*.obj`, the second venae comitantes, added 2026-11-27 on the owner's approval of that day) | CC BY 4.0, as the release-4.0 meshes they adapt (the members were fetched from the same pinned archive by `tools/research/r18b/r18b_bp3d_vessel_fetch.py`; their headers carry the same stale CC BY-SA 2.1 Japan line, reconciled below) | **Yes**, under CC BY 4.0 with the attribution below. Each file's header and `vessels_interim/manifest.json` name the source member and its SHA-256, state that the file was modified and list every change (duplicated vertices merged; the cephalic vein scaled to its measured calibre; from 2026-11-27 the radial and ulnar arteries opened toward the wrist, the deep brachial artery thinned, shortened and capped, the medial brachial, radial and ulnar veins rebuilt as round tubes beside their arteries; the `VC_*` files name the artery whose centreline they follow), and say the files are not under Apache-2.0 and come without warranty. They are produced by `tools/meshes/repair_bp3d_vessels.py`; the originals themselves are not stored (they stay git-ignored under `local/research-data/bp3d-vessels/`). |
| Release 3.0 meshes (140 files, formerly `original/release3.0_obj95/`) | **Treated as CC BY-SA 2.1 Japan.** The archive's licence page grants CC BY 4.0 for "this database", but the README inside the release-3.0 directory still states CC BY-SA 2.1 Japan with a share-alike condition | **No.** Not used by the model and never distributed: a verbatim or adapted copy would have to carry the share-alike licence, which Kenoma, under Apache-2.0, cannot. Kept only locally, git-ignored, for comparison (`local/bodyparts3d-release3/`). Numbers derived from comparing it with release 4.0 (its rows in `quality.csv`, its landmarks in `landmarks.json`) are the project's own and stay committed (`reference/sources/README.md`, "Sources kept only locally"). |

The owner of this decision is the repository owner, who chose release 4.0 (above). The question that could still be put to the licensor (Database Center for Life Science; contact through the form linked from the archive pages), should release 3.0 ever be wanted in the repository, is: *does the 2025-02-27 change to CC BY 4.0 cover the archived releases 1.0 to 3.0 under `https://dbarchive.biosciencedbc.jp/data/bodyparts3d/`, or only release 4.0?*

## The authoritative terms (release 4.0)

Source: `https://dbarchive.biosciencedbc.jp/en/bodyparts3d/lic.html`, stored as `sources/archive_license_page.html` (the same text, apart from per-request page tokens, as the copy taken on 2026-10-04 in `education/data/elbow-v1/sources/bodyparts_license.html`). The Japanese page (`sources/archive_license_page_ja.html`) says the same and links the Japanese CC BY 4.0 deed and legal code.

Exact text:

> **License to Use This Database**
> Last updated : 2025/02/27
>
> You may use this database in compliance with the terms and conditions of the license described below. The license specifies the license terms regarding the use of this database and the requirements you must follow in using this database.
>
> The license for this database is specified in the Creative Commons Attribution 4.0 International. If you use data from this database, please be sure attribute this database as follows: "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International". The summary of the Creative Commons Attribution 4.0 International is found here. With regard to this database, you are licensed to:
>
> 1. freely access part or whole of this database, and acquire data;
> 2. freely redistribute part or whole of the data from this database; and
> 3. freely create and distribute database and other derivative works based on part or whole of the data from this database,
>
> under the license, as long as you comply with the following conditions:
>
> 1. You must attribute this database in the manner specified by the author or licensor when distributing part or whole of this database or any adapted material.
>
> You need to contact the Licensor shown below to request a license for use of this database or any part thereof not licensed under the license.
>
> Database Center for Life Science, Research Organization of Information and Systems

The page links the CC BY 4.0 deed (`https://creativecommons.org/licenses/by/4.0/deed.en`) and legal code (`https://creativecommons.org/licenses/by/4.0/legalcode.en`). The legal code is stored as `sources/cc-by-4.0-legalcode.txt`.

The release-4.0 README in the release directory (`README_e.html`, kept locally, server date 2025-02-27, licence section dated 2025/02/25) carries the same grant and the same attribution sentence. Its "summary … is found here" hyperlink still points at the old CC BY-SA 2.1 Japan deed; the sentence it sits in names CC BY 4.0. That is a stale link, not a second licence.

## Required attribution wording

Use exactly:

> BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International

Under CC BY 4.0 section 3(a) a redistribution must also:

- keep the copyright notice and the notice that refers to the licence, and link or name the licence (`https://creativecommons.org/licenses/by/4.0/`);
- give a link to the material where reasonably practicable (`https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html`; DOI of the archive entry `10.18908/lsdba.nbdc00837-000`);
- say whether the material was modified, and keep any earlier modification notice;
- keep the notice of the disclaimer of warranties;
- not imply that the licensor endorses the project (section 2(a)(6)).

Suggested notice for the repository's third-party notices, once meshes are promoted:

```
Anatomical surface meshes under models/ are taken or derived from BodyParts3D
release 4.0 (IS-A tree, 99 % polygon reduction).
BodyParts3D, © The Database Center for Life Science licensed under CC
Attribution 4.0 International.
Licence: https://creativecommons.org/licenses/by/4.0/
Source: https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html
Changes: <list every change, e.g. unit conversion to metres, vertex welding,
repair of open edges, remeshing, separation of tendon from muscle>.
These files are not covered by the repository's Apache-2.0 licence and are
provided without warranty.
Reference: Mitsuhashi N, Fujieda K, Tamura T, Kawamoto S, Takagi T, Okubo K.
BodyParts3D: 3D structure database for anatomical concepts. Nucleic Acids
Research 37 (2009), D782–D785. doi:10.1093/nar/gkn613.
```

## Why Apache-2.0 does not simply apply to the meshes

- CC BY 4.0 has no share-alike, non-commercial or no-derivatives element, so copying, modifying and redistributing the meshes is permitted (section 2(a)(1)).
- The unmodified originals stay under CC BY 4.0: every recipient receives the licensor's offer directly (section 2(a)(5)(A)) and no further terms may be imposed on the licensed material (section 2(a)(5)(C)).
- Adapted meshes may carry the adapter's own licence only if that licence does not stop recipients from complying with CC BY 4.0 (section 3(a)(4)). The simple, safe arrangement is to keep adapted meshes under CC BY 4.0 as well and state that the Apache-2.0 licence covers the code.
- Patent and trademark rights are not licensed and moral rights are not waived beyond what the licence states (section 2(b)).

## Other licence statements found, and how they are reconciled

| Where | What it says | Treatment |
|---|---|---|
| Comment header of every release-4.0 OBJ file (written 2013) | "The license for this database is specified in the Creative Commons Attribution-Share Alike 2.1 Japan …" followed by the URL of the archive licence page | Kept untouched in the stored files. The header names the archive licence page as its authority, and that page now grants CC BY 4.0. The licensor's update history records "License is updated" on 2025/02/27. |
| Comment header of every release-4.0 OBJ file as republished (archive replaced by the publisher on 2026-11-27, seen 2026-12-25) | "Please refer to the following page for license information: https://dbarchive.biosciencedbc.jp/en/bodyparts3d/lic.html"; the Share Alike line is gone | The publisher has removed the older statement itself; the page named grants CC BY 4.0. All 138 stored files have the same geometry as their republished copies, line for line. They keep their 2013 headers and their pins. The new archive has another size and hash than the pinned one, so the fetch scripts refuse it; its identity is in `audit/isa_archive_republished_2026-11.json`. |
| Comment header of every release-3.0 OBJ file (written 2011) | "BodyParts3D, Copyright(C) 2010-2011 The Database Center for Life Science licensed under CC Attribution-Share Alike 2.1 Japan." | Kept untouched. No URL is given. See the release-3.0 row in the verdict. |
| Release-3.0 README (`sources/release3/README_e.html` in the local copy only, dated 2013/04/11) | CC BY-SA 2.1 Japan; attribution "BodyParts3D, Copyright© The Database Center for Life Science licensed by CC Attribution-Share Alike 2.1 Japan"; "You must distribute any derivative work based on part or whole of the data from this database under this License." | This is why release 3.0 is treated as share-alike, and so kept only locally. |
| Licence page of the original web site (`sources/original_site_license_page_ja.html`, `lifesciencedb.jp/bp3d`) | Site content, including images made with its viewer, is CC BY-SA 2.1 Japan, "details follow the archive's licence" | Nothing in `original/` came from that site. Anything taken from that site in future (it advertises an OBJ download for its newer model versions) needs its own licence check. |
| Archive terms of use (`sources/archive_terms_of_use_en.pdf`, prepared 2025-10-27) | Article 3(3): deposited data are used under the Creative Commons conditions shown for each data item; Article 4 lists prohibited acts, including placing excessive load on the service | No extra limit on redistribution. Downloads here were byte-range reads of 278 members plus one complete copy of each release-4.0 archive. |

The index tables carry Foundational Model of Anatomy concept identifiers and names (University of Washington). They are used here only as labels inside the BodyParts3D tables; the FMA's own licence was not examined in this task.

## Evidence

| File (the legal code under `sources/`; the others kept locally, see above) | SHA-256 | Server date |
|---|---|---|
| `archive_license_page.html` | `880b02f6901eb15366d2c0f8e2d56e07d843f26cce753837651841b2a7c3bcc4` (includes per-request tokens) | fetched 2026-11-14 |
| `archive_license_page_ja.html` | `ac452e0dbe7f6c77588dd7d1581bba735d268b929593e084152a4b56b9fe02cb` (includes per-request tokens) | fetched 2026-11-14 |
| `README_e.html` (release 4.0) | `f9a90b4d945ad0fe50db45c712e931aa54e52667187b30d7085b6cc394f40107` | 2025-02-27 |
| `release3/README_e.html` (local copy only) | `0c2913b3c51f2c6b248ac054acfd0b2a72940386199ca95fa9aa848bd69746e0` | 2017-10-16 |
| `archive_terms_of_use_en.pdf` | `23c092d052b6f0c0257bfc1c17f06304bc2427aa2be2448e97e4c1bc2ddee66d` | fetched 2026-11-14 |
| `original_site_license_page_ja.html` | `63d46abcf1b112da9f2d587677d0f4edb7d1654a3c9a8a2bfd1c3d080340512e` | fetched 2026-11-14 |
| `cc-by-4.0-legalcode.txt` | `9ba9550ad48438d0836ddab3da480b3b69ffa0aac7b7878b5a0039e7ab429411` | 2023-09-11 |

Request receipts (URL, headers, byte count, hash, time) are in `audit/index_download_log.json`, `audit/license_document_download_log.json` and `audit/older_release_index_download_log.json`.
