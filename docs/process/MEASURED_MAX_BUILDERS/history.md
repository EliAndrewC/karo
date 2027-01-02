## 2026-12-27: how fast the count is raised is said once, for every limit (530 T21)

- **Weighed**: a further attempt after 530 T10, not enough because a question was missing: it wrote `SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly` for
  every limit on how much runs at once, a day after `raised_quickly` here, and left this one standing. Both hold the GM's words of 2026-12-24, and nothing the first said is missing from the second.
- **Taken**: the general one. `raised_quickly` is taken out and `count_recorded` points to it, so the count is raised as before.
- **Rejected**: this one kept beside it: whoever changed one would have to know of the other.
- **Reopens**: the builder count needing a step that no other limit does.

## 2026-12-27: the host's io and the build-slot waits leave the rule, not only by a setting (503 T70)

- **Weighed**: a further attempt after 470 T65, 470 T106, 470 T119 and 499 T83, not enough because each moved the lines, kept them once out of
  use, or made them settings: the switches `host-io-report-only` and `slot-wait-report-only`, `on` since they were made, kept beside the lines they put out
  of use, or the code left with the one way they chose.
- **Taken**: the one way, in `stepped_by_sampler`: both readings are figures on a step's record and decide nothing. The two switches and the four
  `host-io-` lines are gone; why each was set is in `F503/rulings-2026-12-27.md`. A step an older record owes either is given back once all is calm.
- **Rejected**: the lines kept for a later trial. The host's io was measured, and no builder was slower over its line (470 T118). The build-slot waits
  were not: their trial (470 T106) has no recorded result, and they go because `count_recorded` has since ruled that no wait sends a count back.
- **Reopens**: a measurement in which either reading goes with fewer tasks landed an hour.

## 2026-12-27: what could be limited in place of the sampler's steps is measured (S2151)

- **Weighed**: `stepped_by_sampler`'s three readings, against `SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers`, by which a count of
  builders is lowered last. In four weeks they took 15.5 builder-hours: the process slots 6.0, a lowered memory limit 5.9, another container 3.6.
- **Taken**: no rule changes yet. S2242 limits the programs that fill the slots, the compiler cache's servers first. S2244 takes out the steps
  on a lowered limit, which the compiler places answer already, and on another container, which has slowed no build measured.
- **Rejected**: all three taken out at once: 10 to 14 compilers ran at once on 2026-12-22 where the lowered limit left 4 places, and nothing limits the slots yet.
- **Reopens**: S2242 or S2244 lands, or a fork fails on the limit.
- **Measurements**:
  - `measurements/2026-12-27/s2151-steps-by-reading/`: each step down by its reading, 2026-11-30 to 2026-12-28.

## A cheaper compile is seen by a tool, and the event for it goes (2026-12-28, S2518)

- **Weighed**: a further attempt after 530 T13, not enough because nothing enforced the rule: its event waited for whoever landed the change, and no figure was
  measured. The event kept beside the tool, or taken out.
- **Taken**: out of `ident.json`. The answers that set the count are kept with the compile minutes they held under, and `make settled` calls them owed again
  once those have doubled or halved (`SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near`). RN-224's ruling stands and is held there.
- **Rejected**: both kept: each such landing would ask for a trial, whether or not compiles moved.
- **Reopens**: a landing that made compiles much cheaper, by any count, with the answer still called SETTLED.

## 2026-12-28: a task's time parted into the busy machine's share and the steps' own (S2551)

- **Weighed**: the GM's question of 2026-12-28, 11:45 AM ET: what each step takes on a quiet machine, on a busy one, and as it should be.
- **Taken**: no rule changes. Of 46.6 minutes that held a compiled task up with twelve builders, at most 27 to 29 go with the load; 1.8 more go with
  steps as their rows say they should be. The processor's power limit is part of the load: the same compiles at twelve took 1.69 times as long at 17.5 W as at 25 W.
- **Rejected**: a count of builders chosen from it: the six and the twelve ran at different power limits. S2505 compares them.
- **Reopens**: a quiet stretch with the clock and the power limit recorded, or a step mended since its quiet day.
- **Measurements**: `measurements/2026-12-28/s2551-steps-by-load/results.md`.

## Six builders against twelve (2026-12-28, S2505, the GM)

