# S3645: what an ask still does with the review record

In `/karo/.worktrees/b4` on 2027-01-01, one `meets-staging asks` of the tree with this work half written, by develop's kept `karo-gate` of
`bbe472971f`, which has S3604 and not S3629. 22 cores, load 44 to 51.

Callgrind, 3,132,743,665 instructions in all, in millions, each with what it calls:

| part | instructions |
|---|---|
| `status::kept::at_texts`, its digests 330 of callgrind's own among them | 619 |
| `rule_first::alone::drawn`, the count of second reads | 578 |
| `cited_rules::altered` | 293 |
| `kept::parsed`, the record's one parse | 366 |
| `cited_rules::answers` | 160 |
| `at_texts`' copy of the record's fields | 97 |

By kind (`kinds.py` of S3604): memory 1,030, JSON 526, lines cut 386, digests 330, patterns 236, hashing 223, formatting 16, the rest 386.

`drawn` read 247 records and parsed each that names the map: five, one of them the standalone tasks' 16.5 MB, which the ask holds parsed already.
It is asked of a task whose number divides by five, so of one ask in five; S3645 is one.

`alone.py` of S3604, the same program twice by turns: own user 0.92 and 0.76, own system 0.70 and 0.54 seconds, 81,860 and 81,844 page
faults, peak 314 and 315 MiB.

The record by field (`fields.py`), of 13.7 MB of JSON: `block_reviews` 5.0, `earlier` 3.6, `process_rules` 1.9, `tasks` 1.7, `blocks` 0.7, `second_reads`
0.6, `rule_rounds` 0.3, `second_plan_reads` 0.03.

NOT TIMED, old against new: the new program's build had not ended after 9 minutes at a load of 29 to 50, and the 10 minutes a task has for trials
were gone. So no gain of S3629 or of S3645 is shown here, in seconds or in instructions. Once this work is on develop its refresh keeps a build of it
beside `bbe472971f`, and `make callgrind REF=<each>` and `alone.py` compare them with nothing compiled: left to S3659.

Asks out of time by `asks.py 2026-12-31T12:00Z`, read 2027-01-01: 1,080 asks, 5.2 of 100 questions passed over, 6.9 of 100 conflict asks.
