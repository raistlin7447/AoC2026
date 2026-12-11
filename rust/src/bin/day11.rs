//! Advent of Code 2026 day 11.

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Clone, Copy)]
enum Cond {
    Always,
    Less(i64),
    Greater(i64),
}

#[derive(Clone, Copy)]
struct Instr {
    op: Op,
    cond: Cond,
}

fn parse_line(line: &str) -> Instr {
    let rest = line.strip_prefix("acc = ").expect("instruction starts with 'acc = '");
    let (expr, cond) = match rest.split_once(" if acc ") {
        Some((expr, c)) => {
            let (sym, val) = c.split_at(1);
            let y: i64 = val.trim().parse().expect("condition value");
            let cond = match sym {
                "<" => Cond::Less(y),
                ">" => Cond::Greater(y),
                _ => panic!("bad condition {c}"),
            };
            (expr, cond)
        }
        None => (rest, Cond::Always),
    };
    let op = if let Some(x) = expr.strip_prefix("acc + ") {
        Op::Add(x.trim().parse().expect("add value"))
    } else if let Some(x) = expr.strip_suffix(" - acc") {
        Op::Sub(x.trim().parse().expect("sub value"))
    } else {
        panic!("bad expression {expr}")
    };
    Instr { op, cond }
}

fn parse(input: &str) -> Vec<Instr> {
    input.lines().filter(|l| !l.trim().is_empty()).map(parse_line).collect()
}

fn execute(program: &[Instr], mut acc: i64) -> i64 {
    for ins in program {
        let run = match ins.cond {
            Cond::Always => true,
            Cond::Less(y) => acc < y,
            Cond::Greater(y) => acc > y,
        };
        if run {
            acc = match ins.op {
                Op::Add(x) => acc + x,
                Op::Sub(x) => x - acc,
            };
        }
    }
    acc
}

fn part1(input: &str) -> i64 {
    execute(&parse(input), 2026)
}

/// Sorted, disjoint, merged inclusive intervals.
fn normalize(mut v: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    v.retain(|&(lo, hi)| lo <= hi);
    v.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

fn clip(set: &[(i64, i64)], lo: i64, hi: i64) -> impl Iterator<Item = (i64, i64)> + '_ {
    set.iter().map(move |&(a, b)| (a.max(lo), b.min(hi))).filter(|&(a, b)| a <= b)
}

/// The accumulator values before `ins` that lead to a value in `after`.
fn preimage(ins: Instr, after: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let inverse = after.iter().map(|&(lo, hi)| match ins.op {
        Op::Add(x) => (lo - x, hi - x),
        Op::Sub(x) => (x - hi, x - lo),
    });
    let v = match ins.cond {
        Cond::Always => inverse.collect(),
        Cond::Less(y) => {
            let ran: Vec<_> = inverse.collect();
            clip(&ran, i64::MIN, y - 1).chain(clip(after, y, i64::MAX)).collect()
        }
        Cond::Greater(y) => {
            let ran: Vec<_> = inverse.collect();
            clip(&ran, y + 1, i64::MAX).chain(clip(after, i64::MIN, y)).collect()
        }
    };
    normalize(v)
}

fn part2(input: &str) -> i64 {
    let program = parse(input);
    let start = program.iter().rev().fold(vec![(2026, 2026)], |set, &ins| preimage(ins, &set));
    start.iter().map(|&(lo, hi)| hi - lo + 1).sum()
}

fn main() {
    aoc::run(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
