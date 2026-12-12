//! Advent of Code 2026 day 12.
//!
//! Every room's doors sit at the middle of its four walls, so a room expanded L times is again a block
//! with four "main" doors at the middle of its sides. Each block type gets, per level, the distances
//! between its main doors, from its west side to each main door, from each main door to its east side,
//! and from its west side to its east side; the next level runs Dijkstra over the n x n grid of
//! sub-blocks, crossing between neighbours through their main doors.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

const INF: u64 = u64::MAX / 4;
// Door order: north, east, south, west.
const N: usize = 0;
const E: usize = 1;
const S: usize = 2;
const W: usize = 3;

struct Schematic {
    n: usize,
    names: Vec<u8>,
    recursive: Vec<Vec<usize>>, // per room, n*n room indices
    mundane: Vec<Vec<u8>>,      // per room, n*n cells
}

fn parse(input: &str) -> Schematic {
    let lines: Vec<&str> = input.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
    let n = lines[1].len();
    let mut names = Vec::new();
    let mut rec_text = Vec::new();
    let mut mundane = Vec::new();
    for block in lines.chunks(1 + 2 * n) {
        names.push(block[0].as_bytes()[6]);
        rec_text.push(block[1..=n].concat().into_bytes());
        mundane.push(block[n + 1..].concat().into_bytes());
    }
    let mut index = [usize::MAX; 256];
    for (i, &c) in names.iter().enumerate() {
        index[c as usize] = i;
    }
    let recursive = rec_text.iter().map(|g| g.iter().map(|&c| index[c as usize]).collect()).collect();
    Schematic { n, names, recursive, mundane }
}

impl Schematic {
    fn room(&self, name: u8) -> usize {
        self.names.iter().position(|&c| c == name).expect("room exists")
    }

    fn doors(&self) -> [(usize, usize); 4] {
        let (n, m) = (self.n, self.n / 2);
        [(0, m), (m, n - 1), (n - 1, m), (m, 0)]
    }
}

#[derive(Clone, Copy)]
struct Summary {
    door: [[u64; 4]; 4], // between main doors
    from_west: [u64; 4], // from any west-side opening to each main door
    to_east: [u64; 4],   // from each main door to any east-side opening
    across: u64,         // from the west side to the east side
}

