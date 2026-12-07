# Advent of Code 2026

Solutions written in Locus, a language we are building alongside the puzzles. The language lives in
the sibling repo `..\locus`. Add that folder to the session when a puzzle needs a language change.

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
- `scripts/fetch-input.ps1 <day>`: downloads a day's input. It reads the user's AoC session cookie
  from Windows Credential Manager (generic credential `adventofcode-session`), or `$env:AOC_SESSION`.
  Run it yourself, from the PowerShell tool and spelled exactly `.\scripts\fetch-input.ps1 <day>` from
  this folder (the form the user's permission rule allows); it prints neither the cookie nor any
  response body. Never read, print or pass the
  cookie any other way (no `cmdkey`, no credential APIs, no echoing the variable), and never ask the
  user to paste it into the chat. When the script says the cookie was rejected, ask the user to save a
  new one in their own terminal: `cmdkey /generic:adventofcode-session /user:aoc /pass`.

## Solving a day

1. Read `..\locus\spec\REFERENCE.md` and `..\locus\spec\STDLIB.md`. They are the whole language.
2. `.\scripts\locus.ps1 new <day> locus` creates `locus\dayNN\dayNN.loc`, and
   `.\scripts\fetch-input.ps1 <day>` downloads the input (once; it skips a day that already has one).
3. Paste the example into the `const` and write a `test` per example answer before solving.
4. `.\scripts\locus.ps1 test locus\dayNN\dayNN.loc`, then `.\scripts\locus.ps1 run locus\dayNN\dayNN.loc`.
   Give the user the answers to submit. Never submit them yourself. Always go through
   `scripts\locus.ps1` (not the binary directly) while writing a solution, so every mistake is logged.
5. When Locus gets in the way, improve the language rather than contorting the solution. Follow
   `..\locus\CLAUDE.md`, commit the language change there first, then commit the solution here.
   Log the friction in `..\locus\PLAN.md`.
6. Before committing here, run `..\locus\scripts\conformance.ps1 -Extra .\locus` so every earlier
   day still passes.
7. Once the user confirms both answers, record the speed: `.\scripts\timings.ps1 -Day <day>` updates
   `timings.csv` and `TIMINGS.md`, and `.\scripts\drafts.ps1 -Day <day>` updates `drafts.csv` and
   `DRAFTS.md`. Commit them with the day's part 2. Mention the part times (both modes) to the user, and
   the mistakes the log counted. When a code recurs or a fix pointed the wrong way, improve the
   diagnostic in `..\locus` (see `hints.go`) and note it in `..\locus\PLAN.md`'s friction log.
   When a language change could affect speed, rerun `.\scripts\timings.ps1` for all days and commit
   the refresh.
8. When the user shares a friend's solution, add it to `references.csv` (pin the commit) and run
   `.\scripts\references.ps1 -Day <day>`. `timings.ps1` warns wherever another implementation beats
   Locus (release mode); treat that as a reason to make Locus faster (profile with
   `locus run --repeat N --cpuprofile FILE`), and never let a day that was ahead fall behind.

Commit messages name the day: `Day 3: part 1` / `Day 3: part 2`.
