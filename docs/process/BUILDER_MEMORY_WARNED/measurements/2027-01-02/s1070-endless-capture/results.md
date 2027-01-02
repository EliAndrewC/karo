# What a builder's terminal capture holds in memory, and how many past ones the guard would have refused (S1070, 2027-01-02)

**What filled the memory.** `script`'s largest resident size, read every 0.1 s for up to 4 s, under `ulimit -v 1500000` (the build half):

| input | the program it ran | output | `script` held |
|---|---|---|---|
| `/dev/zero` | `sleep 9` | all to `/dev/null`, a `timeout` set | 1,498 MB |
| `/dev/zero` | `sleep 9` | `-o 1M` | 173 MB |
| `/dev/null` | `sleep 9` | all to `/dev/null` | 2 MB |
| `/dev/null` | `yes` | `-o 1M` | 2 MB |

**Past cases.** The guard's own `unbounded` was asked of every distinct Bash command of this project's sessions and agents that holds the
word `script` or `attach`, 6,054 of them from 2026-12-19 to 2027-01-02, listed by `make bash-calls PATTERN='\b(script|attach)\b'
SINCE=2026-12-19T00:00Z OUT=<file>` and read by a test written for it and taken out again. It refused one: the capture that memguard killed,
499 T25's builder at 2026-12-21T14:33:03Z, lacking all three bounds. It let through 6,053. A capture typed inside a script file would not show.

**For the looks.** `capture-held.py <since>` counts the memory samples whose largest process was a terminal capture past 1 GiB. It
does not ask the guard, so it shows a capture the guard did not see. Over 54,613 samples from 2026-12-25T22:28Z on: none. The samples of 2026-12-21 are gone.
