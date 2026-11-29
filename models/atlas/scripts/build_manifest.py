#!/usr/bin/env python3
"""Step 4. Write bodyparts3d/manifest.json from the files actually on disk.

Standard library only. Every number is recomputed from the stored bytes:
size, SHA-256, vertex and triangle counts, and the bounding box (source
millimetres and metres). The recorded download-time SHA-256 is compared with
the recomputed one, and a mismatch is reported instead of being overwritten.

Release 3.0 is never committed (issue I48). Its meshes, member pins and parts
list are read from the git-ignored local copy (bp3d_common.RELEASE3_*), and
its element paths are written as they were in the repository
(original/release3.0_obj95/...). Without the local copy release 3.0 is left
out of the manifest with a message.

Run:  python3 -I -B scripts/build_manifest.py
"""
import datetime
import hashlib
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

RELEASES = [
    {
        'key': 'release4.0_isa_obj99',
        'id_field': 'release4_file_id',
        'title': 'BodyParts3D release 4.0 (2013-05-16), IS-A tree, 99 % polygon reduction',
        'identity_file': 'archive_identity.json',
        'identity_key': 'isa',
        'release_note': 'local/research-data/bodyparts3d-4.0-documents/release_4.0_e.html (not committed)',
        'data': c.DATA,
        'audit': c.AUDIT,
    },
    {
        'key': 'release3.0_obj95',
        'id_field': 'release3_file_id',
        'title': 'BodyParts3D release 3.0 (2011-06-20), 95 % polygon reduction',
        'identity_file': 'older_release_archive_identity.json',
        'identity_key': 'release3_obj_95',
        'release_note': 'sources/release3/release_3.0_e.html',
        'data': c.RELEASE3_DATA,
        'audit': c.RELEASE3_AUDIT,
    },
]


def scan_obj(path):
    """Counts and bounds from an OBJ without interpreting anything else."""
    lo = [float('inf')] * 3
    hi = [float('-inf')] * 3
    vertices = triangles = faces = normals = 0
    with path.open('r', encoding='utf-8', errors='replace') as handle:
        for line in handle:
            if line.startswith('v '):
                parts = line.split()
                for k in range(3):
                    value = float(parts[k + 1])
                    lo[k] = min(lo[k], value)
                    hi[k] = max(hi[k], value)
                vertices += 1
            elif line.startswith('f '):
                faces += 1
                triangles += max(0, len(line.split()) - 3)
            elif line.startswith('vn '):
                normals += 1
    return {'vertex_count': vertices, 'face_records': faces, 'triangle_count': triangles,
            'normal_count': normals, 'min_mm': lo, 'max_mm': hi}


