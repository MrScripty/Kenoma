#!/usr/bin/env python3
"""Fetches the trunk's lower bones and back muscles from BodyParts3D 4.0, for `latissimus.py` and the dissection view.

    python3 -I tools/meshes/fetch_trunk_parts.py OUT_DIR

The publisher replaced the archive in November 2026 (issue I71). This script reads that file and no other: its size
and the hash of its central directory must be those in
models/atlas/bodyparts3d/audit/isa_archive_republished_2026-11.json. Only the parts named below are read, by HTTP range
requests; zipfile checks each one's CRC-32, and this script its hash. OUT_DIR must be new or empty.

BodyParts3D, (c) The Database Center for Life Science licensed under CC Attribution 4.0 International.
"""
import hashlib
import io
import json
import os
import sys
import urllib.request
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
PINS = os.path.join(HERE, "../../models/atlas/bodyparts3d/audit/isa_archive_republished_2026-11.json")
AGENT = {"User-Agent": "kenoma-research-fetch"}


class RangeFile(io.RawIOBase):
    """A seekable read-only file over HTTP range requests."""

    def __init__(self, url, size):
        self.url, self.pos, self.size = url, 0, size
        with urllib.request.urlopen(urllib.request.Request(url, method="HEAD", headers=AGENT), timeout=60) as reply:
            found = int(reply.headers["Content-Length"])
        if found != size:
            sys.exit(f"the archive has {found} bytes, not the recorded {size}: it was changed again")

    def seekable(self):
        return True

    def readable(self):
        return True

    def seek(self, to, whence=0):
        self.pos = [0, self.pos, self.size][whence] + to
        return self.pos

    def tell(self):
        return self.pos

    def readinto(self, into):
        count = min(len(into), self.size - self.pos)
        if count <= 0:
            return 0
        asked = {**AGENT, "Range": f"bytes={self.pos}-{self.pos + count - 1}"}
        with urllib.request.urlopen(urllib.request.Request(self.url, headers=asked), timeout=120) as reply:
            data = reply.read()
        into[: len(data)] = data
        self.pos += len(data)
        return len(data)


def main():
    out = sys.argv[1]
    if os.path.exists(out) and os.listdir(out):
        sys.exit(f"{out} is not empty")
    os.makedirs(out, exist_ok=True)
    with open(PINS) as fh:
        pins = json.load(fh)
    file = io.BufferedReader(RangeFile(pins["url"], pins["archive_bytes"]), buffer_size=1 << 16)
    file.seek(pins["central_directory_offset"])
    listing = file.read(pins["central_directory_bytes"])
    if hashlib.sha256(listing).hexdigest() != pins["central_directory_sha256"]:
        sys.exit("the archive's central directory is not the recorded one")
    archive = zipfile.ZipFile(file)
    members = {os.path.basename(m.filename): m for m in archive.infolist()}
    for part in pins["trunk_parts"]:
        data = archive.read(members[part["file_id"] + ".obj"])
        if hashlib.sha256(data).hexdigest() != part["sha256"]:
            sys.exit(f"{part['file_id']} is not the recorded file")
        with open(os.path.join(out, part["file_id"] + ".obj"), "wb") as fh:
            fh.write(data)
        print(part["file_id"], part["name"])


if __name__ == "__main__":
    main()
