# Advent of Code 2026

Solutions written in [Locus](../locus), a small language built alongside this year's puzzles.

```powershell
..\locus\scripts\build.ps1                          # build the compiler once (bin\go\locus.exe)
.\scripts\locus.ps1 new 1 locus                     # locus\day01\day01.loc from a template
cmdkey /generic:adventofcode-session /user:aoc /pass  # once: save your AoC session cookie (prompts)
.\scripts\fetch-input.ps1 1                         # download day 1's input with it
.\scripts\locus.ps1 test locus\day01\day01.loc      # example tests
.\scripts\locus.ps1 run locus\day01\day01.loc       # answers for your input
.\scripts\timings.ps1 -Day 1                       # record how fast each part runs
```

Set `$env:LOCUS` to use a different implementation of the language, such as `..\locus\bin\rust\locus.exe`.

Run times for every day are in [TIMINGS.md](TIMINGS.md), beside friends' solutions to the same puzzles
(`references.csv`, measured by `scripts\references.ps1`). [DRAFTS.md](DRAFTS.md) counts the mistakes
made while writing each day (compile errors, failing tests), from day 5 on.

From day 6 on, fresh Claude sessions also solve each puzzle in Python and in Rust under the same protocol,
without seeing the Locus solution, so Locus can be compared with what an LLM writes today: time to the
example and final answers, toolchain commands and mistakes, solution size, and release-mode speed.
[BASELINE.md](BASELINE.md) is the protocol (`scripts\py.ps1`, `scripts\rs.ps1`) and
[COMPARISON.md](COMPARISON.md) the results (`scripts\baseline.ps1`).

Puzzle inputs and puzzle text are not committed, as Advent of Code asks.
