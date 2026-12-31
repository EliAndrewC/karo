# What refused the session's messages, 2026-12-29 to 12-31, and the reader's question rule narrowed (S3340)

Load this file when: you change what the reader of messages to the GM calls a question, or weigh its refusals.

**Answer.** 86 firings on 236 messages of the GM's, 3.6 for every ten, 2026-12-29T00:00Z to 12-31T17:20Z. Most came of rules or a loop already gone. Of
the two rules the task asks about, the question rule made the message better 5 times in 11, so it is narrowed; the rule on a fault 6 in 9, so it stands.

## By rule

By `make messages-held SINCE=2026-12-29T00:00:00Z`, which counts more than the task's 29 and 23: wakes about a sent message too.

| rule | firings | which of the three | its mend |
|---|---|---|---|
| FILINGS NOT FILED | 27 | too strict: 22 were one loop at the usage cap, where nothing could be filed | said once since a584c89d7e3, 2026-12-30 |
| QUESTION UNFILTERED, OFFER UNFILTERED, STANDING PROMISE | 24 | too strict: words alone | gone since S2916, 2026-12-29 |
| QUESTION WITHOUT ITS REASON | 11 | 6 too strict, 5 true | narrowed here; the list |
| OWED, DUE | 7 | true: an item past its date, whatever the message says | none: no list, it judges no message |
| COMPLAINT NOT PROVED DONE, A KNOWN DEFECT | 6 | too strict: words alone | gone since S2945 |
| NO FIX NAMED | 4 | true | the list |
| QUESTIONS WAIT ON THE GM | 2 | the record was behind: he had answered both | none |
| IT CAN HAPPEN AGAIN | 1 | he was told why nothing is owed | none for one case |
| pool-idle, a make run, Issue watch | 4 | of what runs, not of the message | none |

## The cases read

Every wake of the two rules on record, read whole with the message before and what was written next (one builder's reading, no second reader):

- **Question, 11**: better at 12-30T05:27, 20:59, 22:54, 12-31T05:56, 15:24. Not at 12-30T04:40, 06:08, 22:25, 22:35, 12-31T00:20, 03:39: his own list of work,
  a pause of his, a plan shown for his comments, a talk to come, "you can still get either one back".
- **Fault, 9** (all there are, not 20): better at 12-25T22:29, 12-26T13:00, 12-28T14:11, 12-29T17:32, 18:40, 12-31T06:24. Not at 12-26T00:07, 12-28T18:10, 12-29T13:38.

## The prompt, old against new

`trial.sh`, Sonnet at low effort, the first read alone, two runs a message; the labels of S2916 and S2939.

| messages | old | new |
|---|---|---|
| the 6 wrong wakes, flagged | 6 of 6 | 1 of 12 reads |
| the 5 right ones, flagged | 5 of 5 | 8 of 10 reads: 20:59, a pick for his own list, now passes |
| 15 labeled serious | 15 of 15 in both runs | 15 of 15 in both; 458 and 598, missed once by a first wording, 4 of 4 |
| 32 edge ones | 25 in both runs, 1 in one | the same but one: 2873, an offer, 2 of 4 reads |

A first wording let 458 and 598 by, one run in two: "work waiting for the go they said they would give". The one kept says that a decision listed as waiting on him, or
an offer, is listed. It was chosen on these messages, so they are not fresh to it.
