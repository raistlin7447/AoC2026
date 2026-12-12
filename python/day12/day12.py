"""Advent of Code 2026 day 12."""

import heapq
from collections import deque

EXAMPLE = """\
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"""

INF = float("inf")
N, E, S, W = range(4)
STEP = {N: (-1, 0), E: (0, 1), S: (1, 0), W: (0, -1)}
OPPOSITE = {N: S, S: N, E: W, W: E}


def parse(text: str) -> dict[str, tuple[list[str], list[str]]]:
    """Room name -> (recursive diagram, mundane diagram)."""
    rooms = {}
    for chunk in text.split("Room ")[1:]:
        header, *body = chunk.splitlines()
        name = header.split('"')[1]
        blocks, cur = [], []
        for line in body + [""]:
            if line.strip():
                cur.append(line.strip())
            elif cur:
                blocks.append(cur)
                cur = []
        rooms[name] = (blocks[0], blocks[1])
    return rooms


def doors(grid: list[str]) -> list[tuple[int, int]]:
    """The single opening on each side, in N, E, S, W order."""
    m = len(grid)
    sides = [
        [(0, c) for c in range(m)],
        [(r, m - 1) for r in range(m)],
        [(m - 1, c) for c in range(m)],
        [(r, 0) for r in range(m)],
    ]
    return [next(p for p in side if grid[p[0]][p[1]] == ".") for side in sides]


def mundane_matrix(grid: list[str]) -> list[list[float]]:
    m = len(grid)
    ds = doors(grid)
    matrix = []
    for start in ds:
        dist = {start: 0}
        queue = deque([start])
        while queue:
            r, c = queue.popleft()
            for dr, dc in STEP.values():
                nr, nc = r + dr, c + dc
                if 0 <= nr < m and 0 <= nc < m and grid[nr][nc] == "." and (nr, nc) not in dist:
                    dist[(nr, nc)] = dist[(r, c)] + 1
                    queue.append((nr, nc))
        matrix.append([dist.get(d, INF) for d in ds])
    return matrix


def grid_dijkstra(diagram, matrices, sources):
    """Shortest distances between subroom doors of one recursive diagram.

    Nodes are (row, col, side); crossing a subroom costs its door matrix, stepping
    through a shared wall from one door to the facing one costs 1."""
    n = len(diagram)
    dist = {s: 0 for s in sources}
    heap = [(0, s) for s in sources]
    while heap:
        d, (r, c, side) = heapq.heappop(heap)
        if d > dist.get((r, c, side), INF):
            continue
        row = matrices[diagram[r][c]][side]
        nexts = [((r, c, s2), d + row[s2]) for s2 in range(4) if row[s2] < INF]
        dr, dc = STEP[side]
        if 0 <= r + dr < n and 0 <= c + dc < n:
            nexts.append(((r + dr, c + dc, OPPOSITE[side]), d + 1))
        for node, nd in nexts:
            if nd < dist.get(node, INF):
                dist[node] = nd
                heapq.heappush(heap, (nd, node))
    return dist


def level_matrices(rooms, level: int):
    """Door-to-door distance matrices of every room deployed `level` levels deep."""
    matrices = {name: mundane_matrix(mundane) for name, (_, mundane) in rooms.items()}
    for _ in range(level):
        nxt = {}
        for name, (diagram, _) in rooms.items():
            n, mid = len(diagram), len(diagram) // 2
            ports = [(0, mid, N), (mid, n - 1, E), (n - 1, mid, S), (mid, 0, W)]
            nxt[name] = []
            for p in ports:
                dist = grid_dijkstra(diagram, matrices, [p])
                nxt[name].append([dist.get(q, INF) for q in ports])
        matrices = nxt
    return matrices


def crossing(rooms, expansions: int, start: str = "T") -> int:
    """Fewest steps from the left column to the right column of the workshop."""
    diagram = rooms[start][0]
    n = len(diagram)
    matrices = level_matrices(rooms, expansions)
    dist = grid_dijkstra(diagram, matrices, [(r, 0, W) for r in range(n)])
    return min(dist.get((r, n - 1, E), INF) for r in range(n))


def crossing_bfs(rooms, expansions: int, start: str = "T") -> int:
    """The same on the fully expanded map, for checking small cases."""
    names = rooms[start][0]
    for _ in range(expansions):
        names = [
            "".join(rooms[ch][0][i] for ch in row)
            for row in names
            for i in range(len(rooms[row[0]][0]))
        ]
    grid = [
        "".join(rooms[ch][1][i] for ch in row)
        for row in names
        for i in range(len(rooms[row[0]][1]))
    ]
    size = len(grid)
    dist = {(r, 0): 0 for r in range(size) if grid[r][0] == "."}
    queue = deque(dist)
    while queue:
        r, c = queue.popleft()
        if c == size - 1:
            return dist[(r, c)]
        for dr, dc in STEP.values():
            nr, nc = r + dr, c + dc
            if 0 <= nr < size and 0 <= nc < size and grid[nr][nc] == "." and (nr, nc) not in dist:
                dist[(nr, nc)] = dist[(r, c)] + 1
                queue.append((nr, nc))
    return -1


def part1(text: str) -> int:
    return crossing(parse(text), 8)


def part2(text: str) -> int:
    return 0


def test_unexpanded_example():
    assert crossing(parse(EXAMPLE), 0) == 40
    assert crossing_bfs(parse(EXAMPLE), 0) == 40


def test_small_expansions_match_bfs():
    rooms = parse(EXAMPLE)
    for k in range(1, 3):
        assert crossing(rooms, k) == crossing_bfs(rooms, k), k


def test_part1_example():
    assert part1(EXAMPLE) == 19472200
