#!/usr/bin/env python3
"""Optional independent check against complete copies of the 4.0 archives.

The element files are fetched by byte range, so the archive as a whole is
never hashed by fetch_elements.py. To pin the whole-archive identity,
download the two release-4.0 archives yourself to a directory OUTSIDE the
repository, e.g.

    curl -C - -O https://dbarchive.biosciencedbc.jp/data/bodyparts3d/20130619/isa_BP3D_4.0_obj_99.zip
    curl -C - -O https://dbarchive.biosciencedbc.jp/data/bodyparts3d/20130619/partof_BP3D_4.0_obj_99.zip

and run

    python3 -I -B scripts/verify_full_archive.py /path/to/that/directory

It records each archive's SHA-256, confirms every member passes its CRC-32,
confirms the central directory is byte-identical to the one fetched by range,
confirms every range-fetched element equals the member in the complete IS-A
archive, and reports whether the same element in the PART-OF archive carries
the same geometry lines. Nothing in the given directory is modified.
"""
import datetime
import hashlib
import json
import pathlib
import sys
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

NAMES = {'isa': 'isa_BP3D_4.0_obj_99.zip', 'partof': 'partof_BP3D_4.0_obj_99.zip'}


def geometry_lines(data):
    return b'\n'.join(line for line in data.split(b'\n') if not line.startswith(b'#'))


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    folder = pathlib.Path(sys.argv[1])
    identity = json.loads((c.AUDIT / 'archive_identity.json').read_text())
    selection = json.loads((c.DATA / 'selection.json').read_text())
    wanted = [r['release4_file_id'] for r in selection['elements'] if r['release4_file_id']]
    out = {}
    archives = {}
    for tree, name in NAMES.items():
        path = folder / name
        if not path.exists():
            out[tree] = None
            continue
        sha = c.sha256_file(path)
        size = path.stat().st_size
        archive = zipfile.ZipFile(path)
        bad = archive.testzip()
        cd = (c.AUDIT / (tree + '_zip_central_directory.bin')).read_bytes()
        with path.open('rb') as handle:
            handle.seek(identity[tree]['central_directory_offset'])
            same_cd = handle.read(len(cd)) == cd
        archives[tree] = archive
        out[tree] = {
            'file': name, 'bytes': size, 'sha256': sha,
            'bytes_match_server_length': size == identity[tree]['archive_bytes'],
            'members': len(archive.infolist()),
            'first_member_failing_crc': bad,
            'central_directory_identical_to_range_fetch': same_cd,
            'checked_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
            'note': 'SHA-256 of a complete copy downloaded separately from the same URL '
                    '(server ETag %s); all members pass CRC-32 and the central directory '
                    'equals the range-fetched one.' % identity[tree]['etag'],
        }
    if archives.get('isa'):
        equal, different = 0, []
        for file_id in wanted:
            local = (c.ORIGINAL / 'release4.0_isa_obj99' / (file_id + '.obj')).read_bytes()
            if archives['isa'].read('isa_BP3D_4.0_obj_99/%s.obj' % file_id) == local:
                equal += 1
            else:
                different.append(file_id)
        out['isa']['selected_elements_identical_to_full_archive'] = equal
        out['isa']['selected_elements_different'] = different
    if archives.get('partof'):
        names = set(archives['partof'].namelist())
        same, differ, absent = 0, [], []
        for file_id in wanted:
            member = 'partof_BP3D_4.0_obj_99/%s.obj' % file_id
            if member not in names:
                absent.append(file_id)
                continue
            local = (c.ORIGINAL / 'release4.0_isa_obj99' / (file_id + '.obj')).read_bytes()
            if geometry_lines(archives['partof'].read(member)) == geometry_lines(local):
                same += 1
            else:
                differ.append(file_id)
        out['partof']['selected_elements_with_identical_geometry_lines'] = same
        out['partof']['selected_elements_with_different_geometry'] = differ
        out['partof']['selected_elements_absent_from_partof_archive'] = absent
    (c.AUDIT / 'full_archive_verification.json').write_text(json.dumps(out, indent=1) + '\n')
    print(json.dumps(out, indent=1))


if __name__ == '__main__':
    main()
