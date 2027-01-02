A decision's reviewer criterion is kept with the decision and reaches a shared agent, by its bundle or its own file

A criterion here is an entry of kind `reviewer` in the `enforcement` of a decision's `ident.json`: a judgment that carries the decision
out and that the author cannot make of their own work. A `reviewer` entry of `self_assessment` is the assessor's, and is not held here.

- `criterion_kept_with_decision`: the entry's `what` is the heading of a `## ` section in the decision's own `criteria.md`, and its `agent`
  is the agent that applies it. `karo-gate check process-idents`, in `make quick` and at the push, refuses an entry with no `agent` and
  one whose criterion the file lacks. Instead: name the agent, or write the section under that heading.
- `no_agent_for_one_criterion`: the agent is one that exists. The same check refuses a name with no file `.claude/agents/<agent>.md`.
  Instead: name the shared agent whose work the criterion belongs to. A new agent is made only where the verdicts, the reading or
  the tools differ from every existing one's, which is judged by hand.
- `shared_agent_fed_criteria`: the criterion reaches the agent it names, and brings no other agent's with it, in one of two ways:
  - **in the bundle**, where it is for some of the agent's work alone: the bundle's writer prints the decision's `criteria.md`, which holds the
    whole text, and the file stands in `CRITERIA_BUNDLED` (`rust/gate/crates/plan/src/plan/rule_first/bundle.rs`);
  - **by the agent's own file**, where the agent asks it of all its work of one kind: that file holds the question with a `PROCESS:` citation of the
    decision above it, and `criteria.md` names the file under the criterion's heading.

  The same check refuses a criterion that reaches its agent in neither way. Which of the two fits is judged by hand.

No rule has an escape.
