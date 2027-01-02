# `line-bar-at`: where the 1,000-line bar is asked

Load this file when: you set `line-bar-at`, or judge a value of it.

It stands at `validation` on the GM's word of 2027-01-01. Two figures move it, both read by hand: the merge conflicts met, which an early bar
makes more of, since a split moves lines that other tasks are changing; and the splits owed, which a late bar lets grow.

| figure | part | command | counts from |
|---|---|---|---|
| price of a finished task, in thousands of tokens weighed by price | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| middle minutes of a compiled task, take to hand-in | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: failed promotions, a repair each | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| merge conflicts met | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

The price judges because the setting does not bear on how many builders work. The splits owed are no figure of two times: they are the files
that `make audit` lists as past the bar, now.

- Move it earlier, to `promotion` or `hand-in`, where validation is on and its gate is red for a file's length in more than 1 batch of 20 (GUESS),
  or where the splits owed are more than one task can do before validation is turned on.
- Move it later, back to `validation`, where conflicts met rose after an earlier value was set.
- Before an earlier value is set, split what is owed (534 T26): each later change of a long file would else be refused.

## Span

Look after: 24 hours (GUESS): conflicts and splits are few in a day.

## Other settings that do affect a trial of it

- `validation`: on, the gate asks the bar of every batch; off, nothing asks it at this setting's `validation`.
- `builders`: more trees at work meet more conflicts.

## Past trials

Which still stand, asked before another trial: `make settled SET=line-bar-at TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").
`make trials SET=line-bar-at` lists them. None was run before `validation` was set.
