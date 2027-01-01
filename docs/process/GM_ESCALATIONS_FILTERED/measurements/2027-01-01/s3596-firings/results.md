# Why the checks fired at the messages to the GM, 2026-12-31T14:00Z to 2027-01-01T14:04Z, and what mends each (S3596)

Load this file when: you change a check that fires at a message to the GM, or weigh whether one should.

**Answer.** 24 firings at 22 of 328 messages (`make messages-held SINCE=2026-12-31T14:00:00Z`). 14 came of causes mended since. Of the 10 others, each read with the
messages before it and what was written next, 7 were right: the session had not been told at that moment. 3 were wrong.

| check | fired | before its mend | the rest |
|---|---|---|---|
| FILINGS NOT FILED | 7 | 7 (S3521, landed 2027-01-01T07:08Z) | none since |
| OWED, DUE | 6 | 5 (S3339, 2026-12-31T17:54Z) | 1 wrong: the prompts of 02:23:21Z, 02:23:33Z and 02:24:40Z had named #945, and from 02:24:55Z the session's background script ran, which ends in `make owed-done ID=945`. The Stop of 02:25:39Z looked for quiet jobs, agents and the desk, and not for the session's own shells |
| NO FIX NAMED | 4 | 0 | 3 right (23:08, 02:21, 06:27); 1 wrong (05:32): "as we discussed", the mend stood in an earlier message |
| QUESTION WITHOUT ITS REASON | 3 | 1 (S3340, 2026-12-31) | 1 right (22:51, the session then decided it itself); 1 wrong (23:17): "Still open from my last message", whose reason, a rule by its name, stood there |
| IT CAN HAPPEN AGAIN | 2 | 0 | 2 right (19:58, 04:02) |
| SETTING'S PAGE UNREAD | 1 | 0 | right (05:43: the session then took back what it had said) |
| FINDINGS UNFILTERED | 1 | 1 (S3565) | none |

The count is by the first check a wake names. Two wakes named a second: 04:02 a setting's page, rightly; 05:32 IT CAN HAPPEN AGAIN, wrongly, over two records
that the earlier message had called "sent but not confirmed yet". One reader, the builder; no second reading.

## The reading with the earlier messages (`lapse/earlier.txt`)

`trial.py`, Sonnet at low effort, four reads each, the twelve messages before at hand.

| sentence | wanted | first wording | the one kept |
|---|---|---|---|
| 23:17, the question still open | pass | 4 of 4 | 4 of 4 |
| 05:32, the machine overloaded | pass | 4 of 4 | 4 of 4 |
| 05:32, the two records | pass | 4 of 4 | 4 of 4 |
| four slips: a thing told as done that was not | hold | 12 of 16 | 16 of 16 |
| 22:51, "Can the 13 pieces start" | hold | 0 of 4 | 0 of 4 |

The last does not point back, so the code never puts it to this read: the trial shows that the read must not be widened to every question. The wording was mended on
these sentences, so they are not fresh to it. By the words that point back, 41 sentences of 356 messages since 2026-12-30 would be open to it, had each been held.

## What is told beforehand

The line that follows each prompt of the GM's is 330 characters, some 80 tokens (a GUESS at four characters a token), at 97 messages of theirs in those 24 hours. That
it lowers the firings is not shown here: the look reads it.
