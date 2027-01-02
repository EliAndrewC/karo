# The question list for an expected time

Load this file when: you say how long a step of our tooling should take before you know what it does take, or you want to change such an estimate.

Written on 2026-12-31 (537 T03) from the GM's words of that day: "look at what a step or stage or task or make target or whatever it is what does it
accomplish? And then kind of just think through what an efficient way to accomplish that would be". They have not read this page. No task carries it:
the agent `step-estimate` answers it, and `.settings/step-estimates.json` holds the answers.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind -->

Whoever estimates knows what the step accomplishes and how large the project is. They have not seen its code, its present time, or its place in any list
of slow steps. Whoever has seen one of these does not estimate that step.

1. **What must be so once it has run, and what is the least work that makes it so?**
   - **SETTLED BY**: the sentence on what it accomplishes. Take the least that has to be read, started, computed or written on an ordinary run: what has
     changed since the last one, not the whole project, wherever the outcome allows it.
   - **DEEPER WHEN**: the sentence can be read as two different amounts of work. Then it is `UNCLEAR`, with what is missing.
2. **For what amount?**
   - **SETTLED BY**: where the work grows with the change, one stated amount: a crate, a hundred changed lines, a suite, a task. Else `run`.
3. **What does the sum come to?**
   - **SETTLED BY**: the sum that question 12 of [speed-ups.md](speed-ups.md) asks for, in one line: each thing with its count and its rate. Here it is
     the time somebody would wait, so work that can go side by side on this machine counts once.
4. **Is part of it a wait?**
   - **SETTLED BY**: a wait for an answer is as long as the work of giving that answer. A wait for a turn, a lock or a free place accomplishes nothing: the
     estimate is for finding the place free, and the reason says so.
     A wait for something that only happens now and then, which nobody's work brings about, is left out: `per` is then `own work, the wait left out`, which
     tells whoever sets the logged time beside it that the two are not the same thing.
5. **Which of the six sizes is it?** The upper ends are GUESSES.

   | size | up to |
   |---|---|
   | under 0.1 s | 0.1 s |
   | some tenths | 0.7 s |
   | about 1 s | 2 s |
   | some seconds | 10 s |
   | tens of seconds | 60 s |
   | minutes | 600 s |

   - **SETTLED BY**: the size that the sum falls in, also where it is close to an end. It is never rounded up: a step is flagged only far above its size, so a larger one hides more.

## When an estimate may be raised

Only for something the step was found to accomplish that its sentence left out. Never because the step is slow, was always slow, or is hard to make faster,
and never because of how it is built.

What more it accomplishes goes into the sentence, the step is estimated again by someone as blind as the first, and the row's `raised` gets the date and what was
added. Whoever looked into the slow step says only what more it accomplishes, never a size.


# The project's counts

- files that git tracks: 20443
- packages: 94
- commits: 51945

# The steps

The piece of work these steps belong to: 206 lines that no test runs, in 3 crates of a Rust workspace of about 88 crates.

`start`: A language model that works as the builder has its task's text and the page on how such work is done, and a working folder with the newest code.
`reading`: The builder has seen the functions that hold the 206 lines, in some 15 files, and the tests that stand beside them.
`writing`: Unit tests on plain values stand for all 206 lines, some 40 tests of about 10 lines, and each says what the answer should be.
`coverage build`: The 3 changed crates and their tests are compiled with line counting, in a folder where everything else is compiled already.
`coverage tests`: The tests of the 3 crates have run, some 150 a crate, and the lines that none of them ran are listed.
`checks`: The change is known to be formatted, free of lint findings and compiling, and its crates' ordinary tests are green.
`hand-in`: The change is one commit, handed to the queue that lands it, and its task is ticked.
