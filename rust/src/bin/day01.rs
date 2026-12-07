//! Advent of Code 2026 day 1.

use std::collections::HashMap;

fn counts(input: &str) -> HashMap<u64, usize> {
    let mut counts = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        *counts.entry(line.parse().expect("bad ID")).or_insert(0) += 1;
    }
    counts
}

/// IDs ordered from most to least common.
fn ranked(input: &str) -> Vec<u64> {
    let mut ranked: Vec<(u64, usize)> = counts(input).into_iter().collect();
    ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked.into_iter().map(|(id, _)| id).collect()
}

fn part1(input: &str) -> u64 {
    ranked(input).iter().take(3).product()
}

fn part2(input: &str) -> u64 {
    ranked(input).iter().rev().take(3).product()
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
