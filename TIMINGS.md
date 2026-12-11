# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 9.96 ms | 10 ms | 28 ms | 0.20 ms | 0.16 ms | go 0.1.0 | 2026-12-10 |
| 1 | 10 ms | 10 ms | 27 ms | 0.13 ms | 0.06 ms | rust 0.1.0 | 2026-12-10 |
| 2 | 0.13 ms | 0.69 ms | 8.90 ms | 0.11 ms | 0.05 ms | go 0.1.0 | 2026-12-10 |
| 2 | 0.12 ms | 0.50 ms | 7.20 ms | 0.11 ms | 0.06 ms | rust 0.1.0 | 2026-12-10 |
| 3 | 0.74 ms | 32 ms | 41 ms | 0.73 ms | 31 ms | go 0.1.0 | 2026-12-10 |
| 3 | 0.76 ms | 32 ms | 40 ms | 0.23 ms | 7.04 ms | rust 0.1.0 | 2026-12-10 |
| 4 | 1.95 ms | 9.43 ms | 20 ms | 1.79 ms | 9.25 ms | go 0.1.0 | 2026-12-10 |
| 4 | 1.82 ms | 9.56 ms | 18 ms | 0.80 ms | 4.35 ms | rust 0.1.0 | 2026-12-10 |
| 5 | 0.07 ms | 8.12 ms | 16 ms | 0.07 ms | 8.05 ms | go 0.1.0 | 2026-12-10 |
| 5 | 0.06 ms | 5.85 ms | 13 ms | 0.06 ms | 3.06 ms | rust 0.1.0 | 2026-12-10 |
| 6 | 1.28 ms | 1.74 ms | 11 ms | 1.24 ms | 1.72 ms | go 0.1.0 | 2026-12-10 |
| 6 | 0.85 ms | 1.07 ms | 8.60 ms | 0.85 ms | 1.06 ms | rust 0.1.0 | 2026-12-10 |
| 7 | 2.68 ms | 2.56 ms | 14 ms | 2.77 ms | 2.54 ms | go 0.1.0 | 2026-12-10 |
| 7 | 1.63 ms | 1.40 ms | 9.50 ms | 1.64 ms | 1.41 ms | rust 0.1.0 | 2026-12-10 |
| 8 | 0.11 ms | 0.02 ms | 7.90 ms | 0.11 ms | 0.02 ms | go 0.1.0 | 2026-12-10 |
| 8 | 0.07 ms | 0.01 ms | 6.30 ms | 0.07 ms | 0.01 ms | rust 0.1.0 | 2026-12-10 |
| 9 | 68 ms | 47 ms | 125 ms | 68 ms | 47 ms | go 0.1.0 | 2026-12-10 |
| 9 | 58 ms | 37 ms | 103 ms | 7.30 ms | 12 ms | rust 0.1.0 | 2026-12-10 |
| 10 | 1.58 ms | 1.46 s | 1.47 s | 1.60 ms | 1.43 s | go 0.1.0 | 2026-12-10 |
| 10 | 1.35 ms | 644 ms | 655 ms | 0.96 ms | 379 ms | rust 0.1.0 | 2026-12-10 |
| 11 | 0.07 ms | 221 ms | 234 ms | 0.07 ms | 221 ms | go 0.1.0 | 2026-12-11 |
| 11 | 0.09 ms | 192 ms | 201 ms | 0.09 ms | 131 ms | rust 0.1.0 | 2026-12-11 |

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
| 1 | Bill | Python 3.14.1 | 1.59 ms | 0.48 ms | - | measured | part 1 12.0x faster, part 2 7.8x faster |
| 1 | nforrester | Rust 1.100.1 | - | - | 7.84 ms | measured | whole run 1.2x faster |
| 2 | Bill | Python 3.14.1 | 0.25 ms | 0.20 ms | - | measured | part 1 2.3x faster, part 2 3.5x faster |
| 2 | nforrester | Rust 1.100.1 | - | - | 7.05 ms | measured | whole run 1.1x faster |
| 3 | Bill | Python 3.14.1 | 6.92 ms | 4.53 s | - | measured | part 1 29.9x faster, part 2 643.7x faster |
| 3 | nforrester | Rust 1.100.1 | - | - | 34 ms | measured | whole run 2.2x faster |
| 4 | Bill | Python 3.14.1 | 3.32 ms | 68 ms | - | measured | part 1 4.2x faster, part 2 15.5x faster |
| 4 | nforrester | Rust 1.100.1 | - | - | 10 ms | measured | whole run 1.2x **slower** |
| 4 | Perry | Python | - | 133 ms | - | reported; part 2 as measured during day 4 (locus PLAN.md); source not on GitHub | part 2 30.6x faster |
| 5 | Bill | Python 3.14.1 | 0.35 ms | 12 ms | - | measured | part 1 6.2x faster, part 2 3.8x faster |
| 5 | nforrester | Rust 1.100.1 | - | - | 13 ms | measured | whole run 1.3x faster |
| 6 | Bill | Python 3.14.1 | 3.53 ms | 4.00 ms | - | measured, answers differ | part 1 4.2x faster, part 2 3.8x faster |
| 6 | nforrester | Rust 1.100.1 | - | - | 9.39 ms | measured | whole run 1.1x faster |
