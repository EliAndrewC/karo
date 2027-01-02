## The account a setting, a budget to each key (2026-12-20, 499 T26, 499 T26's plan section)

- **Weighed**: the account chosen by how the runner was started, as a hand-made launcher did, or by a setting; and, as a key nears its
  budget's end, no more starts or the other key's; and, with no key usable, a refused start or the login.
- **Rejected**: the hand-made launcher: it worked only where the runner had been started with it.
- **Rejected**: stopping at one key's margin: the GM named the other key as the better course.
- **Rejected**: the login with no key usable: the task asked for a refused start, and gives no reason.
- **Taken**: `account_by_knob`, `key_replaces_login`, `spent_key_passed_over`, `refused_not_login` and `spend_from_transcripts`. The
  margin and
  `WITHIN_S` were kept from the launcher; the sub-agents' transcripts, which it left out, are counted. The keys' file was put in the git
  directory.
- **Reopens**: a key's counted spending more than 10% under the Console's, or a builder started on a key past its budget less the margin;
  either once (a GUESS).

## The soft cap's pause leaves a key's builders alone (2026-12-21, 499 T40, 499 T40's plan section)

- **Weighed**: the runner's pause at the weekly soft cap holding every builder, or only those on the capped login.
- **Rejected**: every builder: the run list stood idle though no builder it would start used the capped login.
- **Taken**: `soft_cap_not_for_keys`.
- **Reopens**: the GM's word that the cap is to hold spending on the keys too. Set here, no source giving a trigger.

## The keys under the home directory (2026-12-23, 511 T23's plan section, built by 519 T20)

- **Weighed**: the keys' file in the git directory, or where the keys already stood under the runner's home.
- **Rejected**: the git directory: the file there was never filled, and the keys are never copied.
- **Taken**: `keys_in_one_file`, no second place looked in, and a runner with no `HOME` refused under `refused_not_login`.
- **Reopens**: a runner that must start builders where it has no home directory of its own. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T02)

- **Weighed**: which decision owns the account: `POOL_TREES_KEPT_BUSY`, `MEASURED_MAX_BUILDERS`, `BUILDER_SCHEDULING_POLICY`, or an
  ident of its
  own; and which owns `soft_cap_not_for_keys`, this one or `POOL_TREES_KEPT_BUSY`. The three reasons below were judged as this entry was
  written: 528 T02's line and its findings file give none.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it says when a free tree is filled and by what task, and neither that nor who pays is weighed again
  when the other changes. The pause itself is its subject; that a key's builders are outside it follows from the account.
