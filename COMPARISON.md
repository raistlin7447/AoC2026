# Locus against Claude's Python and Rust

Each day from 6 on, three fresh Claude sessions solve the same puzzle with the same model and the same
example-first workflow: one in Locus, one in Python, one in Rust, none seeing another's code
(protocol in [BASELINE.md](BASELINE.md)). Written by `scripts\baseline.ps1`; do not edit by hand.
Days 1-5 have no baseline: their Locus solutions came first, so any later session would know the approach.

Iteration (from each language's toolchain log): minutes from the session's start on a part to the first
test run that passed that part's example ("Example"), and to the first run that printed the final
answer ("Answer"). Part 2 counts from when its text arrived. "Total" adds the two answer times. Commands
are test, run and check calls through the wrapper scripts; "Failed" are those that exited with an
error; the mistake columns count compile or syntax errors, failing tests and runtime errors.
"Size" is non-whitespace characters without comments, the example or tests (`scripts\size.py`).

Release speed, on the same input, median of several fresh processes on 13th Gen Intel(R) Core(TM) i5-13600K: part times are inside
the process with parsing included; "Whole run" is the process, which for Locus includes compiling the
`.loc` file and for Python starting CPython; Rust was built with `cargo build --release` beforehand.
The best value of a day is in bold.

| Day | Language | Example 1 | Answer 1 | Example 2 | Answer 2 | Total | Commands | Failed | Compile errors | Failing tests | Runtime errors | Size | Part 1 | Part 2 | Whole run |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |

No day has baselines yet: day 6 is the first.