fn mundane_summary(s: &Schematic, cells: &[u8]) -> Summary {
    let n = s.n;
    let doors = s.doors();
    for &(r, c) in &doors {
        assert_eq!(cells[r * n + c], b'.', "door off the middle");
    }
    let mut door = [[INF; 4]; 4];
    for (a, &(r, c)) in doors.iter().enumerate() {
        let mut dist = vec![INF; n * n];
        dist[r * n + c] = 0;
        let mut queue = VecDeque::from([(r, c)]);
        while let Some((r, c)) = queue.pop_front() {
            let d = dist[r * n + c];
            let steps = [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)];
            for (nr, nc) in steps {
                if nr < n && nc < n && cells[nr * n + nc] == b'.' && dist[nr * n + nc] == INF {
                    dist[nr * n + nc] = d + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
        for (b, &(r, c)) in doors.iter().enumerate() {
            door[a][b] = dist[r * n + c];
        }
    }
    let from_west = door[W];
    let to_east = std::array::from_fn(|d| door[d][E]);
    Summary { door, from_west, to_east, across: door[W][E] }
}

/// Dijkstra over the n x n sub-blocks' main doors, node = (row * n + col) * 4 + door.
fn dijkstra(n: usize, subs: &[Summary], starts: &[(usize, u64)]) -> Vec<u64> {
    let mut dist = vec![INF; n * n * 4];
    let mut heap = BinaryHeap::new();
    for &(node, d) in starts {
        if d < dist[node] {
            dist[node] = d;
            heap.push(Reverse((d, node)));
        }
    }
    while let Some(Reverse((d, node))) = heap.pop() {
        if d > dist[node] {
            continue;
        }
        let (cell, door) = (node / 4, node % 4);
        let (r, c) = (cell / n, cell % n);
        let mut relax = |next: usize, cost: u64| {
            if cost < INF && d + cost < dist[next] {
                dist[next] = d + cost;
                heap.push(Reverse((d + cost, next)));
            }
        };
        for other in 0..4 {
            relax(cell * 4 + other, subs[cell].door[door][other]);
        }
        let neighbour = match door {
            N if r > 0 => Some(((r - 1) * n + c) * 4 + S),
            E if c + 1 < n => Some((r * n + c + 1) * 4 + W),
            S if r + 1 < n => Some(((r + 1) * n + c) * 4 + N),
            W if c > 0 => Some((r * n + c - 1) * 4 + E),
            _ => None,
        };
        if let Some(next) = neighbour {
            relax(next, 1);
        }
    }
    dist
}

fn expand(s: &Schematic, prev: &[Summary], room: usize) -> Summary {
    let (n, m) = (s.n, s.n / 2);
    let subs: Vec<Summary> = s.recursive[room].iter().map(|&g| prev[g]).collect();
    let subs = &subs[..];
    let main = [m * 4 + N, (m * n + n - 1) * 4 + E, ((n - 1) * n + m) * 4 + S, (m * n) * 4 + W];
    let mut door = [[INF; 4]; 4];
    for a in 0..4 {
        let dist = dijkstra(n, subs, &[(main[a], 0)]);
        for b in 0..4 {
            door[a][b] = dist[main[b]];
        }
    }
    let west: Vec<(usize, u64)> =
        (0..n).flat_map(|r| (0..4).map(move |d| ((r * n) * 4 + d, subs[r * n].from_west[d]))).collect();
    let from_w = dijkstra(n, subs, &west);
    let east: Vec<(usize, u64)> = (0..n)
        .flat_map(|r| (0..4).map(move |d| ((r * n + n - 1) * 4 + d, subs[r * n + n - 1].to_east[d])))
        .collect();
    let to_e = dijkstra(n, subs, &east);
    let across = east.iter().map(|&(node, t)| from_w[node].saturating_add(t)).min().unwrap().min(INF);
    Summary {
        door,
        from_west: main.map(|x| from_w[x]),
        to_east: main.map(|x| to_e[x]),
        across,
    }
}

/// Fewest steps across the map: room `start` in recursive mode, `expansions` times expanded.
fn fewest_steps(s: &Schematic, start: u8, expansions: usize) -> u64 {
    let mut level: Vec<Summary> = s.mundane.iter().map(|cells| mundane_summary(s, cells)).collect();
    for _ in 0..=expansions {
        level = (0..s.names.len()).map(|room| expand(s, &level, room)).collect();
    }
    level[s.room(start)].across
}

/// Builds the whole map and runs BFS from its left column: only for small maps.
#[allow(dead_code)]
fn brute_force(s: &Schematic, start: u8, expansions: usize) -> u64 {
    let n = s.n;
    let mut grid = s.recursive[s.room(start)].clone();
    let mut size = n;
    for _ in 0..expansions {
        let big = size * n;
        let mut next = vec![0; big * big];
        for r in 0..big {
            for c in 0..big {
                next[r * big + c] = s.recursive[grid[(r / n) * size + c / n]][(r % n) * n + c % n];
            }
        }
        grid = next;
        size = big;
    }
    let side = size * n;
    let open = |r: usize, c: usize| s.mundane[grid[(r / n) * size + c / n]][(r % n) * n + c % n] == b'.';
    let mut dist = vec![u32::MAX; side * side];
    let mut queue = VecDeque::new();
    for r in 0..side {
        if open(r, 0) {
            dist[r * side] = 0;
            queue.push_back((r, 0));
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r * side + c];
        if c == side - 1 {
            return d as u64;
        }
        let steps = [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)];
        for (nr, nc) in steps {
            if nr < side && nc < side && dist[nr * side + nc] == u32::MAX && open(nr, nc) {
                dist[nr * side + nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    INF
}

fn part1(input: &str) -> u64 {
    fewest_steps(&parse(input), b'T', 8)
}

fn part2(_input: &str) -> usize {
    0
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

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
"#;

    #[test]
    fn part1_example() {
        let s = parse(EXAMPLE);
        assert_eq!(fewest_steps(&s, b'T', 0), 40);
        assert_eq!(brute_force(&s, b'T', 0), 40);
        for k in 1..4 {
            assert_eq!(fewest_steps(&s, b'T', k), brute_force(&s, b'T', k), "expansions {k}");
        }
        assert_eq!(part1(EXAMPLE), 19472200);
    }
}
