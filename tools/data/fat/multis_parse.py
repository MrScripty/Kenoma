"""Parse the downloaded MULTIS in vivo arm thickness XMLs and subject configs into one per-trial CSV.

usage: multis_parse.py SUBJECT_DIR TESTING_NOTES OUT_CSV OUT_SUBJECTS_CSV
"""
import csv, re, sys, pathlib, statistics
import xml.etree.ElementTree as ET

root = pathlib.Path(sys.argv[1])
notes = pathlib.Path(sys.argv[2]).read_text(errors="replace")
out_trials, out_subjects = sys.argv[3], sys.argv[4]

# Relabelling from TestingNotes.txt: "Trial NN should be LA_PD (distal)", within each === MULTISnnn === block.
relabel = {}
flag = {}
block = None
for line in notes.splitlines():
    m = re.match(r"=== (MULTIS\d+) ===", line.strip())
    if m:
        block = m.group(1)
        continue
    m = re.search(r"Trial (\d+) should be ((?:UA|LA)_[APML][PCD])", line)
    if m and block:
        relabel[(block, int(m.group(1)))] = m.group(2)
    m = re.search(r"Trial (\d+) \((Upper|Lower) Arm[ -]+(\w+)[ -]+(\w+)\): (.*)", line)
    if m and block:
        flag[(block, int(m.group(1)))] = m.group(5).strip()

subjects = []
rows = []
for d in sorted(root.iterdir()):
    sid = d.name
    cfg = d / f"{sid}.xml"
    if not cfg.exists():
        continue
    t = ET.parse(cfg).getroot()
    def val(path):
        e = t.find(path)
        return e.text.strip() if e is not None and e.text else ""
    age = val(".//Demographics/Age")
    g = t.find(".//Demographics/Gender")
    sex = g.get("sel") if g is not None else ""
    h = val(".//Height_and_Mass/Height/Magnitude")
    hu = t.find(".//Height_and_Mass/Height/Units").get("sel")
    mkg = val(".//Height_and_Mass/Mass/Magnitude")
    mu = t.find(".//Height_and_Mass/Mass/Units").get("sel")
    act = t.find(".//Activity_Level/Lifestyle")
    act = act.get("sel").strip() if act is not None else ""
    race = t.find(".//Demographics/Race")
    race = race.get("sel") if race is not None else ""
    anth = {}
    for seg in ("Upper_Arm", "Lower_Arm"):
        s = t.find(f".//Anatomical_Measurements/{seg}")
        if s is None:
            continue
        descs = [e.text.strip() for e in s.iter("description")]
        meas = [e.text.strip() for e in s.iter("measurement")]
        for k, v in zip(descs, meas):
            anth[f"{seg}:{k}"] = v
    accepted = {}
    for c in t.iter("Cluster"):
        p = c.find("Data_File_Path")
        a = c.find("Accepted")
        if p is not None and a is not None and p.text:
            accepted[pathlib.PureWindowsPath(p.text).stem] = a.text.strip()
    subjects.append(dict(subject=sid, age=age, sex=sex, height=h, height_unit=hu, mass=mkg, mass_unit=mu,
                         activity=act, race=race, **anth))
    short = sid.split("-")[0]
    # one file per (trial stem); keep the latest analysis timestamp
    latest = {}
    for f in d.glob("*_manThick*.xml"):
        m = re.match(r"(\d+)_(MULTIS\d+-\d)_((?:UA|LA)_[APML][PCD])_([AI])-(\d+)_manThick(\d+)\.xml", f.name)
        if not m:
            continue
        stem = f"{m.group(1)}_{m.group(2)}_{m.group(3)}_{m.group(4)}-{m.group(5)}"
        if stem not in latest or m.group(6) > latest[stem][0]:
            latest[stem] = (m.group(6), f, m)
    for stem, (ts, f, m) in sorted(latest.items()):
        run, loc, ttype = int(m.group(1)), m.group(3), m.group(4)
        if ttype != "A":
            continue
        loc2 = relabel.get((short, run), loc)
        x = ET.parse(f).getroot()
        frames = []
        for fr in x.iter("Frame"):
            def num(tag):
                e = fr.find(f".//{tag}")
                try:
                    return float(e.text)
                except Exception:
                    return None
            fx, fy, fz = num("Fx"), num("Fy"), num("Fz")
            fmag = (fx ** 2 + fy ** 2 + fz ** 2) ** 0.5 if None not in (fx, fy, fz) else None
            frames.append(dict(skin=num("Skin"), fat=num("Fat"), muscle=num("Muscle"), force=fmag))
        if not frames:
            continue
        def avg(k):
            v = [fr[k] for fr in frames if fr[k] is not None]
            return statistics.mean(v) if v else None
        fmin = min((fr for fr in frames if fr["force"] is not None), key=lambda r: r["force"], default=None)
        rows.append(dict(subject=sid, run=run, stem=stem, location_file=loc, location=loc2,
                         relabelled=int(loc2 != loc), accepted=accepted.get(stem, ""),
                         n_frames=len(frames), skin_mean=avg("skin"), fat_mean=avg("fat"),
                         muscle_mean=avg("muscle"), force_mean=avg("force"),
                         fat_minforce=fmin["fat"] if fmin else None, skin_minforce=fmin["skin"] if fmin else None,
                         force_min=fmin["force"] if fmin else None,
                         fat_range=(max(fr["fat"] for fr in frames if fr["fat"] is not None) -
                                    min(fr["fat"] for fr in frames if fr["fat"] is not None))
                         if any(fr["fat"] is not None for fr in frames) else None,
                         flag=flag.get((short, run), "")))

with open(out_trials, "w", newline="") as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
    w.writeheader()
    w.writerows(rows)
keys = []
for s in subjects:
    for k in s:
        if k not in keys:
            keys.append(k)
with open(out_subjects, "w", newline="") as fh:
    w = csv.DictWriter(fh, fieldnames=keys)
    w.writeheader()
    w.writerows(subjects)
print(len(subjects), "subjects;", len(rows), "arm anatomy trials;", sum(r["relabelled"] for r in rows), "relabelled")
print("relabel map:", relabel)
print("flags:", flag)