- **Rejected**: `MEASURED_MAX_BUILDERS`: its count is set by what the machine carries, whatever the account.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it orders the tasks, and the account changes no order.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-08-25Z/` - 1,046 launches from 2026-12-15 to 2026-12-25, none recorded on a key, so the runner
    has yet to use a rule about keys; one pause of the runner's at the soft cap, on 2026-12-25 at 90%, the setting at `inherit`.
- **Reopens**: a rule of the account found in the code that this card does not hold.

## Named tasks on a key while the rest stay on the setting's account (2026-12-27, S2203, `named_start_own_account`)

- **Weighed**: the setting moved and moved back around such a start, a program that gives every builder one key, or the account as a word of
  the start.
- **Rejected**: the setting moved: every repair and resume begun meanwhile would go to the key too.
- **Rejected**: the program, the session's `eli-claude.sh`: it asked no budget, and a resume by the runner left the key.
- **Taken**: a further attempt after 499 T26, not enough because its one setting moves every builder's account together, so a launcher made by
  hand came back: `ACCOUNT=` on `make builders-start`, kept on the dispatch line for the resumes.
- **Reopens**: a builder so started, or its resume, on another account while the named key had budget left; once (a GUESS).

## One price table, and a new version priced by its family (2026-12-29, S1079, `spend_from_transcripts`)

- **Weighed**: a further attempt after S2830, not enough because other: it listed the 5.6 models for the usage reports alone and left the cause, a
  table by exact version, to this task. Sonnet 5.6 was still counted on a key at Opus 5.5's price, twice its own.
- **Taken**: one table, `list_prices.rs` of `measure_usage`, for a key's spending and the usage reports (`GM_ESCALATIONS_FILTERED.complaint_proved`); an
  unlisted version at its family's newest price and named by every command that weighs by it; the tokens cached in place of the dollars.
- **Rejected**: a refusal on an unlisted version: each release would stop every builder on a key.
- **Rejected**: the cache cleared by a version number: a price put right later would need the number raised by hand too.
- **Rejected**: a crate of its own for the table: `lane_dispatch` already builds on `measure_usage` (S2865).
- **Measurements**: read 2026-12-29: prices from platform.claude.com/docs/en/about-claude/pricing; no launch of 3,019 was on a key, and no cache of
  dollars stood, so no recorded dollar moves.
- **Reopens**: a release whose price is not its family's last, counted wrong for over a week (a GUESS).

## The spending before a key's launches carries its month (2026-12-29, S1687, `spend_from_transcripts`)

- **Weighed**: a further attempt after 499 T26, not enough because its `KARO_SPENT_BEFORE_<ACCOUNT>` was a bare amount, added to every
  month's spending until someone edited it (found by 528 T02). The month in the value, or in the variable's name; and a bare amount
  refused, counted in every month as before, or counted as nothing.
- **Taken**: `<YYYY-MM>:<dollars>`, counted in that month (UTC) alone; a value of any other form is a line the key lacks.
- **Rejected**: the month in the name: a line for a past month would look like any other variable the program does not read.
- **Rejected**: a bare amount counted, the fault itself, or counted as nothing: the key would run past its budget with nothing said.
- **Measurements**: none new; no launch of 3,019 was on a key (S1079, 2026-12-29), so no recorded start moves.
- **Reopens**: a key passed over, or started, on another month's spending; once (a GUESS).

## A record that does not read refuses the start (2026-12-29, S1688, `refused_not_login`)

- **Weighed**: a further attempt after 499 T26 and 511 T23, not enough because a plain bug: a setting that did not read, or held a word it does
  not take, was read as the login with nothing said, and a test held it so. Weighed were a refused start, and the login with a line in the lane's log.
- **Taken**: the refusal, in the setting's own words, by the way every other refused account takes.
- **Rejected**: the login with a line: the builder's spending is on the wrong account before anyone reads it.
- **Reopens**: a run list held for over a day by such a record (a GUESS).

## The keys' credit used up first, then the login, and no start refused for a spent key (2027-01-01, S3647, `refused_not_login`)

- **Weighed**: a further attempt after 499 T26, not enough because other: its task asked for a refused start once every key was spent, and the GM
  asked on 2027-01-01 for the login instead; no case left: each start goes through `choose`. **The cause**: the rule took a key for a
  replacement of the login, where the GM means monthly credit to be used up before it.
- **Taken**: `login_after_the_keys`, `refused_key_resumed` and a key marked spent till its month turns at 12:01 AM Eastern; no margin, since a
  builder whose key runs out goes on. The refusal stays for a setting that does not read (S1688): it names no account to begin from.
- **Rejected**: the month by UTC: the GM says the credits come back later than that.
- **Rejected**: the builder briefed anew in its tree: it would lose all it had read and count as a try.
- **Rejected**: the error's status alone: a bad request is a 400 too, and a rate limit a 429.
- **Measurements**: one real refusal, 2026-12-28T00:47:24Z: `billing_error`, status 400, `Credit balance is too low`.
- **Reopens**: a builder ended by a key out of credit that was not resumed; once (a GUESS).

## A key that had served in the month is used up when refused, however early (2027-01-02, S3757, `spent_key_passed_over`)

- **Weighed**: a further attempt after S3647, not enough because a case was left: a key whose month's credit is used up within two days was
  taken for one whose credit is late; every case: 2 found by reading `key-spent.jsonl`, the keys eli and julie, 2 mended, 0 filed.
  **The cause**: the mark was judged by its date alone, and a date does not tell late credit from credit used up.
- **Taken**: an early refusal is held against the key's launches of that month: a turn with tokens before it, or a
  `KARO_SPENT_BEFORE_<ACCOUNT>` of that month, and it stands till the month turns. Read from the transcripts, so the marks already
  written count too.
- **Rejected**: the early retry dropped: credit that comes back late would be lost for the month.
- **Rejected**: a field on the mark: the marks that gave rise to this have none.
- **Rejected**: the month's dollars so far above 0: a key tried again with success would be marked by its old refusal.
- **Reopens**: a key started in the month after such a refusal, or one whose credit came back late passed over; once (a GUESS).

## A live builder whose key ran out is ended at once, its background run kept (2027-01-01, S3756, `refused_key_resumed`)

- **Weighed**: a further attempt after S3647, not enough because a case was left: it read the refusal of an ended builder alone, and one with a
  background run does not end; and a plain bug: `claude` takes up a key's session on the login only with `--allow-account-switch`.
  **The cause**: `claude -p` waits for its background runs though its account can do no more work.
- **Taken**: the refusal read in each live builder's transcript, its `claude` ended by a KILL once the refusal has stood 10 s, its runs left
  going and named to the builder resumed; the flag on a resume from a key to the login; a resume not taken up counts as no try.
- **Rejected**: the run's end waited for: that is the idle time complained of.
- **Rejected**: a TERM: `claude` may end its runs as it ends.
- **Rejected**: a builder ended with its hand-in under way: the hand-in may let its tree go, so it is left until that ends.
- **Measurements**: `measurements/2027-01-01/s3756-refused-idle/results.md`.
- **Reopens**: a builder refused for credit and idle over two minutes with no hand-in under it, or a run of its own lost at the change; once (a GUESS).

## Research never runs on an API key (2027-01-02, S1112, `research_on_login`)

- **Weighed**: a first attempt: 499 T26 chose the account and its card said that research sessions stay on the login, but a run list or `make
  builders-start` that named a research task would have started its builder on the setting's key. **The cause**: the account was chosen with no
  look at the task. Every start was read: the run list's, a resume's and a named one pass through one function, mended; a fix-up or repair
  mends a red check and is no research; a page session is started by the map project, whose half is S3820.
- **Taken**: the refusal, before the brief, of the task alone; a key in the runner's own environment counts, since a start on the login passes it on.
- **Rejected**: such a task put on the login unasked: the task asked for a refusal.
- **Rejected**: the refusal held as one no time clears: it clears once builders start on the login.
- **Measurements**: `measurements/2027-01-02/s1112-research-on-key/results.md`.
- **Reopens**: a research task's builder or page session on a key; once (a GUESS).
