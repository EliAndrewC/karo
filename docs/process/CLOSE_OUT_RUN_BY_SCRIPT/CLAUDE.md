A conversion's close-out is a task of its own, run by a script that holds its order and gives each judgment to an agent

RETIRED 2027-01-01: the last decision in the old layout is converted, so no conversion is left to close out, and the script, its agents and
its commands are gone (S2629). What a change does to a decision's files is `DECISION_FILES_HELD_TO_FORMAT`'s, where `old_rules_kept`,
`new_citations_judged` and `old_decision_names_the_side` now stand. The rest as it stood until then:

A conversion rewrites a process decision's files; its close-out is the checks, fix rounds and record owed after its hand-in.

**Who runs it**

- `own_docs_task`: the conversion's hand-in files its close-out as a docs task. A light builder other than the conversion's runs it in
  its own tree, and its one hand-in ticks both.
- `order_is_code`: the saved `close-out` workflow holds the order and every branch. Each judgment is an agent of its own type, each
  `make` command a `close-out-runner` step that judges nothing.
- `same_text_read_at_once`: reviews of the same text run at once; every fix, naming and filing waits its turn.
- `scope_asked_at_hand_in`: a conversion's hand-in is refused, nothing done, while its work changes a file its close-out would refuse.
  The close-out's record asks the same of the close-out's own work. Instead: take the change out, and file it if it is needed.

**What it does with a fault**

- `text_fix_applied`: a finding on the decision's text goes to the `verdict-apply` agent; a builder gets only what that cannot settle.
- `faults_filed_not_fixed`: a fault in the code is filed, one task a source file, unless an open task holds it; never fixed in the close-out.
- `own_reds_stop`: a check stops the close-out only on a red in the ident's directory, a citation of it or a file changed there. Any
  other red is printed and passed over.

No escape opens any of these. A run that stops names its step: mend it and run the workflow again with the arguments it prints.
