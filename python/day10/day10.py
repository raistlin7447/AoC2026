"""Advent of Code 2026 day 10."""

from collections import deque
from heapq import heappop, heappush
from math import inf, prod

EXAMPLE = """\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"""


def distances(grid: list[str], start: tuple[int, int]) -> dict[tuple[int, int], int]:
    dist = {start: 0}
    queue = deque([start])
    while queue:
        r, c = queue.popleft()
        for nr, nc in ((r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)):
            if (nr, nc) not in dist and grid[nr][nc] != "#":
                dist[nr, nc] = dist[r, c] + 1
                queue.append((nr, nc))
    return dist


def region_cost(block: str) -> int:
    """Robots are interchangeable, so the fewest moves is a min-cost robot-to-shelter assignment."""
    grid = block.splitlines()
    cells = [(r, c, ch) for r, row in enumerate(grid) for c, ch in enumerate(row)]
    robots = [(r, c) for r, c, ch in cells if ch == "@"]
    shelters = [(r, c) for r, c, ch in cells if ch == "S"]
    cost = []
    for robot in robots:
        dist = distances(grid, robot)
        cost.append([dist.get(s, inf) for s in shelters])
    # best[mask]: cheapest way to send the first popcount(mask) robots to the shelters in mask.
    best = [inf] * (1 << len(shelters))
    best[0] = 0
    for mask in range(len(best)):
        i = mask.bit_count()
        if best[mask] == inf or i == len(robots):
            continue
        for j, d in enumerate(cost[i]):
            if not mask >> j & 1:
                nxt = mask | 1 << j
                best[nxt] = min(best[nxt], best[mask] + d)
    return min(best[m] for m in range(len(best)) if m.bit_count() == len(robots))


def part1(text: str) -> int:
    return prod(region_cost(block) for block in text.strip().split("\n\n"))


STEPS = ((-1, 0), (1, 0), (0, -1), (0, 1))


def compartment(grid: list[str], start: tuple[int, int]) -> tuple[list[list[int]], int]:
    """Number the robot's walled-off area from 0 (the start); moves[d][i] is where cell i goes on step d."""
    index = {start: 0}
    cells = [start]
    for r, c in cells:
        for dr, dc in STEPS:
            p = (r + dr, c + dc)
            if grid[p[0]][p[1]] != "#" and p not in index:
                index[p] = len(cells)
                cells.append(p)
    moves = [[index.get((r + dr, c + dc), i) for i, (r, c) in enumerate(cells)] for dr, dc in STEPS]
    shelter = next(i for i, (r, c) in enumerate(cells) if grid[r][c] == "S")
    return moves, shelter


def pair_costs(a: tuple[list[list[int]], int], b: tuple[list[list[int]], int]) -> list[list[float]]:
    """Exact broadcast cost for robots a and b alone, from every pair of cells (BFS back from the goal)."""
    (ma, sa), (mb, sb) = a, b
    na, nb = len(ma[0]), len(mb[0])
    back: list[list[int]] = [[] for _ in range(na * nb)]
    for d in range(4):
        for i in range(na):
            for j in range(nb):
                back[ma[d][i] * nb + mb[d][j]].append(i * nb + j)
    cost = [inf] * (na * nb)
    cost[sa * nb + sb] = 0
    queue = deque([sa * nb + sb])
    while queue:
        s = queue.popleft()
        for t in back[s]:
            if cost[t] == inf:
                cost[t] = cost[s] + 1
                queue.append(t)
    return [cost[i * nb:(i + 1) * nb] for i in range(na)]


def broadcast_cost(block: str) -> int:
    """Each robot is walled off on its own, so robots never meet. A* over the tuple of positions, bounded
    below by the exact cost of the worst pair of robots."""
    grid = block.splitlines()
    robots = [(r, c) for r, row in enumerate(grid) for c, ch in enumerate(row) if ch == "@"]
    areas = [compartment(grid, rb) for rb in robots]
    n = len(areas)
    pairs = [(i, j) for i in range(n) for j in range(i + 1, n)] or [(0, 0)]
    tables = [(i, j, pair_costs(areas[i], areas[j])) for i, j in pairs]

    def bound(state: tuple[int, ...]) -> float:
        return max(t[state[i]][state[j]] for i, j, t in tables)

    goal = tuple(s for _, s in areas)
    start = (0,) * n
    best = {start: 0}
    heap = [(bound(start), 0, start)]
    while heap:
        _, neg_g, state = heappop(heap)
        g = -neg_g
        if state == goal:
            return g
        if g > best[state]:
            continue
        for d in range(4):
            new = tuple(areas[k][0][d][p] for k, p in enumerate(state))
            if g + 1 < best.get(new, inf):
                h = bound(new)
                if h < inf:
                    best[new] = g + 1
                    heappush(heap, (g + 1 + h, -(g + 1), new))
    raise ValueError("robots can never all be sheltered")


def part2(text: str) -> int:
    return prod(broadcast_cost(block) for block in text.strip().split("\n\n"))


def test_region_examples():
    assert [region_cost(b) for b in EXAMPLE.strip().split("\n\n")] == [28, 36, 48]


def test_part1_example():
    assert part1(EXAMPLE) == 48384


def test_broadcast_examples():
    assert [broadcast_cost(b) for b in EXAMPLE.strip().split("\n\n")] == [21, 16, 34]


def test_part2_example():
    assert part2(EXAMPLE) == 21 * 16 * 34