- **Weighed**: 12 against 6, with 7 compiler places in both, an hour a side.
- **Taken**: 6 for now: 12 did some 20 to 25% more, a possible gain and not a sure one, each task slower, and tokens are the nearer limit.
- **Rejected**: more places for 12: not tried, and the processor stood idle 6% of the time.
- **Reopens**: usage under the GM's 1% of a week an hour; then 8 or 9 is tried first.
- **Measurements**: `docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-28/s2505-six-and-twelve/results.md`.

## 2026-12-30: the steps' processor time with 0 to 2 builders (S2564)

- **Weighed**: what S2551 left open: how much of a step's quiet time is work and how much is waiting, with the clock and the power limit recorded.
- **Taken**: no rule changes. With 0 to 2 builders compiles hardly wait (2 of 136), so what a step takes there beyond what it should is work. Processor
  time is itself higher at 17.5 W than at 25 W, so a figure of it is told with its limit.
- **Rejected**: the first quiet stretch alone, 17 minutes: too few runs of most steps.
- **Reopens**: a step mended since 2026-12-29, or ten hand-ins at a load under 8.
- **Measurements**: `measurements/2026-12-30/s2564-quiet-processor-time/results.md`.

## One builder count for two projects worked at once (2026-12-31, F532.T31, `count_recorded`)

- **Weighed**: a first attempt at this trouble. **The cause**: each project's record gave a count of its own, twice the builders in one container.
- **Taken**: the factory's record counts for both, each project given what the other's builders at work leave.
- **Rejected**: a share fixed for each: a place would stand empty while the other project has work ready.
- **Reopens**: builders of both past the recorded count.

## Conversions and close-outs out of the counts (2027-01-01, S2629)

- **Weighed**: a conversion was a light task by its tag, and a close-out's fix round passed both counts. Neither kind of work is left.
- **Taken**: `light_counted_apart` and the count's exceptions name them no more.
- **Rejected**: leaving the exceptions in place with nothing to use them.
- **Reopens**: a kind of work whose builder another agent waits for inside one turn.

## The disks and their journals sampled, with no hole between two samplers (2027-01-01, S1631)

- **Weighed**: a history of the machine's disks beside its processor and memory, asked for twice, against a figure read only when asked. And the
  sampler's end at 12 hours or 16 MiB, which left 71 minutes unsampled in ten holes from 2026-12-24 to 2026-12-28.
- **Taken**: no rule changes. Each sample holds every mounted disk's free space, the bytes written and its journal's commits with their time;
  `make sampler-report` tells them and says what could not be read. Past its bound the file is changed between two samples, and after its
  hours the sampler hands over to a successor. Answers RN-007. Answers RN-169.
- **Rejected**: the disks' figures as a reason for a step of the count: nothing measured yet says at which figure a builder costs work.
- **Reopens**: a stall of the machine that these figures show, and the processor's and memory's do not; or a stall laid to one long commit, which the kernel's
  running average may not show.

## A lowered memory limit and another container's load take no builder away (2027-01-02, S2244, `stepped_by_sampler`)

- **Weighed**: a further attempt after 477 T631, 489 T76, 499 T83 and S168, not enough because each kept both readings and moved their lines or waits,
  and left a builder to answer for what the compilers use. In four weeks the two took 9.5 builder-hours over 20 steps (S2151). **The cause**:
  a count of workers was lowered in place of the action that fills the thing.
- **Taken**: the process slots alone step the count. A lowered limit lowers the compiler places, which now holds for builds under way too
  (`COMPILER_PLACES_SHARED.limit_lowers_places`, the entry of this task). The settings `other-cpu-cores` and `other-quiet-s` go; both
  readings stay on a step's record, and a change of the limit is still told in the lane's log.
- **Rejected**: the steps kept because the GM expected builders backed off under less memory (2026-12-18, 489's request). His word of
  2026-12-22 (RN-237) is the later one: "throttle the parts that are actually a problem", not the count of builders.
- **Rejected**: the lowered limit's step kept for what ran on 2026-12-22, 10 to 14 compilers at 4 places. That count was set by hand in an
  exported variable, which no limit scales; since 2026-12-23 it is a recorded setting, which the limit does.
- **Rejected**: the process slots' step out too: nothing limits what fills them until S2242.
- **Measurements**: `docs/process/COMPILER_PLACES_SHARED/measurements/2027-01-01/s2244-four-places/results.md`.
- **Reopens**: the memory guard kills under a lowered limit with the compilers within their places, or builds are measured slower while another container
  uses over 4 cores.
