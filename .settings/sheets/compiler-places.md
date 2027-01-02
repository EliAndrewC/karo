# `compiler-places`: the compilers at once

Load this file when: you set `compiler-places`, or judge a value of it.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: failed promotions, a repair each | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| the middle builder's minutes of waiting for a first place, over which the count goes up | names the next value | `make place-waits BEFORE=<before> AFTER=<after>` | 1 (GUESS) |
| builders of a hundred that waited over a minute, from which it goes up | names the next value | `make place-waits BEFORE=<before> AFTER=<after>` | 25 (GUESS) |
| memory stall, the share of the time all work waits for it, from which it does not go up | names the next value | `make place-waits BEFORE=<before> AFTER=<after>` | 5% (GUESS) |
| places more or fewer at a time | names the next value | `make place-waits BEFORE=<before> AFTER=<after>` | 3 (GUESS) |
| minutes waited for a first compiler place, its slot-wait minutes a tree-hour | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| minutes a started build had no further place to take, at most | explains | `make sampler-report SINCE=<from> UNTIL=<to>`, for hours since 529 T10 landed | not measured |
| anonymous memory, memory stall and kills | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| processor stall, its "cpu stall s" and "cpu some avg60", with its line "cores in use" (this container and the whole host) and the speed and the sustained power limit of its processor line; never the load | explains | `make sampler-report SINCE=<from> UNTIL=<to>`, the speed and limit for hours since 2026-12-28T07:42Z, the cores in use since S2941 landed | not measured |
| seconds one fixed compile takes, and the builders over that time, the work a minute can carry: both sides, with the part of the wait and of the speed | explains | `make fixed-compile BEFORE=<before> AFTER=<after>` | not measured |
| the builds by length, which of their minutes held a task up, and how many builds waited for a place at once, both sides | explains | `make build-lengths BEFORE=<before> AFTER=<after>` | not measured |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| compile minutes, and the minutes work was blocked on a compile or a place | explains | `make measure-compare A=<before> B=<after>` | not measured |
| hand-in to `develop`, and `develop` to `main` | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

Read too, before a value is kept: how many builders waited over 4.5 minutes between two calls, since a builder's prompt cache lives 5 minutes
and all it holds is paid for again after such a wait. `life.py` in `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/builders-cache-life/` counts them:
2 of 91 with 6 builders, 8 of 48 with 12, 84 of 254 in the slow hours of 2026-12-28. Past one in four the cache goes back to an hour, or the builders down.

How the seven are read together, and what a kind put first changes: [CLAUDE.md](CLAUDE.md), "How a value is judged".

## Read first: which builds held work up
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.held_minutes_read_first -->

Before a value is judged, or a count of places set, read `make build-lengths BEFORE=<from>..<to> AFTER=<from>..<to>`:

- **Fast builds or slow ones**: where one class alone grew or waited, the trouble is that class's, and what mends it is not what mends the other.
- **Held a task up, or ran beside other work**: a gain in minutes that nothing waited on counts only by the load it takes off.
- **The queue**: how many builds waited for a first place at once, and how many places more would have left nobody waiting 90% of the time. That is
  a least figure: with more compilers at once each is slower. The line `first` is the long builds of prioritized tasks.

## The next value
<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at -->

The look names it beside its word, and the session is told: **UP** where builders wait by either of the first two lines and memory holds, with no kill;
**DOWN**, to the value before where that was lower, where they do not wait and tasks landed or a compiled task's minutes got worse; else **STAYS**.
It is of the builders that asked for a compile, and under 4 of them it cannot say. Nothing is set by itself. The processor does not hold it back,
since the four lines leave it out: read its stall in the look's line, and what got worse, before going up.

Read at one power cap: `make place-waits` and the look name no next value over two windows at different processor power caps (S3486), so give it hours of both at one cap. The trial of 13 to 10, set 2027-01-01T04:04Z, was set on such a
comparison (02-04Z at 17.5 W, 00-02Z mostly at 25 W), and its look must be read at one cap.

