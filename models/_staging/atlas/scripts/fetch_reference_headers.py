#!/usr/bin/env python3
"""Step 3b. Read only the comment headers of a few release-4.0 elements that
are not downloaded, to size the specimen (stature) and to record what else the
atlas holds in the right upper limb (the whole-body skin, vessels).

Each header is read with one small byte-range request: the first 3 kB of the
member's deflate stream is enough to inflate the comment block, which carries
the element's name and its bounding box in millimetres. The partial stream
cannot be CRC-checked, so these values are evidence of what the header says,
nothing more; no mesh is stored.

Run:  python3 -I -B scripts/fetch_reference_headers.py
"""
import json
import pathlib
import re
import struct
import sys
import zlib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

WANTED = {
    'FJ2810': 'whole-body skin (top of head and sole of foot give the stature)',
    'FJ3360': 'right calcaneus (heel level)',
    'FJ3192': 'distal phalanx of right big toe (shows the foot is flat, not pointed)',
    'FJ3380': 'right parietal bone (top of skull)',
}
HEADER_KEY = re.compile(r'#\s*([^:]+?)\s*:\s*(.*)$')


def main():
    entries = {e['filename'].rsplit('/', 1)[1][:-4]: e for e in json.loads(
        (c.AUDIT / 'isa_archive_entries.json').read_text())}
    session = c.Session(budget_bytes=1024 ** 2)
    out = {}
    for file_id, why in WANTED.items():
        entry = entries[file_id]
        start = entry['header_offset']
        blob = session.fetch(c.ARCHIVES['isa'], 3400, '%d-%d' % (start, start + 3399),
                             note='header of ' + file_id)
        sig, _v, _fl, method, _t, _d, _crc, _cs, _us, name_len, extra_len = \
            struct.unpack('<4s5H3I2H', blob[:30])
        if sig != b'PK\x03\x04' or method != 8:
            raise c.FetchError('unexpected local header for ' + file_id)
        if blob[30:30 + name_len].decode() != entry['filename']:
            raise c.FetchError('name mismatch for ' + file_id)
        text = zlib.decompressobj(-15).decompress(blob[30 + name_len + extra_len:], 6000)
        header = {}
        for line in text.decode('utf-8', 'replace').split('\n'):
            if not line.startswith('#'):
                break
            match = HEADER_KEY.match(line.rstrip('\r'))
            if match and not match.group(1).startswith('The license') and match.group(1) != 'http':
                header[match.group(1)] = match.group(2).strip()
        out[file_id] = {'why': why, 'archive_member': entry['filename'],
                        'uncompressed_bytes': entry['bytes'], 'header': header,
                        'read_utc': session.log[-1]['completed_utc']}
        print(file_id, header.get('English name'), header.get('Bounds(mm)'))
    (c.AUDIT / 'release4_reference_headers.json').write_text(json.dumps(out, indent=1) + '\n')
    session.write_log(c.AUDIT / 'release4_reference_headers_download_log.json')


if __name__ == '__main__':
    main()
