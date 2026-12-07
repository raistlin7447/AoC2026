//! Advent of Code 2026 day 7.

use std::collections::HashMap;

type Pos = (i64, i64);

/// One instruction: how a location relates to a fixed point or to other locations.
enum Rule<'a> {
    At(Pos),
    From(Pos, &'a str),
    Between(&'a str, &'a str),
}

fn parse_pair(s: &str) -> Pos {
    let (x, y) = s.trim().split_once(',').expect("pair without a comma");
    (x.parse().expect("bad x"), y.parse().expect("bad y"))
}

/// Every instruction, in order: a location may be described more than once.
fn parse(input: &str) -> Vec<(&str, Rule<'_>)> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (name, rest) = line.split_once(" is ").expect("line without 'is'");
            let rule = if let Some(pair) = rest.strip_prefix("at ") {
                Rule::At(parse_pair(pair))
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").expect("between without 'and'");
                Rule::Between(a.trim(), b.trim())
            } else {
                let (delta, base) = rest.split_once(" from ").expect("unknown instruction");
                Rule::From(parse_pair(delta), base.trim())
            };
            (name, rule)
        })
        .collect()
}

/// Treats every instruction as an equation and solves it in whichever direction its known locations
/// allow (an offset backwards, an endpoint from a midpoint), sweeping until `target` is known or a
/// sweep learns nothing.
fn solve(rules: &[(&str, Rule)], target: &str) -> Option<Pos> {
    let mut known: HashMap<&str, Pos> = HashMap::new();
    loop {
        let before = known.len();
        for &(name, ref rule) in rules {
            let me = known.get(name).copied();
            let (who, pos) = match *rule {
                Rule::At(p) => (name, p),
                Rule::From((dx, dy), base) => match (me, known.get(base).copied()) {
                    (None, Some((x, y))) => (name, (x + dx, y + dy)),
                    (Some((x, y)), None) => (base, (x - dx, y - dy)),
                    _ => continue,
                },
                Rule::Between(a, b) => match (me, known.get(a).copied(), known.get(b).copied()) {
                    (None, Some((ax, ay)), Some((bx, by))) => {
                        assert!((ax + bx) % 2 == 0 && (ay + by) % 2 == 0, "{name} is off the grid");
                        (name, ((ax + bx) / 2, (ay + by) / 2))
                    }
                    (Some((mx, my)), Some((ax, ay)), None) => (b, (2 * mx - ax, 2 * my - ay)),
                    (Some((mx, my)), None, Some((bx, by))) => (a, (2 * mx - bx, 2 * my - by)),
                    _ => continue,
                },
            };
            known.entry(who).or_insert(pos);
        }
        if let Some(&p) = known.get(target) {
            return Some(p);
        }
        if known.len() == before {
            return None;
        }
    }
}

fn find(input: &str, name: &str) -> String {
    let (x, y) = solve(&parse(input), name).unwrap_or_else(|| panic!("{name} cannot be found"));
    format!("{x},{y}")
}

fn part1(input: &str) -> String {
    find(input, "SHOVEL")
}

const P: u64 = (1 << 61) - 1;

fn modp(v: i64) -> u64 {
    v.rem_euclid(P as i64) as u64
}

fn mul(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

fn inv(a: u64) -> u64 {
    let (mut base, mut exp, mut acc) = (a, P - 2, 1);
    while exp > 0 {
        if exp & 1 == 1 {
            acc = mul(acc, base);
        }
        base = mul(base, base);
        exp >>= 1;
    }
    acc
}

/// Solves every instruction at once as a linear system (the same one for x and y, so two right-hand
/// sides), by Gauss-Jordan elimination modulo a large prime: exact for integer coordinates. `target` is
/// known when its pivot row has no free variable left in it.
fn solve_linear(rules: &[(&str, Rule)], target: &str) -> Option<Pos> {
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (name, rule) in rules {
        let refs = match *rule {
            Rule::At(_) => vec![],
            Rule::From(_, b) => vec![b],
            Rule::Between(a, b) => vec![a, b],
        };
        for n in std::iter::once(*name).chain(refs) {
            let next = index.len();
            index.entry(n).or_insert(next);
        }
    }
    let n = index.len();
    let mut rows: Vec<Vec<u64>> = rules
        .iter()
        .map(|(name, rule)| {
            let mut row = vec![0; n + 2];
            let mut add = |who: &str, c: i64| {
                let i = index[who];
                row[i] = (row[i] + modp(c)) % P;
            };
            add(name, 1);
            let rhs = match *rule {
                Rule::At(p) => p,
                Rule::From(d, base) => {
                    add(base, -1);
                    d
                }
                Rule::Between(a, b) => {
                    add(name, 1);
                    add(a, -1);
                    add(b, -1);
                    (0, 0)
                }
            };
            row[n] = modp(rhs.0);
            row[n + 1] = modp(rhs.1);
            row
        })
        .collect();

    let mut pivot_of = vec![None; n];
    let mut r = 0;
    for col in 0..n {
        let Some(p) = (r..rows.len()).find(|&i| rows[i][col] != 0) else { continue };
        rows.swap(r, p);
        let scale = inv(rows[r][col]);
        for v in rows[r].iter_mut() {
            *v = mul(*v, scale);
        }
        let pivot = rows[r].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let f = row[col];
            if i == r || f == 0 {
                continue;
            }
            for (v, &pv) in row.iter_mut().zip(&pivot).skip(col) {
                *v = (*v + P - mul(f, pv)) % P;
            }
        }
        pivot_of[col] = Some(r);
        r += 1;
    }

    let t = index[target];
    let row = &rows[pivot_of[t]?];
    if (0..n).any(|c| c != t && row[c] != 0) {
        return None;
    }
    let signed = |v: u64| if v > P / 2 { v as i64 - P as i64 } else { v as i64 };
    Some((signed(row[n]), signed(row[n + 1])))
}

fn part2(input: &str) -> String {
    let (x, y) = solve_linear(&parse(input), "X").expect("X cannot be found");
    format!("{x},{y}")
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    // The example has no X. Its locations still solve forwards, and a location described twice lets
    // the instructions be solved backwards: N from M's midpoint, then Q from R's offset.
    #[test]
    fn part2_example() {
        assert_eq!(find(EXAMPLE, "D"), "10501,13717");
        let backwards = "\
M is between P and N
M is at 10,20
P is at 4,6
R is +1,-1 from Q
R is between N and P
X is +2,+2 from Q
";
        // N = 2*(10,20) - (4,6) = (16,34); R = midpoint(N, P) = (10,20); Q = R - (1,-1) = (9,21).
        assert_eq!(find(backwards, "N"), "16,34");
        assert_eq!(part2(backwards), "11,23");
        assert_eq!(solve_linear(&parse(EXAMPLE), "SHOVEL"), Some((10185, 13797)));
        assert_eq!(solve_linear(&parse(EXAMPLE), "G"), None);
        // Only solvable together: B + C = 2A and B - C = (2,4) give B = (11,22), C = (9,18).
        let together = "A is at 10,20\nA is between B and C\nB is +2,+4 from C\nX is +0,+1 from B\n";
        assert_eq!(solve(&parse(together), "X"), None);
        assert_eq!(part2(together), "11,23");
    }
}
