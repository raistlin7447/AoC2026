# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 42 ms | 40 ms | 94 ms | 0.37 ms | 0.33 ms | go 0.1.0 | 2026-12-06 |
| 2 | 0.17 ms | 0.90 ms | 10 ms | 0.16 ms | 0.13 ms | go 0.1.0 | 2026-12-06 |
| 3 | 1.82 ms | 93 ms | 106 ms | 1.84 ms | 92 ms | go 0.1.0 | 2026-12-06 |
| 4 | 6.58 ms | 33 ms | 52 ms | 6.29 ms | 33 ms | go 0.1.0 | 2026-12-06 |
