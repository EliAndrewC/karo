# What the stopped hand-ins met in Rust sources, and how much of it only declares (S3561, 2027-01-01)

**Asked**: whether a kind of the Rust passages that stop a hand-in needs no judgment, and how many stops it settles.

**Population**: every no-commit carry the event log calls `stopped`, 2026-12-27T00:00Z to 2027-01-01T09:27Z, each commit and base once: 319, none
sampled. Of them 169 hold a Rust source.

**What the passages hold.** 519 different passages in 329 files, each made again by `git merge-file --diff3` and sorted by a script, roughly:

| the passage | passages | tasks |
|---|---|---|
| lines both sides changed, code or comment | 350 | 79 |
| lines next to each other, each changed by one side | 67 | 52 |
| import and `mod` lines, or comments alone | 69 | 51 at most |
| lines both added at one place | 33 | 32 at most |

Match arms, help text, struct fields and comments each turn on their order or their words, so they still stop. S1587's ruling holds the second row. Were it
lifted for Rust, about 27 more of the 169 stops would hold no other kind (by the script, no merge tried).

**Replayed** (`replay.rs.txt`, by this tree's code with the new rules off and on):

| | rules as they stood | with S3561's |
|---|---|---|
| carries that pass, of 319 | 52 | 65 |
| Rust files that stop, of those S3561's rules reach | 30 | 0 |

No carry that passed stops now. 13 more pass whole; 16 others stop on fewer files. One file is refused by the new check: S2428's `git_starts/tests.rs`,
where one side took out the import of `Ran` and the other used it anew. The merge by hand had kept it; the first form of the rule had lost it.

**Of S3413's 86 pairs** foretold by nothing, 3 are settled whole and 5 in part. So 83 still meet on a passage a person has to read.

**Held to what landed**: 29 of the 30 merged files (one had been renamed) were laid beside the file the task handed in, by names imported, modules
and functions. All parse, none was compiled. 12 are the same to the byte. In 7 a name differs: looked up in the merge's sides and in the base the task landed on
later, each is one that base had gained or lost since, or one the task's builder wrote anew or took out before it landed. No name that a side declared
is missing from a merged file.

**The looks' figures** (`declared.py <start>`, which holds the rules a second time, in short): from 2026-12-27T00:00, 17.2% of the hand-ins stopped on a Rust
source stopped on a file that only declares (29 of 169); none settled yet, none lost.
