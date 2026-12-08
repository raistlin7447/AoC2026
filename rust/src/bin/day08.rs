//! Advent of Code 2026 day 8.

struct Params<'a> {
    seed: &'a [u8],
    start: u128,
    len: u128,
}

fn parse(input: &str) -> Params<'_> {
    let mut seed = "";
    let (mut start, mut len) = (0, 0);
    for line in input.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
        if key.contains("seed") {
            seed = value;
        } else if key.contains("start") {
            start = value.parse().unwrap();
        } else if key.contains("length") {
            len = value.parse().unwrap();
        }
    }
    Params { seed: seed.as_bytes(), start, len }
}

/// The letter at 0-based position `p` of the fully extended string. After step n the string has
/// `seed.len() + n(n+1)/2` letters, and step n appends letters n-1 ..= 2n-2 in reverse, so each
/// position maps back to an earlier one until it lands in the seed.
fn letter_at(seed: &[u8], mut p: u128) -> u8 {
    let l0 = seed.len() as u128;
    let len_after = |n: u128| l0 + n * (n + 1) / 2;
    while p >= l0 {
        // Smallest step n whose output covers p.
        let (mut lo, mut hi) = (1u128, 1u128);
        while len_after(hi) <= p {
            hi *= 2;
        }
        while lo < hi {
            let mid = (lo + hi) / 2;
            if len_after(mid) > p { hi = mid } else { lo = mid + 1 }
        }
        let n = lo;
        let k = p - len_after(n - 1);
        p = 2 * n - 2 - k;
    }
    seed[p as usize]
}

fn password(params: &Params) -> String {
    (params.start - 1..params.start - 1 + params.len)
        .map(|p| letter_at(params.seed, p) as char)
        .collect()
}

fn part1(input: &str) -> String {
    password(&parse(input))
}

fn part2(input: &str) -> String {
    let params = parse(input);
    password(&Params { start: params.start + 100_000_000_000_000, ..params })
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    #[test]
    fn extension_matches_example() {
        let full = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        let got: String = (0..full.len() as u128).map(|p| letter_at(b"abcde", p) as char).collect();
        assert_eq!(got, full);
    }
}
