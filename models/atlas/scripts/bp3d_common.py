#!/usr/bin/env python3
"""Shared helpers for bounded, logged, verified BodyParts3D acquisition.

Standard library only. Every network read is size-capped, logged with its
response headers and SHA-256, and refused if it would breach the free-space
floor. ZIP members are fetched by HTTP byte range and accepted only after
their size and CRC-32 match the archive's own central directory.

Paths: this file lives in <atlas>/scripts/. Data goes to <atlas>/bodyparts3d/.

Release 3.0 is never committed (issue I48): the model uses release 4.0
(CC BY 4.0) only, and release 3.0, to be treated as CC BY-SA 2.1 Japan, is
kept for comparison on the owner's machine, git-ignored, under
<repository>/local/bodyparts3d-release3/<the path it had in the repository>.
Every release-3.0 file is read from and written to that folder (RELEASE3_*
below). The environment variable KENOMA_LOCAL names another folder to use in
place of <repository>/local/ (for instance the main checkout's, from a git
worktree). When the files are absent the release-3.0 steps are skipped with a
message (release3_present).
"""
import datetime
import hashlib
import io
import json
import os
import pathlib
import shutil
import struct
import sys
import urllib.request
import zipfile
import zlib

ATLAS = pathlib.Path(__file__).resolve().parents[1]
DATA = ATLAS / 'bodyparts3d'
SOURCES = DATA / 'sources'
AUDIT = DATA / 'audit'
ORIGINAL = DATA / 'original'


def _repository_root(path):
    """The folder that holds the last `models` component of path."""
    parts = path.parts
    index = len(parts) - 1 - parts[::-1].index('models')
    return pathlib.Path(*parts[:index])


REPOSITORY = _repository_root(ATLAS)
LOCAL = pathlib.Path(os.environ.get('KENOMA_LOCAL', REPOSITORY / 'local'))
# The archive's web pages and the release directory's README, release note and figure: read as
# evidence, pinned by sha256 in audit/, never committed (owner, 2026-11-28: saved third-party pages
# stay local). Only the part lists and the CC BY 4.0 legal code are kept under SOURCES.
LOCAL_DOCUMENTS = LOCAL / 'research-data' / 'bodyparts3d-4.0-documents'
RELEASE3_LABEL = 'release3.0_obj95'
RELEASE3_DATA = LOCAL / 'bodyparts3d-release3' / DATA.relative_to(REPOSITORY)
RELEASE3_SOURCES = RELEASE3_DATA / 'sources' / 'release3'
RELEASE3_AUDIT = RELEASE3_DATA / 'audit'
RELEASE3_ORIGINAL = RELEASE3_DATA / 'original' / RELEASE3_LABEL
RELEASE3_REGISTRATION = RELEASE3_DATA / 'release3_to_release4_registration.json'


def original_folder(label):
    """Where the meshes of one release are kept: release 3.0 only locally."""
    return RELEASE3_ORIGINAL if label == RELEASE3_LABEL else ORIGINAL / label


def release3_present(purpose, *paths):
    """True when every path exists; otherwise say why release 3.0 is skipped."""
    for path in paths:
        if not path.exists():
            print('Release 3.0 skipped (%s): %s not found. Release 3.0 is never '
                  'committed; it is kept only locally, git-ignored, under '
                  'local/bodyparts3d-release3/ (models/atlas/README.md). Set '
                  'KENOMA_LOCAL to the folder that holds bodyparts3d-release3/ '
                  'to use it.' % (purpose, path), file=sys.stderr, flush=True)
            return False
    return True

ARCHIVE_SITE = 'https://dbarchive.biosciencedbc.jp'
# Dated release directory. LATEST/ served the same bytes (same ETag) on the
# acquisition date; the dated path is used because it cannot be repointed.
RELEASE_DIR = ARCHIVE_SITE + '/data/bodyparts3d/20130619/'
ARCHIVES = {
    'isa': RELEASE_DIR + 'isa_BP3D_4.0_obj_99.zip',
    'partof': RELEASE_DIR + 'partof_BP3D_4.0_obj_99.zip',
}
USER_AGENT = 'atlas-geometry-audit/1.0'
FREE_SPACE_FLOOR = 1536 * 1024 ** 2
MAX_MEMBER_BYTES = 40 * 1024 ** 2          # uncompressed OBJ ceiling
MAX_MEMBER_COMPRESSED = 12 * 1024 ** 2


class FetchError(RuntimeError):
    pass


class Session:
    """Network session with a total transfer budget and a request log."""

    def __init__(self, budget_bytes):
        self.budget = budget_bytes
        self.transferred = 0
        self.log = []

    def fetch(self, url, limit, byte_range=None, note=None):
        if not 0 < limit <= self.budget - self.transferred:
            raise FetchError('transfer budget exceeded before request: ' + url)
        if shutil.disk_usage(ATLAS).free < FREE_SPACE_FLOOR + limit:
            raise FetchError('free-space floor would be breached')
        started = datetime.datetime.now(datetime.timezone.utc).isoformat()
        headers = {'User-Agent': USER_AGENT}
        if byte_range:
            headers['Range'] = 'bytes=' + byte_range
        request = urllib.request.Request(url, headers=headers)
        with urllib.request.urlopen(request, timeout=120) as response:
            if byte_range and response.status != 206:
                raise FetchError('server ignored the byte range: ' + url)
            declared = response.headers.get('Content-Length')
            if declared is not None and int(declared) > limit:
                raise FetchError('response larger than limit: ' + url)
            data = response.read(limit + 1)
            if len(data) > limit:
                raise FetchError('response larger than limit: ' + url)
            self.transferred += len(data)
            self.log.append({
                'url': url,
                'final_url': response.geturl(),
                'range': byte_range,
                'status': response.status,
                'bytes': len(data),
                'sha256': hashlib.sha256(data).hexdigest(),
                'headers': dict(response.headers),
                'note': note,
                'started_utc': started,
                'completed_utc': datetime.datetime.now(
                    datetime.timezone.utc).isoformat(),
            })
            return data

    def write_log(self, path):
        path.write_text(json.dumps(self.log, indent=1) + '\n')


