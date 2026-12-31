`make:owed` | under 0.1 s | run | start one small program 0.01 s, read the session's record of owed items 0.01 s, print; about 0.02 s
`make:pace` | some tenths | a day's tasks | read the period's end of the event log, some 50 MB, 0.1 s, parse it on several cores 0.2 s, sum against limits and write the result 0.02 s, hand off to the reader without waiting; about 0.3 s
`make:plan-delta` | under 0.1 s | run | one git diff over the plan files 0.03 s, read the few changed plans and cut out their sections 0.01 s, write one bundle; about 0.05 s
`make:plan-section` | under 0.1 s | a task | start 0.01 s, read one plan and one task file 0.01 s, look up the rule's history entries in 218 small folders 0.02 s; about 0.04 s
`make:plan-verdict` | under 0.1 s | a verdict | start 0.01 s, hash the few changed sections 0.01 s, write one record; about 0.03 s
`make:pool-hold` | under 0.1 s | run | start 0.01 s, read the holds and check the named picks' files 0.01 s, write one small file; about 0.03 s
`make:process-refs` | some tenths | a decision | one search of 172 MB in 20219 files for the affected decisions' names, side by side on 22 cores 0.2 s, read their folders and write a few reference files 0.02 s; about 0.25 s
`make:promotion-fix` | tens of seconds | a repair of one or two crates | merge develop 0.5 s, compile some three crates with their tests, partly one after another, 15 s, lint and text checks alongside, run their tests 1 to 2 s, move develop 0.2 s; about 17 s
`make:quick` | some tenths | a hundred changed lines | find what changed among 20219 files 0.1 s, check the few changed documents and the derived files that hang on them side by side 0.2 s, kept results for the rest; about 0.3 s
`make:rule-history` | under 0.1 s | a rule or a search | start 0.01 s, read the rule cards and the entries of 218 decision folders, a few MB, 0.03 s, match and print; about 0.05 s
`make:rust-compiles` | some seconds | a crate | type-check one crate of some 11000 lines with its tests, no linking, dependencies already built; about 4 s
`make:rust-test` | some seconds | a crate | compile and link one changed crate's test program 5 s, run the changed modules' tests, some 150 at most, side by side 0.5 s; about 6 s
`make:split-count` | some tenths | run | list 20219 tracked files from the index 0.02 s, place each by its path 0.01 s, search 172 MB for ties on 22 cores 0.2 s, read 3068 task files 0.05 s; about 0.3 s
`make:task-add` | some tenths | a task | start 0.01 s, read 3068 task files 0.05 s, compare for a like task 0.02 s, read lists and rule 0.01 s, write and check one file 0.02 s; about 0.11 s
`make:task-files` | under 0.1 s | run | start 0.01 s, read and parse the heads of 3068 small files on several cores 0.04 s, print; about 0.06 s
`make:task-time` | some tenths | a day's window | read the window's end of the logs, some 50 MB, 0.1 s, parse on several cores 0.2 s, list the landed commits 0.03 s, sum by category; about 0.4 s
`make:task-time-turns-and-tokens` | some tenths | a day's window | read the window's end of the usage and event logs, some 50 MB, 0.1 s, parse 0.2 s, list the landed commits 0.03 s, sum; about 0.4 s
`make:ttt` | some tenths | a day's window | read and parse the window's log lines, some 50 MB, 0.3 s, list the landed commits 0.03 s, sum per task and write one page 0.05 s; about 0.4 s
`make:under-load` | tens of seconds | a hundred runs of one test | compile the one crate's test program 5 s, bring up the load 1 s, five rounds of twenty runs at about 1 s each on a full machine 5 s, stop what is left 0.5 s; about 12 s
`make:wait-reply` | tens of seconds | a review | the wait is the reviewer's work: an agent reads the bundle and looks up some five files 15 s, then thinks and writes a few thousand tokens 30 s; about 45 s
`make:word-origin` | about 1 s | a word | search the tracked files for the word 0.2 s, then walk the history of the few files that hold it through 51696 commits, comparing only their versions, 1 s; about 1.2 s
`pace:tool-build` | some seconds | a changed crate | compile one changed crate 3 s, recompile what stands on it and link the program 2 s; about 5 s
`plan-section:plan-section:read` | under 0.1 s | run | read one or two plan files of at most some MB and find the headings asked for; about 0.01 s
`plan-section:plan-section:start` | under 0.1 s | run | start one compiled program and parse its words; about 0.01 s
`plan-section:run` | under 0.1 s | run | start 0.01 s, read the plan, the cited sections and question lists 0.01 s, find the rule's history entries in 218 small folders 0.02 s; about 0.04 s
`process-looks:run` | some tenths | a due look | read the decision's record 0.01 s, take its figures from the log's recent end 0.3 s, commit the record on staging 0.1 s, ask an agent without waiting for it; about 0.4 s
`promotion-fix:build` | tens of seconds | a repair of one or two crates | compile some three crates and their test programs, the repaired ones and those built on them, partly one after another at 5 s each; about 15 s
`promotion-fix:run` | tens of seconds | a repair of one or two crates | merge develop 0.5 s, compile some three crates with tests 15 s, lint and text checks alongside, run the tests 1 to 2 s, move develop 0.2 s; about 17 s
`promotion-fix:slot-tell` | under 0.1 s | a build | compare the file times of the few crates concerned with their last build 0.02 s, write one small note; about 0.02 s
`promotion-fix:suite` | about 1 s | a suite | some fifty cases, each starting the hook once or twice at 0.05 to 0.1 s, side by side on several cores; about 1 s
`promotion-fix:test` | about 1 s | a crate | start one compiled test program and run some 150 tests side by side, a few of them starting git or other programs; about 1 s
`promotion:builder-steps` | some tenths | run | read the list of steps and its rows 0.01 s, read the logs' new end since the last look, some 20 MB, 0.1 s, compare and name; about 0.15 s
`promotion:hooks-changed` | about 1 s | a changed hook's suite | one git diff to find the changed hooks 0.03 s, some fifty cases starting the hook at 0.05 to 0.1 s, side by side; about 1 s
`promotion:rust-changed` | tens of seconds | a change of one or two crates | diff for the changed crates and altered items 0.1 s, compile two changed crates and those built on them in some three stages at 4 s 12 s, run their tests 1 s; about 13 s
`queue:run` | under 0.1 s | run | start 0.01 s, read 3068 task files on several cores 0.04 s, read the claims and the last 7 days' call-outs 0.01 s, order and print; about 0.07 s
`quick:quick` | some tenths | a hundred changed lines | find what changed among 20219 files 0.1 s, check the changed documents and the derived files that hang on them side by side 0.2 s, write the green record; about 0.3 s
`rust-compiles:check` | some seconds | a crate | type-check one crate of some 11000 lines with its tests, no linking, dependencies already built; about 4 s
`rust-test:build` | some seconds | a crate | compile one changed crate with its tests 4 s and link its test program 1 s; about 5 s
`rust-test:kept-read` | under 0.1 s | a crate | read and hash some 50 source files, about 0.5 MB, 0.01 s, compare with the kept results; about 0.01 s
`rust-test:lock-wait` | under 0.1 s | run | take one file lock, the directory found free; well under 0.01 s
`rust-test:run-keep` | under 0.1 s | run | hash the changed files 0.01 s, write one output and one result file; about 0.02 s
`rust-test:run-start` | under 0.1 s | run | work out the code's present state from the changed files 0.04 s, look up one kept result and one running mark, start one process 0.01 s; about 0.05 s
`rust-test:shared-began` | under 0.1 s | run | compare the kept text marks of up to 90 crates with the shared builds' 0.03 s, remove the few files of a crate's own copy 0.01 s; about 0.04 s
`rust-test:slot-small` | under 0.1 s | run | take one lock among a few small places, a place found free; well under 0.01 s
`rust-test:slot-tell` | under 0.1 s | run | look at the file times of the crates to be built, at most 4506 files, 0.02 s, compare with their last build and decide; about 0.03 s
`rust-test:slot-wait` | under 0.1 s | run | take one lock among a few places, a place found free; well under 0.01 s
`rust-test:test` | about 1 s | a crate | start one compiled test program and run some 150 tests side by side, a few of them starting other programs; about 1 s
`rust-test:times-back` | under 0.1 s | run | look at the times of 4506 source files 0.02 s, hash the few that were rewritten 0.01 s, set their times; about 0.03 s
`rust-test:times-kept` | under 0.1 s | run | look at the times of 4506 source files 0.02 s, hash only the changed ones 0.01 s, write one record 0.01 s; about 0.04 s
`rust-test:tool-build` | some seconds | a changed crate | compile one changed crate 3 s, recompile what stands on it and link the tool 2 s; about 5 s
`rust-test:tool-start` | under 0.1 s | run | compare the tool's sources with its build's mark by file times 0.03 s, start one compiled program 0.01 s; about 0.04 s
`rust:slot-wait` | under 0.1 s | run | take one lock among a few places, a place found free; well under 0.01 s
`rust:tool-build` | some seconds | a changed crate | compile one changed crate 3 s, recompile what stands on it and link the tool 2 s; about 5 s
`split-count:split-count:ties` | some tenths | run | read and search 20219 files, 172 MB, for paths and names of the other side on 22 cores 0.2 s, gather by kind 0.02 s; about 0.25 s
`static:cover-run` | tens of seconds | a change of one or two crates | compile two crates with counters and their tests 8 s, run some 300 tests 2 s, merge the counts and compare the lines 2 s; about 12 s
`static:lint` | some seconds | a change of one or two crates | hash the inputs to find the changed crates 0.05 s, lint two crates of some 11000 lines with their tests, partly side by side, 6 s; about 6 s
`static:run` | tens of seconds | a change of one or two crates | the checks go side by side, so the longest counts: coverage's build and tests of two crates 12 s, with lint 6 s and text checks 0.3 s beside it; about 12 s
`task-add:run` | some tenths | a task | start 0.01 s, read 3068 task files 0.05 s, compare for a like task 0.02 s, read lists and rule 0.01 s, write and check one file 0.02 s; about 0.11 s
`task-add:task-add:asks` | under 0.1 s | a task | read the given words and the question lists' conditions, a few small files, and match them; about 0.01 s
`task-add:task-add:checks` | under 0.1 s | a task | read one small file and hold it against the rules of its form; about 0.01 s
`task-add:task-add:holds` | under 0.1 s | a task | compare one title and text with 3068 tasks already in memory 0.02 s, read the feature's hold and priority 0.01 s; about 0.03 s
`task-add:task-add:lists` | under 0.1 s | a task | read a few question lists of some KB and add them to one text; about 0.01 s
`task-add:task-add:read` | under 0.1 s | run | read and parse 3068 small task files and the features' lists on several cores; about 0.05 s
`task-add:task-add:rule` | under 0.1 s | a task | find one rule among 218 decision folders 0.02 s, check three entries' form 0.01 s; about 0.03 s
`task-add:task-add:start` | under 0.1 s | run | start one compiled program and parse its words; about 0.01 s
`task-files:run` | under 0.1 s | run | start 0.01 s, read and parse the heads of 3068 small files on several cores 0.04 s, print; about 0.06 s
`test-times:slot-wait` | under 0.1 s | run | take one lock among a few places, a place found free; well under 0.01 s
`test:rust/gate/crates/author` | under 0.1 s | a suite | start one compiled program 0.01 s, 14 tests side by side on small temporary files at some 0.03 s each; about 0.05 s
`test:rust/gate/crates/checks` | some tenths | a suite | start one compiled program 0.01 s, 410 tests on short texts at some 0.01 s each, 4 s of work over 22 cores; about 0.2 s
`test:rust/gate/crates/cohort` | some tenths | a suite | start one compiled program 0.01 s, 57 tests, many setting up a small git repository at some 0.1 s each, 6 s of work over 22 cores; about 0.3 s
