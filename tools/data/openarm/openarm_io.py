"""Readers for the OpenArm 2.0 files (openarm_simtk), written here so that nothing from the
download is run.

The release is untrusted input: it is extracted under the git-ignored `local/openarm2/` and only
read as bytes by these functions. Run the scripts that use them with `python3 -I` (isolated mode:
no user site-packages, no current directory on the import path), from outside the data folder.
They need numpy and nothing else (the repository's `.tools/opensim-env/bin/python3` has it).

Two formats occur:

- `*_volume.mha`: ITK MetaImage, one header of `key = value` lines, then the voxels, here
  zlib-compressed (`CompressedData = True`), one unsigned byte per voxel (`MET_UCHAR`).
- `*_seg.nii`, `*_pred_seg.nii`: NIfTI-1 single file (`n+1`), uncompressed, 348-byte header and
  the voxels from `vox_offset`. The labels are the indices of `seg_labels.txt` (7 humerus,
  52 biceps brachii).

Both are read into numpy arrays indexed [i, j, k] with i fastest in the file (x, y, z), so that
the voxel (i, j, k) is at origin + direction @ (spacing * (i, j, k)).
"""

import struct
import zlib
from pathlib import Path

import numpy as np

NIFTI_TYPES = {2: np.uint8, 4: np.int16, 8: np.int32, 16: np.float32, 64: np.float64,
               256: np.int8, 512: np.uint16, 768: np.uint32}
MET_TYPES = {"MET_UCHAR": np.uint8, "MET_CHAR": np.int8, "MET_USHORT": np.uint16,
             "MET_SHORT": np.int16, "MET_FLOAT": np.float32}


def nifti_header(path):
    """The fields of a NIfTI-1 header that matter here."""
    with open(path, "rb") as handle:
        raw = handle.read(352)
    if struct.unpack("<i", raw[0:4])[0] != 348:
        raise ValueError(f"{path}: not a little-endian NIfTI-1 file")
    magic = raw[344:348]
    if magic not in (b"n+1\x00", b"ni1\x00"):
        raise ValueError(f"{path}: magic {magic!r}")
    dim = struct.unpack("<8h", raw[40:56])
    datatype, bitpix = struct.unpack("<hh", raw[70:74])
    pixdim = struct.unpack("<8f", raw[76:108])
    vox_offset = struct.unpack("<f", raw[108:112])[0]
    scl_slope, scl_inter = struct.unpack("<ff", raw[112:120])
    qform_code, sform_code = struct.unpack("<hh", raw[252:256])
    quatern = struct.unpack("<6f", raw[256:280])
    srow = np.array(struct.unpack("<12f", raw[280:328])).reshape(3, 4)
    return {
        "dim": dim[1:1 + dim[0]],
        "datatype": datatype,
        "bitpix": bitpix,
        "pixdim": pixdim[1:1 + dim[0]],
        "qfac": pixdim[0],
        "vox_offset": int(vox_offset),
        "scl_slope": scl_slope,
        "scl_inter": scl_inter,
        "qform_code": qform_code,
        "sform_code": sform_code,
        "quatern_bcd_offset": quatern,
        "srow": srow,
        "magic": magic.rstrip(b"\x00").decode(),
    }


def read_nifti(path):
    """(array [i, j, k], header). The data are read with numpy only, never executed."""
    header = nifti_header(path)
    dtype = NIFTI_TYPES[header["datatype"]]
    count = int(np.prod(header["dim"]))
    data = np.fromfile(path, dtype=np.dtype(dtype).newbyteorder("<"), count=count,
                       offset=header["vox_offset"])
    if data.size != count:
        raise ValueError(f"{path}: {data.size} voxels, header says {count}")
    return data.reshape(tuple(reversed(header["dim"]))).transpose(), header


