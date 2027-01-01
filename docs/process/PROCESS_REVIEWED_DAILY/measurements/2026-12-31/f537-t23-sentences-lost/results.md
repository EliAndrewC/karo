# How an asking for 53 sentences came back with none (F537.T23, 2026-12-31)

**Asked**: why the first run's asking for its new steps' sentences gave nothing. Read: the run's rows (`karo-lane/process-review.jsonl`, run 2026-12-31T23:54:19Z), its moves in
`karo-lane/lane.jsonl` and the agent's transcript (session `1424a75d`). All tokens are counted as the runner counts them, each turn with the whole text it reads again.

- It was asked of 53 steps (the task says 49) and ended at 403,462 tokens, its share being 300,000. It had written no sentence.
- The text it read again each turn grew over seven turns: 4,899, 9,725, 37,648, 50,487, 88,156, 96,454 and 107,972 tokens. They add up to 395,341; the last three are 292,582 of it.
- In its sixth turn it wrote that it was checking the last few steps and would then write all the sentences.
- The one step asked of later in that run took 4,619 tokens, but its old sentence was handed over, so this is no measure of a new step.

**The count for the look back**: `make look-script SCRIPT=<this folder>/look.sh ARGS=<since>` prints, for the last closed run, the steps asked for that got no sentence, and the askings. For this run: 53 of 54
steps, 2 askings. A step answered `UNKNOWN` counts as one with no sentence.

**Left**: what a new step costs in an asking of eight was not measured; the first run after the landing shows it.
