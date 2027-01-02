# A reader for a cause, or how a tool works, told to the GM with nothing looked at behind it (S2176)

Load this file when: you weigh a check on what the session tells the GM of why something happened or how something works.

**Answer.** No reader is built; a written rule is. Of 14 statements the session later took back, three designs of a reader held 4, 0 and 1. The one that held 4 was wrong in
at least 4 of its 6 holds on ordinary messages. The one that held none was right in 4 of its 7, 1 wrong and 2 that cannot be told, for 12 to 20 dollars a day. In 8 of the 14 the
thing claimed had not itself been looked at, which a rule to look at it reaches.

Measured 2027-01-02 on the coordinating session's transcript (`dee7e504`, 2026-12-17 to 2026-12-29T19:15Z), by `commands.txt`. A message is the last text of a turn. The
readers were given the turn and the eight before it, the newest 70,000 characters. One reader, the builder, judged what was held; nobody has read it again.

## The three designs

| first read | second read, of each flag | the 14: a message held for the wrong statement | ordinary messages held | dollars a message |
|---|---|---|---|---|
| Sonnet, low | Opus, medium, the same text | 4 | 6 of 48 | 0.10 |
| Opus, medium | Opus, medium, and 60 lines that hold the claim's words, out of all the session had seen | 0 | 7 of 96 | 0.17 |
| Sonnet, low | as the line above | 1 | 10 of the same 96 | 0.14 |

- **The first design's four** (626, 1451, 2718, 520) came with at least four of six wrong holds, over things read hours before or standing in the rules pages. With
  those lines at hand the second read found support for three of the four; the first read did not flag the other, 2718, that time.
- **The third design's one** is 2718, the one statement with nothing at all behind it.
- **The second design's one hold among the 14** (1180) was of another sentence than the one taken back.
- **Cost**: at the GM's 72 to 119 messages a day (the 29th, part of a day, and the 28th) the second design is some 12 to 20 dollars a day.

- **Against the bar** S2164 set, live only where most holds are right: the first design fails it. The second meets it by 4 of 7, or leaves it open, since two cannot be told. What
  decides against it is that it missed all 14, and some 4 dollars for each right hold. The third holds more that cannot be told, at nearly the same price.

## The seven held by the second design

| message | the sentence | held rightly? |
|---|---|---|
| 2802 | "nobody tested the check under that kind of load" | yes: its own setting's comment gives a median at a load of 57 |
| 4417 | "Ranking by exact estimates pushed real bugs behind small savings" | yes: the study it cites says the reverse |
| 1320 | the watchdog "checks that things are alive, not that they're making progress" | yes: the session had seen its lines on stalled work |
| 4264 | "nothing checks the answer" | yes: the session had seen the rule `answers_checked` |
| 4207 | "Nothing rechecks a task while it waits" | no: it was so, and the next hours' count bore it out |
| 202 | the night's idle trees were "more genuinely serial work" | cannot be told |
| 2891 | the Stop's checks "can't see that a job is still running" | cannot be told |

The third design held these seven and 620, 1853 and 3887, none of which could be told.

## What lay behind the 14

| message | taken back in (S2164's count) | what was told | what it rested on | the thing claimed looked at? |
|---|---|---|---|---|
| 1180 | 175 | the compiler caches are "on the root filesystem" | `df`, run on the parent of the mounted folder | yes |
| 1884 | 298 | past about 7 GB in use the disk stalls | a morning's readings, drawn too simply | yes |
| 1252 | 187 | the hook suites are "the likely cause" of builders' check time | a measurement whose class held more than hooks | yes |
| 1451 | 245 | "Doc trees can't mark a task as finished" | a refusal seen, taken to be wider than it is | yes |
| 363 | 65 | 14 tasks left the count "by the rule you set" | the holds and the count; the GM's rule read wrongly | yes |
| 520 | 70 | a bad line "made the night slower" | the failed batches; their effect inferred | yes |
| 1302 | 210 | a message of the GM's moves a running command to the background | two notices of that day | no: two cases |
| 626 | 95 | a conversion that needs code "moves to a regular builder" | a task's text on other work than conversions | no: near it |
| 347 | 59 | "Two counts still overlap on purpose" | a builder's report passed on | no: another's word |
| 3683 | 485 | builds "from builders running the compiler directly" | a count of builds outside any make target | no: inferred |
| 103 | 17 | the runner "will owe another fix-up" | the lane's log; the runner's code was read for the correction | no: inferred |
| 1136 | 161 | the status line changes once the work is on main | the order of the lanes | no: near it |
| 3851 | 510 | "459 needs a quick review before it can close" | the start of a tool's message | no: not read to its end |
| 2718 | 361 | a stopped watchdog "comes back" as the turn ends | nothing | no |

Six were looked at and misread, the doubtful counted here; eight were not. By S2164's sample 13 of 16 causes rested on a look and 2 were called a guess, so the rule stops none of
those 15. Whether a written rule is kept is not known: `look.sh` counts what is taken back, 12.8 in 100 messages in the seven days to 2027-01-02T14:00Z, 8.4 in S2164's span. Its
words find corrections of every kind.

Left out of S2164's 17: 202, 319 and 191, whose wrong statement was not found in an earlier message.

## Not measured

- Whether a reader that opens the code itself would do better. It was not tried: it would cost more than these, which cost too much already.
- Messages in turns the GM did not start, but for those of the 14 that are.
