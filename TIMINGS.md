# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 9.77 ms | 10 ms | 28 ms | 0.19 ms | 0.14 ms | go 0.1.0 | 2026-12-11 |
| 1 | 10 ms | 10 ms | 27 ms | 0.12 ms | 0.06 ms | rust 0.1.0 | 2026-12-11 |
| 2 | 0.13 ms | 0.68 ms | 9.00 ms | 0.11 ms | 0.05 ms | go 0.1.0 | 2026-12-11 |
| 2 | 0.12 ms | 0.48 ms | 7.20 ms | 0.11 ms | 0.06 ms | rust 0.1.0 | 2026-12-11 |
| 3 | 0.72 ms | 31 ms | 40 ms | 0.73 ms | 30 ms | go 0.1.0 | 2026-12-11 |
| 3 | 0.77 ms | 32 ms | 40 ms | 0.22 ms | 7.04 ms | rust 0.1.0 | 2026-12-11 |
| 4 | 1.98 ms | 9.57 ms | 20 ms | 1.80 ms | 9.35 ms | go 0.1.0 | 2026-12-11 |
| 4 | 1.82 ms | 9.69 ms | 18 ms | 0.78 ms | 4.35 ms | rust 0.1.0 | 2026-12-11 |
| 5 | 0.06 ms | 8.51 ms | 17 ms | 0.06 ms | 8.22 ms | go 0.1.0 | 2026-12-11 |
| 5 | 0.06 ms | 5.92 ms | 13 ms | 0.05 ms | 2.98 ms | rust 0.1.0 | 2026-12-11 |
| 6 | 1.22 ms | 1.74 ms | 11 ms | 1.23 ms | 1.75 ms | go 0.1.0 | 2026-12-11 |
| 6 | 0.83 ms | 0.99 ms | 8.50 ms | 0.81 ms | 0.91 ms | rust 0.1.0 | 2026-12-11 |
| 7 | 2.60 ms | 2.59 ms | 13 ms | 2.70 ms | 2.47 ms | go 0.1.0 | 2026-12-11 |
| 7 | 1.65 ms | 1.39 ms | 9.80 ms | 1.61 ms | 1.37 ms | rust 0.1.0 | 2026-12-11 |
| 8 | 0.10 ms | 0.02 ms | 8.00 ms | 0.11 ms | 0.02 ms | go 0.1.0 | 2026-12-11 |
| 8 | 0.07 ms | 0.01 ms | 6.70 ms | 0.07 ms | 0.01 ms | rust 0.1.0 | 2026-12-11 |
| 9 | 66 ms | 45 ms | 120 ms | 66 ms | 45 ms | go 0.1.0 | 2026-12-11 |
| 9 | 58 ms | 36 ms | 105 ms | 6.11 ms | 9.19 ms | rust 0.1.0 | 2026-12-11 |
| 10 | 1.56 ms | 695 ms | 710 ms | 1.57 ms | 682 ms | go 0.1.0 | 2026-12-11 |
| 10 | 1.33 ms | 659 ms | 671 ms | 0.63 ms | 321 ms | rust 0.1.0 | 2026-12-11 |
| 11 | 0.07 ms | 207 ms | 219 ms | 0.07 ms | 203 ms | go 0.1.0 | 2026-12-11 |
| 11 | 0.09 ms | 177 ms | 189 ms | 0.09 ms | 65 ms | rust 0.1.0 | 2026-12-11 |
| 12 | 229 ms | 0.01 ms | 239 ms | 232 ms | 0.01 ms | go 0.1.0 | 2026-12-11 |
| 12 | 209 ms | 0.00 ms | 217 ms | 86 ms | 0.00 ms | rust 0.1.0 | 2026-12-11 |

## Other implementations

Friends' solutions to the same puzzles. "Measured" rows ran on this machine with the same input, timed
like Locus (parsing and solving inside one fresh process, median of several runs) by
`scripts\references.ps1`; their code stays out of this repo (`references.csv` pins where it is).
Rust solutions print both answers from one binary, so they are timed as a whole process (start-up,
reading the input and both parts, already compiled) against the whole `locus run --release`, which
also compiles the `.loc` file.
"Reported" rows are numbers their authors gave, on other machines. The last column compares each with
Locus in release mode (no contracts, like the others); "slower" there means Locus lost.

| Day | Who | Language | Part 1 | Part 2 | Whole run | How | Locus is |
| ---: | --- | --- | ---: | ---: | ---: | --- | --- |
| 1 | Bill | Python 3.14.1 | 1.59 ms | 0.48 ms | - | measured | part 1 12.9x faster, part 2 8.8x faster |
| 1 | nforrester | Rust 1.100.1 | - | - | 7.84 ms | measured | whole run 1.1x faster |
| 2 | Bill | Python 3.14.1 | 0.25 ms | 0.20 ms | - | measured | part 1 2.3x faster, part 2 3.5x faster |
| 2 | nforrester | Rust 1.100.1 | - | - | 7.05 ms | measured | whole run 1.1x faster |
| 3 | Bill | Python 3.14.1 | 6.92 ms | 4.53 s | - | measured | part 1 31.0x faster, part 2 644.0x faster |
| 3 | nforrester | Rust 1.100.1 | - | - | 34 ms | measured | whole run 2.3x faster |
| 4 | Bill | Python 3.14.1 | 3.32 ms | 68 ms | - | measured | part 1 4.3x faster, part 2 15.5x faster |
| 4 | nforrester | Rust 1.100.1 | - | - | 10 ms | measured | whole run 1.2x **slower** |
| 4 | Perry | Python | - | 133 ms | - | reported; part 2 as measured during day 4 (locus PLAN.md); source not on GitHub | part 2 30.6x faster |
| 5 | Bill | Python 3.14.1 | 0.35 ms | 12 ms | - | measured | part 1 6.7x faster, part 2 3.9x faster |
| 5 | nforrester | Rust 1.100.1 | - | - | 13 ms | measured | whole run 1.3x faster |
| 6 | Bill | Python 3.14.1 | 3.53 ms | 4.00 ms | - | measured, answers differ | part 1 4.4x faster, part 2 4.4x faster |
| 6 | nforrester | Rust 1.100.1 | - | - | 9.39 ms | measured | whole run 1.1x faster |
