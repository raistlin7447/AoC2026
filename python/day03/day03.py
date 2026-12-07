"""Advent of Code 2026 day 3."""

EXAMPLE = """\
#.#.#
.....
#.#.#
.....
#.#.#
"""

FULL = """\
#####
#####
#####
#####
#####
"""

TWO_SQUARES = [
    "#..#\n.##.\n.##.\n#..#\n",
    "#...#\n.....\n..#.#\n.....\n#.#.#\n",
    "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
    ".##..\n.##.#\n.....\n#.##.\n..##.\n",
]

ONE_SQUARE = [
    "#...#\n.....\n.....\n.....\n#...#\n",
    ".#..#\n.....\n.....\n.#..#\n.....\n",
    ".....\n.....\n.##..\n.##..\n.....\n",
    "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n",
]


def row_masks(text: str) -> list[int]:
    """Each row as a bitmask with bit c set where column c holds a tree."""
    return [
        sum(1 << c for c, ch in enumerate(line) if ch == "#")
        for line in text.splitlines()
        if line
    ]


def part1(text: str) -> int:
    rows = row_masks(text)
    total = 0
    for top, upper in enumerate(rows):
        for side, lower in enumerate(rows[top + 1 :], start=1):
            common = upper & lower
            total += (common & (common >> side)).bit_count()
    return total


def shifted(mask: int, by: int) -> int:
    """Move column c+by to column c (by may be negative)."""
    return mask >> by if by >= 0 else mask << -by


def part2(text: str) -> int:
    # Every square has exactly one side (dr, dc) = (b, a) with a > 0, b >= 0;
    # from its corner (r, c) the others are (r+b, c+a), (r+a+b, c+a-b), (r+a, c-b).
    rows = row_masks(text)
    height = len(rows)
    total = 0
    for a in range(1, height):
        for b in range(0, height - a):
            for r in range(height - a - b):
                hits = (
                    rows[r]
                    & shifted(rows[r + b], a)
                    & shifted(rows[r + a + b], a - b)
                    & shifted(rows[r + a], -b)
                )
                total += hits.bit_count()
    return total


def test_part1_example():
    assert part1(EXAMPLE) == 5
    assert part1(FULL) == 30
    assert all(part1(m) == 1 for m in ONE_SQUARE)
    assert all(part1(m) == 2 for m in TWO_SQUARES)


def test_part2_example():
    one = [
        "#...#\n.....\n.....\n.....\n#...#\n",
        ".#...\n....#\n.....\n#....\n...#.\n",
        "..#..\n.....\n#...#\n.....\n..#..\n",
        "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
    ]
    six = [
        "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
        "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
    ]
    assert all(part2(m) == 1 for m in one)
    assert all(part2(m) == 6 for m in six)
    assert part2(ONE_SQUARE[3]) == 5
    assert part2("#######\n" * 7) == 196
