`make:owed` | under 0.1 s | run | start 0.01 s, read one small list of open items 0.01 s, print it; about 0.03 s
`make:pace` | some tenths | a day's finished tasks | start 0.01 s, read the period's part of the logs, about 12 MB a log file at 200 MB/s for 2-3 files 0.15 s, sum and compare 0.02 s, keep the result and send it off 0.05 s; about 0.25 s
`make:plan-delta` | under 0.1 s | run | start 0.01 s, one git diff of the plan files 0.03 s, cut out the changed sections and write one bundle 0.01 s; about 0.05 s
`make:plan-section` | under 0.1 s | a task | start 0.01 s, read one plan and one task file 0.01 s, look up a rule's history entries among 218 decisions 0.02 s, print; about 0.04 s
`make:plan-verdict` | under 0.1 s | a verdict | start 0.01 s, read the verdict and the changed sections' fingerprint 0.02 s, write one record 0.01 s; about 0.04 s
`make:pool-hold` | under 0.1 s | run | start 0.01 s, read the holds and the named tasks 0.01 s, write one small file 0.01 s; about 0.03 s
`make:process-refs` | some tenths | a process decision | list 20219 files 0.03 s, search 172 MB for the decision's names across 22 cores 0.15 s, read the few affected folders and write their reference files 0.03 s; about 0.2 s
`make:promotion-fix` | tens of seconds | a repair of one or two crates | merge develop 1 s, compile the changed crates and those built on them, about 4, 8 s, run their tests 1 s, text checks 1 s with lint alongside, move develop 0.5 s; about 12 s
`make:quick` | about 1 s | run | start 0.01 s, git status over 20219 files 0.1 s, check the changed documents and text 0.1 s, compare derived files with their sources across the cores 0.5 s; about 0.7 to 1 s
`make:rule-history` | under 0.1 s | a rule or a search | start 0.01 s, read the rule cards and the history entries of 218 decisions, some hundred small files 0.03 s, print; about 0.05 s
`make:rust-compiles` | some seconds | a crate | type-check one crate of about 11000 lines with and without its tests, side by side 3 s, start and freshness of its dependencies 0.3 s; about 3.5 s
`make:rust-test` | some seconds | a changed crate | compile one changed crate's test program 4 s, link 1 s, run the modules' tests 0.2 s; about 5 s
`make:split-count` | some tenths | run | list 20219 files 0.03 s, sort each by path 0.02 s, read 3068 task files 0.08 s, search 172 MB for ties across 22 cores 0.2 s; about 0.35 s
`make:task-add` | some tenths | a task | start 0.01 s, read 3068 task files for the next id and likenesses 0.08 s, attach the question lists 0.01 s, write and check one file 0.02 s; about 0.12 s
`make:task-files` | under 0.1 s | run | start 0.01 s, read and parse the heads of 3068 small files at about 0.02 ms each 0.06 s, print 0.01 s; about 0.08 s
`make:task-time` | some tenths | a week's window | read the window's part of the event log, about 7 files of 12 MB at 200 MB/s 0.4 s, add up by task, category and command 0.05 s; about 0.45 s
`make:task-time-turns-and-tokens` | some tenths | a week's window | read the window's part of the logs, about 80 MB at 200 MB/s 0.4 s, git log of the window's landings 0.05 s, sum and print 0.05 s; about 0.5 s
`make:ttt` | some tenths | a day's window | read the window's part of the logs, 2-3 files of 12 MB at 200 MB/s 0.15 s, git log of the landings 0.05 s, sum the steps and write one page 0.05 s; about 0.25 s
`make:under-load` | tens of seconds | a hundred runs of one test | compile the crate's test program 5 s, start the load 1 s, five rounds of twenty runs at about 1 s each under load 5 s, stop what is left 0.2 s; about 11 s
`make:wait-reply` | tens of seconds | a plan review | the wait is as long as an agent's review: read the bundle and a few files in some calls 10 s, write about 4,000 tokens of thought and verdict at 7.25 s per 1,000 29 s; about 40 s
`make:word-origin` | some seconds | a word | find the files that hold the word now, 172 MB across the cores 0.15 s, then walk 51696 commits limited to those files and compare the word's count in each version 3 s; about 3 s
`pace:tool-build` | some seconds | a changed crate | compile one changed crate incrementally 3 s, link the program 1 s, check that the rest is fresh 0.2 s; about 4 s
`plan-section:plan-section:read` | under 0.1 s | run | read one plan, or its archive, of at most some MB 0.01 s, find the headings and cut out the sections 0.01 s; about 0.02 s
`plan-section:plan-section:start` | under 0.1 s | run | start one compiled program 0.01 s, read its arguments and settings 0.01 s; about 0.02 s
`plan-section:run` | under 0.1 s | run | start 0.01 s, read one plan and the question lists 0.02 s, look up the rule's history entries 0.02 s, print; about 0.05 s
`process-looks:run` | about 1 s | a due look | find the due looks among 218 decisions 0.02 s, run the look's figure command over its window of the logs 0.5 s, write and commit the record on staging 0.2 s, send the request for judgment 0.05 s; about 0.8 s
`promotion-fix:build` | some seconds | a repair of one or two crates | compile the changed crates and those built on them, about 4, partly side by side 7 s, link their test programs 1 s; about 8 s
`promotion-fix:run` | tens of seconds | a repair of one or two crates | merge develop 1 s, compile about 4 crates 8 s, run their tests 1 s, text checks 1 s with lint alongside, move develop 0.5 s; about 12 s
`promotion-fix:slot-tell` | under 0.1 s | a build | compare file times of the crates to be built, at most 4506 files, 0.02 s, write one small record; about 0.03 s
`promotion-fix:suite` | about 1 s | a suite | some 50 cases that each start the hook and a small fixture at 0.1 s, about eight side by side 0.7 s, start and report 0.1 s; about 0.8 s
`promotion-fix:test` | some tenths | a repair of one or two crates | about 4 crates' tests, 600 at 20 ms across 22 cores 0.55 s, start the already compiled programs 0.05 s; about 0.6 s
`promotion:builder-steps` | some tenths | run | read the list of steps 0.01 s, read what the logs gained since the last look, about 12 MB at 200 MB/s 0.06 s, compare each step 0.01 s, send the day's message 0.05 s; about 0.13 s
`promotion:hooks-changed` | about 1 s | a changed hook's suite | git diff against develop 0.05 s, some 50 cases that each start the hook at 0.1 s, about eight side by side 0.7 s; about 0.8 s
`promotion:rust-changed` | some seconds | a change of one or two crates | git diff and the altered public items 0.1 s, compile the test programs of about 4 crates 8 s, run some 600 tests across the cores 0.6 s; about 9 s
`queue:run` | some tenths | run | start 0.01 s, read 3068 task files 0.08 s, read the claims and the last 7 days' call-outs 0.05 s, order and print 0.02 s; about 0.16 s
`quick:quick` | about 1 s | run | git status over 20219 files 0.1 s, check the changed documents and text 0.1 s, compare derived files with their sources across the cores 0.5 s, record the green 0.01 s; about 0.7 to 1 s
`rust-compiles:check` | some seconds | a crate | type-check one crate of about 11000 lines with and without its tests, side by side 3 s, freshness of its dependencies 0.2 s; about 3 s
`rust-test:build` | some seconds | a changed crate | compile one changed crate's test program incrementally 4 s, link 1 s; about 5 s
`rust-test:kept-read` | under 0.1 s | a crate | read and fingerprint about 50 source files, 0.5 MB, 0.01 s, look up the kept results 0.01 s; about 0.02 s
`rust-test:lock-wait` | under 0.1 s | run | take one file lock, under 0.01 s; the estimate is for finding it free, as a wait for a turn accomplishes nothing
`rust-test:run-keep` | under 0.1 s | run | fingerprint the changed files 0.02 s, write one output file and its result 0.01 s; about 0.03 s
`rust-test:run-start` | under 0.1 s | run | fingerprint the changed files 0.02 s, look up a kept output and a running call 0.01 s, start one process 0.01 s; about 0.04 s
`rust-test:shared-began` | under 0.1 s | run | compare the kept text fingerprints of at most 90 crates 0.02 s, remove the few compiled copies no longer needed 0.01 s; about 0.03 s
`rust-test:slot-small` | under 0.1 s | run | take one of the small places, a file lock, under 0.01 s; the estimate is for finding the place free
`rust-test:slot-tell` | under 0.1 s | run | compare the file times of the crates to be built, at most 4506 files, 0.02 s, decide and write one line; about 0.03 s
`rust-test:slot-wait` | under 0.1 s | run | take one of the compiler places, a file lock, under 0.01 s; the estimate is for finding the place free
`rust-test:test` | some tenths | a changed crate | start one compiled test program 0.02 s, about 150 tests at 20 ms across 22 cores 0.14 s, read the results 0.01 s; about 0.17 s
`rust-test:times-back` | under 0.1 s | run | look at the file times of 4506 sources 0.02 s, fingerprint the few that differ 0.01 s, set their times; about 0.03 s
`rust-test:times-kept` | under 0.1 s | run | look at the file times of 4506 sources 0.02 s, fingerprint only the changed ones 0.01 s, write one record 0.01 s; about 0.04 s
`rust-test:tool-build` | some seconds | a changed crate | compile one changed crate incrementally 3 s, link the tool 1 s, check that the rest is fresh 0.2 s; about 4 s
`rust-test:tool-start` | under 0.1 s | run | compare the tool's record with the file times of its sources, at most 4506, 0.02 s, start one compiled program 0.01 s; about 0.03 s
`rust:slot-wait` | under 0.1 s | run | take one of the compiler places, a file lock, under 0.01 s; the estimate is for finding the place free
`rust:tool-build` | some seconds | a changed crate | compile one changed crate incrementally 3 s, link the tool 1 s, check that the rest is fresh 0.2 s; about 4 s
`split-count:split-count:ties` | some tenths | run | read 20219 files, 172 MB, and search them for names of the other side across 22 cores 0.2 s, gather the hits by kind 0.03 s; about 0.25 s
`static:cover-run` | some seconds | a changed crate | compile one changed crate's tests with counters 5 s, link 1 s, run about 150 tests 0.2 s, merge the counts and compare the lines 0.5 s; about 7 s
`static:lint` | some seconds | a changed crate | lint one changed crate of about 11000 lines with its tests 4 s, check what is built on it alongside 1 s; about 5 s
`static:run` | some seconds | a change of one or two crates | the checks go side by side, so the longest counts: coverage of the changed crates 7 s, with lint 5 s and text checks 1 s beside it, gather the failures 0.1 s; about 7 s
`task-add:run` | some tenths | a task | start 0.01 s, read 3068 task files for the next id and likenesses 0.08 s, attach the question lists 0.01 s, write and check one file 0.02 s; about 0.12 s
`task-add:task-add:asks` | under 0.1 s | a task | read the title and details given, one feature list and the question lists' conditions, some ten small files 0.01 s, match them 0.01 s; about 0.02 s
`task-add:task-add:checks` | under 0.1 s | a task | read one small file 0.001 s, run the text checks on its some dozens of lines 0.01 s; about 0.01 s
`task-add:task-add:holds` | under 0.1 s | a task | compare one title and its words with 3068 tasks already in memory 0.02 s, settle hold and priority from one feature's entry 0.01 s; about 0.03 s
`task-add:task-add:lists` | under 0.1 s | a task | read a few question lists 0.01 s, put them into one text 0.001 s; about 0.01 s
`task-add:task-add:read` | under 0.1 s | run | read and parse 3068 small task files at about 0.02 ms each 0.06 s, the lists beside them 0.01 s; about 0.07 s
`task-add:task-add:rule` | under 0.1 s | a task | read the rule cards and one decision's entries 0.02 s, check three entries 0.001 s; about 0.02 s
`task-add:task-add:start` | under 0.1 s | run | start one compiled program 0.01 s, take in its arguments or one small input file 0.001 s; about 0.01 s
`task-files:run` | under 0.1 s | run | read and parse the heads of 3068 small files at about 0.02 ms each 0.06 s, print the list 0.01 s; about 0.07 s
`test-times:slot-wait` | under 0.1 s | run | take one of the compiler places, a file lock, under 0.01 s; the estimate is for finding the place free
`test:rust/gate/crates/author` | about 1 s | a suite | compile 1299 lines with their tests 1 s, link 0.5 s, run 14 tests side by side 0.05 s; about 1.6 s
`test:rust/gate/crates/checks` | some seconds | a suite | compile 25255 lines with their tests 5 s, link 1 s, run 410 tests at 10 ms across 22 cores 0.2 s; about 6 s
`test:rust/gate/crates/cohort` | some seconds | a suite | compile 3967 lines with their tests 2 s, link 0.7 s, run 57 tests at some 50 ms across 22 cores 0.15 s; about 3 s
