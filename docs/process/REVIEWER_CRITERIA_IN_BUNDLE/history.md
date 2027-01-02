## Shared agents, each decision's criteria in the bundle (2026-12-07, 479 request.md, "Amendment 1"; 479 FR-020, 479 D17)

- **Weighed**: the GM's question there: a reviewer brief for each standard, or shared reviewers with one brief each, fed what is particular
  to a decision.
- **Rejected**: a reviewer for each decision: a criterion alone does not meet the condition `no_agent_for_one_criterion` sets for a new
  agent.
- **Taken**: `criterion_kept_with_decision`, `no_agent_for_one_criterion` and `shared_agent_fed_criteria`. The session's answer, which the
  GM approved with the rest of amendments 1 and 2. Answers RN-098 with `criterion_kept_with_decision`.
  Answers RN-098 with `no_agent_for_one_criterion`.
- **Reopens**: a criterion that no existing agent can judge with its own verdicts, reading and tools.

## The tier review carries them first (2026-12-07, 479 T11)

- **Weighed**: which text the reviewer is given, from which commit, and where it is told how to use it. The commit, ef786f0b66, records this
  entry's choices and reasons; the task's line does not.
- **Rejected**: the whole of `criteria.md`: the agent would judge criteria meant for another.
- **Rejected**: the text in the working tree: it is not what the change under review left.
- **Rejected**: a line in `spec-fidelity`'s own file on how to apply them: it would reach every mode of that agent, and only a bundle
  that holds criteria needs it.
- **Weighed**: the agent named inside `what`, as 479 D17 can be read, or in a field of its own.
- **Rejected**: inside `what`: no tool could read it there and check it.
- **Weighed**: which lines of a diff count as a citation, and whether a fix-up's check carries the criteria. The commit gives the reasons
  for what was taken, in `why.md` now, and records no other option.
- **Taken**: the `agent` field, in `criterion_kept_with_decision`; every line of a diff, and the fix-up's check too.
- **Taken**: the matching sections alone, at the last citing change, under a heading of the bundle that says how to apply them.
- **Reopens**: a criterion naming an agent whose bundle does not carry it.

## An ident of its own (2026-12-25, 528 T75)

- **Weighed**: which decision owns the rules: `AGENT_SHARED_PROMPT_IN_FILE`, `DECISION_FILES_HELD_TO_FORMAT`, `REVIEWER_CALIBRATION`, or an
  ident of its own; and one rule or three.
- **Rejected**: `AGENT_SHARED_PROMPT_IN_FILE`: it keeps text that every dispatch repeats out of the prompts, for the cost of sending it.
  It does not say where a decision's criterion lives, and either could change with the other standing.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it governs how a decision's files are written, not how a reviewer is given its criterion.
- **Rejected**: `REVIEWER_CALIBRATION`: it measures how harsh a reviewer is, whatever it is asked to judge.
- **Rejected**: one rule: the check holds the first, half of the second and none of the third, so a citation of one rule could not say
  which.
- **Taken**: this ident with three rules; no behavior changed. That 11 criteria reach no bundle is left standing: S10
  chooses between bundles that carry them and a changed rule.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-11-10Z/` - 11 criteria of 9 decisions, naming 11 agents; none names `spec-fidelity`, the one agent
    whose bundle carries them.
- **Reopens**: S10's outcome.

## One criterion in the plan review's bundle (2026-12-26, 529 T03)

- **Weighed**: every criterion of `spec-fidelity` in a plan review's bundle, or the one of `PROCESS_CHANGE_NAMES_ITS_RULE`.
- **Taken**: `shared_agent_fed_criteria` for the one: it holds for each tooling task, whatever its files cite, and at the plan there is no change
  yet whose citations would name the others.
- **Reopens**: a second criterion written for the plan review.

## The first bundle that carried criteria goes (2026-12-31, F534.T02, `shared_agent_fed_criteria`)

- **Weighed**: the criteria that the batch review's bundle carried for `spec-fidelity`. **The cause**: the review of a whole batch, which the words spoke of, is taken out. No criterion named that agent, so none is lost.
- **Taken**: the rule stands on the plan review's bundle, which carries one.
- **Reopens**: a criterion declared for an agent whose bundle and whose own file both leave it out.

## The code that chose criteria by a change's citations goes too (2026-12-31, F534.T06, `shared_agent_fed_criteria`)

- **Weighed**: a first attempt: `cited` and `for_agent` (479 T11), called by their own tests alone. **The cause**: the entry before this one took out their caller and
  left them.
- **Taken**: both out, and the card's sentence on them. The rule is cited where the plan review's bundle is written.
- **Rejected**: both kept for a bundle that may want them: none does, and the one that carries a criterion names its file.
- **Reopens**: a second criterion for an agent that is given a bundle, where which to carry goes by the change.

## A criterion may stand in its agent's own file, and one that reaches nobody is refused (2027-01-02, S10, `shared_agent_fed_criteria`)

- **Weighed**: a further attempt after 479 T11, 529 T03 and F534.T06, not enough because nothing enforced the rule: 479 T11 gave one bundle the
  criteria and no criterion named its agent, 529 T03 carried one, and F534.T06 took out the code nobody called. **The cause**: the rule
  allowed the bundle alone, though most criteria are asked by their agent each time, and no check looked at whether one arrived.
- **Taken**: two ways, by whether the agent asks it of all its work of one kind or of some; the check refuses a criterion that arrives by neither.
  `process-drift` now cites `DEFECT_IS_WRONG_OUTCOME`, whose question it asked uncited.
- **Taken**: RN-098's other half, a step pruned once a tool holds it, is asked by question 7 of `question-lists/rule-text.md`, beside which
  tool, step or reviewer holds a rule.
- **Rejected**: the three others carried in bundles too: each run of those agents would be sent the same words, and the question would stand twice.
- **Rejected**: the rule left as it was, its shortfall told in `why.md`: three of four criteria broke it, and a new one that reached nobody would pass.
- **Measurements**: `measurements/2027-01-02/s10-reached/results.md`.
- **Reopens**: an agent's own file grown long with questions that only some of its work needs.
