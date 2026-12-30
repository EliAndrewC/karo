A hand-in built on an ejected change waits for the repair and is not ejected itself

These rules are for a batch that lands hand-ins straight on `main`. Promotion ejects nothing, so there nothing waits so
(`RED_BATCH_SEARCH.red_promotion_given_whole`); what a snapshot batch of validation's leaves out is
`RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too`'s.

- `held_where_it_stands`: the hand-in stays as it is and needs no builder.
- `read_from_its_base`: what a hand-in is built on is what its tree's base held, as its `done` line says, never what its task line names.
- `nothing_passes_it`: the batch is cut at the change before the waiting hand-in, and everything behind waits too.
- `lifted_by_repair`: the wait ends once the batch holds a later hand-in that repairs the change or does its task anew: the change is then
  carried ahead of the hand-in, in the same batch. One ejected in its turn does not count.

Nothing is refused. Where no repair is coming, `make repair-moot R=<repair> REASON=` ends the wait, or `C=<the ejected change>` where
the ejection names no repair or `R=` is refused.
