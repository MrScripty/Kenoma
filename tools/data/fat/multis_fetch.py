"""Fetch MULTIS in vivo subject config XMLs and arm (UA/LA) manual thickness XMLs."""
import re, sys, time, pathlib, urllib.request
BASE = "http://archive.simtk.org/multis/"
out = pathlib.Path(sys.argv[1])


def get(url):
    err = None
    for i in range(3):
        try:
            with urllib.request.urlopen(url, timeout=60) as r:
                return r.read()
        except Exception as e:
            err = e
            time.sleep(2)
    print("FAIL", url, err, flush=True)
    return None


idx = get(BASE).decode()
subs = sorted(set(re.findall(r'href="http://archive.simtk.org/multis/(MULTIS\d+-\d)/"', idx)))
print(len(subs), "subjects", flush=True)
for s in subs:
    d = out / s
    d.mkdir(parents=True, exist_ok=True)
    if not (d / f"{s}.xml").exists():
        b = get(f"{BASE}{s}/Configuration/{s}.xml")
        if b:
            (d / f"{s}.xml").write_bytes(b)
    lst = get(f"{BASE}{s}/TissueThickness/UltrasoundManual/")
    if not lst:
        continue
    names = sorted(set(re.findall(r'href="([^"?/][^"]*\.xml)"', lst.decode())))
    (d / "listing.txt").write_text("\n".join(names))
    for n in names:
        if not re.search(r'_(UA|LA)_', n):
            continue
        p = d / n
        if p.exists():
            continue
        b = get(f"{BASE}{s}/TissueThickness/UltrasoundManual/{n}")
        if b:
            p.write_bytes(b)
        time.sleep(0.05)
    print(s, len(names), flush=True)
print("done")
