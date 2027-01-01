# S3604: an ask's time that callgrind does not count is its memory

In `/karo/.worktrees/b3` on 2027-01-01, one `meets-staging asks` of the same dirty tree by each program, both built `--profile tool` with line
tables: old is S3588's final build, new this work's. 22 cores.

Five runs a side by turns at a load of 38 (`alone.py`, the process apart from the git processes it starts; means, each run in brackets):

| | old | new |
|---|---|---|
| own user seconds | 0.95 (1.08, 0.86, 0.83, 0.99, 1.01) | 0.83 (0.78, 0.79, 0.91, 0.82, 0.87) |
| own system seconds | 0.73 (1.01, 0.56, 0.68, 0.67, 0.72) | 0.49 (0.41, 0.45, 0.52, 0.46, 0.59) |
| page faults | 95,632 to 95,832 | 71,817 to 72,043 |
| peak resident, MiB | 295 | 252 |
| git's processes, user and system seconds | 0.26 and 0.41 | 0.27 and 0.40 |

One run a side, section S3604 still its stub:

| | old | new |
|---|---|---|
| instructions (callgrind) | 2,859,394,443 | 2,581,242,474 |
| bytes given in all (dhat) | 795,628,251 | 647,349,950 |
| bytes held at the peak (dhat) | 234,920,650 | 218,170,920 |

THE PART NOT ACCOUNTED FOR was two things. Callgrind counts no page fault, and the system's time for them was nearly half of the process's
own: some 7 microseconds a fault at this load. And the instructions in no named part were spread over every part: of the new program's 2,010
million (section S3604 written short; `kinds.py` puts each instruction in one kind) memory given, taken back and copied 602, JSON 325,
digests 325 (callgrind's own, `S3588-ask-cuts/results.md`), lines and texts cut 264, hashing for maps 136, patterns 133, formatting 11, and
213 in no kind, none of it over 21 in one function.

What it copied, by `sites.py`, MB, old: the archive's text five times (58) and once more to be held (12), plan and archive kept for the
splits (14), joined for the Approach (22 given), the record's text kept beside what was parsed of it (16).

TRIED, no gain: glibc's huge pages (`glibc.malloc.hugetlb=1`): own system seconds 1.3 to 3.0 against 0.5 to 0.8, three runs a side twice, the
faults as many. Its thresholds for mapping and trimming raised: 90,700 faults against 98,300 (git's among them), a gain the fewer copies give too.

THE SAME ANSWER: 1,570 bytes, compared with what the installed program of the day, without this change, said of the same tree. `counts.sh` of
S3574 compared what stands on the standard output, where an ask says nothing, so its `same-answer` showed nothing; it compares the answer now.

NOT SHOWN: one run of the old program under callgrind, section S3604 short, had not ended after 6 minutes and was stopped; the new one ended
within 2, and the installed program answered at once. Why was not looked into. The splits' third cut (209 million by S3588) is in neither
count: no reviewed block of this tree was edited. That it is gone is shown by `the_splits_are_read_once_for_all_the_blocks_changed`, on texts alone.

LEFT, filed as S3629: the open plan made twice and copied seven times, each cut's own copy of its text (14), the record's review rounds copied.
