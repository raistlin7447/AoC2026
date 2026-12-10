//! Advent of Code 2026 day 10.

use std::collections::{HashSet, VecDeque};

struct Region {
    grid: Vec<Vec<u8>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

fn parse(input: &str) -> Vec<Region> {
    input
        .replace("\r\n", "\n")
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let grid: Vec<Vec<u8>> = block.lines().map(|l| l.bytes().collect()).collect();
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (r, row) in grid.iter().enumerate() {
                for (c, &b) in row.iter().enumerate() {
                    match b {
                        b'@' => robots.push((r, c)),
                        b'S' => shelters.push((r, c)),
                        _ => {}
                    }
                }
            }
            Region { grid, robots, shelters }
        })
        .collect()
}

/// Shortest path lengths from `start` to every tile (u32::MAX if unreachable).
fn bfs(grid: &[Vec<u8>], start: (usize, usize)) -> Vec<Vec<u32>> {
    let mut dist = vec![vec![u32::MAX; grid[0].len()]; grid.len()];
    dist[start.0][start.1] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c];
        for (nr, nc) in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
            let open = grid.get(nr).and_then(|row| row.get(nc)).is_some_and(|&b| b != b'#');
            if open && dist[nr][nc] == u32::MAX {
                dist[nr][nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

/// Fewest moves to put every robot in its own shelter. Robots are interchangeable, so whenever one
/// would bump into another they can swap roles; the answer is the min-cost robot/shelter matching.
fn min_moves(region: &Region) -> u64 {
    let cost: Vec<Vec<u64>> = region
        .robots
        .iter()
        .map(|&robot| {
            let dist = bfs(&region.grid, robot);
            region.shelters.iter().map(|&(r, c)| dist[r][c] as u64).collect()
        })
        .collect();
    let n = region.shelters.len();
    // best[mask]: cheapest way to send the first popcount(mask) robots to the shelters in mask.
    let mut best = vec![u64::MAX; 1 << n];
    best[0] = 0;
    for mask in 0..(1usize << n) {
        let robot = mask.count_ones() as usize;
        if best[mask] == u64::MAX || robot >= cost.len() {
            continue;
        }
        for (s, &c) in cost[robot].iter().enumerate() {
            if mask & (1 << s) == 0 && c != u32::MAX as u64 {
                let next = mask | (1 << s);
                best[next] = best[next].min(best[mask] + c);
            }
        }
    }
    (0..1usize << n)
        .filter(|m| m.count_ones() as usize == cost.len())
        .map(|m| best[m])
        .min()
        .unwrap()
}

fn part1(input: &str) -> u64 {
    parse(input).iter().map(min_moves).product()
}

/// Fewest broadcast instructions that leave every robot on a shelter at once. Each robot lives in a
/// walled-off area of its own, so robots never meet; the search runs over the joint positions.
fn min_broadcast(region: &Region) -> u64 {
    let grid = &region.grid;
    let (h, w) = (grid.len(), grid[0].len());
    // Number each robot's reachable tiles, and tabulate where each tile leads in each direction.
    let mut moves: Vec<Vec<[u32; 4]>> = Vec::new();
    let mut shelter: Vec<Vec<bool>> = Vec::new();
    let mut owner = vec![vec![usize::MAX; w]; h];
    for (i, &robot) in region.robots.iter().enumerate() {
        let dist = bfs(grid, robot);
        let tiles: Vec<(usize, usize)> =
            (0..h).flat_map(|r| (0..w).map(move |c| (r, c))).filter(|&(r, c)| dist[r][c] != u32::MAX).collect();
        let mut index = vec![vec![u32::MAX; w]; h];
        // The robot's own tile is number 0.
        let mut order = vec![robot];
        order.extend(tiles.iter().copied().filter(|&t| t != robot));
        for (k, &(r, c)) in order.iter().enumerate() {
            assert_eq!(owner[r][c], usize::MAX, "two robots share an area");
            owner[r][c] = i;
            index[r][c] = k as u32;
        }
        moves.push(
            order
                .iter()
                .map(|&(r, c)| {
                    let step = |nr: usize, nc: usize| if index[nr][nc] == u32::MAX { index[r][c] } else { index[nr][nc] };
                    [step(r - 1, c), step(r + 1, c), step(r, c - 1), step(r, c + 1)]
                })
                .collect(),
        );
        shelter.push(order.iter().map(|&(r, c)| grid[r][c] == b'S').collect());
    }
    let bits = moves.iter().map(|m| usize::BITS - (m.len() - 1).leading_zeros()).max().unwrap().max(1);
    assert!(bits as usize * moves.len() <= 128, "joint state does not fit in a u128");
    let mask = (1u128 << bits) - 1;
    let n = moves.len();
    let done = |state: u128| (0..n).all(|i| shelter[i][((state >> (bits as usize * i)) & mask) as usize]);

    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    let mut steps = 0;
    loop {
        if frontier.iter().any(|&s| done(s)) {
            return steps;
        }
        assert!(!frontier.is_empty(), "no way to shelter every robot");
        let mut next = Vec::new();
        for &state in &frontier {
            for dir in 0..4 {
                let mut moved = 0u128;
                for i in 0..n {
                    let at = ((state >> (bits as usize * i)) & mask) as usize;
                    moved |= (moves[i][at][dir] as u128) << (bits as usize * i);
                }
                if seen.insert(moved) {
                    next.push(moved);
                }
            }
        }
        frontier = next;
        steps += 1;
    }
}

fn part2(input: &str) -> u64 {
    parse(input).iter().map(min_broadcast).product()
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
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
";

    #[test]
    fn part1_example() {
        let regions = parse(EXAMPLE);
        let each: Vec<u64> = regions.iter().map(min_moves).collect();
        assert_eq!(each, vec![28, 36, 48]);
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn part2_example() {
        let regions = parse(EXAMPLE);
        let each: Vec<u64> = regions.iter().map(min_broadcast).collect();
        assert_eq!(each, vec![21, 16, 34]);
        assert_eq!(part2(EXAMPLE), 21 * 16 * 34);
    }
}
