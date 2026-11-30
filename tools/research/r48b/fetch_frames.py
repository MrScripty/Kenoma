"""R48b: choose and fetch the rest and peak frames of the MULTIS in vivo arm indentation cines.

Owner approval (2026-11-30): the rest and peak frames of the whole in vivo cohort's central arm
indentation trials, about 0.12 GB, fetched by HTTP byte ranges from each cine's DICOM basic offset
table; hard cap about 0.15 GB counting everything; no loading ramps, no whole videos.

Usage (standard library only; downloads are untrusted data, nothing in them is run):
    python3 -I tools/research/r48b/fetch_frames.py select <r25b_indent_trials.csv> <r25b_subjects.csv> \
        <r25b in vivo dir> <selection.tsv>
    python3 -I tools/research/r48b/fetch_frames.py fetch <selection.tsv> <dest dir> <manifest.tsv>

`select` (offline) takes R25b's in vivo trials at the four central arm sites (UA_A, UA_P, LA_A,
LA_P; the trial the archive's TA_inclusion.xml names, as R25b chose it), opens that trial's manual
thickness XML (already local from R25b's fetch; parsed by pattern) and names three frames, as R48a:
  rest1 = MULTIS's first analysed frame, rest2 = its third (both at the least load),
  peak  = the frame of the largest |F - F0| (F0 at rest1; R25b's force processing).

`fetch` (network) works in three steps and keeps one manifest of every byte read:
  1. each subject's Ultrasound/ directory listing (to find the trial's cine, as R48a's plan did);
  2. the first 8 KiB of each cine (an HTTP range): the DICOM header and the basic offset table
     (more is read if the table runs past 8 KiB);
  3. each named frame, by the byte range the offset table gives (one JPEG fragment, with its
     8-byte item tag, which is checked and stripped). The frame is written as <k>.jpg.
Before step 3 the planned total is computed exactly and the run stops if it would pass CAP.
The run is resumable: entries already in the manifest are skipped and still counted.
Source: `multis-simtk` (archive.simtk.org/multis, CC BY 4.0).
"""
import csv
import hashlib
import http.client
import importlib.util
import math
import os
import re
import struct
import sys
import time

HOST = "archive.simtk.org"
BASE = "/multis/"
CAP = 150_000_000  # bytes, everything this lane downloads (the owner's hard cap)
HEAD_BYTES = 8192
SITES = {"UA_A": "UA_AC", "UA_P": "UA_PC", "LA_A": "LA_AC", "LA_P": "LA_PC"}
HERE = os.path.dirname(os.path.abspath(__file__))


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def xml_frames(path):
    """[(frame, time_ms, (Fx, Fy, Fz), skin, fat, muscle)] sorted by frame; parsed by pattern."""
    txt = open(path, "rb").read().decode("latin-1")
    out = []
    for m in re.finditer(r'<Frame value="(\d+)">(.*?)</Frame>', txt, re.S):
        body = m.group(2)

        def g(tag):
            v = re.search(rf"<{tag}\b[^>]*>\s*([-0-9.eEnaN]+)\s*</{tag}>", body)
            return float(v.group(1)) if v else float("nan")
        tm = re.search(r'<Time\b[^>]*value="([^"]+)"', body)
        row = (int(m.group(1)), float(tm.group(1)) if tm else float("nan"),
               (g("Fx"), g("Fy"), g("Fz")), g("Skin"), g("Fat"), g("Muscle"))
        if any(math.isnan(x) for x in (row[1], *row[2], row[3], row[4], row[5])):
            continue
        out.append(row)
    out.sort()
    return out


def select(trials_csv, subjects_csv, invivo, out_tsv):
    it = _load("indent_table", os.path.join(HERE, "..", "r25b", "indent_table.py"))
    subj = {r["subject"]: r for r in csv.DictReader(open(subjects_csv)) if r["cohort"] == "in vivo"}
    rows = []
    for r in csv.DictReader(open(trials_csv)):
        if r["cohort"] != "in vivo" or r["site"] not in SITES:
            continue
        sid, stem = r["subject"], r["trial"]
        um = os.path.join(invivo, sid, "TissueThickness", "UltrasoundManual")
        inc = it.inclusion(os.path.join(um, sid + "_TA_inclusion.xml"))
        seg, side = r["site"].split("_")
        cands = sorted(f for f in os.listdir(um) if f.startswith(stem + "_manThick") and f.endswith(".xml"))
        chosen = inc.get((seg, side))
        if chosen not in cands:
            chosen = cands[-1]
        X = xml_frames(os.path.join(um, chosen))
        if len(X) < 3:
            print("skip (fewer than 3 frames)", stem)
            continue
        F0 = X[0][2]
        mag = [math.dist(x[2], F0) for x in X]
        ipk = max(range(len(X)), key=lambda i: mag[i])
        s = subj[sid]
        rows.append({
            "subject": sid, "sex": s["sex"], "age": s["age"], "bmi": s["bmi"], "activity": s["activity"],
            "site": SITES[r["site"]], "trial": stem, "probe": r["probe"],
            "xml": os.path.join(sid, "TissueThickness", "UltrasoundManual", chosen),
            "rest1": X[0][0], "rest2": X[2][0], "peak": X[ipk][0], "F_peak_N": round(mag[ipk], 3),
        })
    with open(out_tsv, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]), delimiter="\t")
        w.writeheader()
        w.writerows(rows)
    print(len(rows), "trials;", len({r["subject"] for r in rows}), "subjects")


