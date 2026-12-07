//! Advent of Code 2026 day 4.

/// The shortest period `p` such that all legible colors at positions congruent mod `p` agree.
fn min_instructions(code: &[u8]) -> usize {
    (1..=code.len().max(1))
        .find(|&p| {
            (0..p).all(|r| {
                let mut seen = None;
                code[r..].iter().step_by(p).all(|&c| {
                    c == b'?' || *seen.get_or_insert(c) == c
                })
            })
        })
        .unwrap()
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| min_instructions(l.as_bytes()))
        .sum()
}

fn part2(input: &str) -> usize {
    let code: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_instructions(&code)
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
