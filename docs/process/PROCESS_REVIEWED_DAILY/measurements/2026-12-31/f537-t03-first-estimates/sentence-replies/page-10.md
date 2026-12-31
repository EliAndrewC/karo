`test:rust/gate/crates/wait_reply` | It is known whether each unit test of the one crate that waits for an agent's reply passes or fails as that crate now stands.
`test:rust/gate/programs/measure` | It is known whether each unit test of the one crate that is the gate's program for the measurement verbs passes or fails as that crate now stands.
`test:rust/guard` | It is known whether each unit test of the one crate that runs every guard on a tool call's hook event and merges their answers passes or fails.
`test:rust/guard/builders` | It is known whether each unit test of the one crate holding the guards on builders and their pool passes or fails.
`test:rust/guard/command_rules` | It is known whether each unit test of the one crate holding the guards that judge a call itself (the command's shape, make-only, waits, guard files, writes under a running gate, a builder past its context) passes or fails.
`test:rust/guard/questions` | It is known whether each unit test of the one crate holding the guards on the session's questions, promises, owed list and coordinator calls passes or fails.
`test:rust/guard/run_state` | It is known whether each unit test of the one crate holding the guards that read what is running or was run passes or fails.
`test:rust/guard/session` | It is known whether each unit test of the one crate holding the guards on the session's conduct, its coordinator, dispatches and reviews passes or fails.
`test:rust/guard/shared/base` | It is known whether each unit test of the one shared crate of rules and helpers that the guards' hooks and the gate read (escape rule, make targets, waits, kept files, diffs, settings, usage) passes or fails.
`test:rust/guard/shared/check_rounds` | It is known whether each unit test of the one crate keeping the record checks in flight, their rounds, replies and owed triggers passes or fails.
`test:rust/guard/shared/held_git` | It is known whether each unit test of the one crate that stands in for git in other tests passes or fails.
`test:rust/guard/shared/hooks` | It is known whether each unit test of the one crate holding the hook protocol and the guards the gate's crates call passes or fails.
`test:rust/guard/shared/lane` | It is known whether each unit test of the one crate holding the lane's log, wakes, holds and tier settings and the pool's hold passes or fails.
`test:rust/guard/shared/os` | It is known whether each unit test of the one crate that reaches outside the program (other programs, temporary directories, locks, the session and its transcript, the guard log, dates) passes or fails.
`test:rust/guard/shared/queue` | It is known whether each unit test of the one crate holding the builders' queue, its policy, the handout of pool trees and the record of passed-over picks passes or fails.
`test:rust/guard/shared/records` | It is known whether each unit test of the one crate that reads the project's specs, their archive, the ledger and the records beside them passes or fails.
`test:rust/guard/shared/tree_walk` | It is known whether each unit test of the one crate that judges where a shell command's writes land passes or fails.
`test:rust/guard/tree_rules` | It is known whether each unit test of the one crate holding the guards on what a call writes or reads in the tree passes or fails.
`test:rust/guard/upkeep` | It is known whether each unit test of the one crate holding the guards that keep the machine and the trees in order passes or fails.
`ttt:run` | A page reports where the builders' time went and what the time, turns and tokens of the tasks finished between two given times were, with a line told for each task and the page's link, and no earlier page is overwritten.
`ttt:tool-build` | The project's own program that makes the report is compiled from its source as it now stands.
`under-load:under-load` | It is known how many runs of a given command failed, and how many were cut off at the time limit, when the asked number of copies and repeats ran beside the asked extra load, with the machine's load told, the run logged and none of its processes left running.
`wait-reply:run` | The dispatched agent's final reply in the required form is saved whole to the reply file, or it is told that the reply is still owed; it waits for that one agent's final reply.
`watchdog:run` | The session is told which conditions needing its action now hold (such as overdue owed items, idle builders with work offered, a stalled main branch or status faults), having waited for a lane event worth waking on, or for such a condition to hold while the session is quiet.
`watchdog:task-add:start` | The filing of one follow-up task has begun: the program that files it is running and has the request, with nothing yet checked or filed.
