"""Hand H2g step 5: valerocuevas2007's input-ratio sweep on the model's middle-finger network.

valerocuevas2007 (two cadaver middle fingers in T-F2's posture) loaded ED, DI2 and DI3 with 40 N
in all, the interosseous-to-extensor ratio swept from 12:1 to 0:1, and measured the central slip's
and terminal tendon's tensions: their ratio ran about 2.05 -> 1.85 -> 2.25 (R28a section 5, the
helper's reading of Fig. 3; three points read, the middle one's ratio not stated).

The model's network (models/arm/spec.toml) sends fixed shares of each input to the central slip
and the terminal tendon, whatever the load: this script reads those shares and prints the
model's central : terminal ratio over the same sweep (the interossei loaded equally, judgement:
the paper's split between DI2 and DI3 is not in R28a's reading). Statics of the network alone;
the joints' postures do not enter the fixed shares.

Run from the repository root: python3 -I tools/research/h2g/h2g_network_sweep.py
"""
import tomllib

with open("models/arm/spec.toml", "rb") as fh:
    spec = tomllib.load(fh)

shares = {}
for entry in spec["hand"]["tendons"] + spec["hand"]["intrinsics"]:
    if entry.get("digit") == "middle" and entry.get("network"):
        shares[entry["name"]] = (entry["network"]["central"], entry["network"]["terminal"])

ed = shares["extensor_digitorum_middle"]
di = [shares["second_dorsal_interosseous"], shares["third_dorsal_interosseous"]]
print(f"shares (central, terminal): ED {ed}, DI2 {di[0]}, DI3 {di[1]}")
for interossei, extensor in [(12, 1), (6, 1), (3, 1), (1, 1), (1, 3), (0, 1)]:
    total = 40.0
    e = total * extensor / (interossei + extensor)
    i = (total - e) / 2.0
    central = ed[0] * e + di[0][0] * i + di[1][0] * i
    terminal = ed[1] * e + di[0][1] * i + di[1][1] * i
    print(f"DI:ED {interossei}:{extensor}: ED {e:.1f} N, each DI {i:.1f} N; central {central:.2f} N, "
          f"terminal {terminal:.2f} N, ratio {central / terminal:.2f} "
          f"(central share {100 * central / (central + terminal):.1f} per cent)")
print("valerocuevas2007 (Fig. 3 as read): ratio about 2.05 at 12:1, 1.85 between, 2.25 at 0:1; "
      "central share 64.9-69.2 per cent")
