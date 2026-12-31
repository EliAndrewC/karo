`builder-brief:run` | some tenths | a task | start one program 0.05 s, read 1-3 task files and the few documents they name 0.01 s, some 5 git calls to hold a tree at 10-50 ms = 0.2 s, write the brief and the mark 0.01 s; about 0.3 s
`builder-checks:base` | under 0.1 s | run | one git merge-base or one read of a recorded commit, 10-20 ms
`builder-checks:build` | tens of seconds | a crate | incremental compile of one changed crate of some 11000 lines with its tests 5-10 s, plus linking its few test programs 1-3 s; about 12 s, several crates side by side
`builder-checks:check` | some seconds | a crate | one type check without code generation of some 11000 changed-crate lines, dependencies already built; about 2-4 s
`builder-checks:check:feature-sets` | under 0.1 s | run | read 90 small manifests now 5 ms, the changed ones at the base through one git call 20 ms, compare 1 ms; about 30 ms
`builder-checks:check:make-lists` | under 0.1 s | a hundred changed lines | one git diff 30 ms, read the Makefile and a few lists 5 ms, match the added names 1 ms; about 40 ms
`builder-checks:check:md-size` | under 0.1 s | run | list the changed files with one git call 30 ms, size a few documents 1 ms; about 30 ms
`builder-checks:check:process-idents` | some tenths | a hundred changed lines | one git diff 30 ms, scan the few changed files 5 ms, one indexed search of 20219 files for the touched idents 0.2 s, write a few lists 5 ms; about 0.25 s
`builder-checks:check:split-ties` | under 0.1 s | a hundred changed lines | one git diff 30 ms, read the side lists 5 ms, scan the added lines and new file names 1 ms; about 40 ms
`builder-checks:format` | some tenths | a hundred changed lines | start the formatter on some 5 changed files side by side, 20-50 ms each, list the changes 30 ms, compare the asserts 5 ms; about 0.1-0.2 s
`builder-checks:green-tree` | some tenths | run | bring a scratch index up to date over 20219 files 50 ms, hash the few changed ones 5 ms, write the tree 50 ms, one record 1 ms; about 0.1-0.15 s
`builder-checks:lock-wait` | under 0.1 s | run | take one file lock, under 1 ms; a wait for another run accomplishes nothing, so this is for finding it free
`builder-checks:make-start` | under 0.1 s | run | start make and read its Makefile 10-20 ms, start one shell 5 ms; about 30 ms
`builder-checks:meets-staging` | some tenths | run | one in-memory git merge of two trees of 20219 files that differ in few 0.1 s, plus two git calls to make and name the commit 50 ms; about 0.15 s
`builder-checks:reach-pick` | about 1 s | a crate | one git diff 30 ms, read and parse the changed crate's some 50 files and 11000 lines 0.1 s, follow the references from the changed items to some 150 tests, with the using crates' files 0.5 s; about 0.7-1 s
`builder-checks:run-keep` | under 0.1 s | run | write one output file of some KB and one key record, 1-5 ms
`builder-checks:run-start` | some tenths | run | key the code as it stands: git status over 20219 files 50-100 ms, hash the few changed files 5 ms, look up one record 1 ms, start one process 10 ms; about 0.15 s
`builder-checks:slot-small` | under 0.1 s | run | try a few file locks, under 1 ms each; the wait for a turn is left at nothing, for finding a place free
`builder-checks:slot-tell` | under 0.1 s | run | try a few file locks and print one line, about 1 ms; for finding a place free
`builder-checks:slot-wait` | under 0.1 s | run | try a few file locks, under 1 ms each; for finding a place free
`builder-checks:test` | some seconds | a crate | some 150 tests a crate at most, already compiled, at 10-100 ms each = 2-15 s of work, over 22 cores under 1 s, plus starting the test programs and the longest single test 1-2 s; about 2-3 s
`builder-checks:tool-start` | under 0.1 s | run | start one compiled program 5 ms, check that it is current against its sources' stamps 20 ms; about 25 ms
`builder-done:apply` | some tenths | a task | one scratch commit 0.1 s, one apply of some hundred lines onto the tip 0.15 s, checkout of the files staging moved 0.1 s, one record 5 ms; about 0.35 s
`builder-done:apply:detach` | under 0.1 s | run | write one git reference and one small record, 10 ms
`builder-done:apply:pick` | some tenths | a task | one three-way merge of trees that differ in few files 0.1 s, write the changed files and the index 0.1 s, list the conflicts 10 ms; about 0.2 s
`builder-done:apply:scratch` | some tenths | a task | stage the changes, a stat of 20219 files 50 ms, write the tree 50 ms, write the commit and its reference 20 ms; about 0.12 s
`builder-done:base` | under 0.1 s | run | read one git reference, 5 ms
`builder-done:carry` | some tenths | a task | read the new tip 5 ms, one three-way merge 0.1 s, write the files that differ and the index 0.1 s, one commit 30 ms; about 0.25 s
`builder-done:carry:detach` | under 0.1 s | run | write one git reference and one small record, 10 ms
`builder-done:carry:pick` | some tenths | a task | one three-way merge of trees that differ in few files 0.1 s, write the changed files and the index 0.1 s; about 0.2 s
`builder-done:check:process-idents` | some tenths | run | read 218 directories with some 3 small files each 20 ms, one search of 20219 files and 172 MB for the citations over many cores 0.2 s, compare 5 ms; about 0.25 s
`builder-done:commit` | some tenths | a task | stat the index over 20219 files 50 ms, write the changed trees 30 ms, write the commit and move the reference 20 ms; about 0.1-0.15 s
`builder-done:end` | about 1 s | a task | confirm the recorded green 0.1 s, apply onto the tip 0.3 s, checks and written lists 0.3 s, tick 0.1 s, commit 0.1 s, move staging 0.01 s, free the tree and tell 0.1 s; about 1 s
`builder-done:first-pass` | some tenths | a task | one git diff 30 ms, read the message, 1-3 task files, the plan section and the touched decisions 10 ms, match them 5 ms, two or three more git calls 60 ms; about 0.1-0.15 s
`builder-done:found` | under 0.1 s | run | read one small registry of some twenty trees, 1 ms
`builder-done:keep` | some tenths | a task | hold one reference and drop the old ones 20 ms, a few log lines 5 ms, release the tree with one git status 0.1 s, find the next task 50 ms, print the message 1 ms; about 0.2 s
`builder-done:keep:claims` | under 0.1 s | a task | list the commit's files with one git call 20 ms, read the claims list 5 ms, match 1 ms; about 30 ms
`builder-done:keep:list` | under 0.1 s | run | put together a dozen lines from facts already known, 1 ms, with at most one git call 10 ms
`builder-done:keep:log` | under 0.1 s | run | append one line to one log, 1 ms
`builder-done:keep:marks` | under 0.1 s | a task | end 1-3 small mark files, 1 ms each
`builder-done:keep:next` | under 0.1 s | run | read the open tasks of the feature and those in hand, tens of small files 10 ms, order them by what they wait for 1 ms; about 15 ms
`builder-done:keep:refs` | under 0.1 s | a task | write one reference, list the task's held ones and check whether each is carried, 3-4 git calls at 10 ms, drop the old in one; about 50 ms
`builder-done:keep:release` | some tenths | run | one git status over 20219 files to know nothing is left 50-100 ms, detach the tree 50 ms, write its registry row 1 ms; about 0.15 s
`builder-done:lane-start` | under 0.1 s | run | see whether a runner lives 1 ms, start one process without waiting for its work 10 ms; about 10 ms
`builder-done:ready` | some tenths | run | one merge-base 15 ms, one git status over 20219 files 50-100 ms, look for a stopped merge and marks 5 ms; about 0.1-0.15 s
`builder-done:resume` | some tenths | a task | read the stop's record 1 ms, stage the resolutions 0.1 s, one scratch commit 0.05 s, one three-way merge onto the moved base with its files written 0.2 s; about 0.35 s
`builder-done:settle` | some tenths | a task | list the conflicts 10 ms, resolve a few files by rule 10 ms, stage with a stat of 20219 files 0.1 s, scan the changed files for markers 5 ms; about 0.13 s
`builder-done:swap` | under 0.1 s | run | one compare-and-set of a git reference, 5-10 ms
`builder-done:tick` | some tenths | a task | record the index 50 ms, edit 1-3 task files and their archive 5 ms, read the feature's other tasks 5 ms, stage what was written 50 ms; about 0.12 s
`builder-done:tick:index` | under 0.1 s | run | copy one index file of some 2-3 MB, or write its tree with one git call, 5-50 ms
`builder-done:tick:report` | under 0.1 s | a feature | read the feature's tens of task files and notes 10 ms, one git log for its commits 50 ms, write one file 1 ms; about 60 ms, taking the report as put together from records
`builder-done:tick:root` | under 0.1 s | run | one git call or a walk up a few directories, 5 ms
`builder-done:tick:stage` | some tenths | run | stage with a stat of 20219 files 50-100 ms, hash some changed files 5 ms, one git diff of names 30 ms; about 0.12 s
`builder-done:tick:tick` | under 0.1 s | a task | read one task file, change its box and note, move its lines to the archive, 2-3 small writes; about 5 ms
`builder-done:write` | some tenths | a task | one git diff 30 ms, read and write the feature's few files 10 ms, a few ledger rows 5 ms, one search of the tree for the touched decisions 0.2 s; about 0.25 s
`builder-done:write:lists` | some tenths | a task | one git diff 30 ms, one search of 20219 files for the touched idents 0.2 s, write a few lists and the claims list 5 ms; about 0.25 s
`builder-done:write:own` | under 0.1 s | a task | read the feature's tens of small files 10 ms, size and rewrite the few that need it 5 ms, one git call for a changed Makefile 20 ms and its page 5 ms; about 40 ms
`builder-done:write:rows` | under 0.1 s | a task | read the task's few review records 2 ms, write a few ledger rows 2 ms; about 5 ms
`check-tier:build` | tens of seconds | a crate | incremental compile of one changed crate of some 11000 lines with its tests 5-10 s, crates that use it compiled beside each other 10 s, linking 1-3 s, the checks' programs mostly current; about 20 s
`check-tier:guard-cases` | about 1 s | a hundred changed lines | some 10 guards touched by the change with some 20 cases each = 200 starts at 20-50 ms = 4-10 s of work, over 22 cores 0.2-0.5 s, plus the start and the slowest guard; about 0.8 s
`check-tier:kept-read` | some tenths | run | key each of up to 90 crates from the hashes git already holds, one listing of 20219 files 50 ms, close over the dependencies 5 ms, look up 90 records 5 ms, start 20 ms; about 0.1 s
`check-tier:run` | tens of seconds | a crate | the longer of the two checks: compile the changed crate and its users' tests 20 s, run some hundreds of tests over 22 cores 3 s; about 25 s
`check-tier:shared-fill` | tens of seconds | a crate | compile the libraries the tests left out, the changed crate and some users of it at 3-10 s each, side by side 10-15 s, share the results by link 0.1 s; about 15 s
`check-tier:slot-tell` | under 0.1 s | a crate | read the recorded or counted size of a few coming compiles, 1 ms each, start 10 ms; about 15 ms
`check-tier:slot-wait` | under 0.1 s | run | try a few file locks, under 1 ms each; for finding a place free
`check-tier:suite` | some seconds | a suite | start one suite 50 ms, some 100 cases at 50 ms, each starting a guard or a small scratch repository = 5 s of work, partly side by side; about 2-3 s
`check-tier:test` | some seconds | a crate | tests of the changed crate and its users, some 150 each over a few crates = 600 at 10-100 ms = 6-60 s of work, over 22 cores 1-3 s, plus the longest single test 1-2 s, compiling left to its own step; about 4 s
`decide:decide:approach` | under 0.1 s | a plan section | read one plan section and its few task files 2 ms, look for each task's approach lines 1 ms
`decide:decide:change` | under 0.1 s | a plan section | read the same few files 2 ms, match the named rules against 218 decision names 2 ms, look for the owed answers 1 ms; about 5 ms
`decide:decide:checklist` | under 0.1 s | a plan section | read one plan section and the form 2 ms, compare each answer's words with the prompt and measure its length 1 ms
