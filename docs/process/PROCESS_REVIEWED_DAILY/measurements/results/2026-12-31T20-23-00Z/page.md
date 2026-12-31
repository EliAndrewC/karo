# The process review of 2026-12-30T12:00Z to 2026-12-31T00:00Z (72 tasks finished, 70 promotions)

Each line: the step | runs | median | longest | the size it was expected to have, and what it is for | its own past | what a day loses by it. The machine's load is taken out.

## tasks

1. rust-test:slot-wait | 16 runs | 14.7 s | 86.7 s | no size: it waits for a free place to compile | 30.4 s the week before | slow tail, 1.4 min
2. builder-done:write:lists | 122 runs | 6.4 s | 9.8 s | some tenths of a second: the lists of files that carry each process decision are written again after a change | 0.6 s the week before | above its estimate, 12.0 min
3. builder-checks:reach-pick | 272 runs | 0.6 s | 11.1 s | some seconds: which crates' tests a change can reach is worked out | 3.7 s the week before | faster than expected, nothing
4. task-add:holds | 125 runs | 4.9 s | 92.1 s | about 1 s: a new task is set beside the open ones to find a duplicate | 3.2 s the week before | above its estimate, 24.2 min
5. queue:run | 132 runs | 1.1 s | 13.7 s | some tenths of a second: the open tasks are printed in the order they will be built | none | above its estimate, 2.9 min | open task S1002 names it

## promotion

6. promotion:suite karo-gate.sh.23 | 46 runs | 17.6 s | 20 min 1 s | tens of seconds: the shell tests of the program that starts our tools | none | slow tail, 4 runs of 46, 36 min
7. promotion:move | 54 runs | 2.0 s | 52.0 s | about 1 s: develop is set to the checked commit | 2.0 s the week before | slow tail, 1 run of 54, 50 s

Validation: nothing ran, skipped.