Compile minutes and waiting minutes are read together: a place more turns waiting into compiling, and past what the processor carries each
compile grows by as much as the wait falls.

For that trial's look: at 17.5 W, the before is 2027-01-01T01:00Z to 04:00Z at 13 places (not a stretch at 25 W), and the after is the part of the trial at 17.5 W. The trial's first
hours, from 04:04Z to at least 05:59Z, ran mostly at 25 W: leave them out of that pair. The replays of the S3462 task, from 03:31Z, ran in the before: name them as a thing that differs.

## Span

Look after: 4 hours (GUESS), taken by itself; seldom long enough to be sure.
Left out: the hours stood still ([CLAUDE.md](CLAUDE.md), "Hours stood still").

By turns of two hours, the first half hour of each left out as a warm-up (GUESS): 7 turns a side show 2 compiled tasks an hour, 22 show 1, 22 show 2 in
all and 46 a fifth of a compiled task's minutes. One run cannot, however long up to 48 hours. Ask again before a trial: `make how-sure MATTERS=2 FIGURE=compiled`. A build already running keeps the
count it began with.

## Other settings that do affect a trial of it

- `builders`: it sets how many ask for a place. At 8 places the wait was 33 minutes an hour with 8 builders and 138 with 12 (2026-12-25).
- `builders-light`: at 25 of them the processor stall stood at 52% of the time (2026-12-25), and it is the processor that bounds the places.
- `validation`: it runs the whole gate beside the builders, many compilers and test processes for hours; what was best with it off may be too many with it
  on (the GM, 2026-12-31). Turned between a trial's two sides, by its setting or by `make lane-hold`, it spoils it; an answer taken under the other
  state is OWED AGAIN.
- `short-places`: the places that only a build of one crate, or a critical one, starts on. One more is one fewer for the long builds.
- `critical-places`: the places that only what promotion or a landing waits for starts on, taken from the same count.
- `build-wide`: how many builds of more than one crate hold a counted slot. It matters where a lowered memory limit scales it.

TRIED TOGETHER, not one after another by habit: `compiler-places`, `builders` ([its sheet](builders.md)), `short-places`, `critical-places` and `build-wide` share out the same compilers, so weigh as rival next trials more
builders with the places as they are, more places alone, and more short places alone, by which class of builds and which line waited above. Each trial moves
one: two moved at once show neither.

Looked at and left off: `research-trees`, which has no trial that shows it. `critical-places`, `short-places` and `build-wide` were
never moved in a trial.

## Past trials

Which still stand, asked before another trial: `make settled SET=compiler-places TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").

Since 529 T11: `make trials SET=compiler-places`. Before it, by hand:

Rates are tasks an hour: all, compiled, documentation; then the middle minutes of a compiled task.

| from (UTC) | value | first | what else was set | before | after | word |
|---|---|---|---|---|---|---|
| 2026-12-21 | 12, with 8 builders | not said | not read | not taken | compiles took about twice as long, load 44 | none; taken back on load alone: it does not show that the processor was short, nor that 12 are too many |
| 2026-12-24T00:22 | 8 to 10 | not said | `builders` 6 to 9, in three sets | 8.6, 6.5, 2.1; 35.6 | 11.0, 8.9, 2.1; 47.8 | CANNOT TELL, a possible squeeze by the minutes, and no trial of the places alone |
| 2026-12-24T04:12 to 15:48 | 10 to 2 and back to 8, twelve sets | not said | `builders`, seven sets | not taken | not taken | none; each was set on memory or the disk |
| 2026-12-26T05:00 | 8 to 10, with 12 builders | none | nothing | 17.4, 12.9, 4.5; 43.0 | 14.2, 11.1, 3.1; 36.2 | CANNOT TELL, on each; 10 kept |

In the last the wait for a place fell by 88 minutes an hour and compile time rose by 66, and the processor stall went from 19% to 28% of the
time: by the stall the processor is the nearer limit from there, at a speed that was not yet sampled. The trials before 2026-12-21: `docs/process/audits/build-slot/`.
