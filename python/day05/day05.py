"""Advent of Code 2026 day 5."""

import re

EXAMPLE = """\
[9] [*9] [/2] [1->9] [oct] [bksp]
"""


def parse(text: str) -> list[str]:
    return re.findall(r"\[([^\]]*)\]", text)


def press(button: str, value: int) -> int:
    if button == "oct":
        return int(oct(value)[2:])
    if button == "bksp":
        return value // 10
    if button.startswith("*"):
        return value * int(button[1:])
    if button.startswith("/"):
        return value // int(button[1:])
    if "->" in button:
        a, b = button.split("->")
        return int(str(value).replace(a, b))
    return int(button) if value == 0 else int(f"{value}{button}")


def reachable(buttons: list[str], presses: int) -> set[int]:
    seen = {0}
    frontier = {0}
    for _ in range(presses):
        frontier = {press(b, v) for v in frontier for b in buttons}
        seen |= frontier
    return seen


def part1(text: str) -> int:
    return sum(reachable(parse(text), 3))


def part2(text: str) -> int:
    buttons = parse(text)
    seen = {0}
    stack = [0]
    while stack:
        value = stack.pop()
        for b in buttons:
            nxt = press(b, value)
            if nxt <= 9999 and nxt not in seen:
                seen.add(nxt)
                stack.append(nxt)
    return sum(seen)


def test_part1_example():
    assert part1(EXAMPLE) == 4268


def test_part2_example():
    assert part2(EXAMPLE) == 35332647