def main():
    selection = json.loads((c.DATA / 'selection.json').read_text())
    full = {}
    full_path = c.AUDIT / 'full_archive_verification.json'
    if full_path.exists():
        full = json.loads(full_path.read_text())
    names3 = {}
    parts_list3 = c.RELEASE3_SOURCES / 'parts_list_e.txt'
    pins3 = c.RELEASE3_AUDIT / (c.RELEASE3_LABEL + '_members.json')
    releases = RELEASES
    if c.release3_present('manifest', parts_list3, pins3, c.RELEASE3_ORIGINAL):
        with parts_list3.open(encoding='utf-8') as handle:
            handle.readline()
            for line in handle:
                parts = line.rstrip('\r\n').split('\t')
                if len(parts) >= 2:
                    names3[parts[0].strip('"')] = parts[1].strip('"')
    else:
        releases = [r for r in RELEASES if r['key'] != c.RELEASE3_LABEL]
    sources, elements, problems = {}, [], []
    for release in releases:
        identity = json.loads((c.AUDIT / release['identity_file']).read_text())[
            release['identity_key']]
        pins = json.loads((release['audit'] / (release['key'] + '_members.json')).read_text())
        archive = dict(identity)
        archive['title'] = release['title']
        archive['release_note'] = release['release_note']
        whole = full.get(release['identity_key'])
        archive['whole_archive_sha256'] = whole['sha256'] if whole else None
        archive['whole_archive_sha256_note'] = (
            whole['note'] if whole else
            'Not computed: the complete archive was not downloaded. Identity rests on the '
            'URL, byte length, ETag, Last-Modified and the SHA-256 of the central directory.')
        sources[release['key']] = archive
        total_bytes = 0
        for row in selection['elements']:
            file_id = row[release['id_field']]
            if not file_id:
                continue
            path = c.original_folder(release['key']) / (file_id + '.obj')
            if not path.exists():
                problems.append('missing file: ' + str(path.relative_to(release['data'])))
                continue
            data = path.read_bytes()
            sha = hashlib.sha256(data).hexdigest()
            pin = pins.get(file_id)
            if not pin or pin['sha256'] != sha or pin['bytes'] != len(data):
                problems.append('bytes differ from download-time pin: ' + file_id)
            scan = scan_obj(path)
            header = (pin or {}).get('header', {})
            if release['key'].startswith('release4'):
                concept_id = header.get('Concept ID')
                concept_name = header.get('English name')
            else:
                # Release 3.0 files carry no per-file header; the file name is
                # the concept id and the name comes from parts_list_e.txt.
                concept_id = file_id
                concept_name = names3.get(file_id)
            total_bytes += len(data)
            elements.append({
                'release': release['key'],
                'file_id': file_id,
                'path': str(path.relative_to(release['data'])),
                'concept_id': concept_id,
                'concept_name': concept_name,
                'structure': row['structure'],
                'group': row['group'],
                'requirement': row['requirement'],
                'subgroup': row['subgroup'],
                'bytes': len(data),
                'sha256': sha,
                'zip_crc32': pin['crc32'] if pin else None,
                'vertex_count': scan['vertex_count'],
                'triangle_count': scan['triangle_count'],
                'bounding_box_source_units': {
                    'unit': 'mm', 'min': scan['min_mm'], 'max': scan['max_mm']},
                'bounding_box_m': {
                    'min': [round(x / 1000.0, 7) for x in scan['min_mm']],
                    'max': [round(x / 1000.0, 7) for x in scan['max_mm']]},
                'atlas_header': {k: header[k] for k in (
                    'Compatibility version', 'Representation ID', 'Build-up logic',
                    'Bounds(mm)', 'Volume(cm3)') if k in header},
                'source_archive': release['key'],
                'archive_member': pin['archive_member'] if pin else None,
                'downloaded_utc': pin['downloaded_utc'] if pin else None,
                'in_partof_tree': row.get('release4_in_partof_tree')
                if release['key'].startswith('release4') else None,
            })
        sources[release['key']]['element_count'] = sum(
            1 for e in elements if e['release'] == release['key'])
        sources[release['key']]['total_bytes'] = total_bytes
    notes = {
        'FJ1469': 'Atlas header and index call this element "Left flexor pollicis brevis" '
                  '(FMA37389) but its geometry lies on the right side (x < 0); the mirrored '
                  'file FJ1469M is labelled right and lies on the left. Release 3.0 names the '
                  'same shape "deep head of right flexor pollicis brevis" (FMA46110).',
        'FJ1475': 'Header concept is the whole muscle (FMA38470); identified as the '
                  'humero-ulnar head by matching release 3.0 FMA38638.',
        'FJ1499': 'Header concept is the whole muscle (FMA38470); identified as the radial '
                  'head by matching release 3.0 FMA38640.',
        'FJ1472': 'Header concept is the whole muscle (FMA38507); identified as the humeral '
                  'head by matching release 3.0 BP45.',
        'FJ1517': 'Header concept is the whole muscle (FMA38507); identified as the ulnar '
                  'head by matching release 3.0 BP47.',
    }
    for element in elements:
        if element['file_id'] in notes and element['release'].startswith('release4'):
            element['note'] = notes[element['file_id']]
    manifest = {
        'schema_version': '1.0',
        'generated_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'atlas': 'BodyParts3D, The Database Center for Life Science (DBCLS)',
        'license': {
            'record': 'LICENSE-AND-ATTRIBUTION.md',
            'release4.0_isa_obj99': 'CC-BY-4.0 (archive licence page updated 2025-02-27 and '
                                    'the release-4.0 README)',
            'release3.0_obj95': 'Treated as CC-BY-SA-2.1-JP (the README in the release-3.0 '
                                'directory states it; the archive licence page says '
                                'CC-BY-4.0). Not used by the model and never distributed: '
                                'kept only locally, git-ignored, for comparison (issue I48)',
        },
        'attribution': 'BodyParts3D, © The Database Center for Life Science licensed under '
                       'CC Attribution 4.0 International',
        'coordinate_system': {
            'unit_in_files': 'mm',
            'x': 'towards the subject\'s left (right limb has negative x)',
            'y': 'towards posterior (anterior is negative y)',
            'z': 'towards superior (head)',
            'handedness': 'right-handed',
            'documented_in': 'local/research-data/bodyparts3d-4.0-documents/coordinate_system.png (axes; not '
                             'committed) and the Bounds(mm) '
                             'line of every release-4.0 file header (unit)',
        },
        'files_are_unmodified': True,
        'sources': sources,
        'element_count': len(elements),
        'total_bytes': sum(e['bytes'] for e in elements),
        'elements': elements,
        'problems': problems,
    }
    (c.DATA / 'manifest.json').write_text(json.dumps(manifest, indent=1) + '\n')
    for key, src in sources.items():
        print(key, src['element_count'], 'elements', src['total_bytes'], 'bytes')
    print('problems', problems)
    return 1 if problems else 0


if __name__ == '__main__':
    raise SystemExit(main())
