//! Advent of Code 2026 day 9: deduce damaged traces on a grid by constraint propagation.

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

/// Each trace shape: its character, the directions it connects to, and its base print time.
const SHAPES: [(u8, u8, u64); 6] = [
    (b'|', N | S, 2),
    (b'-', E | W, 3),
    (b'F', S | E, 5),
    (b'7', S | W, 7),
    (b'L', N | E, 11),
    (b'J', N | W, 13),
];

const ALL: u8 = 0b11_1111;

/// Returns, per cell, the set of shapes (a bitmask over SHAPES) still possible; 0 for obstructions.
fn solve(input: &str) -> Vec<Vec<u8>> {
    let grid: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
    let h = grid.len();
    let mut dom: Vec<Vec<u8>> = grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|&c| match c {
                    b'#' => 0,
                    b'.' => ALL,
                    _ => 1 << SHAPES.iter().position(|s| s.0 == c).expect("unknown tile"),
                })
                .collect()
        })
        .collect();

    // The union and intersection of the connection masks of the shapes in a domain.
    let conns = |d: u8| -> (u8, u8) {
        let (mut any, mut all) = (0u8, 0b1111u8);
        for (i, s) in SHAPES.iter().enumerate() {
            if d & (1 << i) != 0 {
                any |= s.1;
                all &= s.1;
            }
        }
        if d == 0 { (0, 0) } else { (any, all) }
    };
    let dirs: [(u8, u8, isize, isize); 4] = [(N, S, -1, 0), (E, W, 0, 1), (S, N, 1, 0), (W, E, 0, -1)];

    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..h {
            for c in 0..dom[r].len() {
                let d = dom[r][c];
                if d == 0 {
                    continue;
                }
                let mut nd = d;
                for &(dir, back, dr, dc) in &dirs {
                    let (rr, cc) = (r as isize + dr, c as isize + dc);
                    let neighbour = if rr < 0 || cc < 0 {
                        0
                    } else {
                        dom.get(rr as usize).and_then(|row| row.get(cc as usize)).copied().unwrap_or(0)
                    };
                    let (any, all) = conns(neighbour);
                    for (i, s) in SHAPES.iter().enumerate() {
                        let has = s.1 & dir != 0;
                        if (has && any & back == 0) || (!has && all & back != 0) {
                            nd &= !(1 << i);
                        }
                    }
                }
                if nd != d {
                    dom[r][c] = nd;
                    changed = true;
                }
            }
        }
    }
    dom
}

