## A guard suite, case by case

A suite has no size of the six: each is several times as long at its upper end as at its lower, too wide to hold a suite to (535 plan D7). One agent writes the suite's cases in groups that
test the same kind of thing; another, shown those lines and the names of the kinds alone, answers the three questions below for each group; a program multiplies by
`tests/hooks/expected-rates.tsv` and adds. The command is `make expected-suites SUITE=<suite>`. Whoever has seen how long a suite takes writes none of it.

1. **What must one case do, at the least, to test what it tests?**
   - **SETTLED BY**: counts of the kinds, and of nothing else. A question with an answer is a decision, asked in the program that decides, with no start of it. A launcher, the built program, `make`
     or a shell script is started only where the start itself is what the cases test, or where nothing smaller could show it. Git is called only where what is tested is in a repository.
     The gate and the guard stand built before any suite starts.
   - **DEEPER WHEN**: a case needs something that is none of the kinds, and is no small file or piece of text, which count as nothing. Then it is `UNCLEAR`, with what it is.
2. **What is set up once for all of the group's cases?**
   - **SETTLED BY**: counts of the kinds again. Cases that only read a thing share it; one that changes it needs its own, and that stands under question 1. What several groups of a suite share stands with the
     first of them alone.
3. **Does one real run stand somewhere?**
   - **SETTLED BY**: each suite starts what it is the suite of at least once for real, as it is started in use, so that the decisions asked inside are known to be the ones used. That one start stands under "once" of its
     first group, unless a case of the suite starts it already.

# The kinds

- `decision`: a question asked in the program that decides, with no start of it
- `shell`: a start of a shell script
- `git`: a git call on a scratch repository
- `copy`: a copy of a scratch repository of 20 files, or its making
- `program`: a start of the built gate or guard
- `launcher`: a start of the built gate or guard through its launcher, a shell script that reads a few files
- `make`: a run of make
- `wait`: a wait that is itself what the case tests

# The groups

- `karo-guard#1` (cases: 38): Whether the guard wrapper, as a fake build and its sources in a scratch tree are changed, builds, keeps and runs the right binary: a new one when a source or the container's setup is newer, the kept one without a build when fresh, the last good one when a build fails or cannot be tried, and the fresh one a caller names.
- `karo-guard#2` (cases: 24): Whether a call that has no usable guard, because none was ever built or another call holds the build, goes through or exits with the right code, notice, guard-log entry and session name read from a scratch repository's claims, leaving the running build's log alone and a command's open input unread.
- `karo-guard#3` (cases: 47): Whether a call whose build outlasts its limit returns while the build, left running, finishes, says where its output goes and serves the next call, with the limit and fallback that fit a hook's call, another caller, a disk-floor call and a source edited during the build.
- `karo-guard#4` (cases: 25): Whether a running build is ended only when it is hung or the run it was made for is gone, not while it writes files, waits for a turn at a compiler or is still wanted by another call, and whether the suites that start one name their run.
- `karo-guard#5` (cases: 28): Whether a build that fails to link drops only the bad build state and rebuilds once, marking the build failed only where that does not heal it, and whether a call held up by that heal or another build says so or returns at its limit.
- `karo-guard#6` (cases: 59): Whether each hook call and command runs the guard from develop or this tree's own, as the state of develop's tools in a scratch tree is changed, and whether a develop guard that crashes, blocks, passes or runs past its memory bound gets the right answer, exit, input and log entry.
- `karo-guard#7` (cases: 14): Whether the project's hook settings hold short commands with long enough timeouts that reach the right script by event, and whether the launcher picks the mirror's or the tree's copy and passes input, errors, exit code and the hook mark correctly.
- `karo-guard#8` (cases: 6): Whether the real guard crate, built through the wrapper, is kept and answers, ends a hook call past its memory bound but not a command, writes nothing during its self-check and does not wait on an open input.