def read_labels(path):
    """(label array [i, j, k] as uint8, header). The predicted segmentations store the label
    scaled to 0-255 with `scl_slope` = 52/255 (raw 255 is label 52, biceps; raw 34 is 6.93,
    label 7, humerus); the label is the scaled value rounded."""
    data, header = read_nifti(path)
    slope, inter = header["scl_slope"], header["scl_inter"]
    if slope not in (0.0, 1.0) or inter != 0.0:
        lut = np.rint(np.arange(256) * slope + inter).astype(np.uint8)
        if data.dtype != np.uint8:
            raise ValueError(f"{path}: scaled labels in {data.dtype}")
        data = lut[data]
    elif data.dtype != np.uint8:
        if data.max() > 255:
            raise ValueError(f"{path}: label above 255")
        data = data.astype(np.uint8)
    return data, header


def nifti_affine(header):
    """Voxel (i, j, k) to NIfTI RAS millimetres, from the sform when set, else the qform."""
    if header["sform_code"] > 0:
        return np.vstack([header["srow"], [0, 0, 0, 1]])
    b, c, d, qx, qy, qz = header["quatern_bcd_offset"]
    a = np.sqrt(max(0.0, 1.0 - (b * b + c * c + d * d)))
    rot = np.array([
        [a * a + b * b - c * c - d * d, 2 * (b * c - a * d), 2 * (b * d + a * c)],
        [2 * (b * c + a * d), a * a + c * c - b * b - d * d, 2 * (c * d - a * b)],
        [2 * (b * d - a * c), 2 * (c * d + a * b), a * a + d * d - b * b - c * c],
    ])
    scale = np.array(header["pixdim"][:3], dtype=float)
    scale[2] *= header["qfac"] if header["qfac"] in (-1.0, 1.0) else 1.0
    affine = np.eye(4)
    affine[:3, :3] = rot * scale
    affine[:3, 3] = (qx, qy, qz)
    return affine


def mha_header(path):
    """The `key = value` header of a MetaImage file, and the byte offset of its data."""
    fields, offset = {}, 0
    with open(path, "rb") as handle:
        while True:
            line = handle.readline()
            if not line:
                raise ValueError(f"{path}: no ElementDataFile line")
            offset += len(line)
            key, _, value = line.decode("ascii").partition("=")
            fields[key.strip()] = value.strip()
            if key.strip() == "ElementDataFile":
                break
    return fields, offset


def read_mha(path, header_only=False):
    """(array [i, j, k] or None, header dict with parsed spacing, origin and direction)."""
    fields, offset = mha_header(path)
    if fields["ElementDataFile"] != "LOCAL":
        raise ValueError(f"{path}: data in a separate file, not handled")
    info = {
        "dim": tuple(int(v) for v in fields["DimSize"].split()),
        "spacing": tuple(float(v) for v in fields["ElementSpacing"].split()),
        "origin": tuple(float(v) for v in fields["Offset"].split()),
        "direction": np.array([float(v) for v in fields["TransformMatrix"].split()]).reshape(3, 3),
        "orientation": fields.get("AnatomicalOrientation", ""),
        "element_type": fields["ElementType"],
        "compressed": fields.get("CompressedData", "False") == "True",
        "fields": fields,
    }
    if header_only:
        return None, info
    raw = Path(path).read_bytes()[offset:]
    if info["compressed"]:
        raw = zlib.decompress(raw)
    data = np.frombuffer(raw, dtype=MET_TYPES[info["element_type"]])
    count = int(np.prod(info["dim"]))
    if data.size != count:
        raise ValueError(f"{path}: {data.size} voxels, header says {count}")
    return data.reshape(tuple(reversed(info["dim"]))).transpose(), info


def parse_name(name):
    """('sub3', 30, 'fs', 'pred') from 'sub3_30_fs_pred_seg.nii', or None."""
    stem = name.split(".")[0]
    parts = stem.split("_")
    if len(parts) < 4 or not parts[0].startswith("sub"):
        return None
    kind = {"volume": "volume", "seg": "ground", "pred": "pred"}[parts[3]]
    return int(parts[0][3:]), int(parts[1]), parts[2], kind
