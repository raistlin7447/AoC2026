"""Advent of Code 2026 day 2."""

EXAMPLE = "obbvb"

COLORS = "roygbv"


def part1(text: str) -> int:
    pos = 0
    total = 0
    for c in text.strip():
        step = (COLORS.index(c) - pos) % 6 or 6
        total += step
        pos = (pos + step) % 6
    return total


def part2(text: str) -> int:
    counts = [0] * 6
    for c in text.strip():
        counts[COLORS.index(c)] += 1
    pos = 0
    total = 0
    remaining = sum(counts)
    while remaining:
        # Farthest first: the current color (6), then the one just behind it (5), and so on.
        for step in range(6, 0, -1):
            color = (pos + step) % 6
            if counts[color]:
                break
        if step == 6:
            # Repeating the current color leaves the robot on the same color.
            total += 6 * counts[color]
            remaining -= counts[color]
            counts[color] = 0
        else:
            total += step
            counts[color] -= 1
            remaining -= 1
            pos = color
    return total


def test_part1_example():
    assert part1(EXAMPLE) == 16
    assert part1("roygbv") == 11
    assert part1("vbgyor") == 30
    assert part1("vvvvvv") == 35


def test_part2_example():
    assert part2("rybryb") == 32
    assert part2("vrvbvg") == 33
    assert part2("groovyyoyo") == 55
    assert part2("roygbvroygbvroygbv") == 103
