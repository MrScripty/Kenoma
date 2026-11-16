#!/usr/bin/env python3
"""Step 3. Fetch every selected element from the official archives.

Each element is one deflated ZIP member, read with a single HTTP byte-range
request, inflated in memory, and written only after its uncompressed size and
CRC-32 equal the values in the archive's own central directory. The bytes are
stored exactly as distributed (no line-ending, header or geometry change).

Two official sources are used:
  release 4.0 (2013), IS-A tree archive, 99 % polygon reduction  -> the
      current release; the only one with the FJ element ids;
  release 3.0 (2011), 95 % polygon reduction -> an older release whose meshes
      carry about five times as many triangles, and the only one that
      contains latissimus dorsi.

Run:  python3 -I -B scripts/fetch_elements.py --release 4
      python3 -I -B scripts/fetch_elements.py --release 3
Re-running skips files that are already present with the recorded SHA-256.

Release 3.0 is never committed (issue I48). Its archive directory is read
from, and its meshes and download records are written to, the git-ignored
local copy (bp3d_common.RELEASE3_*); without the local archive directory the
script says so and fetches nothing.
"""
import argparse
import datetime
import hashlib
import json
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

SOURCES = {
    '4': {
        'label': 'release4.0_isa_obj99',
        'url': c.ARCHIVES['isa'],
        'entries': 'isa_archive_entries.json',
        'identity_file': 'archive_identity.json',
        'identity_key': 'isa',
        'id_field': 'release4_file_id',
        'budget': 60 * 1024 ** 2,
        'audit': c.AUDIT,
    },
    '3': {
        'label': 'release3.0_obj95',
        'url': c.ARCHIVE_SITE + '/data/bodyparts3d/20110915/BodyParts3D_3.0_obj_95.zip',
        'entries': 'release3_obj_95_archive_entries.json',
        'identity_file': 'older_release_archive_identity.json',
        'identity_key': 'release3_obj_95',
        'id_field': 'release3_file_id',
        'budget': 200 * 1024 ** 2,
        'audit': c.RELEASE3_AUDIT,
    },
}
SAFE_ID = re.compile(r'^[A-Za-z0-9]+$')
HEADER_KEY = re.compile(r'#\s*([^:]+?)\s*:\s*(.*)$')


def parse_header(raw):
    header = {}
    for line in raw[:4000].decode('utf-8', 'replace').split('\n'):
        if not line.startswith('#'):
            break
        match = HEADER_KEY.match(line.rstrip('\r'))
        if match and match.group(1) not in header:
            header[match.group(1)] = match.group(2).strip()
    return header


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--release', choices=sorted(SOURCES), required=True)
    args = parser.parse_args()
    source = SOURCES[args.release]
    audit = source['audit']
    if args.release == '3' and not c.release3_present(
            'fetching meshes', audit / source['entries']):
        return 0
    selection = json.loads((c.DATA / 'selection.json').read_text())
    if selection['problems']:
        raise SystemExit('selection.json lists problems; fix them first')
    entries = {}
    for entry in json.loads((audit / source['entries']).read_text()):
        base = re.split(r'[\\/]', entry['filename'])[-1]
        if base.endswith('.obj'):
            entries[base[:-4]] = entry
    identity = json.loads((c.AUDIT / source['identity_file']).read_text())[source['identity_key']]
    out_dir = c.original_folder(source['label'])
    out_dir.mkdir(parents=True, exist_ok=True)
    pins_path = audit / (source['label'] + '_members.json')
    pins = json.loads(pins_path.read_text()) if pins_path.exists() else {}
    log_path = audit / (source['label'] + '_download_log.json')
    previous_log = json.loads(log_path.read_text()) if log_path.exists() else []
    session = c.Session(budget_bytes=source['budget'])
    failures = []
    wanted = [row for row in selection['elements'] if row[source['id_field']]]
    for row in wanted:
        file_id = row[source['id_field']]
        if not SAFE_ID.match(file_id):          # never build a path from odd input
            failures.append({'file_id': file_id, 'error': 'unsafe file id'})
            continue
        target = out_dir / (file_id + '.obj')
        if target.exists() and file_id in pins and \
                c.sha256_file(target) == pins[file_id]['sha256']:
            continue
        entry = entries.get(file_id)
        if entry is None:
            failures.append({'file_id': file_id, 'error': 'not in archive directory'})
            continue
        try:
            raw = c.fetch_member(session, source['url'], entry)
        except Exception as error:                # recorded, never hidden
            failures.append({'file_id': file_id, 'error': repr(error)})
            print('FAILED', file_id, error, flush=True)
            continue
        target.write_bytes(raw)
        pins[file_id] = {
            'file_id': file_id,
            'archive_member': entry['filename'],
            'bytes': len(raw),
            'compressed_bytes': entry['compressed_bytes'],
            'crc32': entry['crc32'],
            'sha256': hashlib.sha256(raw).hexdigest(),
            'header_offset': entry['header_offset'],
            'zip_date_time': entry['zip_date_time'],
            'header': {k: v for k, v in parse_header(raw).items()
                       if not k.startswith('The license') and k != 'http'},
            'downloaded_utc': session.log[-1]['completed_utc'],
            'archive_url': source['url'],
            'archive_etag': identity['etag'],
            'archive_bytes': identity['archive_bytes'],
        }
        print('ok', file_id, len(raw), row['structure'], flush=True)
        pins_path.write_text(json.dumps(pins, indent=1) + '\n')
    pins_path.write_text(json.dumps(pins, indent=1) + '\n')
    log_path.write_text(
        json.dumps(previous_log + session.log, indent=1) + '\n')
    (audit / (source['label'] + '_failures.json')).write_text(json.dumps({
        'checked_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'wanted': len(wanted),
        'present': sum(1 for row in wanted
                       if (out_dir / (row[source['id_field']] + '.obj')).exists()),
        'failures': failures}, indent=1) + '\n')
    print('wanted', len(wanted), 'transferred', session.transferred,
          'bytes; failures', len(failures))
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
