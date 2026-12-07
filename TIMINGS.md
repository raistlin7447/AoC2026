# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K. Default mode (contracts and runtime checks on).

| Day | Part 1 | Part 2 | Whole run | Implementation | Measured |
| ---: | ---: | ---: | ---: | --- | --- |
| 1 | 0.42 ms | 0.40 ms | 11 ms | go 0.1.0 | 2026-12-06 |
| 2 | 0.26 ms | 0.99 ms | 11 ms | go 0.1.0 | 2026-12-06 |
| 3 | 4.10 ms | 594 ms | 623 ms | go 0.1.0 | 2026-12-06 |
