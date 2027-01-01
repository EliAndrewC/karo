# S3725: trials that nobody's decision opened

Observed 2027-01-01, method: `jq` over the sets of `karo-lane/trials.jsonl` in the clone's git directory, those whose reason has one of the words of
`looks.py` beside this page. One set of all it holds: `builders` 4 to 8, set 2027-01-01T22:20:44Z, the restore after an unfinished
hook test had set 4 at 22:14:58Z. Of the trials looked at (`looks.py 2026-12-01T00:00:00Z`): 0, since that one's look was due at 2027-01-02T02:20:44Z.

`looks.py` reads the words of a set's reason, so a restore that does not say so is not counted.
