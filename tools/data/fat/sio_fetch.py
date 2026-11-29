"""Read the SIO zip's central directory over HTTP ranges and extract only the label TIFFs.

usage: sio_fetch.py list|get OUTDIR
"""
import io, sys, zipfile, urllib.request, pathlib

URL = "https://zenodo.org/records/15882019/files/VOXEL-MAN_segmented-internal-organs.zip?download=1"


class HttpFile(io.RawIOBase):
    def __init__(self, url):
        self.url = url
        req = urllib.request.Request(url, method="HEAD")
        with urllib.request.urlopen(req, timeout=60) as r:
            self.size = int(r.headers["Content-Length"])
            self.url = r.url
        self.pos = 0

    def seekable(self):
        return True

    def readable(self):
        return True

    def seek(self, off, whence=0):
        if whence == 0:
            self.pos = off
        elif whence == 1:
            self.pos += off
        else:
            self.pos = self.size + off
        return self.pos

    def tell(self):
        return self.pos

    def read(self, n=-1):
        if n is None or n < 0:
            n = self.size - self.pos
        if n == 0 or self.pos >= self.size:
            return b""
        end = min(self.size, self.pos + n) - 1
        req = urllib.request.Request(self.url, headers={"Range": f"bytes={self.pos}-{end}"})
        with urllib.request.urlopen(req, timeout=120) as r:
            data = r.read()
        self.pos += len(data)
        return data

    def readinto(self, b):
        data = self.read(len(b))
        b[: len(data)] = data
        return len(data)


f = io.BufferedReader(HttpFile(URL), buffer_size=1 << 20)
z = zipfile.ZipFile(f)
names = z.namelist()
if sys.argv[1] == "list":
    print(len(names))
    for i in z.infolist()[:20]:
        print(i.filename, i.compress_size, i.file_size, i.compress_type)
    labs = [i for i in z.infolist() if "label" in i.filename.lower()]
    print("labels:", len(labs), sum(i.compress_size for i in labs))
else:
    out = pathlib.Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    for i in z.infolist():
        if "label" in i.filename.lower() and i.filename.lower().endswith((".tif", ".tiff")):
            p = out / pathlib.Path(i.filename).name
            if not p.exists():
                p.write_bytes(z.read(i))
    print("done")
