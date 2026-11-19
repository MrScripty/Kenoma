"""Fetch whole axial slices of an uncompressed NIfTI-1 file by HTTP range.

Usage: python3 -I fetch_slices.py <url> <out.npy> <z0> <z1> <step> [nx ny bytes_per_voxel vox_offset]
Saves an int16 array (nz, ny, nx) plus the list of z indices (<out>.z.npy).
Used on the MULTIS in vitro CT (CC BY 4.0, archive.simtk.org/multisgamma),
so only the elbow slab of each whole-arm scan is downloaded.
"""
import sys
import urllib.request

import numpy as np

url, out = sys.argv[1], sys.argv[2]
z0, z1, step = (int(a) for a in sys.argv[3:6])
nx, ny, bpv, off = (int(float(a)) for a in (sys.argv[6:10] or ["512", "512", "2", "352"]))
slice_bytes = nx * ny * bpv
zs = list(range(z0, z1, step))
vol = np.empty((len(zs), ny, nx), dtype="<i2")


def get(a, b):
    req = urllib.request.Request(url, headers={"Range": f"bytes={a}-{b}", "User-Agent": "research-client"})
    return urllib.request.urlopen(req, timeout=600).read()


if step == 1:
    data = get(off + z0 * slice_bytes, off + z1 * slice_bytes - 1)
    assert len(data) == len(zs) * slice_bytes, len(data)
    vol[:] = np.frombuffer(data, dtype="<i2").reshape(len(zs), ny, nx)
else:
    for i, z in enumerate(zs):
        a = off + z * slice_bytes
        data = get(a, a + slice_bytes - 1)
        assert len(data) == slice_bytes
        vol[i] = np.frombuffer(data, dtype="<i2").reshape(ny, nx)
np.save(out, vol)
np.save(out + ".z.npy", np.array(zs))
print("saved", vol.shape, vol.min(), vol.max())
