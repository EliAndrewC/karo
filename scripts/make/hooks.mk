# The guards: their messages, permits, log and timings.

# The suites fan out in parallel. A suite that turns out to race is serialized, never retried: a retry hides the race.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier, CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion
hooks-changed:  ## [tests] the correctness tier's hook suites (461 T182; the GM 2026-11-29: "if we do change a hook, then we should rerun the tests for that specific hook ... we certainly don't need to run all 72 every time"): make hooks-test HOOKS_OWN=develop, only the suites whose hook's own sources (its module, script, suite and fixtures) changed since develop, without the guard-messages step (462 T603); every suite and the guard-messages step run in the full make hooks-test, at make done and the develop-to-main promotion
hooks-changed: HOOKS_OWN = $(BRANCH_DEVELOP)
# A PROMOTION'S REPAIR JUDGES staging'S OWN GUARDS (r804, 2026-12-31): in its pool tree a commit on staging counts as no work of the task's, so
# the suites that S3339 had changed with its guard ran on develop's kept guard and were red. The lane hands no such word of its caller's
# on, so it is given here. The correctness tier's own tree does not read it: that runs develop's tools.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
hooks-changed: export OWN_BUILD_OK = a promotion's repair judges what staging holds
hooks-changed: hooks-test

# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
# PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind
guard-messages: ## [tests] the guard messages the suites rendered that are past their budget (451 T170; no check waits on a review, 534 T03); BUNDLE=1 writes the unreviewed ones for a message-check asked by hand; KEY= VERDICT=PASS|FAIL BY="<agent id>" [OVER="<why>"] records a verdict, VERDICT=BASELINE BY="<its measured characters a session>" leaves a newly rendered wording unreviewed under T177's break-even (451 T174); REHEAD=1 writes every stored head again with its paths masked, no other column moved; SUITE=<guard> runs that one guard's suite into the tree's store and judges its wordings alone - for a red suite's repair and a batch's fix-up, promotion running a changed guard's suite (S2462) and with BUNDLE=1 bundles them without a run; it names the recorded wordings no suite renders now, of the guards it ran, and SUITE=<guard> PRUNE=1 drops that guard's (477 T101)   [BUNDLE=1] [KEY= VERDICT= BY= OVER=] [REHEAD=1] [SUITE=<guard> [PRUNE=1]]
	@exec < /dev/null; : "NO STEP READS THE CALLER'S STDIN (527 T36): a run in the background holds one that never ends, and a step that read it hung"; \
	: "SAID BEFORE ANY STEP (S123): the first of them can build the guard"; \
	if [ -n "$(SUITE)" ] && [ -z "$$KEY$(REHEAD)$(BUNDLE)$(PRUNE)" ]; then echo "guard-messages: the guard is made ready, then the suite of $(SUITE) runs; in a builder's tree a call cut short is followed on by the same command"; fi; \
	root=$$(git rev-parse --show-toplevel); g="$(TOOLS_AT)/scripts/hooks/karo-guard.sh"; c=$$("$$g" messages store "$$root") || exit 1; r="$$root/$(LOGS)/guard-messages.tsv"; \
	: "EACH TREE'S AND SUITE'S OWN BUNDLE (477 T21): one /tmp/karo-check/guard-messages/MANIFEST.md for every bundle let a second builder's replace the first's before its message-check read it; a bundle is <that dir>/<tree, - for />/<guard|all>/MANIFEST.md, its path printed"; \
	: "THE OLD WORDINGS NAMED AND DROPPED (477 T101): a recorded wording no suite renders now - workflow-hooks' three UNTYPED rows, cut by 451 T216 - was read as a live finding by 477 T96's audit; a guard the store lacks is unknown here, never stale"; \
	: "ONE GUARD'S SUITE, ITS WORDINGS JUDGED ALONE (470 T09): only make hooks-test filled the store, a run the first tier forbids, so a builder's changed wording met its review at the landing tier (467 T21, T22, T32, T51 on 2026-12-01); a wording no case renders is owed nothing, so a new one gets a case"; \
	: "A GUARD AS EVERY SUITE RENDERS IT (477 T128): test-checks-hooks.sh renders check-bundle-hooks' refusals, so SUITE=<guard> judged on its own suite's file left 7 such wordings to the whole-store check and PRUNE=1 could drop a row only another suite renders; hookrun.sh --stored adds each other suite's renderings of the guard, from the tree's store or the clone's keyed rendering"; \
	: "ONLY A RENDERING AT THIS TREE'S KEY (477 T137): T128 took another suite's newest keyed rendering, its key not computed, so another tree's content was judged as this one's; hookrun.sh --stored takes the rendering at that suite's key here, and with none names the suite and its run here (exit 3: the rest judged, then a failure), its guess only keeping rows under PRUNE=1 (messages prune's kept dir)"; \
	: "A LIGHT TREE RUNS ITS SUITE ON DEVELOP'S KEPT GUARD (500 T18, the GM 2026-12-21; 500 T09 had skipped it): its suite ran on no guard - 119 of 128 context-cap-hooks cases red, a guard build started there (500 T04, 2026-12-21T04:36Z) - until tests/hooks/guard-shim.sh named the shared tools there, which scripts/hooks/karo-guard.sh's light rule runs"; \
	: "ANOTHER SUITE WITH NO RENDERING AT THIS CONTENT IS NO RED OF ONE SUITE'S RUN (S2277), which had a second suite run"; \
	if [ -n "$(SUITE)" ] && [ -z "$$KEY" ] && [ -z "$(REHEAD)" ]; then h="$$root/tests/hooks/hookrun.sh"; one=$$(mktemp -d); trap 'rm -rf "$$one"' EXIT; \
	  : "A PROJECT WITH NO TOOLS OF ITS OWN HOLDS NO RUNNER (S3181): hookrun.sh runs in the world project-suites.sh lays out, as that project's hooks-test runs its suites"; \
	  if [ -f "$$h" ]; then run() { "$$h" "$$@"; }; else run() { "$(TOOLS_AT)/scripts/gates/project-suites.sh" --hookrun "$$root" "$$@"; }; fi; \
	  [ -n "$(BUNDLE)" ] || run --suite "$$(git rev-parse --path-format=absolute --git-common-dir)" "$$c" "$(SUITE)" || exit 1; \
	  run --stored "$$c" "$(SUITE)" "$$one" "$$(git rev-parse --path-format=absolute --git-common-dir)/hooks-test/rendered" $(if $(PRUNE),"$$one/kept") 2> "$$one/said"; s=$$?; if [ "$$s" = 3 ] && [ -z "$(BUNDLE)$(PRUNE)" ]; then s=0; else cat "$$one/said" >&2; fi; [ "$$s" = 2 ] && exit 0; [ "$$s" = 0 ] || [ "$$s" = 3 ] || exit 1; \
	  o=$(SUITE); o=$${o##*/}; o=$${o#test-}; o=--only=$${o%.sh}; \
	  if [ -n "$(PRUNE)" ]; then "$$g" messages prune "$$one" "$$r" "$$one/kept" "$$o"; \
	  elif [ -n "$(BUNDLE)" ]; then "$$g" messages owed "$$one" "$$r" /tmp/karo-check/guard-messages "$$root" "$$o"; \
	  else "$$g" messages check "$$one" "$$r" "$$o"; fi; \
	  e=$$?; [ "$$s" != 3 ] || exit 1; exit $$e; \
	elif [ -n "$$KEY" ]; then "$$g" messages verdict "$$c" "$$r" "$$KEY" "$(VERDICT)" "$$BY" $${OVER:+"$$OVER"}; \
	elif [ -n "$(BUNDLE)" ]; then "$$g" messages owed "$$c" "$$r" /tmp/karo-check/guard-messages "$$root"; \
	elif [ -n "$(REHEAD)" ]; then "$$g" messages rehead "$$c" "$$r"; \
	else "$$g" messages check "$$c" "$$r"; fi

# PROCESS: GUARD_EDIT_STATES_REASON.permit_an_hour
guard-edit: export GUARD_WHY = $(WHY)
guard-edit:     ## [project] permit edits to one guard file for an hour, the reason recorded in the guard log - the root Makefile takes no marker comment (feature 170 amendment 1)   FILE=Makefile WHY="<why the edit is legitimate>"
	@"$(TOOLS_AT)/scripts/hooks/karo-guard.sh" permit grant "$(abspath $(FILE))" "$$GUARD_WHY"

# D9's per-agent permit (feature 451 T13): the key is the tree's top level, not a bare `context-cap:<id>`, so the permit store is found.
# PROCESS: BUILDER_CONTEXT_CAP.cap
context-ok: export CONTEXT_WHY = $(WHY)
context-ok:     ## [project] let one builder past the context cap for an hour, after its resume was escaped with CONTEXT_OK - each call it lets through recorded in the guard log (feature 451 T13, plan D9)   AID=<agent id> WHY="<why this builder goes on past the cap>"
	@[ -n "$(AID)" ] && [ -n "$$CONTEXT_WHY" ] || { echo 'Usage: make context-ok AID=<agent id> WHY="<why this builder goes on past the cap>"' >&2; exit 2; }
	@"$(TOOLS_AT)/scripts/hooks/karo-guard.sh" permit grant "$$(git rev-parse --show-toplevel)/context-cap:$(AID)" "$$CONTEXT_WHY"

# PROCESS: STOP_HOOKS_TIME_BUDGET.other_hook_asked_why
# PROCESS: MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
call-cost:      ## [project] what the shipped guard spends on one ordinary tool call, in millions of instructions, counted by callgrind so that load does not move it; and KEPT, the share of the last two hours' calls that read no task start again (S2299), not read where none was recorded in them   [GUARD=<another built guard>]
	@d="$$(git rev-parse --show-toplevel)/docs/process/STOP_HOOKS_TIME_BUDGET/measurements"; bash "$$d/kept-share.sh" && bash "$$d/call-instructions.sh" $(GUARD)

guard-log:      ## [project] the guard firings, listed - GUARD=<name> SINCE=YYYY-MM-DD EVENT=blocked|rewrote|escaped|reminded|passed FULL=1; COUNT=<rule> [OF=<rule>] only counts a rule's, for each 100 of another's
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure guard-log $(if $(GUARD),--guard $(GUARD)) $(if $(SINCE),--since $(SINCE)) $(if $(EVENT),--event $(EVENT)) $(if $(COUNT),--count $(COUNT)) $(if $(OF),--of $(OF)) $(if $(FULL),--full)

hook-output:    ## [project] a session transcript's hook-output firings and bytes per window: the karo-hook UserPromptSubmit notes and the Stop holds (alone: the hold the Stop's only text, an extra turn), each block's bytes as the session reads it and by its form; the patterns default to the owed reminders' (468 T133, 468 T116's replay.py; the method: F468/measurements/2026-12-03/468-t116-owed-after/results.md)   TRANSCRIPT=<the session's .jsonl> FROM=<ISO UTC> TO=<ISO UTC> [NOTE=<regex>] [HOLD=<regex>] [LIST=1] [JSON=1]
	@if [ -z "$(TRANSCRIPT)" ] || [ -z "$(FROM)" ] || [ -z "$(TO)" ]; then printf 'make hook-output: TRANSCRIPT=, FROM= and TO= are required, e.g. TRANSCRIPT=%s FROM=2026-12-03T04:41:49Z TO=2026-12-03T06:41:49Z\n' "$$(ls -t $$HOME/.claude/projects/-karo/*.jsonl 2>/dev/null | head -1)" >&2; exit 2; fi
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure hook-output --transcript "$(TRANSCRIPT)" --from "$(FROM)" --to "$(TO)" $(if $(NOTE),--note "$$NOTE",) $(if $(HOLD),--hold "$$HOLD",) $(if $(LIST),--list,) $(if $(JSON),--json,)

# PROCESS: HOUSE_STYLE_CORRECTED.exemption_replayed
hookbench:      ## [project] replay the frozen command window through a guard decision, in process   GUARD=house-style [AGAINST=<ref>] | REFRESH=1
##  GUARD=<name>         any guard of the karo-guard binary, with or without its -hooks
##  AGAINST=<ref>        also print the verdict diff against the guard develop's refresh keeps of <ref> (none is built; with none kept it names the nearest) - what an exemption change owes
##  REFRESH=1            freeze a new dated window of real commands into tests/hooks/fixtures/ instead
	@"$(TOOLS_AT)/scripts/hooks/karo-guard.sh" bench $(if $(REFRESH),--refresh,$(GUARD) $(if $(AGAINST),--against $(AGAINST),))

guards: ## [project] what is enforced, printed now and written nowhere: each file citing a process ident with PROCESS: and its idents, and under each what its docs/process/<IDENT>/ident.json gives - label, values, triggers, enforcement, self_assessment, retired; GUESS and NONE left out (481 T17, plan D20, docs/process/process-idents.md)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check process-idents --view "$$(git rev-parse --show-toplevel)"
