Validation searches a red batch only where a change can be the cause; a red promotion goes whole to one builder

Validation (`develop` to `main`) splits a red batch no record places on a change, and runs its parts until one change is left. The first
three rules say what is split, where, and which change the end is read on. Promotion (`staging` to `develop`) searches for nothing: the last
rule is its own.

- `unnamed_red_not_split`: a red of validation whose output names no unit (cargo could not load the workspace, a preflight refused) is not
  split. A snapshot batch files one repair of `develop` on the whole candidate and ends, nothing ejected, and no snapshot batch forms until
  that repair is on `develop`. A batch carried straight to `main` ends too: every change that ran is ejected, into one repair for each
  feature. A split under way ends so as well.
- `cut_at_chain_ends`: validation's search ends no part inside a repair's chain: the repair, the changes it repairs, their reverts, and each
  later commit, no merge, that rewrites a line the repair wrote. The whole batch is always a part.
- `chain_red_read_on_repair`: where the first red part of validation's search added a whole chain, one change of it is ejected: of those the
  red's units name, or of all where they name none, the earliest repair, else the last change.
- `red_promotion_given_whole`: a red promotion is not searched, and no change is ejected for it. One repair is filed, and one builder gets the
  whole of `staging` as it stands when they start. They mend every red, and put the tree straight onto `develop` by `make promotion-fix`,
  with no second promotion. They alone take a commit out, one that is wrong in itself, and file its work again. No snapshot is taken until
  that repair is answered; once it has been open for 45 minutes (a GUESS), the session is told, once. A failed quick check ends the run at
  once. A snapshot held by the runner's own questions is such a red; a test that passed when run again alone is none, and neither is a check that passes with the
  code `develop` took during the run: the next snapshot holds that code. The builder's steps: `docs/instructions/builder/promotion-fix.md`. A project beside
  karo that records no `lane-dispatch` takes karo's, so its builder is started too.

Nothing is refused, so there is no escape.
