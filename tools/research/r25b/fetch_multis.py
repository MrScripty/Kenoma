"""R25b: plan, size and fetch the MULTIS indentation files (no images, no raw force streams).

Usage (standard library only; downloads are untrusted data, nothing in them is run):
    python3 -I tools/research/r25b/fetch_multis.py plan-invivo  <plan.tsv>
    python3 -I tools/research/r25b/fetch_multis.py plan-invitro <plan.tsv>
    python3 -I tools/research/r25b/fetch_multis.py size  <plan.tsv>            # listed total, MB
    python3 -I tools/research/r25b/fetch_multis.py fetch <plan.tsv> <dest dir> <manifest.tsv>

In vivo (archive.simtk.org/multis, `neumann2018`, CC BY 4.0), per subject:
  - Configuration/<id>.xml (age, sex, height, mass, activity, limb lengths and circumferences);
  - the indentation trials' (`_I-`) manual thickness XMLs from TissueThickness/UltrasoundManual
    (skin, fat and muscle thickness with the synchronised probe force and moment at every analysed
    ultrasound frame of the loading ramp), and each such trial's State.cfg (names the probe used);
  - the subject readme (file matching notes).
In vitro (archive.simtk.org/multisgamma, `schimmoeller2020`, CC BY 4.0), per donor:
  - Configuration/<id>.xml and .cfg; every TissueThickness XML (ultrasound, CT and MR manual
    thickness at the probe, all 24 sites per limb, and the indentation trials); the indentation
    trials' State.cfg; Registration/*/USPositions (probe positions in the image frame).
Not fetched: ultrasound images (.IMA), PNG overviews, raw .tdms force streams (about 2 MB a trial;
the XMLs carry the synchronised force), CT and MRI volumes (round R24b).

The plan lists the archive's listed sizes; `fetch` writes the exact size and sha256 of each file.
"""
import hashlib
import os
import re
import sys
import time
import urllib.request

INVIVO = "http://archive.simtk.org/multis/"
INVITRO = "http://archive.simtk.org/multisgamma/"
ROW = re.compile(r'<a href="([^"?][^"]*)">[^<]*</a>.*?(\d{2}-[A-Za-z]{3}-\d{4} [\d:]+|\d{4}-\d\d-\d\d [\d:]+)\s*(?:</td><td[^>]*>)?\s*([\d.]+[KMG]?|-)', re.S)


def get(url, binary=False):
    err = None
    for _ in range(4):
        try:
            with urllib.request.urlopen(url, timeout=90) as r:
                b = r.read()
                return b if binary else b.decode("utf-8", "replace")
        except Exception as e:  # noqa: BLE001 - retry, then report
            err = e
            time.sleep(3)
    print("FAIL", url, err, file=sys.stderr, flush=True)
    return None


def listing(url):
    """(name, listed size) of each entry of an Apache index; directories end with '/'."""
    html = get(url) or ""
    out = []
    for line in html.splitlines():
        m = ROW.search(line)
        if not m:
            continue
        href, _date, size = m.groups()
        if href.startswith("/") or href.startswith("http"):
            if not href.startswith(url):
                continue
            href = href[len(url):]
        out.append((href, size))
    return out


def subjects(base, pattern):
    html = get(base) or ""
    return sorted(set(re.findall(pattern, html)))


def plan_invivo(path):
    rows = [(INVIVO + n, s) for n, s in listing(INVIVO) if not n.endswith("/")]
    for sid in subjects(INVIVO, r'href="(?:http://archive\.simtk\.org/multis/)?(MULTIS\d+-\d)/"'):
        b = f"{INVIVO}{sid}/"
        for n, s in listing(b):
            if n.endswith("readme.txt") or n.endswith(".txt"):
                rows.append((b + n, s))
        for n, s in listing(b + "Configuration/"):
            if n == f"{sid}.xml" or ("_I-" in n and n.endswith("_State.cfg")):
                rows.append((b + "Configuration/" + n, s))
        for n, s in listing(b + "TissueThickness/UltrasoundManual/"):
            if n.endswith(".xml") and ("_I-" in n or "inclusion" in n):
                rows.append((b + "TissueThickness/UltrasoundManual/" + n, s))
        print(sid, len(rows), flush=True)
    write_plan(path, rows)


