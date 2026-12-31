S3184: would two searches before a first plan have found what stopped 531's reviewer and 532's builder, and at what cost?

Taken 2026-12-31T03:20Z to 03:35Z on `docs/process` and the code as they stood when each first spec was committed: `c3aec0d37aa` for 531 and
`760c576ff9f` for 532. The program that searched is today's.

## What was left out, and whether a search finds it

The population is the five things that S1589 counted as left out (`../../results/2026-12-31T03-20-52Z/results.md`), all read.

| left out | search | found | size of the answer |
|---|---|---|---|
| 531: S1565 had turned down the record file | `make rule-history WORDS="pool-hold.json"` | yes, with the rejection itself, the first of 3 entries | 1,217 bytes |
| 531: 477 T464 and T360, the earlier attempts | the same with `pool-hold.json\|run list\|confine` | yes, among 41 entries | 15,098 bytes |
| 531: the second ranking, `lane_dispatch/src/research.rs` | files that call `policy::rank` or `policy::ranked` | yes, 1 of 7 files | 7 lines |
| the same | files that name `pool_hold::paused` or `pool_hold::run` | yes, 1 of 35 files, so easy to pass over | 35 lines |
| 532: `MAP_DECISIONS_MARKED_APART` | `make rule-history WORDS="about the tooling\|the maps\|map project"` | yes, 2 of its rules among 10 | 6,308 bytes |
| the same | the same with `tooling\|maps` | yes, 3 of its rules among 102 | 19,884 bytes |
| 531: questions left at the placeholder | none: no search shows it | asked by the words of the rule alone | - |

So the searches find 4 of 5. `run::read(`, the search 531's own T01 had planned, finds no second ranking, as its review said.

## What it costs

- The program: 0.4 to 0.7 s a search by `rule-history`, 0.8 to 1.3 s a `git grep` over the code.
- The drafter: one message of two calls and the reading of a few hits, under 1 minute (GUESS). 531's whole plan draft took 2.3 minutes and 532's 1.1.
- What it is set against (S1589's figures): 531's first plan review and its fixes about 7 minutes, part of them on words the GM added later;
  532 T01's rounds about 18 minutes of a builder. One stop avoided in seven features (GUESS, from 7 minutes against 1) pays for it.

## The two features since

533 and 534 had their first plans on 2026-12-30. Read: their three plan reviews in `/karo/.git/karo-spec-cycle/`.

- 533's first review was BLOCKED on two holds that its command did not ask, though its own T4 named them; 534's on a point of the GM's words. Neither is
  an earlier decision or a reader not found, so neither counts for or against the look.
- 533 T08 was filed after the plan: each reader of the builders' long commands keeps its own list, and the new command stood in none. A search
  for `"builder-done"` finds those lists. It stopped nobody.

## How far it can be trusted

- The words were chosen by a reader who knew the answers. A drafter may choose others: that the plain words work too (`tooling|maps`, `run list`)
  is the only evidence against it. The `looks` trigger of S3184 reads what real drafters find.
- Two features, one reader.
