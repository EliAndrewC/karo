Where two live documents disagree, the GM's latest words win, then the decision that owns the rule

- `gm_words_first`: the GM's own words come before any document of ours, and his later words before his earlier ones.
- `owning_decision_next`: where he has not spoken, the process decision that owns the rule wins over a guide, an agent file, a
  checklist, or another decision that only mentions it.
- `wrong_one_corrected`: the document found wrong is corrected, so that the two no longer disagree.

One kind alone is found: `make builder-checks` refuses a change that removes a make target still named (`removed-name-ok: <why>` keeps a
line). No other disagreement is found by a tool or has an escape: whoever meets one settles it by this order. Where no decision owns the
rule, `docs/process/placement-checklist.md` finds or makes its owner.
