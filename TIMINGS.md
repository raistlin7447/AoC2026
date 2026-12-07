# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 9.94 ms | 9.89 ms | 29 ms | 0.21 ms | 0.18 ms | go 0.1.0 | 2026-12-07 |
| 1 | 13 ms | 13 ms | 32 ms | 0.15 ms | 0.10 ms | rust 0.1.0 | 2026-12-07 |
| 2 | 0.13 ms | 0.64 ms | 9.30 ms | 0.11 ms | 0.05 ms | go 0.1.0 | 2026-12-07 |
| 2 | 0.11 ms | 0.50 ms | 7.40 ms | 0.10 ms | 0.06 ms | rust 0.1.0 | 2026-12-07 |
| 3 | 0.75 ms | 59 ms | 69 ms | 0.76 ms | 59 ms | go 0.1.0 | 2026-12-07 |
| 3 | 0.88 ms | 52 ms | 61 ms | 0.89 ms | 52 ms | rust 0.1.0 | 2026-12-07 |
| 4 | 2.28 ms | 11 ms | 22 ms | 2.15 ms | 11 ms | go 0.1.0 | 2026-12-07 |
| 4 | 1.98 ms | 12 ms | 22 ms | 1.79 ms | 13 ms | rust 0.1.0 | 2026-12-07 |
| 5 | 0.06 ms | 8.14 ms | 17 ms | 0.07 ms | 8.34 ms | go 0.1.0 | 2026-12-07 |
| 5 | 0.06 ms | 6.36 ms | 14 ms | 0.06 ms | 6.10 ms | rust 0.1.0 | 2026-12-07 |
| 6 | 1.31 ms | 1.85 ms | 12 ms | 1.28 ms | 1.89 ms | go 0.1.0 | 2026-12-07 |
| 6 | 0.87 ms | 1.26 ms | 9.50 ms | 0.87 ms | 1.27 ms | rust 0.1.0 | 2026-12-07 |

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
| 1 | Bill | Python 3.14.1 | 1.59 ms | 0.48 ms | - | measured | part 1 10.6x faster, part 2 4.9x faster |
| 1 | nforrester | Rust 1.100.1 | - | - | 7.84 ms | measured | whole run 1.2x faster |
| 2 | Bill | Python 3.14.1 | 0.25 ms | 0.20 ms | - | measured | part 1 2.5x faster, part 2 3.2x faster |
| 2 | nforrester | Rust 1.100.1 | - | - | 7.05 ms | measured | whole run 1.0x **slower** |
| 3 | Bill | Python 3.14.1 | 6.92 ms | 4.53 s | - | measured | part 1 7.8x faster, part 2 86.8x faster |
| 3 | nforrester | Rust 1.100.1 | - | - | 34 ms | measured | whole run 1.8x **slower** |
| 4 | Bill | Python 3.14.1 | 3.32 ms | 68 ms | - | measured | part 1 1.9x faster, part 2 5.4x faster |
| 4 | nforrester | Rust 1.100.1 | - | - | 10 ms | measured | whole run 2.1x **slower** |
| 4 | Perry | Python | - | 133 ms | - | reported; part 2 as measured during day 4 (locus PLAN.md); source not on GitHub | part 2 10.6x faster |
| 5 | Bill | Python 3.14.1 | 0.35 ms | 12 ms | - | measured | part 1 6.2x faster, part 2 1.9x faster |
| 5 | nforrester | Rust 1.100.1 | - | - | 13 ms | measured | whole run 1.0x **slower** |
| 6 | nforrester | Rust 1.100.1 | - | - | 9.00 ms | measured | whole run 1.0x **slower** |
