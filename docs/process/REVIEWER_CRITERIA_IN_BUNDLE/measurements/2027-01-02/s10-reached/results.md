# How each declared reviewer criterion reaches its agent

Load this file when: a look at S10 is taken, or you ask whether a decision's criterion is given to the agent it names.

Read on 2027-01-02 by `reached.sh` beside this file, in the tree of S10, on 537514adda:

| | declared | in a bundle | by the agent's own file | neither |
|---|---|---|---|---|
| before | 4 | 1 | 2 | 1 |
| after | 4 | 1 | 3 | 0 |

- The one that reached neither is `DEFECT_IS_WRONG_OUTCOME`'s. `process-drift` did ask its question, but its file did not cite the decision, so
  a change of that text would have warned nobody.
- On 2026-12-25's count (`../../results/`) there were 11 criteria of 9 decisions. The rest have since been taken out by other work.
- Whether an agent's file asks the question well is not measured.
