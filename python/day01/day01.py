"""Advent of Code 2026 day 1."""

from collections import Counter
from math import prod

EXAMPLE = """\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"""


def by_frequency(text: str) -> list[int]:
    """IDs from most to least common."""
    counts = Counter(int(line) for line in text.split())
    return [id_ for id_, _ in counts.most_common()]


def part1(text: str) -> int:
    return prod(by_frequency(text)[:3])


def part2(text: str) -> int:
    return prod(by_frequency(text)[-3:])


def test_part1_example():
    assert part1(EXAMPLE) == 186276


def test_part2_example():
    assert part2(EXAMPLE) == 193050
