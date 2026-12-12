# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 10 ms | 9.95 ms | 28 ms | 0.19 ms | 0.16 ms | go 0.1.0 | 2026-12-12 |
| 1 | 10 ms | 10 ms | 27 ms | 0.12 ms | 0.05 ms | rust 0.1.0 | 2026-12-12 |
| 2 | 0.13 ms | 0.66 ms | 9.10 ms | 0.11 ms | 0.06 ms | go 0.1.0 | 2026-12-12 |
| 2 | 0.12 ms | 0.48 ms | 6.80 ms | 0.11 ms | 0.05 ms | rust 0.1.0 | 2026-12-12 |
| 3 | 0.76 ms | 32 ms | 41 ms | 0.77 ms | 31 ms | go 0.1.0 | 2026-12-12 |
| 3 | 0.76 ms | 32 ms | 40 ms | 0.22 ms | 6.99 ms | rust 0.1.0 | 2026-12-12 |
| 4 | 2.08 ms | 9.73 ms | 23 ms | 1.82 ms | 9.41 ms | go 0.1.0 | 2026-12-12 |
| 4 | 1.83 ms | 9.65 ms | 19 ms | 0.80 ms | 4.36 ms | rust 0.1.0 | 2026-12-12 |
| 5 | 0.07 ms | 8.46 ms | 17 ms | 0.07 ms | 8.07 ms | go 0.1.0 | 2026-12-12 |
| 5 | 0.06 ms | 5.79 ms | 13 ms | 0.06 ms | 3.02 ms | rust 0.1.0 | 2026-12-12 |
| 6 | 1.24 ms | 1.78 ms | 12 ms | 1.26 ms | 1.80 ms | go 0.1.0 | 2026-12-12 |
| 6 | 0.84 ms | 0.99 ms | 8.50 ms | 0.85 ms | 0.99 ms | rust 0.1.0 | 2026-12-12 |
| 7 | 2.72 ms | 2.63 ms | 14 ms | 2.66 ms | 2.89 ms | go 0.1.0 | 2026-12-12 |
| 7 | 1.61 ms | 1.37 ms | 9.60 ms | 1.61 ms | 1.38 ms | rust 0.1.0 | 2026-12-12 |
| 8 | 0.10 ms | 0.02 ms | 8.50 ms | 0.10 ms | 0.02 ms | go 0.1.0 | 2026-12-12 |
| 8 | 0.06 ms | 0.01 ms | 6.50 ms | 0.07 ms | 0.01 ms | rust 0.1.0 | 2026-12-12 |
| 9 | 68 ms | 47 ms | 125 ms | 67 ms | 47 ms | go 0.1.0 | 2026-12-12 |
| 9 | 58 ms | 37 ms | 103 ms | 7.16 ms | 9.28 ms | rust 0.1.0 | 2026-12-12 |
| 10 | 1.55 ms | 706 ms | 723 ms | 1.56 ms | 694 ms | go 0.1.0 | 2026-12-12 |
| 10 | 1.33 ms | 667 ms | 677 ms | 0.97 ms | 317 ms | rust 0.1.0 | 2026-12-12 |
| 11 | 0.08 ms | 216 ms | 228 ms | 0.07 ms | 213 ms | go 0.1.0 | 2026-12-12 |
| 11 | 0.09 ms | 175 ms | 183 ms | 0.09 ms | 65 ms | rust 0.1.0 | 2026-12-12 |
| 12 | 200 ms | 0.01 ms | 211 ms | 198 ms | 0.01 ms | go 0.1.0 | 2026-12-12 |
| 12 | 192 ms | 0.00 ms | 199 ms | 54 ms | 0.00 ms | rust 0.1.0 | 2026-12-12 |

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
| 1 | Bill | Python 3.14.1 | 1.59 ms | 0.48 ms | - | measured | part 1 12.8x faster, part 2 8.9x faster |
| 1 | nforrester | Rust 1.100.1 | - | - | 7.84 ms | measured | whole run 1.2x faster |
| 2 | Bill | Python 3.14.1 | 0.25 ms | 0.20 ms | - | measured | part 1 2.3x faster, part 2 3.6x faster |
| 2 | nforrester | Rust 1.100.1 | - | - | 7.05 ms | measured | whole run 1.1x faster |
| 3 | Bill | Python 3.14.1 | 6.92 ms | 4.53 s | - | measured | part 1 31.4x faster, part 2 648.4x faster |
| 3 | nforrester | Rust 1.100.1 | - | - | 34 ms | measured | whole run 2.4x faster |
| 4 | Bill | Python 3.14.1 | 3.32 ms | 68 ms | - | measured | part 1 4.1x faster, part 2 15.5x faster |
| 4 | nforrester | Rust 1.100.1 | - | - | 10 ms | measured | whole run 1.2x **slower** |
| 4 | Perry | Python | - | 133 ms | - | reported; part 2 as measured during day 4 (locus PLAN.md); source not on GitHub | part 2 30.5x faster |
| 5 | Bill | Python 3.14.1 | 0.35 ms | 12 ms | - | measured | part 1 6.4x faster, part 2 3.9x faster |
| 5 | nforrester | Rust 1.100.1 | - | - | 13 ms | measured | whole run 1.3x faster |
| 6 | Bill | Python 3.14.1 | 3.53 ms | 4.00 ms | - | measured, answers differ | part 1 4.1x faster, part 2 4.0x faster |
| 6 | nforrester | Rust 1.100.1 | - | - | 9.39 ms | measured | whole run 1.0x faster |
