//! Advent of Code 2026 day 5: Rhythmic Factory.

use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split('[')
        .skip(1)
        .map(|chunk| {
            let label = chunk.split(']').next().unwrap().trim();
            if label == "oct" {
                Button::Oct
            } else if label == "bksp" {
                Button::Bksp
            } else if let Some(n) = label.strip_prefix('*') {
                Button::Mul(n.parse().unwrap())
            } else if let Some(n) = label.strip_prefix('/') {
                Button::Div(n.parse().unwrap())
            } else if let Some((a, b)) = label.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                label.parse::<u128>().unwrap_or_else(|_| panic!("unknown button [{label}]"));
                Button::Append(label.to_string())
            }
        })
        .collect()
}

fn from_digits(s: &str) -> u128 {
    if s.is_empty() {
        0
    } else {
        s.parse().unwrap_or_else(|_| panic!("value {s} overflows"))
    }
}

fn press(value: u128, button: &Button) -> u128 {
    match button {
        Button::Append(a) => {
            if value == 0 {
                from_digits(a)
            } else {
                from_digits(&format!("{value}{a}"))
            }
        }
        Button::Mul(a) => value.checked_mul(*a).expect("product overflows"),
        Button::Div(a) => value / a,
        Button::Replace(a, b) => from_digits(&value.to_string().replace(a.as_str(), b)),
        Button::Oct => from_digits(&format!("{value:o}")),
        Button::Bksp => value / 10,
    }
}

/// Every value reachable from 0 within `presses` presses (unbounded if `None`), where a press
/// that would make the value exceed `max` does nothing.
fn reachable(buttons: &[Button], presses: Option<usize>, max: u128) -> HashSet<u128> {
    let mut seen = HashSet::from([0u128]);
    let mut frontier = vec![0u128];
    let mut depth = 0;
    while !frontier.is_empty() && presses.is_none_or(|p| depth < p) {
        depth += 1;
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let w = press(v, b);
                if w <= max && seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn part1(input: &str) -> u128 {
    reachable(&parse(input), Some(3), u128::MAX).into_iter().sum()
}

fn part2(input: &str) -> u128 {
    reachable(&parse(input), None, 9999).into_iter().sum()
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
