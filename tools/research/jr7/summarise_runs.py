"""Joint round 7: one row per test log of real_elbow_round3 + real_elbow_round5.

Usage: python3 -I summarise_runs.py <log> [<log> ...]
Reads the printed tables (RADIAL_PLAY=r17 runs) and prints T1 at 90 degrees
under 100 N, T2's passes, T4's mean radial share, T6's passes (film area,
incongruent, 100 N), T5's change, the round-3 Solitro row (no wrap, capsule
and LCL on) and round 5's height-held cut slopes.
"""
import re
import sys

for path in sys.argv[1:]:
    t = open(path, encoding="utf8", errors="replace").read()
    t1 = re.search(r"T1 play-r17\s+90\.0° neutral, 100 N: bearing ([\d.]+)°", t)
    t2 = re.findall(r"T2 play-r17\s+\d+° rotation .*?\(rim [\d.]+°\) (pass|FAIL)", t)
    t4 = re.search(r"T4 play-r17 incongruent: mean radial share ([\d.]+) %", t)
    t6 = re.findall(r"T6 play-r17 incongruent .*?100 N: .*? ([\d]+) mm² \(77 ± 33\) T6 (pass|FAIL)", t)
    t5 = re.search(r"T5 play-r17 supination - pronation ([+\-\d.]+) mm", t)
    sol = re.search(r"Solitro \[none\] capsule \+ LCL on: intact slope ([\d.]+) .*?AOL cut slope ([\d.\-]+)", t)
    held = re.findall(r"hinge height held, ([\d.]+) kg .*? AOL cut: slope ([\d.]+) N·m/°.*?at 5 N·m ([\d.]+)° .*?PB tension at 5 N·m ([\d.]+) N", t)
    print(path.split("/")[-1])
    print("  T1 90°/100 N bearing:", t1.group(1) if t1 else "-")
    print("  T2 passes:", f"{t2.count('pass')} of {len(t2)}")
    print("  T4 mean radial share:", t4.group(1) if t4 else "-")
    print("  T6 film-area passes:", f"{sum(1 for a in t6 if a[1] == 'pass')} of {len(t6)}", [int(a[0]) for a in t6])
    print("  T5 Geyer change:", t5.group(1) if t5 else "-")
    print("  Solitro (round 3, flexion held) intact / cut:", sol.groups() if sol else "-")
    print("  Solitro height held (kg, cut slope, deg at 5 N m, PB N):", held)
