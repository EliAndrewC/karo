A repair of several ejected changes is one builder's work, and a task of it is briefed only as that repair

Validation files one repair for each feature whose changes it ejects together. Promotion ejects nothing, so no later change joins a repair
(`RED_BATCH_SEARCH.red_promotion_given_whole`).

- `briefed_as_its_repair`: a task of an open repair is briefed only as that repair, with its `REPAIR=` and all of its tasks. `make
  builder-brief` refuses any other brief of it, alone or beside other tasks, and prints the command to run instead. A batch's fix-up
  holds none of its tasks so.

There is no escape. Instead: the printed command, and a brief of its own for a task that is not the repair's.
