#!/usr/bin/env python3
"""Step 1. Fetch the official index tables, documents and ZIP directories.

Writes the part lists and the legal code into <atlas>/bodyparts3d/sources/, the web pages,
README, release note and figure into the git-ignored local/research-data/bodyparts3d-4.0-documents/
(saved pages are not committed), and <atlas>/bodyparts3d/audit/ (ZIP central directories, entry
lists, request log, and every document's sha256 in source_document_pins.json).
Nothing here downloads mesh data.

Run:  python3 -I scripts/fetch_indexes.py
"""
import hashlib
import json
import sys

sys.path.insert(0, str(__import__('pathlib').Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

DOCUMENTS = [
    # (local name, url, byte limit)
    ('README_e.html', c.RELEASE_DIR + 'README_e.html', 200_000),
    ('release_4.0_e.html', c.RELEASE_DIR + 'release_4.0_e.html', 200_000),
    ('coordinate_system.png', c.RELEASE_DIR + 'coordinate_system.png', 200_000),
    ('isa_parts_list_e.txt', c.RELEASE_DIR + 'isa_parts_list_e.txt', 2_000_000),
    ('isa_element_parts.txt', c.RELEASE_DIR + 'isa_element_parts.txt', 4_000_000),
    ('isa_inclusion_relation_list.txt',
     c.RELEASE_DIR + 'isa_inclusion_relation_list.txt', 2_000_000),
    ('partof_parts_list_e.txt', c.RELEASE_DIR + 'partof_parts_list_e.txt', 2_000_000),
    ('partof_element_parts.txt', c.RELEASE_DIR + 'partof_element_parts.txt', 4_000_000),
    ('partof_inclusion_relation_list.txt',
     c.RELEASE_DIR + 'partof_inclusion_relation_list.txt', 2_000_000),
    ('archive_license_page.html', c.ARCHIVE_SITE + '/en/bodyparts3d/lic.html', 400_000),
    ('archive_download_page.html', c.ARCHIVE_SITE + '/en/bodyparts3d/download.html', 400_000),
    ('archive_description_page.html', c.ARCHIVE_SITE + '/en/bodyparts3d/desc.html', 400_000),
    ('archive_update_page.html', c.ARCHIVE_SITE + '/en/bodyparts3d/update.html', 400_000),
    ('cc-by-4.0-legalcode.txt',
     'https://creativecommons.org/licenses/by/4.0/legalcode.txt', 200_000),
]


def main():
    for directory in (c.SOURCES, c.AUDIT, c.LOCAL_DOCUMENTS):
        directory.mkdir(parents=True, exist_ok=True)
    session = c.Session(budget_bytes=40 * 1024 ** 2)
    pins = {}
    failures = []
    for name, url, limit in DOCUMENTS:
        try:
            data = session.fetch(url, limit, note='document ' + name)
        except Exception as error:  # recorded, not hidden
            failures.append({'name': name, 'url': url, 'error': repr(error)})
            print('FAILED', name, error, flush=True)
            continue
        committed = name.endswith('.txt')
        ((c.SOURCES if committed else c.LOCAL_DOCUMENTS) / name).write_bytes(data)
        pins[name] = {'url': url, 'bytes': len(data),
                      'sha256': hashlib.sha256(data).hexdigest(),
                      'last_modified': session.log[-1]['headers'].get('Last-Modified'),
                      'fetched_utc': session.log[-1]['completed_utc']}
        print('ok', name, len(data), flush=True)
    archives = {}
    for tree, url in c.ARCHIVES.items():
        entries, identity, cd, end = c.read_central_directory(session, url)
        (c.AUDIT / (tree + '_zip_central_directory.bin')).write_bytes(cd)
        (c.AUDIT / (tree + '_zip_end_record.bin')).write_bytes(end)
        (c.AUDIT / (tree + '_archive_entries.json')).write_text(
            json.dumps(entries, indent=1) + '\n')
        archives[tree] = identity
        print('archive', tree, identity['archive_bytes'], 'bytes,',
              len(entries), 'entries', flush=True)
    (c.AUDIT / 'archive_identity.json').write_text(json.dumps(archives, indent=1) + '\n')
    (c.AUDIT / 'source_document_pins.json').write_text(
        json.dumps({'documents': pins, 'failures': failures}, indent=1) + '\n')
    session.write_log(c.AUDIT / 'index_download_log.json')
    print('transferred', session.transferred, 'bytes; failures', len(failures))
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
