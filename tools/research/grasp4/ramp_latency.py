"""Grasp round 4: the grip response's latency after a load ramp, as a
detection threshold plus a fixed delay.

johansson1992b (abstract) gives the latency of the grip response to a
2 N trapezoidal pull at four load rates: 80 +/- 9, 108 +/- 13, 138 +/- 27
and 174 +/- 39 ms at 32, 8, 4 and 2 N/s. If the response starts a fixed
delay L0 after the load has risen by a threshold F, the latency from the
ramp's start is L0 + F / rate. This script fits L0 and F by least squares,
unweighted and weighted by 1/SD^2, and prints each point's residual in its
own SDs. Standard library only:

    python3 -I tools/research/grasp4/ramp_latency.py
"""

RATES = [32.0, 8.0, 4.0, 2.0]  # N/s
LATENCY = [80.0, 108.0, 138.0, 174.0]  # ms
SD = [9.0, 13.0, 27.0, 39.0]  # ms


def fit(weights):
    """Weighted least squares of latency = l0 + f * (1 / rate)."""
    xs = [1.0 / r for r in RATES]
    sw = sum(weights)
    sx = sum(w * x for w, x in zip(weights, xs))
    sy = sum(w * y for w, y in zip(weights, LATENCY))
    sxx = sum(w * x * x for w, x in zip(weights, xs))
    sxy = sum(w * x * y for w, x, y in zip(weights, xs, LATENCY))
    f = (sw * sxy - sx * sy) / (sw * sxx - sx * sx)
    l0 = (sy - f * sx) / sw
    return l0, f


for name, weights in [
    ("unweighted", [1.0] * 4),
    ("weighted by 1/SD^2", [1.0 / s**2 for s in SD]),
]:
    l0, f = fit(weights)
    print(f"{name}: L0 = {l0:.1f} ms, threshold F = {f / 1000.0:.3f} N")
    for rate, latency, sd in zip(RATES, LATENCY, SD):
        model = l0 + f / rate
        print(
            f"  {rate:4.0f} N/s: measured {latency:5.1f} ms, model {model:5.1f} ms, "
            f"{(model - latency) / sd:+.2f} SD"
        )
