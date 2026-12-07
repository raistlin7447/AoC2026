"""Advent of Code 2026 day 4."""

EXAMPLE = """\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"""


def fits(code: str, period: int) -> bool:
    """True if every residue class mod period has at most one known color."""
    for start in range(period):
        known = {c for c in code[start::period] if c != "?"}
        if len(known) > 1:
            return False
    return True


def min_instructions(code: str) -> int:
    return next(p for p in range(1, len(code) + 1) if fits(code, p))


def part1(text: str) -> int:
    return sum(min_instructions(line) for line in text.split())


def part2(text: str) -> int:
    return min_instructions("".join(text.split()))


def test_part1_example():
    assert part1(EXAMPLE) == 16


EXAMPLE2 = """\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"""


def test_part2_example():
    assert part2(EXAMPLE2) == 16
