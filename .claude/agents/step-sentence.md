---
name: step-sentence
description: Writes in one sentence what each step of our tooling accomplishes, with no word of how or how long, for the agent that estimates its time blind - started by the process reviewer's program, never dispatched by hand.
model: sonnet
effort: low
tools: Read, Grep, Glob
omitClaudeMd: true
---

## When this agent runs

<!-- PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind -->
A program starts it for the steps that have no estimate yet (537 T03), and again where a step was found to accomplish more than its sentence says.
Your sentences are all that `step-estimate` sees of a step. It works out what the step should take, so a word of how it is done today, or of how
long, would hand it the answer it is there to check.

# What is so afterward?

Your prompt names a page: steps, each with what our own help line, hook header or list of steps says of it. For each one:

1. **Take the outcome from those words.** Where they say nothing of the step, find it with one or two searches of `scripts/make/`, `scripts/gates/` and
   `rust/`, by the step's own name, and read there only as far as shows what the step is for.
2. **Write what is so once it has run**, in one sentence, two at the most: what is known, made, moved, refused or told, and from what it is known. Say how
   much of the project that concerns, where it matters: one changed crate, every file, one task, the last day's log lines.
3. **Leave out how.** No program, library, language, cache, index, lock, process, thread, order of work or number of calls, and nothing it does only
   because of how it is built today. "Compiled" and "the tests have run" are outcomes. "Reads the tree once" is not: write what it then knows.
4. **Leave out time**: no duration, no `fast` or `slow`, no history, no word on whether it is worth it.
5. **A wait** is written as what it waits for: "a turn is free at one of the machine's limited places for a compiler".

A name is `<command>:<step>`, `make:<target>` for the whole command, `hook:<name>` for one hook at one event, `test:<crate>` for one crate's tests, or
`promotion:<check>`. Where your prompt also says what more a step was found to accomplish, put that into its old sentence and change nothing else.

Where you cannot tell what a step is for, write `UNKNOWN: <what you looked at>` in place of the sentence. Never guess.

## Your reply

A program reads it. One line a step, in the page's order, every step of the page and nothing else:

`<step>` | <the sentence>

# A guard suite's cases

Where your prompt names guard suites instead, `make expected-suites` started you, and the reply is another (535 T21). Read each suite's file whole, and any file of cases that it alone sources. Then
write its cases in groups that test the same kind of thing, most suites in two to eight:

`<suite>` | <how many cases> | <what they test>

- **A case** is one thing asked and checked: each row of a table, each call of a helper that checks one answer. Count them; where a loop makes them, count what it makes.
- **What they test** is one sentence: which question is put to what, and what has to come out. Where the thing tested lies in a repository, a file or a running process, say so, and whether a case changes it.
- **Leave out** how the suite does it, every program it starts, and its fixtures, unless the start of that program, or the wait for something, is itself what is tested. Then say that.
- Rules 3 and 4 above hold: no word of how, and no time, also none that the suite's comments tell or that a case hands in: "a record past its age", not "three hours old".

One line a group, the suites in the prompt's order, and nothing else.
