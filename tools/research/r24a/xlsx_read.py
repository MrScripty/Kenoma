"""A minimal XLSX reader (standard library): sheet names and cell values as rows of strings.

Used on `hong2021`'s S1 workbook (CC BY 4.0), an untrusted download: it is opened only as a zip of XML text and parsed
with the standard library's ElementTree; nothing in it is executed.
"""
import re
import zipfile
import xml.etree.ElementTree as ET

NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
      "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships"}


def _col(ref):
    letters = re.match(r"[A-Z]+", ref).group(0)
    n = 0
    for ch in letters:
        n = n * 26 + ord(ch) - 64
    return n - 1


def sheets(path):
    """{sheet name: [[cell text, ...], ...]} in workbook order."""
    z = zipfile.ZipFile(path)
    shared = []
    if "xl/sharedStrings.xml" in z.namelist():
        root = ET.fromstring(z.read("xl/sharedStrings.xml"))
        for si in root.findall("m:si", NS):
            shared.append("".join(t.text or "" for t in si.iter("{%s}t" % NS["m"])))
    wb = ET.fromstring(z.read("xl/workbook.xml"))
    rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
    target = {r.get("Id"): r.get("Target") for r in rels}
    out = {}
    for sh in wb.find("m:sheets", NS):
        rid = sh.get("{%s}id" % NS["r"])
        name = sh.get("name")
        t = target[rid].lstrip("/")
        t = t if t.startswith("xl/") else "xl/" + t
        root = ET.fromstring(z.read(t))
        rows = []
        for row in root.iter("{%s}row" % NS["m"]):
            cells = {}
            for c in row.findall("m:c", NS):
                v = c.find("m:v", NS)
                if v is None:
                    isv = c.find("m:is", NS)
                    txt = "".join(x.text or "" for x in isv.iter("{%s}t" % NS["m"])) if isv is not None else ""
                elif c.get("t") == "s":
                    txt = shared[int(v.text)]
                else:
                    txt = v.text or ""
                cells[_col(c.get("r"))] = txt
            if cells:
                rows.append([cells.get(i, "") for i in range(max(cells) + 1)])
        out[name] = rows
    return out
