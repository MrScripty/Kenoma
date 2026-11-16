#!/usr/bin/env python3
"""Step 1b. Fetch the indexes of the older official releases that were
published at a lower polygon-reduction rate (95 %) than release 4.0 (99 %).

Release 4.0 is distributed only at 99 % reduction. Releases 2.0 and 3.0 were
also distributed at 95 % reduction, i.e. roughly five times the triangle
count. This script fetches only documents, tables and ZIP directories so the
two releases can be compared; it downloads no mesh.

Release 3.0 is never committed (issue I48). Its documents and ZIP directories
are written to the git-ignored local copy (bp3d_common.RELEASE3_SOURCES and
RELEASE3_AUDIT); release 2.0's documents and directory, and the combined
receipts (URLs, sizes, hashes and response headers), go to the repository's
sources/ and audit/ as before.

Run:  python3 -I -B scripts/fetch_release3_indexes.py
"""
import hashlib
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

R3 = c.ARCHIVE_SITE + '/data/bodyparts3d/20110915/'
R2 = c.ARCHIVE_SITE + '/data/bodyparts3d/20100816/'
DOCUMENTS = [
    ('release3/README_e.html', R3 + 'README_e.html', 200_000),
    ('release3/release_3.0_e.html', R3 + 'release_3.0_e.html', 200_000),
    ('release3/parts_list_e.txt', R3 + 'parts_list_e.txt', 2_000_000),
    ('release3/composite_parts.txt', R3 + 'composite_parts.txt', 4_000_000),
    ('release3/conventional_part_of.txt', R3 + 'conventional_part_of.txt', 2_000_000),
    ('release3/coordinate_system.png', R3 + 'coordinate_system.png', 200_000),
    ('release2/README_e.html', R2 + 'README_e.html', 200_000),
    ('release2/release_2.0_e.html', R2 + 'release_2.0_e.html', 200_000),
]
ARCHIVES = {
    'release3_obj_95': R3 + 'BodyParts3D_3.0_obj_95.zip',
    'release3_obj_99': R3 + 'BodyParts3D_3.0_obj_99.zip',
    'release2_obj_95': R2 + 'BodyParts3D_2.0_obj_95.zip',
}


def document_target(name):
    """Release-3.0 documents go only to the local copy."""
    if name.startswith('release3/'):
        return c.RELEASE3_SOURCES / name.split('/', 1)[1]
    return c.SOURCES / name


def audit_folder(tag):
    """Release-3.0 ZIP directories go only to the local copy."""
    return c.RELEASE3_AUDIT if tag.startswith('release3') else c.AUDIT


def main():
    session = c.Session(budget_bytes=40 * 1024 ** 2)
    pins, failures, archives = {}, [], {}
    for name, url, limit in DOCUMENTS:
        target = document_target(name)
        target.parent.mkdir(parents=True, exist_ok=True)
        try:
            data = session.fetch(url, limit, note='document ' + name)
        except Exception as error:
            failures.append({'name': name, 'url': url, 'error': repr(error)})
            print('FAILED', name, error, flush=True)
            continue
        target.write_bytes(data)
        pins[name] = {'url': url, 'bytes': len(data),
                      'sha256': hashlib.sha256(data).hexdigest(),
                      'last_modified': session.log[-1]['headers'].get('Last-Modified'),
                      'fetched_utc': session.log[-1]['completed_utc']}
        print('ok', name, len(data), flush=True)
    for tag, url in ARCHIVES.items():
        try:
            entries, identity, cd, end = c.read_central_directory(session, url)
        except Exception as error:
            failures.append({'name': tag, 'url': url, 'error': repr(error)})
            print('FAILED', tag, error, flush=True)
            continue
        folder = audit_folder(tag)
        folder.mkdir(parents=True, exist_ok=True)
        (folder / (tag + '_zip_central_directory.bin')).write_bytes(cd)
        (folder / (tag + '_zip_end_record.bin')).write_bytes(end)
        (folder / (tag + '_archive_entries.json')).write_text(
            json.dumps(entries, indent=1) + '\n')
        archives[tag] = identity
        print('archive', tag, identity['archive_bytes'], 'bytes,',
              len(entries), 'entries', flush=True)
    (c.AUDIT / 'older_release_archive_identity.json').write_text(
        json.dumps(archives, indent=1) + '\n')
    (c.AUDIT / 'older_release_document_pins.json').write_text(
        json.dumps({'documents': pins, 'failures': failures}, indent=1) + '\n')
    session.write_log(c.AUDIT / 'older_release_index_download_log.json')
    print('transferred', session.transferred, 'bytes; failures', len(failures))
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