class Getter:
    """One kept-alive HTTP connection; counts every body byte against the cap."""

    def __init__(self, total):
        self.total = total
        self.err_bytes = 0
        self.conn = None

    def get(self, path, rng=None):
        err = None
        for attempt in range(5):
            try:
                if self.conn is None:
                    self.conn = http.client.HTTPConnection(HOST, timeout=120)
                hdr = {"Range": f"bytes={rng[0]}-{rng[1]}"} if rng else {}
                self.conn.request("GET", path, headers=hdr)
                r = self.conn.getresponse()
                n = int(r.headers.get("Content-Length", "-1"))
                if r.status not in (200, 206):
                    # a refusal (the archive answered 403 once, transiently): count its body, back off, retry
                    self.err_bytes += len(r.read())
                    raise OSError(f"status {r.status}")
                if rng and (r.status != 206 or n != rng[1] - rng[0] + 1):
                    sys.exit(f"{path}: range not honoured (status {r.status}, {n} bytes)")
                if n < 0 or self.total + n > CAP:
                    sys.exit(f"stop before {path}: {n} bytes would bring the total to {(self.total + n) / 1e6:.2f} MB")
                body = r.read()
                if len(body) != n:
                    raise OSError(f"short read {len(body)} of {n}")
                self.total += n
                return body, r.headers.get("Content-Range", "")
            except (OSError, http.client.HTTPException) as e:
                err = e
                if self.conn is not None:
                    self.conn.close()
                self.conn = None
                time.sleep(5 * 3 ** attempt)
        sys.exit(f"FAIL {path} {err}")


def bot_of(head):
    """(base, offsets, n_frames_listed) from a cine's first bytes; None if the table is cut off."""
    if head[128:132] != b"DICM":
        raise ValueError("not a DICOM part-10 file")
    dl = _load("dicom_lite", os.path.join(HERE, "..", "r48a", "dicom_lite.py"))
    out = {}
    dl._walk(head, 132, len(head), out, 0)
    if "pixel_offset" not in out:
        return None
    po = out["pixel_offset"]
    if po + 8 > len(head):
        return None
    g, e, ln = struct.unpack_from("<HHI", head, po)
    if (g, e) != (0xFFFE, 0xE000) or ln % 4:
        raise ValueError("no basic offset table item")
    if po + 8 + ln > len(head):
        return None
    bot = list(struct.unpack_from(f"<{ln // 4}I", head, po + 8))
    nfr = int(dl.scalar(out["frames"][0])) if "frames" in out else len(bot)
    return po + 8 + ln, bot, nfr


