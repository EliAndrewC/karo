The GM asked to choose, as builders are launched, between the logged-in account and an API key; what he wanted the choice for is not
recorded beyond that.

- `account_by_knob`: read at each start, a change of the setting reaches the next builder with nothing restarted. It is asked before the
  brief so that a refused start holds no tree. It covers builders because builders are what was asked for.
- `research_on_login`: the GM, 2026-12-22: "I think as a general rule, we should never run research tasks on API keys." They gave no reason.
  It is refused, not put on the login unasked, because the task asked for a refusal.
- `key_replaces_login`: the header is needed because the keys are not scoped to a workspace: a request without it was refused with a 400
  when tried. Why the login's token is taken out, not left beside the key, is unexplained, no source giving a reason.
- `keys_in_one_file`: a file outside every repository can never be committed. Why the keys are never copied is unexplained: the source
  gives it as a standing rule, with no reason.
- `spent_key_passed_over`: room is kept back because builders already running go on spending after a start is decided. The $30 is a GUESS,
  never sized from what the builders running at once spend.
  - Each budget is a month's dollars, `KARO_BUDGET_<ACCOUNT>`, written by hand in the keys' file; no source gives a figure or what it is
    set from.
- `refused_not_login`: why a start is refused, and not put on the login, is unexplained: the task asked for it and gave no reason. A refused
  run-list start is logged with its reason; a refused fix-up or repair is left to the session.
  - The account named and lacking a line refuses even where the other key could be used. The other, lacking one, is not the account named,
    so it is passed over and told in the refusal.
  - Only the word `inherit`, set or by default, gives the login. `make tiers` writes no word the setting does not take, so such a record was
    edited by hand or damaged, and which account it meant is not known.
- `spend_from_transcripts`: the count agreed with the Anthropic Console on the day it was checked, before sub-agents were counted. They
  are, because the same key is billed for them.
  - A launch is matched to the first transcript begun in its tree within 600 s, `WITHIN_S`, a GUESS. A launch with no match counts nothing,
    so a key can run past its budget by what went uncounted.
  - A builder's spending falls in the month it was started in, what it spends after the month turns too. Why, and why the clock is UTC, is
    unexplained, no source giving a reason.
  - A version the price table does not name is priced as its family's newest, since releases have mostly kept their family's price (Opus and
    Sonnet 5.6 cost what 5.5 did); a family it does not name, as Opus 5.5.
  - Tokens are cached, never dollars, so that a price put right reaches what was counted before it.
  - `KARO_SPENT_BEFORE_<ACCOUNT>` is the spending no launch records. It names its month because the budget is a month's: with none it
    counted in every later month too, and the key was passed over early. One with no month is refused, not guessed at: counted, it holds
    the key back; left out, the key runs past its budget.
- `soft_cap_not_for_keys`: the soft cap is the login's, and a builder on a key uses none of it. It is 90% of the week's usage unless
  `~/.claude/usage-cap/caps.json` gives the account another, a default of the user's own usage hook and not of this project.
  - A standing pause is passed by and not lifted, so it stays the record of the session that wrote it, and holds again the moment the keys
    are spent or the setting goes back to `inherit`.
  - Why any other pause holds a key's builders is unexplained: the task left the GM's own pause as it was, with no reason.
