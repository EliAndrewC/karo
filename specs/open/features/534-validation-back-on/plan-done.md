# 534-validation-back-on - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-31 -->
### D1. An import is judged over every setup before any goes (T01; FR-005)

The fix passes stop taking out unused imports by themselves. The fixer gathers what each of the lint's passes says, for the library alone and for its tests, and
takes an import out only where every one that compiled the file names it. What is left is judged by the strict lint, as today. Turned down: putting an import
back after the build breaks, which is today's rollback; and never taking one out, which leaves work a script can do.

<!-- plan-archive: archived 2026-12-31 -->
### D2. Which of clippy's other fixes are held back (T01; FR-006)

S3163 read the 391 changes of the fixer's patch of 2026-12-30 that were more than spacing, and that is the evidence for this list.

| fix | what it does | ruling |
|---|---|---|
| `cmp_owned`, `double_ended_iterator_last` | change what code does, each seen in a red test | held back already |
| `a > b \|\| a < b` to `a != b` (clippy's `double_comparisons`, the name a GUESS) | differs where a figure is NaN | held back |
| `must_use_candidate` | same behavior, but 76 added marks made 100 new findings (observed 2026-12-30, method: S3163's task text) | held back |
| `let_and_return` | can move when a value is dropped, a lock's among them (GUESS) | T01 tries it on a small case, and holds it back if so |
| `unnecessary_lazy_evaluations` | works a value out even where it is not used (GUESS) | the same |
| `redundant_closure`, `redundant_closure_for_method_calls` | can work out once what was worked out at each call (GUESS) | the same |
| borrows, other imports, `match` to `if`, raw strings, inlined format arguments | same behavior, as S3163 read them | applied |

A fix nobody has read is still applied, and a test it turns red adds it to the list, as today. S3163 and S3167 are done, and nothing of theirs is done again.

<!-- plan-archive: archived 2026-12-31 -->
### D3. The practice run goes around the runner (T04; FR-011)

Validation stays off by the hold of 2026-12-22 (`make lane-hold`; the setting `validation` itself reads `on`), and the runner forms no batch while it is held. So the run calls the same steps by their commands, in a tree of its own at one
`develop` commit, and calls nothing that pushes. It says nothing of the runner's own code, and its record says so, for the GM to be told (FR-013). It has three legs:

1. As it stands: the cheap fixes, then every check, each step timed.
2. Again with nothing changed: whatever is not answered from kept results is a rebuild, a cache miss or a repeat to explain.
3. Again after a small edit to one crate: whatever runs beyond the parts that edit reaches is a check run whole where a part would do.

What it finds is recorded and not mended. A red ends no leg. Its fixes stay in that tree, and the talk decides on them.