def fetch(sel_tsv, dest, manifest):
    sel = list(csv.DictReader(open(sel_tsv), delimiter="\t"))
    done = {}
    if os.path.exists(manifest):
        for r in csv.DictReader(open(manifest), delimiter="\t"):
            done[r["key"]] = r
    elif os.path.exists(dest) and os.listdir(dest):
        sys.exit("destination is not empty: use a new empty directory")
    os.makedirs(dest, exist_ok=True)
    G = Getter(sum(int(r["bytes"]) for r in done.values()))
    newfile = not os.path.exists(manifest)
    mf = open(manifest, "a", newline="")
    if newfile:
        mf.write("key\tkind\turl\trange\tbytes\tsha256_of_bytes_read\tlocal_path\n")

    def record(key, kind, path, rng, body, local):
        mf.write(f"{key}\t{kind}\thttp://{HOST}{path}\t{rng}\t{len(body)}\t{hashlib.sha256(body).hexdigest()}\t{local}\n")
        mf.flush()

    def safe(rel):
        if rel.startswith("/") or ".." in rel.split("/"):
            sys.exit(f"refusing path {rel}")
        p = os.path.join(dest, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        return p

    # 1. listings
    cine = {}
    for sid in sorted({r["subject"] for r in sel}):
        if not re.fullmatch(r"MULTIS\d{3}-\d", sid):
            sys.exit(f"bad subject id {sid}")
        key, rel = f"list:{sid}", f"listings/{sid}_Ultrasound.html"
        path = f"{BASE}{sid}/Ultrasound/"
        if key not in done:
            body, _ = G.get(path)
            open(safe(rel), "wb").write(body)
            record(key, "listing", path, "", body, rel)
        html = open(os.path.join(dest, rel), "rb").read().decode("utf-8", "replace")
        cine[sid] = sorted(set(re.findall(r'href="(\d{3}_MULTIS[0-9A-Za-z._]+\.IMA)"', html)))
        print(f"listing {sid}: {len(cine[sid])} cines; total {G.total / 1e6:.2f} MB", flush=True)

    # 2. headers and offset tables
    plan = []
    for r in sel:
        sid, stem = r["subject"], r["trial"]
        if not re.fullmatch(r"\d{3}_" + re.escape(sid) + r"_[A-Z]{2}_[A-Z]{2}_I-\d", stem):
            sys.exit(f"bad trial {stem}")
        ima = [n for n in cine[sid] if n.startswith(stem[:3] + "_")]
        if len(ima) != 1:
            print(f"SKIP {stem}: {len(ima)} cines for run {stem[:3]}", flush=True)
            continue
        path = f"{BASE}{sid}/Ultrasound/{ima[0]}"
        rel = f"{sid}/{stem}/header.bin"
        key = f"head:{stem}"
        if key not in done:
            body, cr = G.get(path, (0, HEAD_BYTES - 1))
            if bot_of(body) is None:
                more, cr = G.get(path, (HEAD_BYTES, 4 * HEAD_BYTES - 1))
                body += more
            open(safe(rel), "wb").write(body)
            size = cr.rsplit("/", 1)[-1]
            record(key, "header", path, f"0-{len(body) - 1}/{size}", body, rel)
            done[key] = {"range": f"0-{len(body) - 1}/{size}"}
        head = open(os.path.join(dest, rel), "rb").read()
        res = bot_of(head)
        if res is None:
            sys.exit(f"{stem}: offset table past the bytes read")
        base, bot, nfr = res
        fsize = int(done[key]["range"].rsplit("/", 1)[-1])
        for role in ("rest1", "rest2", "peak"):
            k = int(r[role])
            if k + 1 >= len(bot) or len(bot) != nfr:
                print(f"SKIP {stem} {role}: frame {k} is the last or past the table ({len(bot)}, {nfr} listed)", flush=True)
                continue
            start, end = base + bot[k], base + bot[k + 1] - 1
            if not 0 < end - start < 1_000_000 or end >= fsize:
                sys.exit(f"{stem} frame {k}: implausible range {start}-{end} of {fsize}")
            plan.append((stem, sid, role, k, path, start, end))
    print(f"headers done: total {G.total / 1e6:.2f} MB", flush=True)

    # 3. frames (each distinct frame once)
    uniq = {}
    for p in plan:
        uniq.setdefault((p[0], p[3]), p)
    todo = [p for (stem, k), p in uniq.items() if f"frame:{stem}:{k}" not in done]
    need = sum(p[6] - p[5] + 1 for p in todo)
    print(f"{len(uniq)} frames, {len(todo)} to fetch, {need / 1e6:.2f} MB; total would be {(G.total + need) / 1e6:.2f} MB (cap {CAP / 1e6:.0f})", flush=True)
    if G.total + need > CAP:
        sys.exit("planned total is over the cap: stopping")
    for i, (stem, sid, role, k, path, start, end) in enumerate(todo):
        body, _ = G.get(path, (start, end))
        g, e, ln = struct.unpack_from("<HHI", body, 0)
        if (g, e) != (0xFFFE, 0xE000) or ln > len(body) - 8 or body[8:10] != b"\xff\xd8":
            sys.exit(f"{stem} frame {k}: not a JPEG fragment item")
        rel = f"{sid}/{stem}/{k:03d}.jpg"
        open(safe(rel), "wb").write(body[8:8 + ln])
        record(f"frame:{stem}:{k}", "frame", path, f"{start}-{end}", body, rel)
        time.sleep(0.05)
        if i % 50 == 0:
            print(f"{i + 1}/{len(todo)} total {G.total / 1e6:.2f} MB", flush=True)
    mf.close()
    print(f"fetched; total {G.total / 1e6:.2f} MB; manifest {manifest}; refused responses' bodies this run {G.err_bytes} bytes")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    if sys.argv[1] == "select" and len(sys.argv) == 6:
        select(*sys.argv[2:])
    elif sys.argv[1] == "fetch" and len(sys.argv) == 5:
        fetch(*sys.argv[2:])
    else:
        sys.exit(__doc__)
