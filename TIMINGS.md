# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 9.96 ms | 9.91 ms | 29 ms | 0.22 ms | 0.19 ms | go 0.1.0 | 2026-12-07 |
| 1 | 12 ms | 12 ms | 31 ms | 0.14 ms | 0.09 ms | rust 0.1.0 | 2026-12-07 |
| 2 | 0.13 ms | 0.65 ms | 10 ms | 0.11 ms | 0.06 ms | go 0.1.0 | 2026-12-07 |
| 2 | 0.11 ms | 0.47 ms | 7.20 ms | 0.10 ms | 0.06 ms | rust 0.1.0 | 2026-12-07 |
| 3 | 0.81 ms | 59 ms | 70 ms | 0.80 ms | 59 ms | go 0.1.0 | 2026-12-07 |
| 3 | 0.89 ms | 54 ms | 62 ms | 0.89 ms | 54 ms | rust 0.1.0 | 2026-12-07 |
| 4 | 2.29 ms | 11 ms | 23 ms | 2.14 ms | 11 ms | go 0.1.0 | 2026-12-07 |
| 4 | 1.97 ms | 13 ms | 22 ms | 1.77 ms | 12 ms | rust 0.1.0 | 2026-12-07 |
| 5 | 0.07 ms | 8.38 ms | 19 ms | 0.06 ms | 8.37 ms | go 0.1.0 | 2026-12-07 |
| 5 | 0.06 ms | 6.41 ms | 14 ms | 0.05 ms | 6.05 ms | rust 0.1.0 | 2026-12-07 |
| 6 | 1.29 ms | 1.88 ms | 13 ms | 1.30 ms | 1.90 ms | go 0.1.0 | 2026-12-07 |
| 6 | 0.87 ms | 1.25 ms | 9.80 ms | 0.87 ms | 1.23 ms | rust 0.1.0 | 2026-12-07 |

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
| 1 | Bill | Python 3.14.1 | 1.59 ms | 0.48 ms | - | measured | part 1 11.6x faster, part 2 5.4x faster |
| 1 | nforrester | Rust 1.100.1 | - | - | 7.84 ms | measured | whole run 1.2x faster |
| 2 | Bill | Python 3.14.1 | 0.25 ms | 0.20 ms | - | measured | part 1 2.5x faster, part 2 3.3x faster |
| 2 | nforrester | Rust 1.100.1 | - | - | 7.05 ms | measured | whole run 1.0x **slower** |
| 3 | Bill | Python 3.14.1 | 6.92 ms | 4.53 s | - | measured | part 1 7.8x faster, part 2 83.6x faster |
| 3 | nforrester | Rust 1.100.1 | - | - | 34 ms | measured | whole run 1.9x **slower** |
| 4 | Bill | Python 3.14.1 | 3.32 ms | 68 ms | - | measured | part 1 1.9x faster, part 2 5.4x faster |
| 4 | nforrester | Rust 1.100.1 | - | - | 10 ms | measured | whole run 2.1x **slower** |
| 4 | Perry | Python | - | 133 ms | - | reported; part 2 as measured during day 4 (locus PLAN.md); source not on GitHub | part 2 10.6x faster |
| 5 | Bill | Python 3.14.1 | 0.35 ms | 12 ms | - | measured | part 1 6.6x faster, part 2 1.9x faster |
| 5 | nforrester | Rust 1.100.1 | - | - | 13 ms | measured | whole run 1.0x **slower** |
| 6 | nforrester | Rust 1.100.1 | - | - | 9.00 ms | measured | whole run 1.1x **slower** |
