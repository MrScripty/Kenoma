"""Joint round 8: one row per log of real_elbow_round3 + real_elbow_round5.

Usage: python3 -I summarise_runs.py <log> [<log> ...]
Extends tools/research/jr7/summarise_runs.py with Roth's intact secant
(slides free and all held), T3 at 10 and 1280 N, the head's travel and
T6's whole areas. Prints a markdown table, one row per log.
"""
import re
import sys


def first(pattern, text, group=1):
    m = re.search(pattern, text)
    return m.group(group) if m else "-"


print("| Run | T1 90°/100 N | T2 | T4 % | T6 film | T6 film areas (mm²) | Geyer mm | Roth intact free / held | T3 10 N / 1280 N % | Solitro r3 intact / cut | Solitro held cut 1.5 / 5 kg (°, PB N) |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for path in sys.argv[1:]:
    t = open(path, encoding="utf8", errors="replace").read()
    t1 = first(r"T1 play-r17\s+90\.0° neutral, 100 N: bearing ([\d.]+)°", t)
    t2 = re.findall(r"T2 play-r17\s+\d+° rotation .*?\(rim [\d.]+°\) (pass|FAIL)", t)
    t4 = first(r"T4 play-r17 incongruent: mean radial share ([\d.]+) %", t)
    t6 = re.findall(r"T6 play-r17 incongruent .*?100 N: .*? ([\d]+) mm² \(77 ± 33\) T6 (pass|FAIL)", t)
    t5 = first(r"T5 play-r17 supination - pronation ([+\-\d.]+) mm", t)
    roth_free = first(r"Roth \[none\] intact, slides free: .*?secant ([\d.]+) N", t)
    roth_held = first(r"Roth \[none\] intact, all held: .*?secant ([\d.]+) N", t)
    t3a = first(r"T3 incongruent\s+10 N: contact ([\d.]+) %", t)
    t3b = first(r"T3 incongruent\s+1280 N: contact ([\d.]+) %", t)
    sol = re.search(r"Solitro \[none\] capsule \+ LCL on: intact slope ([\d.]+) .*?AOL cut slope ([\d.\-]+)", t)
    held = re.findall(r"hinge height held, ([\d.]+) kg .*? AOL cut: slope ([\d.]+) N·m/°.*?at 5 N·m ([\d.]+)° .*?PB tension at 5 N·m ([\d.]+) N", t)
    name = path.split("/")[-1].removesuffix(".log")
    t6s = f"{sum(1 for a in t6 if a[1] == 'pass')} of {len(t6)}"
    areas = ", ".join(a[0] for a in t6)
    sols = f"{sol.group(1)} / {sol.group(2)}" if sol else "-"
    helds = "; ".join(f"{h[1]} ({h[2]}°, {h[3]} N)" for h in held) or "-"
    print(f"| {name} | {t1}° | {t2.count('pass')} of {len(t2)} | {t4} | {t6s} | {areas} | {t5} | {roth_free} / {roth_held} | {t3a} / {t3b} | {sols} | {helds} |")
