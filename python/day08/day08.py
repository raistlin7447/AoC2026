"""Advent of Code 2026 day 8."""

import re
from math import isqrt

EXAMPLE = """\
Seed: abcde
Password start: 60
Password length: 8
"""


def parse(text: str) -> tuple[str, int, int]:
    seed = re.search(r"Seed:\s*(\w+)", text).group(1)
    start = int(re.search(r"start:\s*(\d+)", text).group(1))
    length = int(re.search(r"length:\s*(\d+)", text).group(1))
    return seed, start, length


def letter(seed: str, p: int) -> str:
    """The letter at 0-based position p of the extended string."""
    base = len(seed)
    while p >= base:
        q = p - base
        # Step n writes positions base + (n-1)n/2 .. base + n(n+1)/2 - 1.
        n = (1 + isqrt(1 + 8 * q)) // 2
        k = q - (n - 1) * n // 2
        # It copies positions n-1 .. 2n-2 in reverse, so offset k came from 2n-2-k.
        p = 2 * n - 2 - k
    return seed[p]


def password(text: str, shift: int = 0) -> str:
    seed, start, length = parse(text)
    first = start + shift - 1
    return "".join(letter(seed, p) for p in range(first, first + length))


def part1(text: str) -> str:
    return password(text)


def part2(text: str) -> str:
    return password(text, 100_000_000_000_000)


def test_part1_example():
    assert part1(EXAMPLE) == "dceacbed"


def test_part2_example():
    assert part2(EXAMPLE) == "edebcaac"
