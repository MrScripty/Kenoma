"""Own-mesh stage 1: reading the MULTIS in vitro whole-arm CT (CC BY 4.0, `multis-simtk`, `schimmoeller2020`).

The NIfTI files are untrusted data: nibabel parses them as numbers only, and nothing runs from inside their
directories. Volumes are returned as (z, y, x) int16 arrays, z rising proximally (the hand at z = 0), as the
earlier rounds' slabs (`../r24b/donors.py`) index them, so slice numbers are comparable with R24b's.
"""
import json
import os

import nibabel as nib
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
DONORS = ("004", "005", "006", "007", "008", "009", "010", "011", "012")


def ct_path(D, d):
    return os.path.join(D, "multis-ct-full", d, f"CMULTIS{d}-1_WA_CT.nii")


def load(D, d):
    """(volume (z, y, x) int16 HU, spacing (dz, dy, dx) mm, affine of the file's (x, y, z) voxel grid)."""
    im = nib.load(ct_path(D, d))
    h = im.header
    assert h.get_data_dtype() == np.int16 and im.shape[:2] == (512, 512), (d, im.shape)
    slope, inter = h["scl_slope"], h["scl_inter"]
    assert (np.isnan(slope) or slope in (0.0, 1.0)) and (np.isnan(inter) or inter == 0.0), (slope, inter)
    vol = np.asarray(im.dataobj, dtype=np.int16).T.copy()
    zx, zy, zz = (float(v) for v in h.get_zooms()[:3])
    assert abs(zx - zy) < 1e-6
    return vol, np.array([zz, zy, zx]), np.asarray(im.affine, float)


def load_header(D, d):
    """(shape (z, y, x), spacing (dz, dy, dx) mm, affine) without reading the voxels."""
    im = nib.load(ct_path(D, d))
    zx, zy, zz = (float(v) for v in im.header.get_zooms()[:3])
    return im.shape[::-1], np.array([zz, zy, zx]), np.asarray(im.affine, float)


def meta(D, d):
    """Demographics from bone round 2's copy of each donor's Configuration XML (as `../r24b/donors.meta`)."""
    with open(os.path.join(D, "bone2-ct", f"d{d}_meta.json")) as f:
        m = json.load(f)
    p = m["demographics"]
    return dict(sex=p["sex"][0], age=float(p["age_years"]), height_cm=float(p["height_cm"]),
                mass_kg=float(p["mass_kg"]))
