"""R28a: print an .xlsx workbook's cells as text rows (standard library; untrusted input).

The workbook is read as a zip of XML text; nothing in it is executed.
Run: python3 -I tools/research/r28a/xlsx_text.py <file.xlsx>
"""
import re
import sys
import zipfile


def rows(path):
    z = zipfile.ZipFile(path)
    shared = []
    if "xl/sharedStrings.xml" in z.namelist():
        x = z.read("xl/sharedStrings.xml").decode("utf-8")
        for si in re.findall(r"<si>(.*?)</si>", x, re.S):
            shared.append("".join(re.findall(r"<t[^>]*>(.*?)</t>", si, re.S)))
    for sheet in sorted(n for n in z.namelist() if n.startswith("xl/worksheets/sheet")):
        x = z.read(sheet).decode("utf-8")
        for row in re.findall(r"<row[^>]*>(.*?)</row>", x, re.S):
            out = []
            for attrs, body in re.findall(r"<c ([^>]*?)(?:/>|>(.*?)</c>)", row, re.S):
                v = re.search(r"<v>(.*?)</v>", body or "")
                t = re.search(r't="(\w+)"', attrs)
                val = v.group(1) if v else ""
                if t and t.group(1) == "s" and val:
                    val = shared[int(val)]
                elif t and t.group(1) == "inlineStr":
                    val = "".join(re.findall(r"<t[^>]*>(.*?)</t>", body))
                out.append(val)
            yield sheet, out


if __name__ == "__main__":
    for sheet, r in rows(sys.argv[1]):
        print(" | ".join(r))
