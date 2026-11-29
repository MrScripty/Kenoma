"""Print the NIfTI-1 header fields needed to read slabs by HTTP range.

Usage: python3 -I nifti_header.py <header.bin>
The input is the first 352 bytes of a .nii file (treated as untrusted data).
"""
import struct
import sys


def parse(buf):
    end = "<" if struct.unpack("<i", buf[0:4])[0] == 348 else ">"
    dim = struct.unpack(end + "8h", buf[40:56])
    datatype, bitpix = struct.unpack(end + "2h", buf[70:74])
    pixdim = struct.unpack(end + "8f", buf[76:108])
    vox_offset = struct.unpack(end + "f", buf[108:112])[0]
    scl = struct.unpack(end + "2f", buf[112:120])
    qform, sform = struct.unpack(end + "2h", buf[252:256])
    quat = struct.unpack(end + "6f", buf[256:280])
    srow = [struct.unpack(end + "4f", buf[280 + 16 * i:296 + 16 * i]) for i in range(3)]
    return dict(endian=end, dim=dim, datatype=datatype, bitpix=bitpix, pixdim=pixdim,
                vox_offset=vox_offset, scl_slope=scl[0], scl_inter=scl[1],
                qform_code=qform, sform_code=sform, quatern=quat, srow=srow,
                magic=buf[344:348])


if __name__ == "__main__":
    with open(sys.argv[1], "rb") as f:
        h = parse(f.read(352))
    for k, v in h.items():
        print(k, v)
