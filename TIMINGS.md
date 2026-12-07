# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 11 ms | 10 ms | 33 ms | 0.21 ms | 0.20 ms | go 0.1.0 | 2026-12-07 |
| 2 | 0.15 ms | 0.65 ms | 13 ms | 0.13 ms | 0.06 ms | go 0.1.0 | 2026-12-07 |
| 3 | 0.81 ms | 76 ms | 89 ms | 0.81 ms | 75 ms | go 0.1.0 | 2026-12-07 |
| 4 | 4.31 ms | 25 ms | 42 ms | 4.17 ms | 25 ms | go 0.1.0 | 2026-12-07 |
| 5 | 0.06 ms | 8.86 ms | 21 ms | 0.07 ms | 9.27 ms | go 0.1.0 | 2026-12-07 |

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
| 1 | Bill | Python 3.14.1 | 1.59 ms | 0.48 ms | - | measured | part 1 7.7x faster, part 2 2.5x faster |
| 1 | nforrester | Rust 1.100.1 | - | - | 7.84 ms | measured | whole run 1.5x **slower** |
| 2 | Bill | Python 3.14.1 | 0.25 ms | 0.20 ms | - | measured | part 1 1.9x faster, part 2 3.5x faster |
| 2 | nforrester | Rust 1.100.1 | - | - | 7.05 ms | measured | whole run 1.6x **slower** |
| 3 | Bill | Python 3.14.1 | 6.92 ms | 4.53 s | - | measured | part 1 8.5x faster, part 2 60.7x faster |
| 3 | nforrester | Rust 1.100.1 | - | - | 34 ms | measured | whole run 2.6x **slower** |
| 4 | Bill | Python 3.14.1 | 3.32 ms | 68 ms | - | measured | part 1 1.3x **slower**, part 2 2.7x faster |
| 4 | nforrester | Rust 1.100.1 | - | - | 10 ms | measured | whole run 4.2x **slower** |
| 4 | Perry | Python | - | 133 ms | - | reported; part 2 as measured during day 4 (locus PLAN.md); source not on GitHub | part 2 5.2x faster |
| 5 | Bill | Python 3.14.1 | 0.35 ms | 12 ms | - | measured | part 1 5.4x faster, part 2 1.3x faster |
| 5 | nforrester | Rust 1.100.1 | - | - | 13 ms | measured | whole run 1.7x **slower** |
