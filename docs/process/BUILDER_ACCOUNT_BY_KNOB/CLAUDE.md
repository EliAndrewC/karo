The lane's runner starts builders on the API keys' monthly credit first, from the key a setting names, then on the login

- `account_by_knob`: the setting `builder-account` (`inherit`, `julie` or `eli`; `make tiers SET=builder-account=<account> REASON=`) is read
  at each start of a run-list builder, a resume, a fix-up or a repair, before its brief takes a tree. `inherit`, the default
  where nothing is set, is the login; a name is that person's API key. The runner's other agents stay on the login.
- `research_on_login`: research never runs on an API key. A research task (its `research:` field names `sources`, or its kind is `docs/map`) that
  would start on one, the setting's or one in the runner's own environment, is refused before its brief, with the reason; the next task starts, and
  `make builders-start ACCOUNT=inherit` starts it on the login. The map project's page
  sessions are its own runner's to keep off a key.
- `named_start_own_account`: `make builders-start ACCOUNT=` puts the builders it starts, and their resumes, on that account, whatever the
  setting says; its key is held to its budget as the setting's is.
- `key_replaces_login`: on a key the builder is given the key and its workspace's header, and the login's token is taken out of its
  environment.
- `keys_in_one_file`: the keys, workspaces and budgets are read from `~/.config/l7r/builder-keys.env` alone, under the runner's `HOME`.
  They are never copied, and a key is never printed.
- `spent_key_passed_over`: a key the API refused for want of credit is tried by no start till its month turns, at 12:01 AM Eastern
  (America/New_York) on the 1st. One refused in the month's first two days is tried again a day later, but not where it had served a
  request that month before the refusal: it is used up, not late. So is a key passed over whose counted spending reached its budget
  (less `KARO_MARGIN` in the file, 0 where it has none), or that lacks a line of the file.
- `login_after_the_keys`: the key named is tried first, then the other, then the login, and the dispatch line says which and why. No start
  is refused for a spent key. What the file lacks, or a file that does not read, is said to the session once a month for the same words.
- `refused_key_resumed`: a builder whose key runs out under it is resumed at once on the next account, its tree and session kept: no
  failure, no red, no try of its task. One that a background run of its own holds open is ended, but for a hand-in, and the run goes on. Only an error that says the money is gone counts, never a plain rate limit or bad request.
- `refused_not_login`: a setting's record that does not read, or holds a word it does not take, starts no builder, and the refusal says
  what to mend. It is never read as the login.
- `spend_from_transcripts`: a key's spending is counted from the transcripts of the builders the runner started on it in this
  month (`spent_key_passed_over`'s), each whole, and of their sub-agents; of a session resumed on another account, each its own part, at API prices, plus the `KARO_SPENT_BEFORE_<ACCOUNT>=<YYYY-MM>:<dollars>` its
  file gives, in that month alone; one with no month is a line the key lacks. A model version with no listed price is
  counted at its family's newest listed one, and named where a key is passed over. `make tiers` shows each key's dollars of its budget,
  and the account builders start on now.
- `soft_cap_not_for_keys`: while builders run on a key with budget left, the runner writes no pause when the login reaches its weekly soft
  cap, and a pause recorded as the soft cap's (the runner's, or `make pool-pause SOFT_CAP=1`) holds none of them. Any other pause does.

No escape: the setting is the one way to change the account, but for a start by name (`named_start_own_account`).
