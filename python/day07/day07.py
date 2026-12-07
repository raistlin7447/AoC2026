"""Advent of Code 2026 day 7.

Every instruction is a linear equation on a location's coordinates (the same equation for x and for y),
and names may have several instructions, so the locations are solved by exact Gaussian elimination.
"""

import re
from fractions import Fraction

EXAMPLE = """\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"""

# The puzzle gives no part 2 example; X here is only found by solving the cycle X -> B -> X.
EXAMPLE2 = """\
A is at 10,20
X is between A and B
B is +4,-2 from X
Q is +1,+1 from R
"""

AT = re.compile(r"([A-Z]+) is at (-?\d+),(-?\d+)")
FROM = re.compile(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)")
BETWEEN = re.compile(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)")

Equation = tuple[dict[str, Fraction], tuple[Fraction, Fraction]]


def equations(text: str) -> list[Equation]:
    """Each line as {name: coefficient} = (x, y)."""
    eqs = []
    for line in text.splitlines():
        if m := AT.fullmatch(line):
            coef, rhs = {m[1]: 1}, (int(m[2]), int(m[3]))
        elif m := FROM.fullmatch(line):
            coef, rhs = {m[1]: 1, m[4]: -1}, (int(m[2]), int(m[3]))
        elif m := BETWEEN.fullmatch(line):
            coef, rhs = {m[1]: 2}, (0, 0)
            for other in (m[2], m[3]):
                coef[other] = coef.get(other, 0) - 1
        elif line:
            raise ValueError(f"bad line: {line!r}")
        else:
            continue
        eqs.append(({k: Fraction(v) for k, v in coef.items() if v}, (Fraction(rhs[0]), Fraction(rhs[1]))))
    return eqs


def subtract(row: dict, rhs: tuple, factor: Fraction, prow: dict, prhs: tuple) -> tuple:
    """row -= factor * prow, in place; returns the new right-hand side."""
    for k, v in prow.items():
        nv = row.get(k, 0) - factor * v
        if nv:
            row[k] = nv
        else:
            row.pop(k, None)
    return rhs[0] - factor * prhs[0], rhs[1] - factor * prhs[1]


def solve(text: str) -> dict[str, tuple[Fraction, Fraction]]:
    """The locations the instructions determine, in reduced row echelon form."""
    pivots: dict[str, tuple[dict, tuple]] = {}
    for row, rhs in equations(text):
        while k := next((k for k in row if k in pivots), None):
            rhs = subtract(row, rhs, row[k], *pivots[k])
        if not row:
            assert rhs == (0, 0), "inconsistent instructions"
            continue
        p = next(iter(row))
        f = row[p]
        row = {k: v / f for k, v in row.items()}
        rhs = (rhs[0] / f, rhs[1] / f)
        for q, (qrow, qrhs) in pivots.items():
            if p in qrow:
                pivots[q] = (qrow, subtract(qrow, qrhs, qrow[p], row, rhs))
        pivots[p] = (row, rhs)
    return {name: rhs for name, (row, rhs) in pivots.items() if len(row) == 1}


def locate(text: str, name: str) -> str:
    x, y = solve(text)[name]
    assert x.denominator == y.denominator == 1, (name, x, y)
    return f"{x},{y}"


def part1(text: str) -> str:
    return locate(text, "SHOVEL")


def part2(text: str) -> str:
    return locate(text, "X")


def test_part1_example():
    assert part1(EXAMPLE) == "10185,13797"


def test_part2_example():
    assert part2(EXAMPLE2) == "14,18"
