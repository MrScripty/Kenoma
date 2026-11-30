"""R48a: plan and fetch the MULTIS ultrasound cine pilot (owner-approved, about 200 MB, 2026-11-30).

Usage (standard library only; downloads are untrusted data, nothing in them is run):
    python3 -I tools/research/r48a/fetch_pilot.py plan  <selection.tsv> <plan.tsv>
    python3 -I tools/research/r48a/fetch_pilot.py fetch <plan.tsv> <empty dest dir> <manifest.tsv>

`selection.tsv` names one trial per row (subject, trial). For each, the plan lists:
  - the trial's ultrasound cine, Ultrasound/<run>_*.IMA (the run number is the trial's prefix);
  - the trial's manual thickness XML (TissueThickness/UltrasoundManual/<trial>_manThick*.xml),
    which MULTIS's own readers wrote (skin, fat, muscle);
  - the trial's State.cfg (names the probe).
`fetch` reads only the first PER_FILE bytes of each cine (an HTTP range request): the header and
the first 150-odd of its about 300 JPEG frames, which hold the unloaded frames and the whole
loading ramp of an indentation trial (MULTIS analysed frames 30-80 of them). Small files are read
whole. It checks each response's length before reading, and stops before the running total
would pass CAP. It writes the exact size and
sha256 of every file. Source: `multis-simtk` (archive.simtk.org/multis, CC BY 4.0).
"""
import hashlib
import os
import re
import sys
import time
import urllib.request

BASE = "http://archive.simtk.org/multis/"
CAP = 200_000_000  # bytes: the owner's pilot limit
PER_FILE = 15_000_000  # bytes read from the start of each cine
ROW = re.compile(r'<a href="([^"?][^"]*)">[^<]*</a>.*?(\d{4}-\d\d-\d\d [\d:]+|\d{2}-[A-Za-z]{3}-\d{4} [\d:]+)\s*(?:</td><td[^>]*>)?\s*([\d.]+[KMG]?|-)', re.S)


def get(url):
    err = None
    for _ in range(3):
        try:
            with urllib.request.urlopen(url, timeout=90) as r:
                return r.read().decode("utf-8", "replace")
        except Exception as e:  # noqa: BLE001 - retry, then report
            err = e
            time.sleep(3)
    sys.exit(f"FAIL {url} {err}")


def listing(url):
    out = []
    for line in get(url).splitlines():
        m = ROW.search(line)
        if m:
            href, _d, size = m.groups()
            if href.startswith("http") or href.startswith("/"):
                continue
            out.append((href, size))
    return out


def to_bytes(s):
    if s in ("-", ""):
        return 0
    mult = {"K": 1024, "M": 1024 ** 2, "G": 1024 ** 3}.get(s[-1], 1)
    return float(s[:-1] if s[-1] in "KMG" else s) * mult


def plan(selection, path):
    rows = [l.rstrip("\n").split("\t") for l in open(selection)]
    head, rows = rows[0], rows[1:]
    i_sub, i_trial = head.index("subject"), head.index("trial")
    out = []
    for r in rows:
        sid, trial = r[i_sub], r[i_trial]
        if not re.fullmatch(r"MULTIS\d{3}-\d", sid) or not re.fullmatch(r"\d{3}_" + re.escape(sid) + r"_[A-Z]{2}_[A-Z]{2}_[AI]-\d", trial):
            sys.exit(f"bad selection row {r}")
        run = trial[:3]
        b = f"{BASE}{sid}/"
        ima = [(n, s) for n, s in listing(b + "Ultrasound/") if n.startswith(run + "_") and n.endswith(".IMA")]
        if len(ima) != 1:
            sys.exit(f"{trial}: {len(ima)} cine files for run {run}")
        out.append((b + "Ultrasound/" + ima[0][0], ima[0][1], trial))
        for n, s in listing(b + "TissueThickness/UltrasoundManual/"):
            if n.startswith(trial + "_manThick") and n.endswith(".xml"):
                out.append((b + "TissueThickness/UltrasoundManual/" + n, s, trial))
        for n, s in listing(b + "Configuration/"):
            if n == trial + "_State.cfg":
                out.append((b + "Configuration/" + n, s, trial))
        print(sid, trial, ima[0][1], flush=True)
    with open(path, "w") as f:
        f.write("listed_size\turl\ttrial\n")
        for u, s, t in out:
            f.write(f"{s}\t{u}\t{t}\n")
    total = sum(to_bytes(s) for _u, s, _t in out)
    print(len(out), "files; listed total", round(total / 1e6, 2), "MB (cap", CAP / 1e6, "MB)")


def fetch(plan_path, dest, manifest):
    rows = [l.rstrip("\n").split("\t") for l in open(plan_path)][1:]
    planned = sum(min(to_bytes(s), PER_FILE) for s, _u, _t in rows)
    if planned > CAP:
        sys.exit(f"planned total {planned / 1e6:.1f} MB is over the cap: stopping")
    if os.path.exists(dest) and os.listdir(dest):
        sys.exit("destination is not empty: use a new empty directory")
    os.makedirs(dest, exist_ok=True)
    total = 0
    with open(manifest, "w") as m:
        m.write("url\tbytes\tsha256_of_bytes_read\tlocal_path\n")
        for _s, u, _t in rows:
            rel = u[len(BASE):]
            if not u.startswith(BASE) or ".." in rel.split("/"):
                sys.exit(f"refusing {u}")
            req = urllib.request.Request(u)
            if u.endswith(".IMA"):
                req.add_header("Range", f"bytes=0-{PER_FILE - 1}")
            with urllib.request.urlopen(req, timeout=120) as r:
                n = int(r.headers.get("Content-Length", "0"))
                if u.endswith(".IMA") and (r.status != 206 or n > PER_FILE):
                    sys.exit(f"{u}: range request not honoured (status {r.status}, {n} bytes)")
                if n <= 0 or total + n > CAP:
                    sys.exit(f"stop before {u}: {n} bytes would bring the total to {(total + n) / 1e6:.1f} MB")
                h = hashlib.sha256()
                p = os.path.join(dest, rel)
                os.makedirs(os.path.dirname(p), exist_ok=True)
                got = 0
                with open(p, "wb") as f:
                    while True:
                        b = r.read(1 << 20)
                        if not b:
                            break
                        got += len(b)
                        if got > n:
                            sys.exit(f"{u}: more bytes than its Content-Length")
                        h.update(b)
                        f.write(b)
            total += got
            m.write(f"{u}\t{got}\t{h.hexdigest()}\t{rel}\n")
            m.flush()
            print(f"{got / 1e6:8.2f} MB  total {total / 1e6:8.2f} MB  {rel}", flush=True)
    print("fetched", round(total / 1e6, 2), "MB; manifest", manifest)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    if sys.argv[1] == "plan":
        plan(sys.argv[2], sys.argv[3])
    elif sys.argv[1] == "fetch":
        fetch(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        sys.exit(__doc__)
