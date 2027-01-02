# The question list for an overloaded machine

Load this file when: `make watchdog` says that the machine is overloaded, or you are about to say that things are slow because it is.

Written on 2027-01-01 (S2510) from the GM's words of 2026-12-31: "some kind of checklist-based analysis of what we should do ... altering
compiler slots and builder slots is one possible action but also probably not the only option", and "looking at what's running ... should be
one of the steps on the checklist, since it might not even be compiler related!" He has not gone through it. No task carries it: it is for
the helper or the session the alarm reaches.

<!-- PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered -->

Answer them in order. Nothing is stopped or lowered before the first has an answer.

1. **What runs, and what does it take?** By kind of work, by program and by task: of the processor, of memory and of the disk, whichever the
   alarm says is short.
   - **SETTLED BY**: the alarm's own line, and `make overload` now, which reads ten seconds afresh. Name the largest by task, and what it is doing.
   - **DEEPER WHEN**: "other containers' and the host's own" is the most. Then it is not ours to end: `make sampler-report` names the
     containers. Or much "ended too soon to be seen": something starts very many short programs, mostly git or a shell.
2. **Is any of it work that can wait?** A measurement, a replay, a trial in a scratch copy, a loop that hunts a flaky test.
   - **DO**: tell its builder, by `SendMessage` to its session's name in `ListAgents` (its handoff notes reach only the next one), to run fewer at once or later. End no builder and no command of another's.
3. **Is any of it needless?** A process nobody waits for, a tool that reads the same thing again and again, a check run twice.
   - **DO**: a runaway with no live session or builder above it is a `SESSION:` line with its pid and command. A tool: find the cause, and note it in the
     open task that holds it or file one (`make task-files`, `make task-add`).
4. **Are test runs or guard suites the most of it?** Then fewer side by side: the count that run was given, or a suite put off. Lowering the
   compiler places does nothing to them.
5. **Are compilers the most of it?** Only then are the compiler places looked at: `make settled SET=compiler-places TO=<fewer>`, then
   `.settings/sheets/compiler-places.md`. Setting it opens a trial by itself.
6. **Are the builders themselves the most of it**, their sessions, their many small commands, or memory in every tree alike? Only then is the
   count looked at: `make settled SET=builders TO=<fewer>`, then `.settings/sheets/builders.md`. Setting it opens a trial by itself. That a tie
   keeps the higher count settles a trial that was run, and is no reason not to run one.
7. **Does it need an answer at all?** A full machine is no fault where waiting work still gets done as fast: `make tasks-landed` of the last
   two hours beside the two before. Then the answer is `nothing`, with the two figures.

A setting is the session's to change: a helper gives the value, the figures and the command in a `SESSION:` line. Then, whoever did it:

    make overload DID=<postponed|mended|tests|builders|places|nothing|none|other> WHY="<what the figures showed>"

Several with commas between. `none` says that the alarm was wrong, and is what moves the lines: 50% waiting for a processor, 20% for the disk
and 5% for memory over ten minutes (`LANE_WATCHDOG_OVERLOAD_CPU`, `_IO`, `_MEM`, `_S`).
