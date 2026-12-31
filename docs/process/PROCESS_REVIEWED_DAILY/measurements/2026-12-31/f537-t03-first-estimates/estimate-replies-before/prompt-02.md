`decide:decide:lint` | under 0.1 s | run | read one plan section of some hundred lines and the open-task index, about 10 small files at 0.1 ms, and match some patterns: about 10 ms
`decide:decide:questions` | under 0.1 s | run | read one plan section and one question list, 2 to 5 small files, and match answers to tasks: about 5 ms
`decide:decide:read` | under 0.1 s | run | read one feature's plan file or files, some 100 KB, and cut out the named section: about 5 ms
`decide:decide:start` | under 0.1 s | run | parse the arguments, find the feature's folder and read the task's row and its procedure mark, a few small files: about 5 ms
`decide:run` | some tenths | a task or bundle | start one program 10 ms, read the plan section, question lists and named task files, some 20 files at 0.1 ms, a few git calls at 10 ms for the bundle, write it: about 0.1 to 0.2 s
`decide:run-keep` | under 0.1 s | run | hash the few files the run read, some 20 at 0.1 ms, and write one small record: about 5 ms
`decide:run-start` | under 0.1 s | run | read one record and compare the state of some 20 files at 0.1 ms: about 5 ms
`decide:tool-start` | under 0.1 s | run | compare the compiled program's stamp with its sources, some hundred file stats at 5 us, and start it at 10 ms: about 20 ms, no compile on an ordinary run
`develop-fix:build` | tens of seconds | a fix of one or two crates | pick one commit onto a kept scratch tree 0.5 s, compile 1 or 2 changed crates and the test programs that need them on 22 cores, about 5 to 10 s each, and link: about 20 s
`figures:suite` | some seconds | a suite | start the compiled guard some 100 to 200 times at 10 to 20 ms with small fixtures, side by side on several cores: about 2 to 3 s
`format:format` | about 1 s | run | find the changed files with git 0.1 s and format them; even all 4506 files, 989868 lines at some 100000 lines a second a core over 22 cores, come to 0.5 to 1 s
`guard-messages:guard-cases` | some seconds | a suite | start the compiled guard some 100 to 200 times at 10 to 20 ms, side by side on several cores, and write the rendered messages: about 2 to 3 s
`guard-messages:slot-wait` | under 0.1 s | run | the place found free: try a handful of lock files at 0.1 ms each; any wait for a turn accomplishes nothing and is not counted
`guard-messages:tool-build` | some seconds | one changed crate | check freshness 0.2 s, compile one crate of some ten thousand lines unoptimized 2 to 4 s, link 1 s: about 4 s
`help:run` | under 0.1 s | run | read the Makefile and its included parts, some 10 files, and print one line a target: about 10 ms
`hook:Stop` | some tenths | run | start one program 10 ms, read the tail of the transcript and some 20 small state files, a git status over 20219 files at 50 to 100 ms: about 0.15 s
`hook:SubagentStop` | some tenths | run | start one program 10 ms, read the agent's transcript of a few MB for its cost 20 ms, a git status and one or two git calls for readiness 0.1 s, write a few records: about 0.15 s
`hook:UserPromptSubmit` | some tenths | run | start one program 10 ms, read the lane's state, run records and owed list, some 20 small files, a git status or fetch-free compare 50 to 100 ms, signal any idle run, append one line: about 0.15 s
`hook:batching-hooks` | under 0.1 s | run | start 10 ms, read the last 100 KB or so of the transcript and classify a few turns: about 15 ms
`hook:builder-confine-hooks` | under 0.1 s | run | start 10 ms, read the brief's record and the tree assignment, 2 small files, and compare paths: about 12 ms
`hook:builder-stop-hooks` | some tenths | run | start 10 ms, look up the agent's background commands, a git status over 20219 files 50 to 100 ms and the task's check record: about 0.12 s
`hook:checks-hooks` | under 0.1 s | run | start 10 ms, read the check state, compare the held plan text of one or two files and write the state back: about 15 ms
`hook:clone-sync-hooks` | some tenths | run | start 10 ms, compare base and tip with 2 or 3 git calls at 10 ms, a git status 50 to 100 ms before a clean tree is moved, read the lane's state: about 0.15 s
`hook:context-cap-hooks` | under 0.1 s | run | start 10 ms, read the last usage entry from the transcript's tail, some 100 KB: about 12 ms
`hook:escalation-hooks` | under 0.1 s | run | start 10 ms, read the turn's messages from the transcript's tail and the owed list, match patterns, write a record: about 20 ms
`hook:event-log-hooks` | under 0.1 s | an event | start 10 ms, find the active feature from one small file and append one line at the log's end: about 11 ms
`hook:finished-run-hooks` | under 0.1 s | run | start 10 ms, read some 20 run records at 0.1 ms and check whether their processes live: about 15 ms
`hook:gate-write-hooks` | under 0.1 s | run | start 10 ms, read the tree's gate lock and compare one path: about 11 ms
`hook:guard-file-hooks` | under 0.1 s | run | start 10 ms, match one path against the guard list, read the declaration and scan the edit's text: about 12 ms
`hook:idle-tests-hooks` | under 0.1 s | run | start 10 ms, read the idle state and last verdict, launch a detached run or signal one; whether the tree changed can be judged in that detached run: about 20 ms
`hook:last-run-hooks` | some tenths | run | start 10 ms, fingerprint the tree by a git status over 20219 files 50 to 100 ms plus hashing the changed files, read the kept output: about 0.12 s
`hook:listed-hooks` | under 0.1 s | an event | start one program 10 ms, judge some 20 guards within it or side by side, each reading a few small files at 1 to 2 ms: about 50 ms
`hook:make-only-hooks` | under 0.1 s | run | start 10 ms, parse one command line and match it against the rules: about 11 ms
`hook:pool-idle-hooks` | under 0.1 s | run | start 10 ms, read the lane's state, its holds and the live waiters, some 10 small files: about 15 ms
`hook:readme-hooks` | under 0.1 s | run | start 10 ms, match the call's paths for a README and look for the quoted authorization: about 11 ms
`hook:source-block-hooks` | under 0.1 s | run | start 10 ms, read the one file being changed, apply the change in memory and compare its marked blocks: about 12 ms
`hook:static-runs-hooks` | under 0.1 s | run | start 10 ms, read the task's count of runs since its landing, and for a refusal name the crates from one git diff at 20 ms: about 30 ms
`hook:wake-calls-hooks` | under 0.1 s | run | start 10 ms, read the transcript backward to the last wake, up to a few MB at some 500 MB a second: about 20 ms
`hook:wakeup-hooks` | under 0.1 s | run | start 10 ms, read the pending wakeup's record or the transcript's tail: about 12 ms
`hooks-test:run` | some seconds | the changed suites | find the changed suites 0.1 s, run a few of them side by side at 2 to 3 s each, the other checks on guards and tools about 1 s beside them, write the pass: about 4 s
`hooks-test:slot-wait` | under 0.1 s | run | the place found free: try a handful of lock files at 0.1 ms each; any wait for a turn accomplishes nothing and is not counted
`hooks-test:suite` | some seconds | a suite | start the guard some 100 to 200 times at 10 to 20 ms with small fixtures, side by side on several cores: about 2 to 3 s
`hooks-test:tool-build` | some seconds | one changed crate | check freshness 0.2 s, compile one crate of some ten thousand lines unoptimized 2 to 4 s, link 1 s: about 4 s
`lint-fix:lint-fix` | tens of seconds | a crate | lint-check one crate of about 11000 lines with its tests 3 to 5 s, apply the fixes and check again 3 to 5 s, format 0.1 s, strict lint 3 to 5 s: about 12 s
`lint-fix:lint-joined` | some seconds | a family of one or two crates | lint-check the crates together 3 to 5 s, write the fixes and check once more 3 to 5 s: about 8 s
`lint-fix:lock-wait` | under 0.1 s | run | the build output found free: try one lock at 0.1 ms; the wait for another run accomplishes nothing and is not counted
`lint-fix:slot-small` | under 0.1 s | run | the place found free: try a handful of lock files at 0.1 ms each; any wait for a turn is not counted
`lint-fix:slot-wait` | under 0.1 s | run | the place found free: try a handful of lock files at 0.1 ms each; any wait for a turn is not counted
`look-script:run` | some tenths | run | start a script 30 ms, read 218 decision folders at 0.1 ms a file, or the last seven days at the logs' ends, some 100 MB at 500 MB a second, and count: about 0.3 s
`make:arbiter-bundle` | some tenths | a trigger | start 10 ms, read the feature's round records, some 20 small files, a few git diffs of the edits at 20 ms, compare the rounds and write the bundle: about 0.15 s
`make:arbiter-ruled` | under 0.1 s | run | start 10 ms, check the ruling against its trigger and write one small record for each: about 15 ms
`make:builder-checks` | tens of seconds | a task of one or two crates | compile-free checks on the changed files 1 to 2 s and a trial merge with staging 0.2 s, beside compiling 1 or 2 crates' tests 5 to 10 s each and running the some 150 to 300 that reach the change 2 to 5 s: about 15 to 20 s
`make:builder-done` | about 1 s | a task | compare the tree with the checked fingerprint 0.1 s, apply some hundred lines onto staging's tip 0.3 s, commit 0.2 s, write the hand-in record: about 0.7 to 1 s
`make:builder-next` | some tenths | run | start 10 ms, read the run list and its open tasks' files, at most 3068 at 0.05 ms or 0.15 s, and the pool's state of some twenty trees: about 0.2 s
`make:builder-steps-cost` | some tenths | a day | start 10 ms, read one day's end of the logs, some 20 to 50 MB at 200 MB a second parsed on several cores, sum by step and sort: about 0.2 s
`make:builder-trees` | about 1 s | run | read some twenty tree records, ask git once for the commits develop lacks 0.1 s, and size some twenty build outputs side by side, about 20000 files each at 5 us a stat over 22 cores: about 0.5 to 1 s
`make:decide` | some tenths | a task or bundle | start 10 ms, read the plan section, question lists and named files, some 20 at 0.1 ms, a few git calls at 10 ms, write the bundle; the reviewer's ruling comes after: about 0.15 s
`make:designate` | under 0.1 s | run | start 10 ms, read and write one small designation file and look up the named tasks: about 15 ms
`make:disk-sweep` | some seconds | run | stat the build output of some twenty trees and the scratch folders, some 500000 to 1000000 files at 5 to 10 us, side by side on the one drive: about 2 to 3 s for the listing
`make:docs` | under 0.1 s | run | read the Makefile's parts, some 10 files, render one page, compare and write it: about 15 ms
`make:file-staged` | about 1 s | run | git status 0.1 s, commit a few files 0.2 s, bring the commit onto staging's tip and update it 0.3 to 0.5 s: about 0.8 s
`make:format` | some tenths | a crate or the changed files | find the files 0.05 s and format one crate of about 50 files and 11000 lines at 100000 lines a second a core over several cores: about 0.1 to 0.2 s
`make:guard-edit` | under 0.1 s | run | start 10 ms, write one permit with its end time and append one line to the guard log: about 12 ms
`make:guard-log` | some tenths | run | start 10 ms and read the recorded firings, some tens of MB at 200 MB a second if they have a log of their own or an index kept at its end: about 0.2 s
`make:guard-messages` | some seconds | a changed guard | compile the one changed crate and link 4 s, run its suite of some 100 to 200 starts side by side 2 to 3 s, compare each message with its budget and review record 10 ms: about 7 s
`make:help` | under 0.1 s | run | read the Makefile and its parts, some 10 files, and print one line a target: about 10 ms
`make:hooks-test` | some seconds | a suite | compile the one changed guard crate and link 4 s, run the named suite of some 100 to 200 starts side by side 2 to 3 s: about 7 s
`make:how-sure` | some tenths | run | start 10 ms, read the two periods' hand-ins from the lane's log, at most 25 MB at 200 MB a second or 0.12 s, and draw some 10000 resamples of some hundred figures 10 to 50 ms: about 0.2 s
`make:lane` | under 0.1 s | run | start 10 ms, read the lane's state, queue and open repairs, some 20 small files, the log's tail and 1 or 2 git calls at 10 ms for the runner's build against main: about 40 ms
`make:lint-fix` | tens of seconds | one or two crates | lint-check with fixes 3 to 5 s, check again after them 3 to 5 s, format 0.1 s, strict lint 3 to 5 s, measure the changed functions' lengths 0.1 s: about 12 to 15 s
