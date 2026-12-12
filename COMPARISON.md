# Locus against Claude's Python and Rust

Each day from 6 on, three fresh Claude sessions solve the same puzzle with the same model and the same
example-first workflow: one in Locus, one in Python, one in Rust, none seeing another's code
(protocol in [BASELINE.md](BASELINE.md)). Written by `scripts\baseline.ps1`; do not edit by hand.
Days 1-5 were backfilled after their Locus solutions (see BASELINE.md): Locus has no iteration numbers there,
so compare their iteration columns only between Python and Rust.

Iteration (from each language's toolchain log): minutes from the session's start on a part to the first
test run that passed that part's example ("Example"), and to the first run that printed the final
answer ("Answer"). Part 2 counts from when its text arrived. "Total" adds the two answer times. Commands
are test, run and check calls through the wrapper scripts, up to the run that printed both answers;
"Failed" are those that exited with an
error; the mistake columns count compile or syntax errors, failing tests and runtime errors.
"Size" is non-whitespace characters without comments, the example or tests (`scripts\size.py`).

Release speed, on the same input, median of several fresh processes on 13th Gen Intel(R) Core(TM) i5-13600K: part times are inside
the process with parsing included; "Whole run" is the process, which for Locus includes compiling the
`.loc` file and for Python starting CPython; Rust was built with `cargo build --release` beforehand.
Locus's times are `locus run --release` from [TIMINGS.md](TIMINGS.md), on each implementation: its first row
is the Rust implementation, whose Cranelift native tier is what release mode is for, and carries the
session's iteration numbers; the row below it is the Go implementation's VM, for reference only.
The best value of a day is in bold, judged among Locus's Rust implementation, Python and Rust.

| Day | Language | Example 1 | Answer 1 | Example 2 | Answer 2 | Total | Commands | Failed | Compile errors | Failing tests | Runtime errors | Size | Part 1 | Part 2 | Whole run |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | Locus rust 0.1.0 | - | - | - | - | - | - | - | - | - | - | 425 | 0.12 ms | 0.06 ms | **7.00 ms** |
| 1 | Locus go 0.1.0 | | | | | | | | | | | | 0.19 ms | 0.14 ms | 8.50 ms |
| 1 | Python 3.14.1 | 0:09 | 0:11 | 0:06 | 0:07 | **0:18** | **4** | **0** | 0 | 0 | 0 | **287** | 0.30 ms | 0.21 ms | 87 ms |
| 1 | Rust 1.100.1 | 0:13 | 0:16 | 0:09 | 0:12 | 0:28 | **4** | **0** | 0 | 0 | 0 | 569 | **0.07 ms** | **0.05 ms** | 7.10 ms |
| 2 | Locus rust 0.1.0 | - | - | - | - | - | - | - | - | - | - | 794 | 0.11 ms | 0.06 ms | **6.70 ms** |
| 2 | Locus go 0.1.0 | | | | | | | | | | | | 0.11 ms | 0.05 ms | 7.90 ms |
| 2 | Python 3.14.1 | 0:10 | 0:10 | 0:10 | 0:10 | **0:20** | **4** | **0** | 0 | 0 | 0 | **465** | 0.07 ms | 0.05 ms | 86 ms |
| 2 | Rust 1.100.1 | 0:15 | 0:17 | 0:13 | 0:15 | 0:32 | **4** | **0** | 0 | 0 | 0 | 708 | **0.01 ms** | **0.01 ms** | 6.80 ms |
| 3 | Locus rust 0.1.0 | - | - | - | - | - | - | - | - | - | - | **785** | 0.22 ms | 7.04 ms | 15 ms |
| 3 | Locus go 0.1.0 | | | | | | | | | | | | 0.73 ms | 30 ms | 39 ms |
| 3 | Python 3.14.1 | 0:15 | 0:16 | 0:17 | 0:17 | **0:33** | **4** | **0** | 0 | 0 | 0 | 1020 | 1.30 ms | 120 ms | 207 ms |
| 3 | Rust 1.100.1 | 0:20 | 0:20 | 0:18 | 0:18 | 0:38 | **4** | **0** | 0 | 0 | 0 | 952 | **0.08 ms** | **2.55 ms** | **9.50 ms** |
| 4 | Locus rust 0.1.0 | - | - | - | - | - | - | - | - | - | - | 653 | 0.78 ms | 4.35 ms | 12 ms |
| 4 | Locus go 0.1.0 | | | | | | | | | | | | 1.80 ms | 9.35 ms | 19 ms |
| 4 | Python 3.14.1 | 0:11 | 0:11 | 0:09 | 0:09 | **0:20** | **4** | **0** | 0 | 0 | 0 | **372** | 4.12 ms | 3.70 ms | 85 ms |
| 4 | Rust 1.100.1 | 0:15 | 0:18 | 0:11 | 0:14 | 0:32 | **4** | **0** | 0 | 0 | 0 | 443 | **0.17 ms** | **0.16 ms** | **6.40 ms** |
| 5 | Locus rust 0.1.0 | - | - | - | - | - | - | - | - | - | - | 886 | 0.05 ms | **2.98 ms** | **10 ms** |
| 5 | Locus go 0.1.0 | | | | | | | | | | | | 0.06 ms | 8.22 ms | 18 ms |
| 5 | Python 3.14.1 | 0:14 | 0:14 | 0:07 | 0:07 | **0:21** | **4** | **0** | 0 | 0 | 0 | **833** | 0.13 ms | 15 ms | 101 ms |
| 5 | Rust 1.100.1 | 0:26 | 0:29 | 0:13 | 0:16 | 0:45 | **4** | **0** | 0 | 0 | 0 | 1672 | **0.04 ms** | 3.27 ms | 11 ms |
| 6 | Locus rust 0.1.0 | 0:27 | 0:29 | 0:26 | 0:26 | 0:55 | **4** | **0** | 0 | 0 | 0 | **1245** | 0.81 ms | 0.91 ms | 8.90 ms |
| 6 | Locus go 0.1.0 | | | | | | | | | | | | 1.23 ms | 1.75 ms | 12 ms |
| 6 | Python 3.14.1 | 0:18 | 0:20 | 0:25 | 0:27 | **0:47** | **4** | **0** | 0 | 0 | 0 | 1817 | 1.68 ms | 2.39 ms | 92 ms |
| 6 | Rust 1.100.1 | 0:24 | 0:27 | 0:26 | 0:29 | 0:56 | **4** | **0** | 0 | 0 | 0 | 2605 | **0.47 ms** | **0.39 ms** | **8.80 ms** |
| 7 | Locus rust 0.1.0 | 0:31 | 0:33 | 1:23 | 2:23 | 2:56 | 8 | 3 | 3 | 0 | 1 | 3675 | 1.61 ms | **1.37 ms** | **10 ms** |
| 7 | Locus go 0.1.0 | | | | | | | | | | | | 2.70 ms | 2.47 ms | 13 ms |
| 7 | Python 3.14.1 | 0:18 | 0:18 | 1:23 | 1:31 | **1:49** | **6** | **1** | 0 | 0 | 1 | **1667** | 26 ms | 26 ms | 146 ms |
| 7 | Rust 1.100.1 | 0:21 | 0:23 | 0:13 | 2:07 | 2:30 | 10 | 2 | 0 | 0 | 2 | 3434 | **0.40 ms** | 8.62 ms | 17 ms |
| 8 | Locus rust 0.1.0 | 0:21 | 0:23 | 0:14 | 0:14 | 0:37 | 5 | 1 | 2 | 0 | 0 | 911 | 0.07 ms | 0.01 ms | 6.70 ms |
| 8 | Locus go 0.1.0 | | | | | | | | | | | | 0.11 ms | 0.02 ms | 7.60 ms |
| 8 | Python 3.14.1 | 0:20 | 0:23 | 0:08 | 0:08 | **0:31** | **4** | **0** | 0 | 0 | 0 | **621** | 0.14 ms | 0.02 ms | 77 ms |
| 8 | Rust 1.100.1 | 0:31 | 0:33 | 0:08 | 0:08 | 0:41 | **4** | **0** | 0 | 0 | 0 | 1044 | **0.00 ms** | **0.00 ms** | **5.80 ms** |
| 9 | Locus rust 0.1.0 | 0:54 | 0:57 | 2:26 | 2:29 | 3:26 | 9 | 5 | 0 | 15 | 15 | 3808 | **6.11 ms** | 9.19 ms | **24 ms** |
| 9 | Locus go 0.1.0 | | | | | | | | | | | | 66 ms | 45 ms | 121 ms |
| 9 | Python 3.14.1 | 0:30 | 0:33 | 1:00 | 1:02 | **1:35** | **4** | **0** | 0 | 0 | 0 | **3668** | 292 ms | 106 ms | 487 ms |
| 9 | Rust 1.100.1 | 0:34 | 0:36 | 1:19 | 1:22 | 1:58 | 5 | 1 | 0 | 1 | 1 | 5062 | 17 ms | **8.49 ms** | 35 ms |
| 10 | Locus rust 0.1.0 | 0:35 | 0:38 | 0:39 | 0:43 | **1:21** | 5 | **0** | 0 | 0 | 0 | **2169** | 0.63 ms | **321 ms** | **334 ms** |
| 10 | Locus go 0.1.0 | | | | | | | | | | | | 1.57 ms | 682 ms | 697 ms |
| 10 | Python 3.14.1 | 0:37 | 0:40 | 0:32 | 7:22 | 8:02 | 9 | 3 | 3 | 0 | 0 | 2737 | 2.32 ms | 1.06 s | 1.14 s |
| 10 | Rust 1.100.1 | 0:41 | 0:44 | 0:33 | 1:39 | 2:23 | **4** | **0** | 0 | 0 | 0 | 3369 | **0.14 ms** | 53.63 s | 53.64 s |
| 11 | Locus rust 0.1.0 | 0:20 | 0:20 | 0:32 | 0:32 | 0:52 | **4** | **0** | 0 | 0 | 0 | 1806 | 0.09 ms | 65 ms | 75 ms |
| 11 | Locus go 0.1.0 | | | | | | | | | | | | 0.07 ms | 203 ms | 213 ms |
| 11 | Python 3.14.1 | 0:14 | 0:17 | 0:19 | 2:49 | 3:06 | 6 | 1 | 0 | 0 | 0 | **1130** | 0.13 ms | 224 ms | 301 ms |
| 11 | Rust 1.100.1 | 0:23 | 0:24 | 0:23 | 0:24 | **0:48** | **4** | **0** | 0 | 0 | 0 | 2171 | **0.02 ms** | **8.38 ms** | **15 ms** |
| 12 | Locus rust 0.1.0 | 3:07 | 3:10 | - | - | - | 4 | 2 | 2 | 2 | 2 | **2533** | 86 ms | 0.00 ms | 94 ms |
| 12 | Locus go 0.1.0 | | | | | | | | | | | | 232 ms | 0.01 ms | 242 ms |
| 12 | Python 3.14.1 | 2:21 | 2:27 | - | - | - | **2** | **0** | 0 | 0 | 0 | 2764 | 504 ms | 0.00 ms | 592 ms |
| 12 | Rust 1.100.1 | 3:12 | 3:16 | - | - | - | 5 | 1 | 4 | 0 | 0 | 4527 | **36 ms** | **0.00 ms** | **43 ms** |

## All days (6, 7, 8, 9, 10, 11)

Sums over the days where every language reached both answers and was timed. The Go implementation's
row sums only its times, over the same days.

| Language | Total | Commands | Failed | Compile errors | Failing tests | Runtime errors | Size | Part 1 + Part 2 | Whole runs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Locus rust 0.1.0 | 10:07 | 35 | 9 | 5 | 15 | 16 | 13614 | 407 ms | 458 ms |
| Locus go 0.1.0 | | | | | | | | 1.01 s | 1.06 s |
| Python 3.14.1 | 15:50 | 33 | 5 | 3 | 0 | 1 | 11640 | 1.74 s | 2.24 s |
| Rust 1.100.1 | 9:16 | 31 | 3 | 0 | 1 | 3 | 17685 | 53.68 s | 53.72 s |