def plan_invitro(path):
    rows = [(INVITRO + n, s) for n, s in listing(INVITRO) if not n.endswith("/")]
    for sid in subjects(INVITRO, r'href="(?:http://archive\.simtk\.org/multisgamma/)?(CMULTIS\d+-\d)/"'):
        b = f"{INVITRO}{sid}/"
        for n, s in listing(b):
            if not n.endswith("/"):
                rows.append((b + n, s))
        for n, s in listing(b + "Configuration/"):
            if n.startswith(sid) or ("_I-" in n and n.endswith("_State.cfg")):
                rows.append((b + "Configuration/" + n, s))
        for sub in ("UltrasoundManual/", "CTManual_zProbe/", "MRManual_zProbe/"):
            for n, s in listing(b + "TissueThickness/" + sub):
                if n.endswith(".xml"):
                    rows.append((b + "TissueThickness/" + sub + n, s))
        for r, _ in listing(b + "Registration/"):
            if r.endswith("/"):
                for n, s in listing(b + "Registration/" + r + "USPositions/"):
                    if not n.endswith("/"):
                        rows.append((b + "Registration/" + r + "USPositions/" + n, s))
        print(sid, len(rows), flush=True)
    write_plan(path, rows)


def write_plan(path, rows):
    with open(path, "w") as f:
        f.write("listed_size\turl\n")
        for u, s in rows:
            f.write(f"{s}\t{u}\n")
    print(len(rows), "files; listed total", round(listed_total(path) / 1e6, 2), "MB")


def to_bytes(s):
    if s in ("-", ""):
        return 0
    mult = {"K": 1024, "M": 1024 ** 2, "G": 1024 ** 3}.get(s[-1], 1)
    return float(s[:-1] if s[-1] in "KMG" else s) * mult


def listed_total(path):
    rows = [l.rstrip("\n").split("\t") for l in open(path)][1:]
    return sum(to_bytes(s) for s, _ in rows)


def fetch(plan, dest, manifest):
    rows = [l.rstrip("\n").split("\t") for l in open(plan)][1:]
    if listed_total(plan) > 200e6:
        sys.exit(f"listed total {listed_total(plan) / 1e6:.1f} MB is over 200 MB: stopping")
    done = {}
    if os.path.exists(manifest):
        for l in list(open(manifest))[1:]:
            u, n, h, p = l.rstrip("\n").split("\t")
            done[u] = (n, h, p)
    with open(manifest, "w") as m:
        m.write("url\tbytes\tsha256\tlocal_path\n")
        for _s, u in rows:
            base = INVIVO if u.startswith(INVIVO) else INVITRO
            rel = u[len(base):]
            if ".." in rel.split("/"):
                continue
            p = os.path.join(dest, rel)
            if u in done and os.path.exists(p):
                n, h, _ = done[u]
            else:
                b = get(u, binary=True)
                if b is None:
                    continue
                os.makedirs(os.path.dirname(p), exist_ok=True)
                with open(p, "wb") as f:
                    f.write(b)
                n, h = len(b), hashlib.sha256(b).hexdigest()
                time.sleep(0.02)
            m.write(f"{u}\t{n}\t{h}\t{rel}\n")
            m.flush()
    print("fetched; manifest", manifest)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "plan-invivo":
        plan_invivo(sys.argv[2])
    elif cmd == "plan-invitro":
        plan_invitro(sys.argv[2])
    elif cmd == "size":
        print(round(listed_total(sys.argv[2]) / 1e6, 2), "MB")
    elif cmd == "fetch":
        fetch(sys.argv[2], sys.argv[3], sys.argv[4])
    else:
        sys.exit(__doc__)
