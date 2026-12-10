"""Advent of Code 2026 day 9."""

from collections import deque

EXAMPLE = """\
...#..
......
F...F.
L..7..
......
...#..
"""

EXAMPLE_SMALL = """\
F-7
|#|
L-J
"""

EXAMPLE_LARGE = """\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"""

UP, DOWN, LEFT, RIGHT = (-1, 0), (1, 0), (0, -1), (0, 1)
OPPOSITE = {UP: DOWN, DOWN: UP, LEFT: RIGHT, RIGHT: LEFT}
SHAPES = {
    "|": frozenset({UP, DOWN}),
    "-": frozenset({LEFT, RIGHT}),
    "F": frozenset({DOWN, RIGHT}),
    "7": frozenset({DOWN, LEFT}),
    "L": frozenset({UP, RIGHT}),
    "J": frozenset({UP, LEFT}),
}
COST = {"|": 2, "-": 3, "F": 5, "7": 7, "L": 11, "J": 13}


def deduce(text: str) -> dict[tuple[int, int], set[str]]:
    """Arc-consistent domains of possible shapes for every trace tile."""
    domains: dict[tuple[int, int], set[str]] = {}
    damaged = set()
    for r, line in enumerate(text.splitlines()):
        for c, ch in enumerate(line):
            if ch == ".":
                domains[(r, c)] = set(SHAPES)
                damaged.add((r, c))
            elif ch in SHAPES:
                domains[(r, c)] = {ch}

    def supported(pos, shape):
        r, c = pos
        for d in (UP, DOWN, LEFT, RIGHT):
            connects = d in SHAPES[shape]
            nb = domains.get((r + d[0], c + d[1]))
            if nb is None:
                if connects:
                    return False
            elif not any((OPPOSITE[d] in SHAPES[t]) == connects for t in nb):
                return False
        return True

    queue = deque(damaged)
    queued = set(damaged)
    while queue:
        pos = queue.popleft()
        queued.discard(pos)
        dom = domains[pos]
        keep = {s for s in dom if supported(pos, s)}
        if keep != dom:
            domains[pos] = keep
            r, c = pos
            for dr, dc in (UP, DOWN, LEFT, RIGHT):
                nb = (r + dr, c + dc)
                if nb in damaged and nb not in queued:
                    queue.append(nb)
                    queued.add(nb)
    return domains


def part1(text: str) -> int:
    total = 0
    for (r, c), dom in deduce(text).items():
        if len(dom) == 1:
            (shape,) = dom
            total += COST[shape] * (1 + r + 1000 * c)
    return total


class Contradiction(Exception):
    pass


class LoopState:
    """Edge states (-1 unknown, 0 off, 1 on) plus the far end of each path endpoint."""

    def __init__(self, edge, end, deg, on):
        self.edge, self.end, self.deg, self.on = edge, end, deg, on

    def copy(self):
        return LoopState(self.edge[:], self.end[:], self.deg[:], self.on)


def solve_loop(text: str) -> dict[tuple[int, int], str]:
    """Shape of every trace tile in the single closed loop through all of them."""
    lines = text.splitlines()
    h, w = len(lines), len(lines[0])
    n = h * w
    trace = [lines[i // w][i % w] != "#" for i in range(n)]
    ncells = sum(trace)
    # Edge 2*i joins cell i to its right neighbour, edge 2*i+1 to the one below.
    nbrs = [[] for _ in range(n)]
    edge = [0] * (2 * n)
    for i in range(n):
        if not trace[i]:
            continue
        r, c = divmod(i, w)
        if c + 1 < w and trace[i + 1]:
            edge[2 * i] = -1
            nbrs[i].append((2 * i, RIGHT))
            nbrs[i + 1].append((2 * i, LEFT))
        if r + 1 < h and trace[i + w]:
            edge[2 * i + 1] = -1
            nbrs[i].append((2 * i + 1, DOWN))
            nbrs[i + w].append((2 * i + 1, UP))

    def ends(e):
        a = e // 2
        return a, (a + 1 if e % 2 == 0 else a + w)

    def edge_between(p, q):
        if p > q:
            p, q = q, p
        if q == p + 1 and p // w == q // w:
            return 2 * p
        if q == p + w:
            return 2 * p + 1
        return None

    def set_edge(st, e, v, queue):
        cur = st.edge[e]
        if cur == v:
            return
        if cur != -1:
            raise Contradiction
        st.edge[e] = v
        a, b = ends(e)
        queue.append(a)
        queue.append(b)
        if v == 0:
            return
        st.deg[a] += 1
        st.deg[b] += 1
        if st.deg[a] > 2 or st.deg[b] > 2:
            raise Contradiction
        st.on += 1
        oa, ob = st.end[a], st.end[b]
        if oa == b:
            if st.on != ncells:
                raise Contradiction
            return
        st.end[oa], st.end[ob] = ob, oa
        if st.on + 1 != ncells:
            e2 = edge_between(oa, ob)
            if e2 is not None and st.edge[e2] == -1:
                set_edge(st, e2, 0, queue)

    def propagate(st, queue):
        while queue:
            i = queue.pop()
            on = 0
            unknown = []
            for e, _ in nbrs[i]:
                s = st.edge[e]
                if s == 1:
                    on += 1
                elif s == -1:
                    unknown.append(e)
            if on > 2 or on + len(unknown) < 2:
                raise Contradiction
            if unknown and on == 2:
                for e in unknown:
                    set_edge(st, e, 0, queue)
            elif unknown and on + len(unknown) == 2:
                for e in unknown:
                    set_edge(st, e, 1, queue)

    st = LoopState(edge, list(range(n)), [0] * n, 0)
    queue = [i for i in range(n) if trace[i]]
    for i in queue[:]:
        ch = lines[i // w][i % w]
        if ch in SHAPES:
            dirs = {d for _, d in nbrs[i]}
            if not SHAPES[ch] <= dirs:
                raise Contradiction
            for e, d in nbrs[i]:
                set_edge(st, e, 1 if d in SHAPES[ch] else 0, queue)
    propagate(st, queue)

    stack = [st]
    while stack:
        st = stack.pop()
        # Branch on an unknown edge of a path end with the fewest choices.
        best = None
        for i in range(n):
            if trace[i] and st.deg[i] < 2:
                unknown = [e for e, _ in nbrs[i] if st.edge[e] == -1]
                key = (st.deg[i] != 1, len(unknown))
                if best is None or key < best[0]:
                    best = (key, unknown)
                    if key == (False, 2):
                        break
        if best is None:
            break
        e = best[1][0]
        for v in (0, 1):
            child = st.copy()
            try:
                q = []
                set_edge(child, e, v, q)
                propagate(child, q)
            except Contradiction:
                continue
            stack.append(child)
    else:
        raise ValueError("no single loop")

    shapes = {}
    by_dirs = {dirs: ch for ch, dirs in SHAPES.items()}
    for i in range(n):
        if trace[i]:
            dirs = frozenset(d for e, d in nbrs[i] if st.edge[e] == 1)
            shapes[divmod(i, w)] = by_dirs[dirs]
    return shapes


def part2(text: str) -> int:
    return sum(COST[s] * (1 + r + 1000 * c) for (r, c), s in solve_loop(text).items())


def test_part1_example():
    assert part1(EXAMPLE) == 290521
    assert part1(EXAMPLE_SMALL) == 50104
    assert part1(EXAMPLE_LARGE) == 1853455


def test_part2_example():
    assert part2(EXAMPLE) == 662985
    assert part2(EXAMPLE_LARGE) == 2663193
