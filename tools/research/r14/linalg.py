"""Small dense linear algebra for the research scripts (standard library only).

lstsq(A, b): least squares by the normal equations (fine for the few, well-scaled unknowns used here).
nnls(A, b): non-negative least squares by trying every support set (exact, for up to about 10
unknowns), the method of the R14d scratch script `calc2.py`.
"""
import itertools


def solve(M, y):
    """Solve M x = y by Gaussian elimination with partial pivoting."""
    n = len(M)
    A = [list(map(float, M[i])) + [float(y[i])] for i in range(n)]
    for c in range(n):
        p = max(range(c, n), key=lambda r: abs(A[r][c]))
        A[c], A[p] = A[p], A[c]
        for r in range(c + 1, n):
            f = A[r][c] / A[c][c]
            if f:
                A[r] = [a - f * b for a, b in zip(A[r], A[c])]
    x = [0.0] * n
    for i in range(n - 1, -1, -1):
        x[i] = (A[i][n] - sum(A[i][j] * x[j] for j in range(i + 1, n))) / A[i][i]
    return x


def lstsq(A, b):
    k = len(A[0])
    AtA = [[sum(r[i] * r[j] for r in A) for j in range(k)] for i in range(k)]
    Atb = [sum(r[i] * bb for r, bb in zip(A, b)) for i in range(k)]
    return solve(AtA, Atb)


def residual_norm(A, x, b):
    return sum((sum(a * xx for a, xx in zip(r, x)) - bb) ** 2 for r, bb in zip(A, b)) ** 0.5


def nnls(A, b):
    """min |A x - b| subject to x >= 0, by enumerating support sets. Returns (x, residual norm)."""
    n = len(A[0])
    best = None
    for k in range(1, n + 1):
        for S in itertools.combinations(range(n), k):
            sub = [[r[j] for j in S] for r in A]
            try:
                xs = lstsq(sub, b)
            except ZeroDivisionError:
                continue
            if min(xs) < 0:
                continue
            x = [0.0] * n
            for j, v in zip(S, xs):
                x[j] = v
            r = residual_norm(A, x, b)
            if best is None or r < best[1]:
                best = (x, r)
    return best
