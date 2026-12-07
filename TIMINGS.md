# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 46 ms | 45 ms | 100 ms | 0.44 ms | 0.40 ms | go 0.1.0 | 2026-12-06 |
| 2 | 0.28 ms | 1.19 ms | 11 ms | 0.27 ms | 0.21 ms | go 0.1.0 | 2026-12-06 |
| 3 | 2.79 ms | 137 ms | 151 ms | 2.80 ms | 137 ms | go 0.1.0 | 2026-12-06 |
| 4 | 16 ms | 130 ms | 156 ms | 15 ms | 135 ms | go 0.1.0 | 2026-12-06 |
