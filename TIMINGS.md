# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 46 ms | 43 ms | 103 ms | 0.43 ms | 0.39 ms | go 0.1.0 | 2026-12-06 |
| 2 | 0.28 ms | 1.15 ms | 12 ms | 0.26 ms | 0.22 ms | go 0.1.0 | 2026-12-06 |
| 3 | 2.75 ms | 119 ms | 134 ms | 2.76 ms | 118 ms | go 0.1.0 | 2026-12-06 |
| 4 | 9.16 ms | 49 ms | 70 ms | 8.55 ms | 50 ms | go 0.1.0 | 2026-12-06 |
