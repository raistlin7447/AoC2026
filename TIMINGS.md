# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 43 ms | 40 ms | 95 ms | 0.38 ms | 0.34 ms | go 0.1.0 | 2026-12-07 |
| 2 | 0.17 ms | 0.85 ms | 12 ms | 0.16 ms | 0.13 ms | go 0.1.0 | 2026-12-07 |
| 3 | 1.57 ms | 84 ms | 97 ms | 1.57 ms | 83 ms | go 0.1.0 | 2026-12-07 |
| 4 | 6.05 ms | 27 ms | 45 ms | 5.72 ms | 27 ms | go 0.1.0 | 2026-12-07 |
| 5 | 0.10 ms | 33 ms | 46 ms | 0.10 ms | 32 ms | go 0.1.0 | 2026-12-07 |
