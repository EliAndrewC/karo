`builder-brief:run` | some tenths | a task | read 1 task file, its plan section and some 5 linked files at under 1 ms each, 3 git calls at 10-20 ms to hold a ready tree, write 2 small files; about 0.1-0.2 s
`builder-checks:base` | under 0.1 s | run | 1-2 git calls (merge-base or a recorded ref) at 5-20 ms each; about 0.03 s
`builder-checks:build` | tens of seconds | a changed crate | incremental compile of 1 crate of some 11000 lines in test form at 5-10 s, plus its changed dependencies and linking 1-3 test programs at 1-2 s each; about 10-15 s
`builder-checks:check` | some seconds | a changed crate | 1 incremental type check of some 11000 lines without code generation or linking at 2-4 s, plus 0.5 s for the build tool to start; about 3-4 s
`builder-checks:check:feature-sets` | under 0.1 s | run | read 90 small manifests now at 0.05 ms each, 1 git call for the changed manifests at the base at 20 ms, parse and compare at some ms; about 0.04 s
`builder-checks:check:make-lists` | under 0.1 s | run | 1 git diff of the Makefile and gate files at 20 ms, read some 5 list files at under 1 ms each, compare names; about 0.03 s
`builder-checks:check:md-size` | under 0.1 s | run | 1 git call for the changed names at 20-30 ms, read the size of some 10 documents at under 0.1 ms each; about 0.03 s
`builder-checks:check:process-idents` | some tenths | a hundred changed lines | 1 git diff at 30 ms to find some 5 touched idents, 1 indexed text search over 20219 files (172 MB) for them at 0.1-0.2 s, write some 5 small lists; about 0.2 s
`builder-checks:check:split-ties` | under 0.1 s | a hundred changed lines | 1 git diff at 30 ms, read 1 list of the two sides, match some hundred added lines against its patterns at under 1 ms; about 0.04 s
`builder-checks:format` | some tenths | a hundred changed lines | 1 git call at 20 ms, parse and format some 5-10 Rust files at 10-20 ms each, side by side; about 0.1 s
`builder-checks:green-tree` | some tenths | run | 1 git status over 20219 files at 50 ms, hash some 10 changed files and write 1 tree through a scratch index at 50 ms, write 1 record; about 0.1-0.15 s
`builder-checks:lock-wait` | under 0.1 s | run | take 1 file lock at under 1 ms, estimated for finding it free since waiting for a turn accomplishes nothing; about 0.001 s
`builder-checks:make-start` | under 0.1 s | run | start make at 5 ms, read the Makefile and evaluate its variables, start 1 shell at 5 ms; about 0.02 s
`builder-checks:meets-staging` | some tenths | run | 1 git merge in memory of 2 commits over 20219 paths at 50-100 ms, plus 1-2 git calls at 10 ms for the tip and the working state; about 0.1-0.15 s
`builder-checks:reach-pick` | some tenths | a changed crate | 1 git diff at 30 ms, read and scan the crate's some 50 files (11000 lines) and its kept map of tests at 0.1 ms each, walk from the changed items to some 150 tests; about 0.1 s
`builder-checks:run-keep` | under 0.1 s | run | write 1 output file of some 100 KB and 1 record under the code's already known key at under 1 ms each; about 0.01 s
`builder-checks:run-start` | some tenths | run | 1 git status over 20219 files at 50 ms, hash some 10 changed files for the key at 20 ms, look up 1 record, start 1 process at 10 ms; about 0.1 s
`builder-checks:slot-small` | under 0.1 s | run | try some 5-20 lock files at under 0.1 ms each, estimated for finding a place free since the wait accomplishes nothing; about 0.002 s
`builder-checks:slot-tell` | under 0.1 s | run | try some 5-20 lock files at under 0.1 ms each and print 1 line naming the holders, estimated for finding a place free; about 0.002 s
`builder-checks:slot-wait` | under 0.1 s | run | try some 5-20 lock files at under 0.1 ms each, estimated for finding a place free since the wait accomplishes nothing; about 0.002 s
`builder-checks:test` | some seconds | a changed crate | start 1-3 built test programs at 10 ms each, run some 50-150 reaching tests at 10-50 ms each over 22 cores, with a few slower ones of 1-2 s setting the end; about 2-3 s
`builder-checks:tool-start` | under 0.1 s | run | 1 check that the built program is current against its sources' times at 10-20 ms, start 1 program at 5 ms; about 0.03 s
`builder-done:apply` | some tenths | a task | 1 scratch commit at 100 ms, 1 three-way apply of some 10 files onto the tip at 100-150 ms, write 1 record, 2 small git calls at 10 ms; about 0.3 s
`builder-done:apply:detach` | under 0.1 s | run | write 1 git reference at 10 ms and 1 small record at under 1 ms; about 0.01 s
`builder-done:apply:pick` | some tenths | a task | 1 git merge of some 10 changed files over 20219 paths at 50-100 ms, write the files that differ from the tip and refresh the index at 50 ms; about 0.15 s
`builder-done:apply:scratch` | some tenths | a task | 1 git add over 20219 files at 50 ms, write 1 tree and 1 commit at 30-50 ms; about 0.1 s
`builder-done:base` | under 0.1 s | run | read 1 git reference with 1 git call at 5 ms; about 0.005 s
`builder-done:carry` | some tenths | a task | 1 git merge of some 10 changed files onto the new tip at 50-100 ms, 1 checkout of the differing files at 50 ms, 1 commit at 30 ms, 1 record; about 0.2 s
`builder-done:carry:detach` | under 0.1 s | run | write 1 git reference at 10 ms and 1 small record at under 1 ms; about 0.01 s
`builder-done:carry:pick` | some tenths | a task | 1 git merge of some 10 changed files over 20219 paths at 50-100 ms, write the differing files and refresh the index at 50 ms; about 0.15 s
`builder-done:check:process-idents` | some tenths | run | read 218 folders of some 3 files each at 0.05 ms a file, 1 search for `PROCESS:` over 20219 files (172 MB) on 22 cores at 0.1-0.2 s, compare the lists; about 0.25 s
`builder-done:commit` | some tenths | a task | 1 git add over 20219 files at 50 ms, write 1 tree and 1 commit at 30-50 ms; about 0.1 s
`builder-done:end` | about 1 s | a task | look up 1 green record, apply onto the tip at 0.3 s, write lists and rows at 0.2 s, check idents at 0.2 s, tick and archive at 0.1 s, commit and move the reference at 0.15 s, free the tree and print at 0.05 s; about 1 s
`builder-done:first-pass` | some tenths | a task | 1 git diff of some hundred lines at 30 ms, read the message, 1-3 task files, 1 plan section and some 5 decision and measurement files at under 1 ms each, 2-3 git calls at 10-20 ms; about 0.1 s
`builder-done:found` | under 0.1 s | run | read 1 registry file of some 20 trees at under 1 ms and match the task; about 0.002 s
`builder-done:keep` | some tenths | a task | write 1-3 references and drop old ones at 10 ms each, append 1 log line, end 1-3 marks, detach the tree at 50 ms, read the open tasks for the next one at 20 ms, print 1 message; about 0.15 s
`builder-done:keep:claims` | under 0.1 s | a task | 1 git call for the commit's changed names at 10-20 ms, read 1 list of claims at some ms and match some 10 files; about 0.03 s
`builder-done:keep:list` | under 0.1 s | run | put together some 10 lines from facts already known, with at most 1 git call at 10 ms; about 0.01 s
`builder-done:keep:log` | under 0.1 s | run | append 1 line to 1 file at under 1 ms; about 0.001 s
`builder-done:keep:marks` | under 0.1 s | a task | remove or rewrite 1-3 small mark files at under 1 ms each; about 0.002 s
`builder-done:keep:next` | under 0.1 s | run | read the open feature's some 10-50 task files or 1 index of them at 0.05 ms each, and 1 registry of what is already out; about 0.01 s
`builder-done:keep:refs` | under 0.1 s | a task | list the task references with 1 git call at 10 ms, write 1 and delete some 1-3 in one git call at 10 ms, test ancestry of a few at 10 ms; about 0.04 s
`builder-done:keep:release` | under 0.1 s | run | rewrite 1 registry row under a lock at 1 ms, 1-2 git calls to leave the tree clean at 20-30 ms; about 0.05 s
`builder-done:lane-start` | under 0.1 s | run | look whether a runner is alive at under 1 ms, else start 1 detached process at 10 ms without waiting for its work; about 0.01 s
`builder-done:ready` | some tenths | run | 1 git status over 20219 files at 50 ms, 2-3 git calls for the base, the branch and any half-done merge at 10-20 ms each; about 0.1 s
`builder-done:resume` | some tenths | a task | read 1 record, stage the resolutions and write 1 scratch commit at 100 ms, 1 merge onto the moved base at 100-150 ms; about 0.25 s
`builder-done:settle` | some tenths | a task | list the conflicts with 1 git call at 10 ms, resolve some 1-5 files at some ms each, scan some 10 changed files for markers, 1 git add at 50 ms; about 0.1 s
`builder-done:swap` | under 0.1 s | run | 1 compare-and-set of a git reference at 10 ms, plus 1 git call for the reason when refused at 10 ms; about 0.02 s
`builder-done:tick` | some tenths | a task | record the index at 20 ms, edit and archive 1-3 task files at 1 ms each, read the feature's some 10-50 tasks to see whether it closes, 1-2 git adds at 50 ms; about 0.15 s
`builder-done:tick:index` | under 0.1 s | run | write the index as 1 tree or copy its file of some 2 MB with 1 git call at 20-30 ms; about 0.03 s
`builder-done:tick:report` | some tenths | a closed feature | read the feature's some 10-50 task files at 0.05 ms each, 1-2 git calls for its commits at 50-100 ms, write 1 file, taking the report to be put together by the program from records; about 0.15 s
`builder-done:tick:root` | under 0.1 s | run | 1 git call at 5 ms or a walk up some 3 folders; about 0.005 s
`builder-done:tick:stage` | some tenths | run | 1 git add over 20219 files at 50 ms, hash some 10 changed files, 1 git diff for the names at 20 ms; about 0.1 s
`builder-done:tick:tick` | under 0.1 s | a task | read 1 task file and its plan lines at under 1 ms each, check the box and the note, write 2-3 small files; about 0.01 s
`builder-done:write` | some tenths | a task | 1 git diff at 30 ms, 1 search over 20219 files for the touched decisions at 0.1-0.2 s, read and write some 10-20 small files at under 1 ms each; about 0.25 s
`builder-done:write:lists` | some tenths | a task | 1 search over 20219 files (172 MB) for some 5 touched idents at 0.1-0.2 s, write some 5 `refs.json` files and 1 list of claims at under 1 ms each; about 0.2 s
`builder-done:write:own` | under 0.1 s | a task | 1 git call for the changed names at 20 ms, read the feature's some 10-50 files at 0.05 ms each, write the few that change, make 1 page from the Makefile at some ms; about 0.04 s
`builder-done:write:rows` | under 0.1 s | a task | read the task's some 1-5 review records and 1 ledger file at some ms, write its rows; about 0.01 s
`check-tier:build` | tens of seconds | a changed crate | incremental compile of 1 changed crate at 5-10 s, of some 5 crates that use it side by side at 10-15 s, linking their test programs at 1-2 s each, the checks' programs mostly being current; about 25 s
`check-tier:guard-cases` | about 1 s | a guard | start the guard once a case for some 20-50 cases at 20-50 ms each, over 22 cores, plus 0.1 s to set the cases up; guards go side by side; about 0.3-1 s
`check-tier:kept-read` | some tenths | run | 1 git call for the tree's hashes of 90 crates at 20-50 ms, join each with its dependencies' hashes, look up 90 small records at 0.05 ms each; about 0.1 s
`check-tier:run` | tens of seconds | a changed crate | for the longer of the two checks, compile the changed crate and some 5 users of it at 25 s, then run some 900 tests at 20-50 ms over 22 cores at 2-5 s; the list of steps is only reads at under 1 s; about 30 s
`check-tier:shared-fill` | tens of seconds | a changed crate | compile the libraries left out by the tests, some 5-10 of 90 crates at 5-10 s each, side by side in 2-3 layers at 15-20 s, then link or copy their outputs at under 1 s; about 20 s
`check-tier:slot-tell` | under 0.1 s | run | read 1 record of earlier compile sizes and the list of some 1-10 crates to compile at under 1 ms each, 1 git call at 20 ms; about 0.03 s
`check-tier:slot-wait` | under 0.1 s | run | try some 5-20 lock files at under 0.1 ms each, estimated for finding a place free since the wait accomplishes nothing; about 0.002 s
`check-tier:suite` | some seconds | a suite | start 1 suite of some 50-100 cases, each starting a guard and a small scratch setup at 0.1-0.3 s, over 22 cores with a few slow cases setting the end; suites go side by side; about 2-3 s
`check-tier:test` | some seconds | a changed crate | with the programs built, run the tests of some 6 reached crates, some 900 at 20-50 ms each over 22 cores at 1-2 s, with a few slower tests of 2-4 s setting the end; about 4 s
`decide:decide:approach` | under 0.1 s | a plan section | read 1 plan section and its some 5-10 task files at under 0.1 ms each, look for 1 statement in each; about 0.005 s
`decide:decide:change` | under 0.1 s | a plan section | read some 5-10 task texts and 1 question list at under 0.1 ms each, match rule names against 218 folder names; about 0.01 s
`decide:decide:checklist` | under 0.1 s | a plan section | read 1 plan section and 1 form at under 0.1 ms each, compare some 10-20 answers by presence, length and wording; about 0.005 s
