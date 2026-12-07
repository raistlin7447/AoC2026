"""Advent of Code 2026 day 6."""

import math
from collections import defaultdict, deque
from fractions import Fraction

EXAMPLE = """\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"""


def parse(text: str) -> dict[str, set[str]]:
    graph: dict[str, set[str]] = defaultdict(set)
    for line in text.splitlines():
        if not line.strip():
            continue
        light, _, others = line.strip().partition("-")
        for other in others.split(","):
            graph[light].add(other)
            graph[other].add(light)
    return graph


def part1(text: str) -> str:
    graph = parse(text)
    # Multi-source BFS from the border (lights with fewer than 4 wires): the
    # light farthest from the border is the middle of the grid.
    dist = {light: 0 for light, wires in graph.items() if len(wires) < 4}
    queue = deque(dist)
    last = None
    while queue:
        last = queue.popleft()
        for nxt in graph[last]:
            if nxt not in dist:
                dist[nxt] = dist[last] + 1
                queue.append(nxt)
    return last


def distances(graph: dict[str, set[str]], start: str) -> dict[str, int]:
    dist = {start: 0}
    queue = deque([start])
    while queue:
        cur = queue.popleft()
        for nxt in graph[cur]:
            if nxt not in dist:
                dist[nxt] = dist[cur] + 1
                queue.append(nxt)
    return dist


def layout(graph: dict[str, set[str]]) -> dict[str, tuple[int, int]]:
    """Grid coordinates of every light, with some corner at (0, 0)."""
    side = math.isqrt(len(graph))
    corners = [light for light, wires in graph.items() if len(wires) == 2]
    origin = corners[0]
    from_origin = distances(graph, origin)
    # A corner on the same edge as the origin becomes (side - 1, 0).
    edge = next(c for c in corners if from_origin[c] == side - 1)
    from_edge = distances(graph, edge)
    return {
        light: ((d + side - 1 - from_edge[light]) // 2,
                (d - side + 1 + from_edge[light]) // 2)
        for light, d in from_origin.items()
    }


def place(text: str, anchors: dict[str, tuple[int, int]], target: str) -> str:
    pos = layout(parse(text))
    (a, pa), (b, pb), (c, pc) = anchors.items()
    # Solve the linear map M with M (pos[b] - pos[a]) = pb - pa and likewise for c.
    d1 = (pos[b][0] - pos[a][0], pos[b][1] - pos[a][1])
    d2 = (pos[c][0] - pos[a][0], pos[c][1] - pos[a][1])
    t1 = (pb[0] - pa[0], pb[1] - pa[1])
    t2 = (pc[0] - pa[0], pc[1] - pa[1])
    det = Fraction(d1[0] * d2[1] - d2[0] * d1[1])
    # Inverse of D = [d1 d2] (columns), then M = T D^-1.
    inv = ((d2[1] / det, -d2[0] / det), (-d1[1] / det, d1[0] / det))
    m = [[t1[r] * inv[0][k] + t2[r] * inv[1][k] for k in range(2)] for r in range(2)]
    v = (pos[target][0] - pos[a][0], pos[target][1] - pos[a][1])
    x = pa[0] + m[0][0] * v[0] + m[0][1] * v[1]
    y = pa[1] + m[1][0] * v[0] + m[1][1] * v[1]
    return f"{x},{y}"


def part2(text: str) -> str:
    return place(text, {"1": (47, 30), "2": (29, 59), "3": (56, 35)}, "2026")


def test_part1_example():
    assert part1(EXAMPLE) == "6"


def test_part2_example():
    assert place(EXAMPLE, {"1": (11, 20), "2": (10, 22), "3": (12, 20)}, "7") == "12,22"
