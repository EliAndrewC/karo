# S3144: what builders carry from decision history pages

PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred

**Figures.** Measured 2026-12-30 with a scratch script over the builder transcripts (not kept; its rules are below).

## Which cases

All 166 finished Opus builder sessions started 2026-12-29T19:23Z to 2026-12-30T22:15Z in the `b*` and `light*` trees (finished: a
call naming `builder-done`). Left out: unfinished sessions, Sonnet builders, sub-agents, attached CLAUDE.md files, system prompt.

## What is counted

A result's weight is its characters times the turns after it arrived ("carried"). The total is every tool result of those
sessions, 1,575 million character-turns. A "history call" is a Bash or Read call whose command or path names a decision's
`history.md` or `history/` file, an append alone left out. "History text" is the result lines (25 characters or more) equal to a
line of a history page in today's tree, so a line cut short or since changed is missed.

## Figures

- History calls: 667 in 136 sessions, 7.1% of carried results (S3140: 8.2% on 20 of 142). 96% of that weight is calls that
  also printed other things. 4.9 million characters, of which 1.12 million are history lines.
- History text, all calls: 2.6% of carried. In history calls 1.6%, `make plan-section` prints 0.71%, `make rule-history` 0.07%,
  other calls 0.19%.
- By day: 7.98% (12-29, 86 sessions), 6.32% (12-30, 80). A session's history calls: 439,250 character-turns at the middle,
  7.9 million at most (7% of the history total).
- Why: 116 of 166 sessions write a history entry, all 116 among the 136 that read one; 95% of history-call weight is in
  sessions that write one.
- `tail` of a history page (the form of the last entry, before appending): 122 calls in 88 sessions, 2.3% of carried whole call,
  0.6% history text, 2,309 history characters a call at the middle.
- Told `WHERE TO WRITE` (S2955, 51 sessions): 1.16 such tails a session, against 0.57 untold. The two groups are different
  tasks, so this shows the tails go on, not that the block causes them. The block gives the place and no form of an entry.
- What first named the page (the script's rule, not checked by eye), share of history-call weight: a `make plan-section` print 24%
  and 15% more where it said `history.md` without the page; another output or file 30% and 14%; an instruction page or CLAUDE.md 9%;
  a refusal 4%; `make rule-history` 2%.
- Three of the counted calls, read by hand: `sed -n 200,260p` of EXPENSIVE_RUN_NOT_REPEATED's history after two source files;
  `tail -75` of FILING_STRAIGHT_TO_DEVELOP's after its card; `cat` of RUST_FORMATTED_ON_COMMIT's card, why, history and
  ident.json. All three print history, each with other pages.

## Levers

| lever | bound, of carried results | taken |
|---|---|---|
| `WHERE TO WRITE` prints the entry's form, so no tail | 0.6% history text (2.3% whole call, which also prints other things) | filed, S3147 |
| `make rule-history` a line an entry, pages pointing to it | `make rule-history` prints are 0.07% history text; past 6,000 bytes it already prints heading and `Reopens` | declined: pages' pointers are 9% of history-call weight (0.6% of carried), and most reads are to write |
| `make plan-section` prints less history | 0.71% | not filed: S3143 measures the plan section's prints |

Not measured: the turns a shorter read would cost. 0.6% is about 57,000 character-turns a session, 17,000 token-turns at 3.3
characters a token (GUESS, S2536).