fn part1(input: &str) -> u64 {
    let dom = solve(input);
    let mut total = 0;
    for (r, row) in dom.iter().enumerate() {
        for (c, &d) in row.iter().enumerate() {
            if d.count_ones() == 1 {
                let base = SHAPES[d.trailing_zeros() as usize].2;
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

const UNKNOWN: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

/// The fixed board: cells are `r * w + c`; each edge joins two adjacent non-obstruction cells.
struct Board {
    w: usize,
    /// Number of non-obstruction cells, which is also the number of edges in the full loop.
    n: usize,
    open: Vec<bool>,
    /// The edge leaving each cell in direction N, E, S, W.
    cell_edges: Vec<[Option<usize>; 4]>,
    ends: Vec<(usize, usize)>,
}

const DIR_BITS: [u8; 4] = [N, E, S, W];

/// Search state: each edge's state, and for each path endpoint the other end of its path.
#[derive(Clone)]
struct State {
    edge: Vec<u8>,
    other: Vec<usize>,
    on: usize,
}

impl State {
    fn degree(&self, b: &Board, i: usize) -> usize {
        b.cell_edges[i].iter().flatten().filter(|&&e| self.edge[e] == ON).count()
    }

    fn set(&mut self, b: &Board, e: usize, s: u8, queue: &mut Vec<usize>) -> bool {
        let cur = self.edge[e];
        if cur == s {
            return true;
        }
        if cur != UNKNOWN {
            return false;
        }
        let (x, y) = b.ends[e];
        if s == ON && (self.degree(b, x) >= 2 || self.degree(b, y) >= 2) {
            return false;
        }
        self.edge[e] = s;
        queue.push(x);
        queue.push(y);
        if s == OFF {
            return true;
        }
        self.on += 1;
        let (ex, ey) = (self.other[x], self.other[y]);
        if ex == y {
            // Closing a loop: only allowed when it is the whole circuit.
            return self.on == b.n;
        }
        self.other[ex] = ey;
        self.other[ey] = ex;
        // Joining the new path's two ends would close a loop too early.
        if self.on + 1 < b.n {
            if let Some(&e2) = b.cell_edges[ex].iter().flatten().find(|&&e2| {
                let (p, q) = b.ends[e2];
                e2 != e && ((p == ex && q == ey) || (p == ey && q == ex))
            }) {
                return self.set(b, e2, OFF, queue);
            }
        }
        true
    }

    fn propagate(&mut self, b: &Board, mut queue: Vec<usize>) -> bool {
        while let Some(i) = queue.pop() {
            let es: Vec<usize> = b.cell_edges[i].iter().flatten().copied().collect();
            let on = es.iter().filter(|&&e| self.edge[e] == ON).count();
            let unknown = es.iter().filter(|&&e| self.edge[e] == UNKNOWN).count();
            if on > 2 || on + unknown < 2 {
                return false;
            }
            if unknown > 0 && (on == 2 || on + unknown == 2) {
                let s = if on == 2 { OFF } else { ON };
                for &e in &es {
                    if self.edge[e] == UNKNOWN && !self.set(b, e, s, &mut queue) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// An unknown edge to branch on, preferring one at a path end with the fewest choices.
    fn pick(&self, b: &Board) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for i in (0..b.open.len()).filter(|&i| b.open[i]) {
            let unk: Vec<usize> =
                b.cell_edges[i].iter().flatten().copied().filter(|&e| self.edge[e] == UNKNOWN).collect();
            if unk.is_empty() {
                continue;
            }
            let score = if self.degree(b, i) == 1 { unk.len() } else { 10 + unk.len() };
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, unk[0]));
            }
        }
        best.map(|(_, e)| e)
    }
}

fn search(b: &Board, mut st: State, queue: Vec<usize>) -> Option<State> {
    if !st.propagate(b, queue) {
        return None;
    }
    let Some(e) = st.pick(b) else {
        return (st.on == b.n).then_some(st);
    };
    for s in [ON, OFF] {
        let mut next = st.clone();
        let mut q = Vec::new();
        if next.set(b, e, s, &mut q) {
            if let Some(done) = search(b, next, q) {
                return Some(done);
            }
        }
    }
    None
}

fn part2(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
    let (h, w) = (grid.len(), grid[0].len());
    let open: Vec<bool> = grid.iter().flat_map(|row| row.iter().map(|&c| c != b'#')).collect();
    let mut cell_edges = vec![[None; 4]; h * w];
    let mut ends = Vec::new();
    for r in 0..h {
        for c in 0..w {
            let i = r * w + c;
            if !open[i] {
                continue;
            }
            if c + 1 < w && open[i + 1] {
                cell_edges[i][1] = Some(ends.len());
                cell_edges[i + 1][3] = Some(ends.len());
                ends.push((i, i + 1));
            }
            if r + 1 < h && open[i + w] {
                cell_edges[i][2] = Some(ends.len());
                cell_edges[i + w][0] = Some(ends.len());
                ends.push((i, i + w));
            }
        }
    }
    let board = Board { w, n: open.iter().filter(|&&o| o).count(), open, cell_edges, ends };
    let mut st = State { edge: vec![UNKNOWN; board.ends.len()], other: (0..h * w).collect(), on: 0 };
    let mut queue: Vec<usize> = (0..h * w).filter(|&i| board.open[i]).collect();
    for (i, &ch) in grid.iter().flat_map(|row| row.iter()).enumerate() {
        let Some(shape) = SHAPES.iter().find(|s| s.0 == ch) else { continue };
        for (d, &bit) in DIR_BITS.iter().enumerate() {
            let want = if shape.1 & bit != 0 { ON } else { OFF };
            match board.cell_edges[i][d] {
                Some(e) => assert!(st.set(&board, e, want, &mut queue), "contradictory input"),
                None => assert!(want == OFF, "trace leads off the board"),
            }
        }
    }
    let st = search(&board, st, queue).expect("no single loop");
    let mut total = 0;
    for i in (0..board.open.len()).filter(|&i| board.open[i]) {
        let mask = DIR_BITS
            .iter()
            .zip(board.cell_edges[i])
            .filter(|(_, e)| e.is_some_and(|e| st.edge[e] == ON))
            .fold(0, |m, (&bit, _)| m | bit);
        let shape = SHAPES.iter().find(|s| s.1 == mask).expect("cell not on the loop");
        let (r, c) = (i / board.w, i % board.w);
        total += shape.2 * (1 + r as u64 + 1000 * c as u64);
    }
    total
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const TINY: &str = "\
F-7
|#|
L-J
";

    const LARGER: &str = "\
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
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 290521);
        assert_eq!(part1(TINY), 50104);
        assert_eq!(part1(LARGER), 1853455);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 662985);
        assert_eq!(part2(TINY), 50104);
        assert_eq!(part2(LARGER), 2663193);
    }
}
