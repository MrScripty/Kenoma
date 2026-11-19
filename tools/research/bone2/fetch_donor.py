"""Fetch what bone round 2 measures from one MULTIS in vitro donor.

Usage: python3 -I fetch_donor.py <donor, e.g. 005> <data dir> <slice step>

Standard library only. The MULTIS in vitro archive (CC BY 4.0,
http://archive.simtk.org/multisgamma/, doi 10.18735/JHE9-JH38; registry ids
`multis-simtk`, `schimmoeller2020`) holds one whole-arm CT per donor,
`CMULTIS<d>-1/CT/CMULTIS<d>-1_WA_CT.nii`, about 600 MB, uncompressed NIfTI-1.
Only every <step>-th axial slice is downloaded, by HTTP range requests.

Written to <data dir> (keep it a directory of its own: everything downloaded
is untrusted data and is only parsed as numbers here):

- d<d>_header.bin   the first 352 bytes of the .nii (the NIfTI-1 header);
- d<d>_slices.i16   the slices, little-endian int16, (count, ny, nx) in order;
- d<d>_meta.json    header fields, slice indices, and the donor's
                    demographics from Configuration/CMULTIS<d>-1.xml (age,
                    sex, height, mass), parsed by pattern, not by an XML parser.

A file already present is not fetched again.
"""
import json
import os
import re
import struct
import sys
import urllib.request

BASE = "http://archive.simtk.org/multisgamma"
AGENT = "research-client"


def get(url, first=None, last=None):
    headers = {"User-Agent": AGENT}
    if first is not None:
        headers["Range"] = f"bytes={first}-{last}"
    request = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(request, timeout=600) as response:
        return response.read()


def parse_header(buf):
    """The NIfTI-1 fields needed to read slices (untrusted bytes: checked)."""
    if len(buf) < 352:
        raise ValueError("short header")
    end = "<" if struct.unpack("<i", buf[0:4])[0] == 348 else ">"
    if struct.unpack(end + "i", buf[0:4])[0] != 348:
        raise ValueError("not a NIfTI-1 header")
    dim = struct.unpack(end + "8h", buf[40:56])
    datatype, bitpix = struct.unpack(end + "2h", buf[70:74])
    pixdim = struct.unpack(end + "8f", buf[76:108])
    vox_offset = struct.unpack(end + "f", buf[108:112])[0]
    slope, inter = struct.unpack(end + "2f", buf[112:120])
    sform = struct.unpack(end + "h", buf[254:256])[0]
    srow = [list(struct.unpack(end + "4f", buf[280 + 16 * i:296 + 16 * i])) for i in range(3)]
    if dim[0] < 3 or datatype != 4 or bitpix != 16:
        raise ValueError(f"unexpected volume: dim {dim}, datatype {datatype}, bitpix {bitpix}")
    return {
        "endian": end,
        "nx": dim[1],
        "ny": dim[2],
        "nz": dim[3],
        "dx": pixdim[1],
        "dy": pixdim[2],
        "dz": pixdim[3],
        "vox_offset": int(vox_offset),
        "scl_slope": slope,
        "scl_inter": inter,
        "sform_code": sform,
        "srow": srow,
    }


def demographics(text):
    """Age, sex, height and mass from the configuration XML, by pattern."""
    def field(pattern):
        found = re.search(pattern, text)
        return found.group(1) if found else None

    return {
        "subject": field(r"<Subject_ID type='String'>([A-Za-z0-9-]{1,32})</Subject_ID>"),
        "side": (field(r"<Side type='Enum U32' sel='([A-Za-z ]{1,16})'") or "").strip(),
        "age_years": float(field(r"<Age type='DBL'>([0-9.]{1,6})</Age>") or "nan"),
        "sex": field(r"<Gender type='Enum U32' sel='([A-Za-z]{1,16})'"),
        "height_cm": float(
            field(r"<Height mems='2'>\s*<Magnitude type='DBL'>([0-9.]{1,7})</Magnitude>") or "nan"
        ),
        "mass_kg": float(
            field(r"<Mass mems='2'>\s*<Magnitude type='DBL'>([0-9.]{1,7})</Magnitude>") or "nan"
        ),
    }


def main():
    donor, out, step = sys.argv[1], sys.argv[2], int(sys.argv[3])
    if not re.fullmatch(r"[0-9]{3}", donor):
        raise SystemExit("donor must be three digits")
    os.makedirs(out, exist_ok=True)
    subject = f"CMULTIS{donor}-1"
    url = f"{BASE}/{subject}/CT/{subject}_WA_CT.nii"
    meta_path = os.path.join(out, f"d{donor}_meta.json")
    slices_path = os.path.join(out, f"d{donor}_slices.i16")
    header_path = os.path.join(out, f"d{donor}_header.bin")
    if not os.path.exists(header_path):
        with open(header_path, "wb") as f:
            f.write(get(url, 0, 351))
    with open(header_path, "rb") as f:
        header = parse_header(f.read())
    config = get(f"{BASE}/{subject}/Configuration/{subject}.xml").decode("utf-8", "replace")
    people = demographics(config)
    zs = list(range(0, header["nz"], step))
    slice_bytes = header["nx"] * header["ny"] * 2
    if header["endian"] != "<":
        raise SystemExit("big-endian volumes are not handled")
    if not os.path.exists(slices_path):
        partial = slices_path + ".part"
        with open(partial, "wb") as f:
            for z in zs:
                first = header["vox_offset"] + z * slice_bytes
                data = get(url, first, first + slice_bytes - 1)
                if len(data) != slice_bytes:
                    raise SystemExit(f"slice {z}: {len(data)} bytes, wanted {slice_bytes}")
                f.write(data)
        os.replace(partial, slices_path)
    with open(meta_path, "w") as f:
        json.dump({"donor": donor, "url": url, "step": step, "z": zs, "header": header,
                   "demographics": people}, f, indent=1)
    print(donor, people, header["nx"], header["ny"], header["nz"],
          header["dx"], header["dy"], header["dz"], len(zs), "slices")


if __name__ == "__main__":
    main()
