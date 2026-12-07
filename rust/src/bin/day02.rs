//! Advent of Code 2026 day 2.

const COLORS: &[u8; 6] = b"roygbv";

fn color_index(c: u8) -> usize {
    COLORS
        .iter()
        .position(|&k| k == c)
        .unwrap_or_else(|| panic!("unknown color {:?}", c as char))
}

/// Total distance travelled following `program`, starting at a red waypoint.
fn travel(program: &str) -> usize {
    let mut at = 0;
    let mut total = 0;
    for c in program.bytes().filter(|c| !c.is_ascii_whitespace()) {
        let to = color_index(c);
        total += (to + 5 - at) % 6 + 1;
        at = to;
    }
    total
}

fn part1(input: &str) -> usize {
    travel(input)
}

/// Distance from a waypoint of color `at` to the next one of color `to`.
fn step(at: usize, to: usize) -> usize {
    (to + 5 - at) % 6 + 1
}

/// Total distance when every move takes the remaining instruction that goes furthest.
fn part2(input: &str) -> usize {
    let mut counts = [0usize; 6];
    for c in input.bytes().filter(|c| !c.is_ascii_whitespace()) {
        counts[color_index(c)] += 1;
    }
    let mut at = 0;
    let mut total = 0;
    // The furthest move is to the current color (6), then the color just behind it (5), and so on.
    while let Some(to) = (0..6).map(|back| (at + 6 - back) % 6).find(|&t| counts[t] > 0) {
        total += step(at, to);
        counts[to] -= 1;
        // Once on `to`, the rest of that color are each a full lap.
        total += 6 * counts[to];
        counts[to] = 0;
        at = to;
    }
    total
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
