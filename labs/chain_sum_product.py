"""Exact sum-product on a four-position binary chain."""
from itertools import product
import sys

T = ((3, 1), (1, 3))
START = (1, 1)
N = 4


def messages(e):
    """Return (state-0 mass, state-1 mass) at each position."""
    left = [START]
    for i in range(1, N):
        left.append(tuple(sum(left[-1][x] * e[i-1][x] * T[x][y]
                              for x in range(2)) for y in range(2)))
    right = [(1, 1)] * N
    for i in range(N-2, -1, -1):
        right[i] = tuple(sum(T[x][y] * e[i+1][y] * right[i+1][y]
                             for y in range(2)) for x in range(2))
    return [tuple(left[i][x] * e[i][x] * right[i][x] for x in range(2))
            for i in range(N)]


def enumerate_paths(e):
    masses = [[0, 0] for _ in range(N)]
    for path in product(range(2), repeat=N):
        w = START[path[0]]
        for i, x in enumerate(path):
            w *= e[i][x]
            if i:
                w *= T[path[i-1]][x]
        for i, x in enumerate(path):
            masses[i][x] += w
    return list(map(tuple, masses))


def main():
    if sys.argv[1:] == ["--test"]:
        opts = ((1, 1), (1, 0), (0, 1), (0, 0), (1, 3))
        for e in product(opts, repeat=N):
            m = messages(e)
            if m != enumerate_paths(e) or len(set(map(sum, m))) != 1:
                raise AssertionError((e, m))
        print("625 evidence patterns matched exact enumeration")
    else:
        for name, first in (("unknown", (1, 1)), ("observed 1", (0, 1)),
                            ("impossible", (0, 0))):
            m = messages([first] + [(1, 1)] * (N-1))[-1]
            print(f"{name}: " + (f"P(last=1)={m[1]}/{sum(m)}" if sum(m)
                                 else "posterior undefined"))


if __name__ == "__main__":
    main()