def read_central_directory(session, url):
    """Return (entries, identity) for a remote ZIP using two range requests."""
    tail = session.fetch(url, 65557, '-65557', note='zip end record')
    i = tail.rfind(b'PK\x05\x06')
    if i < 0:
        raise FetchError('no ZIP end record: ' + url)
    sig, disk, cd_disk, n_here, n_total, cd_size, cd_off, comment_len = \
        struct.unpack('<4s4H2LH', tail[i:i + 22])
    if not (disk == 0 and cd_disk == 0 and n_here == n_total):
        raise FetchError('multi-disk ZIP not supported: ' + url)
    if cd_size > 8 * 1024 ** 2:
        raise FetchError('central directory implausibly large')
    cd = session.fetch(url, cd_size, '%d-%d' % (cd_off, cd_off + cd_size - 1),
                       note='zip central directory')
    end = struct.pack('<4s4H2LH', sig, 0, 0, n_here, n_total, cd_size, 0, 0)
    archive = zipfile.ZipFile(io.BytesIO(cd + end))
    entries = [{
        'filename': v.filename,
        'compressed_bytes': v.compress_size,
        'bytes': v.file_size,
        'header_offset': v.header_offset,
        'crc32': '%08x' % v.CRC,
        'compression': v.compress_type,
        'flag_bits': v.flag_bits,
        'zip_date_time': list(v.date_time),
    } for v in archive.infolist()]
    last = session.log[-1]
    content_range = last['headers'].get('Content-Range', '')
    total = int(content_range.rsplit('/', 1)[1]) if '/' in content_range else None
    identity = {
        'url': url,
        'archive_bytes': total,
        'etag': last['headers'].get('ETag'),
        'last_modified': last['headers'].get('Last-Modified'),
        'entry_count': len(entries),
        'central_directory_offset': cd_off,
        'central_directory_bytes': cd_size,
        'central_directory_sha256': hashlib.sha256(cd).hexdigest(),
        'end_record_sha256': hashlib.sha256(tail[i:]).hexdigest(),
        'observed_utc': last['completed_utc'],
    }
    return entries, identity, cd, tail[i:]


def fetch_member(session, url, entry):
    """Fetch one deflated ZIP member by range; verify name, size and CRC-32."""
    if entry['compression'] != 8 or entry['flag_bits'] & 1:
        raise FetchError('unsupported member encoding: ' + entry['filename'])
    if entry['bytes'] > MAX_MEMBER_BYTES or \
            entry['compressed_bytes'] > MAX_MEMBER_COMPRESSED:
        raise FetchError('member exceeds size ceiling: ' + entry['filename'])
    name = entry['filename'].encode('utf-8')
    # Local header is 30 bytes + name + extra field. The extra field length is
    # not in the central directory, so over-read by a bounded margin once.
    margin = 256
    length = 30 + len(name) + margin + entry['compressed_bytes']
    start = entry['header_offset']
    blob = session.fetch(url, length, '%d-%d' % (start, start + length - 1),
                         note='member ' + entry['filename'])
    sig, _ver, flags, method, _t, _d, _crc, _cs, _us, name_len, extra_len = \
        struct.unpack('<4s5H3I2H', blob[:30])
    if sig != b'PK\x03\x04' or flags & 1 or method != 8:
        raise FetchError('bad local header: ' + entry['filename'])
    if blob[30:30 + name_len] != name:
        raise FetchError('local header name mismatch: ' + entry['filename'])
    if extra_len > margin:
        raise FetchError('extra field larger than margin: ' + entry['filename'])
    body = blob[30 + name_len + extra_len:
                30 + name_len + extra_len + entry['compressed_bytes']]
    if len(body) != entry['compressed_bytes']:
        raise FetchError('short member read: ' + entry['filename'])
    inflater = zlib.decompressobj(-15)
    raw = inflater.decompress(body, entry['bytes'] + 1)
    if len(raw) != entry['bytes'] or inflater.unconsumed_tail:
        raise FetchError('size mismatch: ' + entry['filename'])
    if '%08x' % zlib.crc32(raw) != entry['crc32']:
        raise FetchError('CRC-32 mismatch: ' + entry['filename'])
    return raw


def read_table(path):
    """Read a tab-delimited index file into a list of row lists (no header)."""
    rows = []
    with path.open(encoding='utf-8', errors='replace') as handle:
        header = handle.readline().rstrip('\r\n').split('\t')
        for line in handle:
            line = line.rstrip('\r\n')
            if line:
                rows.append(line.split('\t'))
    return header, rows


def sha256_file(path):
    digest = hashlib.sha256()
    with path.open('rb') as handle:
        for block in iter(lambda: handle.read(1 << 20), b''):
            digest.update(block)
    return digest.hexdigest()
