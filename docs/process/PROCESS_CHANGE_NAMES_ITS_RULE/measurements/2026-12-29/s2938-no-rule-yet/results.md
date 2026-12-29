# Who still runs `make rule-history` after S2474 (S2938, 2026-12-29)

`python3 -I after.py 2026-12-28T16:07`, run on 2026-12-29 at about 22:15Z over the builders' transcripts (414 builders):

| The task's file, as its builder started | Builders | Shown entries by `make plan-section` | Ran `make rule-history` | For a rule already shown | Then opened that rule's card, history or `ident.json` |
|---|---|---|---|---|---|
| names a rule | 253 | 197 | 38 | 10 | 28 |
| names none yet (`unsettled`, `none: <why>`, or no field) | 161 | 14 | 74 | 1 | 66 |

- Of the 66, 62 opened the history, 58 the `ident.json` and 47 the card. The calls that opened them printed 33.8 KB for the middle builder and
  3.2 MB in all, with whatever else those calls read.
- S2474's figure, 95 of 309, put both rows together. What S2474 changed is the first: 10 of the 197 shown their rule's entries ran the command for it.
- Could the rule be guessed at the start? For the 61 standalone tasks filed `unsettled` whose file names a rule now, the rules that the task's text
  names, and those of the tasks it names, held the right one for 10 and its decision for 20, among up to 25 guessed.

The bound: a call is told by its words. A command that a script starts is not seen, and a page opened through a shell variable is counted only
where its name ends in `history`, `ident` or `CLAUDE`.
