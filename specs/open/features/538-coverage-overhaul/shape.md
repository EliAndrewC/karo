# 538-coverage-overhaul: Overhaul

**Phase**: design
**Trial**:
**The GM's go**:

No piece goes to a builder but the one task that the `**Trial**:` line names. The GM's go, once they give it, is written on its line as
`<YYYY-MM-DD>, "<their words>"`. `make feature-shape F=538 GATE=1` ends each phase, and reads the table below where it ends the trials.

## The trials, the latest last

| trial | piece | lines | crates | model and effort | tokens | expected minutes | minutes | faults that count | causes |
|---|---|---|---|---|---|---|---|---|---|
| 1 | S3324 | 271 | 17 | Sonnet, the start and the hand-in on Opus | 27.6 M | 1.4 | 101 | 4 | S3400, S3408, S3409, S3410 |

S3324's figures: `specs/open/standalone-tasks/measurements/2026-12-31/S3324-uncovered/results.md`, its tokens from the plan's price. Its expected minutes are those of a
piece of 206 lines in 3 crates, below, since none were worked out for its own 271 lines in 17.

## What a piece should take

Worked out on 2026-12-31, before the next trial, by `step-estimate`: `measurements/2026-12-31/expected-times/reply.md`, where each sum stands whole. A piece of 206 lines, 3 crates.

| step | seconds | the sum |
|---|---|---|
| start | 5 | the folder brought up to date 1, the model's process 2, its first response 2 |
| reading | 8 | two rounds of calls 4, the text taken in 4 |
| writing | 52 | 7,200 tokens at 7.25 s per 1,000 |
| coverage build | 5 to 8 | 3 crates side by side |
| coverage tests | 1.1 | 450 tests 0.3, their counts merged 0.3, the lines listed 0.5 |
| checks | 6 | the lint beside the ordinary tests' build 5, the rest under 1 |
| hand-in | 3 | the message and the calls 2, the commit and the queue 0.5 |
| the piece | 80 to 83, 1.4 minutes | the sum, none of them side by side |

### 538 Questions: Overhaul, design (docs/process/question-lists/overhaul.md)

How to answer: docs/process/question-lists/answering.md. Asked: 1, 2.

1. **Should it be done to all of them, and what will it cost?**
   - **Answer**: <one or two sentences naming what you saw>
2. **What counts as a fault, and when do the trials stop?**
   - **Answer**: <one or two sentences naming what you saw>
