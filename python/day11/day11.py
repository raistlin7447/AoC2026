"""Advent of Code 2026 day 11."""

EXAMPLE = """\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"""


def parse(text: str):
    """Each line becomes (negate, x, cond, y): acc = x - acc if negate else acc + x."""
    prog = []
    for line in text.splitlines():
        if not line.strip():
            continue
        instr, _, cond = line.partition(" if ")
        rhs = instr.split("=", 1)[1].split()
        if rhs[0] == "acc":
            op = (False, int(rhs[2]))
        else:
            op = (True, int(rhs[0]))
        if cond:
            _, c, y = cond.split()
            prog.append((*op, c, int(y)))
        else:
            prog.append((*op, None, 0))
    return prog


def run(prog, acc: int) -> int:
    for negate, x, cond, y in prog:
        if cond == "<" and not acc < y:
            continue
        if cond == ">" and not acc > y:
            continue
        acc = x - acc if negate else acc + x
    return acc


def part1(text: str) -> int:
    return run(parse(text), 2026)


def merge(intervals):
    """Sort inclusive intervals and join the ones that overlap or touch."""
    out = []
    for lo, hi in sorted(intervals):
        if out and lo <= out[-1][1] + 1:
            if hi > out[-1][1]:
                out[-1] = (out[-1][0], hi)
        else:
            out.append((lo, hi))
    return out


def part2(text: str, target: int = 2026) -> int:
    """Walk the program backwards, keeping the set of accumulator values that end at target."""
    big = 10**30
    ends = [(target, target)]
    for negate, x, cond, y in reversed(parse(text)):
        # Values the instruction maps into ends when it runs.
        if negate:
            moved = [(x - hi, x - lo) for lo, hi in ends]
        else:
            moved = [(lo - x, hi - x) for lo, hi in ends]
        if cond is None:
            ends = merge(moved)
            continue
        runs = (-big, y - 1) if cond == "<" else (y + 1, big)
        skips = (y, big) if cond == "<" else (-big, y)
        nxt = []
        for (lo, hi), (a, b) in [(iv, runs) for iv in moved] + [(iv, skips) for iv in ends]:
            lo, hi = max(lo, a), min(hi, b)
            if lo <= hi:
                nxt.append((lo, hi))
        ends = merge(nxt)
    return sum(hi - lo + 1 for lo, hi in ends)


def test_part1_example():
    assert part1(EXAMPLE) == 3545


def test_part2_example():
    assert part2(EXAMPLE) == 40
