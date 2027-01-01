# Which stops of make builder-checks for a test naming no rule could be told ahead (2027-01-01, S2765)

`python3 -I ahead.py 2026-12-31T00:00:00 2027-01-01T13:00:00`, over the builders' transcripts: 2,038 runs of `make builder-checks` in 516
sessions. 11.6 sessions in 100 had a run refused for a test naming no rule; 7.8 runs in 100 stopped before compiling, for any cause.

| the 64 runs refused for such a test | runs |
|---|---|
| every test named had been written when the session last ran `make rust-test` | 27 |
| `make rust-test` had run, and a test named was not seen written by then | 19 |
| no `make rust-test` before | 18 |

So a word at the end of `make rust-test` reaches at least 27 of the 64, and would leave some 7 sessions in 100. By `reds.py` of
`2026-12-27/s2221-check-reds/` the sessions refused were 34 of 241 on 2026-12-29 (from 03:00Z), 18 of 136 on 2026-12-30.

The question took 2.2, 1.4 and 1.2 s on this tree, a setting planted that cites nothing, which it named.

Bounds: a test is taken as written where its name stands in the words of an earlier tool call, so one written by a script whose text the call
does not hold counts as not seen. A name cut short in what the builder printed does too.
