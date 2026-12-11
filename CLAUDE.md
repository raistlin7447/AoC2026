# Advent of Code 2026

Solutions written in Locus, a language we are building alongside the puzzles. The language lives in
the sibling repo `..\locus`. Add that folder to the session when a puzzle needs a language change.

From day 6 on, two more fresh sessions solve each puzzle in Python and in Rust, as a baseline for Locus
(BASELINE.md). If you are one of them, follow BASELINE.md and your brief, not "Solving a day" below.

## Layout

- `locus/dayNN/dayNN.loc`: the solution, with the puzzle's example in a `const` and `test` blocks
  that check the example answers.
- `locus/dayNN/dayNN_input.txt`: the user's puzzle input. It is gitignored because AoC asks that
  inputs are not published.
- `scripts/locus.ps1`: runs the toolchain (`$env:LOCUS`, else `..\locus\bin\go\locus.exe`) and logs
  every diagnostic, failing test and runtime error to `.locus-log.jsonl` (gitignored).
- `scripts/drafts.ps1 [-Day N]`: counts those mistakes per day into `drafts.csv` and `DRAFTS.md`.
- `scripts/timings.ps1 [-Day N]`: measures each day's parts (median of 5 runs), in default and `--release`
  mode, into `TIMINGS.md`.
- `references.csv`: friends' solutions to compare speed with (repo, path, pinned commit), or times they
  reported. `scripts/references.ps1 [-Day N]` fetches them into `.references\` (gitignored; never commit
  their code), runs each part in fresh processes on our input, checks their answers match ours, and writes
  `reference-timings.csv`; `TIMINGS.md` then compares them with Locus. Python and Rust have runners.
  A Rust row names a Cargo project's `src/bin` file and the `input_path` it reads; it is built with
  `cargo build --release` (Rust is installed through rustup) and timed as a whole process.
- `python/dayNN/dayNN.py`, `rust/src/bin/dayNN.rs` (one Cargo project in `rust/`): the Python and Rust
  baselines (BASELINE.md), run through `scripts/py.ps1` and `scripts/rs.ps1`, which log like `locus.ps1`
  to `.py-log.jsonl` and `.rs-log.jsonl`. `scripts/baseline.ps1 [-Day N]` compares the three languages'
  iteration (time to example and final answers, commands, mistakes), size and release speed in
  `baseline.csv` and `COMPARISON.md`. Locus's release speed there comes from `timings.csv`: the Rust
  binary's (its native tier is what `--release` is for), judged against the baselines, with Go's beside it;
  `-RenderOnly` refreshes it after new timings without re-measuring anything.
  `puzzles/dayNN.md` (gitignored) holds the puzzle text for them.
- `scripts/fetch-input.ps1 <day>`: downloads a day's input. It reads the user's AoC session cookie
  from Windows Credential Manager (generic credential `adventofcode-session`), or `$env:AOC_SESSION`.
  Run it yourself, from the PowerShell tool and spelled exactly `.\scripts\fetch-input.ps1 <day>` from
  this folder (the form the user's permission rule allows); it prints neither the cookie nor any
  response body. Never read, print or pass the
  cookie any other way (no `cmdkey`, no credential APIs, no echoing the variable), and never ask the
  user to paste it into the chat. When the script says the cookie was rejected, ask the user to save a
  new one in their own terminal: `cmdkey /generic:adventofcode-session /user:aoc /pass`.

## Solving a day

0. First command, before anything else: `.\scripts\locus.ps1 start <day>` (and `start <day> 2` first thing
   when part 2's text arrives). Then save the puzzle text with `.\scripts\fetch-input.ps1 <day> -Puzzle` (again after part 1 is
   accepted, for part 2) and start the Python and
   Rust baseline sessions with the brief in BASELINE.md ("Running a day with baselines"), or propose them
   if the user has not asked for them. Pass on part 2 and AoC's verdicts to them as that section says.
1. Read `..\locus\spec\REFERENCE.md` and `..\locus\spec\STDLIB.md`. They are the whole language.
2. `.\scripts\locus.ps1 new <day> locus` creates `locus\dayNN\dayNN.loc`, and
   `.\scripts\fetch-input.ps1 <day>` downloads the input (once; it skips a day that already has one).
3. Paste the example into the `const` and write a `test` per example answer (`part1_example`,
   `part2_example`) before solving and before the first test run.
4. `.\scripts\locus.ps1 test locus\dayNN\dayNN.loc`, then `.\scripts\locus.ps1 run locus\dayNN\dayNN.loc`.
   Give the user the answers to submit. Never submit them yourself. Always go through
   `scripts\locus.ps1` (not the binary directly) while writing a solution, so every mistake is logged.
5. When Locus gets in the way, improve the language rather than contorting the solution. Follow
   `..\locus\CLAUDE.md`: a language change lands in both the Go and the Rust implementation, commit it
   there first, then commit the solution here. Log the friction in `..\locus\PLAN.md`.
6. Before committing here, run `..\locus\scripts\conformance.ps1 -Extra .\locus, ..\AoC2025\locus` with each binary (the
   second time with `-Locus ..\locus\bin\rust\locus.exe`) so every earlier day still passes in both.
7. Once the user confirms both answers, record the speed with both implementations:
   `.\scripts\timings.ps1 -Day <day>` with Go's binary, then again with `$env:LOCUS` set to
   `..\locus\bin\rust\locus.exe`, updates `timings.csv` and `TIMINGS.md`; and
   `.\scripts\drafts.ps1 -Day <day>` updates `drafts.csv` and `DRAFTS.md`. Once both baselines have the answers, `.\scripts\baseline.ps1 -Day <day>` updates
   `baseline.csv` and `COMPARISON.md`. Commit them with the day's part 2. Mention the part times (both
   modes) to the user, and the mistakes the log counted. When a code recurs or a fix pointed the wrong
   way, improve the diagnostic in `..\locus` (see `hints.go` and `hints.rs`) and note it in
   `..\locus\PLAN.md`'s friction log.
   When a language change could affect speed, rerun `.\scripts\timings.ps1` for all days, with both
   binaries, and commit the refresh.
8. Reflect, once `COMPARISON.md` has the day (the baselines are committed, so reading them no longer
   affects the timings). Read `python\dayNN\dayNN.py`, `rust\src\bin\dayNN.rs` and the day's rows in
   `COMPARISON.md`, `TIMINGS.md` and `DRAFTS.md`, and compare them with the Locus solution, against
   both goals in `..\locus\spec\DESIGN.md`:
   - Iteration: where Python or Rust said something shorter or more directly (an idiom, a builtin, a
     pattern), where Locus needed more commands or mistakes, and what Locus's spec or diagnostics
     could have spared.
   - Speed: where either baseline is faster, why (algorithm, data structure, or interpreter cost),
     measured on the same algorithm where possible (profile Go with `locus run --repeat N --cpuprofile FILE`,
     Rust with `..\locus\scripts\profile.ps1 [-Lines] run FILE --release --repeat N`).
     Look at both implementations: Go's VM, and Rust's VM with its native tier
     (`LOCUS_NATIVE_STATS=1` shows what compiled and which instructions still fall back).
   Report a ranked list of concrete changes to the language, stdlib, diagnostics or compiler/VM, each
   with its evidence and expected gain, and log the findings in `..\locus\PLAN.md`'s friction log.
   Implement only what the user picks; each change follows `..\locus\CLAUDE.md` and lands in both
   implementations. To save tokens, give each picked change bigger than a few tool calls (a builtin, a
   VM or native-tier change, anything that needs a build) its own fresh session in `..\locus`, with a
   brief that carries the evidence; do only doc lines and one-line fixes in the day's session.
   Rank by what helps an LLM writing Locus first: Locus is an LLM-first language. A solution in
   another language is evidence, never code to copy into Locus.
9. When the user shares a friend's solution, add it to `references.csv` (pin the commit) and run
   `.\scripts\references.ps1 -Day <day>`. `timings.ps1` warns wherever another implementation beats
   Locus (release mode); treat that as a reason to make Locus faster (profile with
   `locus run --repeat N --cpuprofile FILE`, or `..\locus\scripts\profile.ps1` for Rust), and never let a
   day that was ahead fall behind.

Commit messages name the day: `Day 3: part 1` / `Day 3: part 2`. Commit after each part, but don't push
then: push once per day, after step 7's commit. Run the push as its own command, a bare `git push` from the
repo's folder, never chained after `git commit` or with `-C`: only that form can run without the user's
approval, and a push that waits for them stalls a run while they are away.
