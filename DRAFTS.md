# First drafts

What went wrong while each solution was being written, counted by `scripts\drafts.ps1` from the
toolchain log that `scripts\locus.ps1` keeps; do not edit by hand. "Commands" are `check`, `test` and
`run` calls through that script. A failing test is an example answer that did not match yet, or a
test that hit a runtime error. Codes are in `..\locus\spec\errors.md`.

| Day | Commands | Failed | Compile errors | Failing tests | Runtime errors | Codes |
| ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 5 | 13 | 0 | 0 | 0 | 0 |  |
| 6 | 6 | 0 | 0 | 0 | 0 |  |
| 7 | 8 | 3 | 3 | 0 | 1 | E-NAME-UNDEFINED; E-RT-KEY; E-PARSE-PATTERN; E-MATCH-NONEXHAUSTIVE |
| 8 | 5 | 1 | 2 | 0 | 0 | E-TYPE-MISMATCH x2 |
| 9 | 9 | 5 | 0 | 15 | 15 | E-RT-UNWRAP x15 |
| 10 | 5 | 0 | 0 | 0 | 0 |  |
| 11 | 5 | 0 | 0 | 0 | 0 |  |
| 12 | 4 | 2 | 2 | 2 | 2 | E-RT-ASSERT x2; E-TYPE-OPERAND x2 |
