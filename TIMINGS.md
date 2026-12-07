# Timings

Median of several runs per day, measured with `scripts\timings.ps1` and written there; do not edit by hand.
Part times are the time spent inside `part1` / `part2` on the real input. "Whole run" is the full
`locus run` process: start-up, compiling the file, reading the input and both parts.

Machine: 13th Gen Intel(R) Core(TM) i5-13600K.

Default mode has contracts and runtime type checks on. Release mode is `locus run --release`, with
both off. The gap between them is what the checks cost.

| Day | Part 1 | Part 2 | Whole run | Part 1 (release) | Part 2 (release) | Implementation | Measured |
| ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| 1 | 47 ms | 45 ms | 104 ms | 0.42 ms | 0.40 ms | go 0.1.0 | 2026-12-06 |
| 2 | 0.27 ms | 1.21 ms | 13 ms | 0.25 ms | 0.22 ms | go 0.1.0 | 2026-12-06 |
| 3 | 4.33 ms | 588 ms | 616 ms | 3.99 ms | 566 ms | go 0.1.0 | 2026-12-06 |
