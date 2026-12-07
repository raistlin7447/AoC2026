//! Advent of Code 2026 day 3.

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect()
}

/// Counts axis-aligned squares with a tree at each corner: for every pair of trees in a row,
/// the side is their distance, and the two corners that far below must also be trees.
fn part1(input: &str) -> usize {
    let grid = parse(input);
    let tree = |r: usize, c: usize| grid.get(r).and_then(|row| row.get(c)).copied().unwrap_or(false);
    let mut count = 0;
    for (r, row) in grid.iter().enumerate() {
        let cols: Vec<usize> = (0..row.len()).filter(|&c| row[c]).collect();
        for (i, &a) in cols.iter().enumerate() {
            for &b in &cols[i + 1..] {
                let d = b - a;
                if tree(r + d, a) && tree(r + d, b) {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Counts squares at any rotation. Of a square's four side vectors exactly one has dx > 0 and
/// dy >= 0, so each square is found once from the pair of trees along that side.
fn part2(input: &str) -> usize {
    let grid = parse(input);
    let tree = |x: i64, y: i64| {
        x >= 0
            && y >= 0
            && grid
                .get(y as usize)
                .and_then(|row| row.get(x as usize))
                .copied()
                .unwrap_or(false)
    };
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &t)| t)
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();
    let mut count = 0;
    for &(ax, ay) in &trees {
        for &(bx, by) in &trees {
            let (dx, dy) = (bx - ax, by - ay);
            if dx > 0 && dy >= 0 && tree(bx - dy, by + dx) && tree(ax - dy, ay + dx) {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: [&str; 4] = [
        "#...#\n.....\n.....\n.....\n#...#\n",
        ".#..#\n.....\n.....\n.#..#\n.....\n",
        ".....\n.....\n.##..\n.##..\n.....\n",
        "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n",
    ];

    const TWO: [&str; 4] = [
        "#..#\n.##.\n.##.\n#..#\n",
        "#...#\n.....\n..#.#\n.....\n#.#.#\n",
        "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
        ".##..\n.##.#\n.....\n#.##.\n..##.\n",
    ];

    const FIVE: &str = "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n";

    const EXAMPLE: &str = "#####\n#####\n#####\n#####\n#####\n";

    #[test]
    fn part1_example() {
        for map in ONE {
            assert_eq!(part1(map), 1, "{map}");
        }
        for map in TWO {
            assert_eq!(part1(map), 2, "{map}");
        }
        assert_eq!(part1(FIVE), 5);
        assert_eq!(part1(EXAMPLE), 30);
    }

    const ROTATED_ONE: [&str; 4] = [
        "#...#\n.....\n.....\n.....\n#...#\n",
        ".#...\n....#\n.....\n#....\n...#.\n",
        "..#..\n.....\n#...#\n.....\n..#..\n",
        "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
    ];

    const ROTATED_SIX: [&str; 2] = [
        "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
        "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
    ];

    const ROTATED_FIVE: &str = "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n";

    const FULL7: &str = "#######\n#######\n#######\n#######\n#######\n#######\n#######\n";

    #[test]
    fn part2_example() {
        for map in ROTATED_ONE {
            assert_eq!(part2(map), 1, "{map}");
        }
        for map in ROTATED_SIX {
            assert_eq!(part2(map), 6, "{map}");
        }
        assert_eq!(part2(ROTATED_FIVE), 5);
        assert_eq!(part2(FULL7), 196);
    }
}
