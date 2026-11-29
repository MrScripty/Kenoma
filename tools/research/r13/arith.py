"""Tiny helper for the R13 and R14 arithmetic scripts: print a computed value beside the report's printed one.

`check(label, value, printed, tol)` prints one line and records a mismatch when |value - printed|
exceeds tol (default: half a unit of the printed value's last digit, from the string). `summary()`
prints the count and exits non-zero when anything failed, so the scripts can be run as checks.
"""
import sys

_failed = []
_count = [0]


def _half_unit(printed):
    s = str(printed)
    if "e" in s.lower():
        mant, exp = s.lower().split("e")
        d = len(mant.split(".")[1]) if "." in mant else 0
        return 0.5 * 10 ** (int(exp) - d)
    d = len(s.split(".")[1]) if "." in s else 0
    return 0.5 * 10 ** (-d)


def check(label, value, printed, tol=None):
    """printed may be a number or a string such as "0.35" (its digits set the tolerance)."""
    _count[0] += 1
    p = float(printed)
    t = _half_unit(printed) * 1.0001 if tol is None else tol
    ok = abs(value - p) <= t
    print(f"{'ok      ' if ok else 'MISMATCH'} {label}: computed {value:.6g}, report {printed}")
    if not ok:
        _failed.append(label)
    return value


def note(text):
    print(f"         {text}")


def summary():
    print(f"{_count[0] - len(_failed)} of {_count[0]} values match the report")
    if _failed:
        print("mismatches: " + "; ".join(_failed))
        sys.exit(1)
