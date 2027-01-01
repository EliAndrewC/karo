# `builder-account`: whose money a builder spends

Load this file when: you move `builder-account`, or ask why builders start on the account they do.

It changes who pays, never what a builder does, so the price of a task judges it and should not move. A key (`eli`, `julie`) uses up
both keys' monthly credit and then the login, by itself, every month; it is the value to leave standing. `inherit` leaves the credits unspent.

| figure | part | command | counts from |
|---|---|---|---|
| price of a finished task, in thousands of tokens weighed by price | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| middle minutes of a compiled task, take to hand-in | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: failed promotions, a repair each | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |

What each key has spent of its budget, and the account builders start on now: `make tiers`, the lines under the settings.

## Span

Look after: 24 hours (GUESS), so that a key running out falls inside it.

## Other settings that do affect a trial of it

- `builder-model`: it moves the price of a task, and so how long a key's credit lasts.
- `builder-effort`: the same.
- `builders`: more at once use a key up sooner.

## Past trials

`make trials SET=builder-account`.
