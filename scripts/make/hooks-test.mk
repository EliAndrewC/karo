# The hook suites' run, one recipe.

# A VARIABLE THIS RECIPE DOES NOT READ IS REFUSED: HOOKS_ONLY=context-cap-hooks, meant to run one suite, was passed over and all 96 ran.
# Typed by itself, the target takes only the names below, an escape and the lane's own KARO_ settings; under another make, whose
# variables reach it too, only a HOOKS_ name is judged.
HOOKS_TEST_READS = HOOKS_ALL HOOKS_OWN HOOKS_NAMED HOOKS_JOBS SUITE CPU_COUNT LOGS %_OK KARO_%
HOOKS_TEST_GIVEN = $(foreach v,$(.VARIABLES),$(if $(filter command,$(firstword $(origin $v))),$v))
HOOKS_TEST_UNREAD = $(filter-out $(HOOKS_TEST_READS),$(if $(filter-out 0,$(MAKELEVEL))$(filter-out hooks-test hooks-changed,$(MAKECMDGOALS)),$(filter HOOKS_%,$(HOOKS_TEST_GIVEN)),$(HOOKS_TEST_GIVEN)))
HOOKS_TEST_REFUSED = printf 'hooks-test: it does not read %s=, so no suite was run\n  fix: one suite: make hooks-test SUITE=<guard>; the changed ones: make hooks-test; every one: HOOKS_ALL=1\n' '$(firstword $(HOOKS_TEST_UNREAD))' >&2; exit 1
# THE ROSTER OF make hooks-test, written once (S3498): the recipe reads it twice, and make builder-checks asks it which suites are on none
# (hooks-orphans, below). Each is a piece of a recipe's shell that takes the tree as $$root.
HOOKS_ROSTER_PATHS = $$root/scripts/hooks/*-hooks.sh $$root/scripts/gates/review-gate.sh $$theirs $$root/scripts/gates/plan-gate.sh $$root/scripts/gates/static-run.sh $$root/scripts/gates/review-tree.sh $$root/scripts/gates/karo-gate.sh $$root/scripts/sync-with-main.sh $$root/scripts/land-tooling.sh $$root/scripts/state-sync.sh $$root/scripts/container/setup-dev-env.sh $$root/scripts/git-hooks/pre-commit $$root/scripts/git-hooks/commit-msg $$root/scripts/git-hooks/post-checkout $$root/scripts/pages/page-session.sh $$root/scripts/hooks/karo-guard.sh $$root/tests/hooks/parts.sh $$(for s in layout-world project-tools verify-wait-layout makefile-layout check-tool-signals one-build guard-log karo-hook project-suites placed-cargo own-script; do [ -f $$root/tests/hooks/test-$$s.sh ] && echo $$root/tests/hooks/$$s.sh; done) $$(find $$root/tests/hooks -maxdepth 1 -lname guard-shim.sh | sort)
HOOKS_THEIRS = theirs=$$(bash -c '. "$$1/scripts/hooks/lib/engines.sh" && for k in push-gates gated-route-gates; do project_list "$$2" $$k || exit 1; for g in "$${PROJECT_LIST[@]}"; do echo "$$2/scripts/gates/$$g"; done; done' lists "$(TOOLS_AT)" "$$root") || { echo "hooks-test: the lists push-gates and gated-route-gates were not read from .settings/project/names.toml, so no suite was run" >&2; exit 1; }
HOOKS_ROSTER = roster=$$(for h in $(HOOKS_ROSTER_PATHS); do echo "$${h\#\#*/}"; done | sort -u)
HOOKS_OWNED = owned=$$(for b in $$roster; do t=test-$${b%.py}; case $$t in *.sh) ;; *) t=$$t.sh ;; esac; printf '%s ' "$$t"; done)

# PROCESS: CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.unread_variable_refused
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.affected_alone
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.read_when_green
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
# PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind
# PROCESS: CONTAINER_MISSING_PROGRAM_SUDO.self_test
# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
hooks-test:    ## [tests] run every tests/hooks/test-*-hooks.sh, and prove each guard still has a companion; HOOKS_OWN=<rev> runs only the suites whose hook's own sources changed since its merge base with HEAD (karo-guard deps --own, 461 T182), and each suite HOOKS_NAMED names besides (499 T04), writing the hooks stamp only where every suite is green or unchanged at its key and the messages check green (464 T65); SUITE=<guard> runs that one guard's suite, every shard, stamped at its key, and nothing else (477 T182)   [HOOKS_ALL=1] [HOOKS_OWN=<rev> [HOOKS_NAMED=<guard>,...]] [SUITE=<guard>]
	@$(if $(HOOKS_TEST_UNREAD),$(HOOKS_TEST_REFUSED),:)
	@root=$$(git rev-parse --show-toplevel); gitdir=$$(git rev-parse --path-format=absolute --git-common-dir); fail=""; n=0; skipped=0; unpicked=0; across=0; \
	: "A PROJECT WITH NO TOOLS OF ITS OWN (S2839; 532 FR-024): it holds suites and neither their runner nor their helpers, so they run in a world laid out for them, the tools' beside its own"; \
	[ -f "$$root/tests/hooks/hookrun.sh" ] || KARO_HOOKS_LOGS="$(LOGS)" exec "$(TOOLS_AT)/scripts/gates/project-suites.sh" "$$root" $(SUITE); \
	: "SUITE=<guard> RUNS THAT ONE GUARD'S SUITE (477 T182): hooks-test took no SUITE=, so 484 T28's builder, briefed to run one suite with it, got '0 guard suites green, 74 unchanged' and nothing run; it runs as make guard-messages SUITE= runs it (hookrun.sh --suite: every shard, even at a stamped key, stamped green), its wordings left to that target"; \
	if [ -n "$(SUITE)" ]; then export KARO_SUITE_BUILD="$${KARO_SUITE_BUILD:-kept}"; st=$$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages store "$$root") && [ -n "$$st" ] || { echo "hooks-test: no store of rendered messages (karo-guard messages store $$root said nothing)" >&2; exit 1; }; \
	  exec "$$root/tests/hooks/hookrun.sh" --suite "$$gitdir" "$$st" "$(SUITE)" hooks-test; fi; \
	work=$$(mktemp -d); trap 'rm -rf "$$work"' EXIT; \
	: "WHAT RUNS BEFORE THE SUITES AND AFTER THEM IS LOGGED TOO (S3354), as suite-pick and suite-checks: 10 to 30 s each in promotions of 2026-12-31 that no step told"; \
	stage=suite-pick; since=$$(date +%s.%N); picking=; \
	: "THE STAMP NAMES WHAT THE SUITES RAN OVER (524 T92): the hook paths' key is taken here, before any suite is keyed, picked or skipped, and the stamp at the end is written only where the tree still has it; hashed at the end alone, a guard edited after its suite ran was stamped green and pushed untested. HOOKS_HELD has hookrun.sh ask the same of each suite's own key"; \
	ranat=$$("$(TOOLS_AT)/scripts/gates/karo-gate.sh" stamp --key hooks); export HOOKS_HELD=1; moved="a hook path changed while the suites ran, so they vouch for neither content - run make hooks-test again and edit none till it ends"; \
	: "THE PROJECT'S OWN GATES ARE THOSE ITS SETTINGS NAME (S3273), and a list that cannot be read stops the run: read as empty, their suites would be passed over; bash reads them, this recipe's own shell being sh, to which the reader's arrays are a syntax error (r799)"; \
	$(HOOKS_THEIRS); \
	$(HOOKS_ROSTER); \
	: "A NAME ON THE ROSTER RUNS ITS SUITE, test-<name>: layout-world is the helper of test-layout-world.sh, the guards in the new layout's trees (463 T113); project-tools runs test-project-tools.sh, another project's engines built and kept (main r777); verify-wait-layout is no file, only the name that runs test-verify-wait-layout.sh (463 T074), which no roster named (463 T114); makefile-layout is no file either, the name that runs test-makefile-layout.sh, the guard and builder-done recipes in the new layout (476 T54); check-tool-signals runs test-check-tool-signals.sh, the suite of the gate check this recipe asks below (496 T31); one-build runs test-one-build.sh, the list of the places that may compile a tool; guard-log runs test-guard-log.sh, the log entry of every guard; karo-hook runs test-karo-hook.sh, the hooks' shell, whose script ends in no .sh (F532.T74); placed-cargo runs test-placed-cargo.sh, the cargo that stands first on a session's PATH, whose script ends in no .sh either (S3448, r815); own-script runs test-own-script.sh, the python3 and node that stand there, the same (S3504). Each is named where its suite stands: test-parts.3.sh runs this recipe in a tree of stubs that holds neither"; \
	: "A SUITE'S STAMP IS A SET OF KEYS (feature 451 T304): one key a suite in the common git directory let each tree's green run replace the key another tree's content went green at, so trees run in turn reran each other's suites; its stamp is one line a kept key, newest first (hookrun.sh, HOOKS_STAMP_KEEP), a fresh trace names the key it was kept at, and a suite is skipped at any kept key with its rendering"; \
	: "THE GUARD BUILT FIRST, OR NOTHING RUNS (feature 451 T449): with no fresh guard binary every fixture that execs it failed for a cause no suite named (2026-11-27: test-parts.3.sh 14 FAIL, an exec of an empty path; test-context-cap-hooks.sh on the old rules), so the run stops on the build log's first error; this first call builds outside any hook, so it takes 600 s, not a hook's 45 s, and a loaded machine does not cut it"; \
	: "A TREE THAT RUNS DEVELOP'S KEPT TOOLS STAMPS NOTHING WHERE ITS OWN SOURCES DIFFER: the launchers make this file (tools_which, scripts/hooks/lib/tool-source.sh), and hookrun.sh and the hooks stamp below read it"; \
	export KARO_SUITE_OTHER="$$work/other-build"; \
	: "THE MARK IS THIS TREE'S AND THESE TOOLS' ALONE, never a suite's scratch copy of the launchers (535 T03)"; \
	export KARO_SUITE_OTHER_OF="$$(bash -c '. "$$1/scripts/hooks/lib/tool-source.sh" && tools_other_of "$$1"' of "$(TOOLS_AT)")"; \
	gfresh=$$(KARO_GUARD_RUN=$$$$ KARO_GUARD_BUILD_SECS=600 KARO_GUARD_PRINT_FRESH=1 "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" 2> "$$work/guard-fresh" </dev/null) || { echo "hooks-test: the guard does not build - $$(head -1 "$$work/guard-fresh")" >&2; exit 1; }; \
	: "ONLY THE CHANGED HOOKS' SUITES WITH HOOKS_OWN (feature 461 T182): the freshness key holds a suite to the guard and gate binaries' whole sources, so a promotion re-ran 34 to 136 suites (2026-11-29, the Phase lines under make=check-tier); here a suite runs where its hook's own sources changed since the merge base, the rest held at their last renderings"; \
	if [ -n "$(HOOKS_OWN)" ]; then mb=$$(git merge-base "$(HOOKS_OWN)" HEAD) || { echo "hooks-test: HOOKS_OWN=$(HOOKS_OWN) has no merge base with HEAD - name a commit or branch of this repository (the correctness tier's is develop)" >&2; exit 1; }; \
	  git diff --name-only --no-renames "$$mb" > "$$work/changed" && picked=" $$(KARO_OWN_RUST="$$([ ! -e "$$work/other-build" ] || echo text)" "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" deps --own "$$work/changed" $$roster | tr '\n' ' ')" || { echo "hooks-test: karo-guard deps --own failed" >&2; exit 1; }; fi; \
	: "A SUITE GREEN ON OLDER TOOLS IS RUN AGAIN ONCE THE TOOLS HOLD THE CHANGE (S2882): promotion compiles no tool, so the suite of a guard changed in Rust passes there on the guard of before the change; check-5029 (2026-12-30) let S3099's new wording by, red three and a half hours later in check-5045, in another's batch. hookrun.sh --judged writes such a green down and --owed names those whose change the guard that answers now holds; a run told which suites to run adds none"; \
	: > "$$work/rust-picked"; : > "$$work/again"; [ ! -e "$$work/other-build" ] || : > "$$work/older"; \
	if [ -n "$(HOOKS_OWN)" ]; then holds=HEAD; \
	  if [ -e "$$work/older" ]; then holds=$$(cat "$${gfresh%/*}/commit" 2>/dev/null); \
	    if grep '^rust/' "$$work/changed" > "$$work/changed-rust"; then "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" deps --own "$$work/changed-rust" $$roster > "$$work/rust-picked" || { echo "hooks-test: karo-guard deps --own failed" >&2; exit 1; }; fi; fi; \
	  "$$root/tests/hooks/hookrun.sh" --owed "$$gitdir" "$$root" "$$holds" > "$$work/again"; \
	  if [ -z "$(HOOKS_NAMED)" ] && [ -s "$$work/again" ]; then again=$$(cut -d' ' -f1 "$$work/again" | sort -u | tr '\n' ' '); picked="$$picked $$again"; echo "hooks-test: run again, the tools now holding the change these passed without: $$again"; fi; \
	  : "A SUITE CHANGED WITH ITS GUARD IS PUT OFF TOO (r805): check-5120 (2026-12-31) ran finished-run-hooks and escalation-hooks, whose suites S3339 had changed with their guards, on the tools of before S3339, red though develop held both. What moved is counted from the tools' commit, for they may lag develop; only a guard in Rust, <name>-hooks.sh, for a shell script's suite judges the tree's own"; \
	  if [ -e "$$work/older" ] && [ -n "$$holds" ] && git diff --name-only --no-renames "$$holds" > "$$work/since-tools" 2>/dev/null && grep '^rust/' "$$work/since-tools" > "$$work/since-rust"; then \
	    for b in $$picked; do case $$b in *-hooks.sh) ! grep -qE "^tests/hooks/test-$${b%.sh}([.][0-9]+)?[.]sh$$" "$$work/since-tools" || echo "$$b" ;; esac; done | sort -u > "$$work/suite-moved"; \
	    if [ -s "$$work/suite-moved" ]; then "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" deps --own "$$work/since-rust" $$(cat "$$work/suite-moved") > "$$work/ahead" || { echo "hooks-test: karo-guard deps --own failed" >&2; exit 1; }; \
	      picked=" $$(printf '%s\n' $$picked | grep -vxF -f "$$work/ahead" | tr '\n' ' ')"; sort -u -o "$$work/rust-picked" "$$work/rust-picked" "$$work/ahead"; fi; fi; \
	fi; \
	: "A SUITE NAMED RUNS WHETHER OR NOT ITS HOOK CHANGED (499 T04): HOOKS_NAMED=<guard>[,<guard>...] adds each to the HOOKS_OWN pick - the correctness tier's prefix runs name the suites its snapshot was red in, since check-3378 (2026-12-20) ran sync-with-main.sh's suite only where 496 T20 changed that script, blind to the stale list an earlier close-out had written, and ejected T20"; \
	[ -z "$(HOOKS_NAMED)" ] || picked="$$picked $$(printf '%s' "$(HOOKS_NAMED)" | tr ',' ' ') "; \
	: "A GUARD'S CHANGE IN RUST IS PUT OFF WHILE THE TOOLS LACK IT (535 T02): a suite run for it now would judge the guard of before the change, and run again once the tools hold it (S2882), so it runs then alone; one picked for another reason runs now as well"; \
	while read -r b; do case "$$picked " in *" $$b "*) ;; *) echo "$$b" ;; esac; done < "$$work/rust-picked" > "$$work/put-off"; \
	[ ! -s "$$work/put-off" ] || echo "hooks-test: put off until the tools hold their guard's change in Rust: $$(tr '\n' ' ' < "$$work/put-off")"; \
	: "A REACH KEEP RUNS ONLY THE SUITES ITS FIX-UP'S PATHS SELECT (468 T203; the GM 2026-12-05: \"I feel like the rerun gate should be partial\"): the lane tells a fix-up's attempt hooks:reach, and the suites deps --own names over its commit's files - the hooks-changed reading - run, the rest stand on the red attempt's mark; a commit or a selection that does not read is '!', and every suite runs"; \
	reached=; case "$${KARO_KEPT_ACROSS:-}" in *"hooks:reach"*) git diff-tree -r --root --no-commit-id --name-only --no-renames "$${KARO_KEPT_ACROSS%% *}" > "$$work/reached" 2>/dev/null && reached=" $$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" deps --own "$$work/reached" $$roster | tr '\n' ' ') " || reached='!' ;; esac; \
	traced=$$(if [ -z "$(HOOKS_ALL)" ]; then "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" trace fresh "$$gitdir" "$$root" $$roster 2>/dev/null; fi); \
	: "A HELD SUITE'S RENDERING TAKEN WHEN ITS SKIP IS DECIDED (repair r599, batch lane-567): read from the shared directory after the fan-out, minutes on, it was gone where another tree's green run of that suite had meanwhile removed the oldest past the bound (hookrun.sh, stamp_keep), and messages gather failed the run (shell-check-hooks, source-block-hooks, lane-567-2); each rendering at the key is copied into this run's own directory here, the suite held only where one copy landed, and gather reads those copies"; \
	mkdir -p "$$work/rendered"; kept_at() { [ -n "$$1" ] || return 1; k=1; for f in "$$gitdir/hooks-test/rendered/$$b@$$1.jsonl" "$$gitdir/hooks-test/rendered/$$b".[0-9]*"@$$1.jsonl"; do [ -f "$$f" ] && cp "$$f" "$$work/rendered/" 2>/dev/null && k=0; done; return $$k; }; \
	: "A TIER RUN SKIPS ONLY ON ITS OWN GREEN (477 T84): from check-1595 the tier held test-karo-guard.sh green on a key a pool tree had stamped, red at every tier run of it since check-1591 (477 T73); with HOOKS_OWN a suite the run picks (its hook changed) is skipped only at a key a HOOKS_OWN run stamped (hookrun.sh, <guard>.tier, written where HOOKS_TIER is 1); a suite it does not pick is never run here, so it is held on any stamp as before, or the tier would never write the hooks stamp (464 T65); every other run counts any stamp"; \
	: "A SUITE NAMED STANDS ON NO STAMP (501 T60): a prefix run names the suites its snapshot was red in to ask whether they are red there now, and a stamp is keyed by the tree alone, never by the host state a suite may read (the stall watchdog's read of /proc, 2026-12-21)"; \
	tier_at() { case ",$(HOOKS_NAMED), $${again:-} " in *",$$b,"*|*" $$b "*) return 1 ;; esac;[ -z "$(HOOKS_OWN)" ] || case "$$picked " in *" $$b "*) key_in "$$1" "$$stf.tier" ;; esac; }; export HOOKS_TIER="$(if $(HOOKS_OWN),1)"; \
	export HOOKS_SHIM="$$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" trace shim "$$gitdir" 2>/dev/null)" HOOKS_ROOT="$$root"; \
	: "THE LAUNCHERS' BINARIES BUILT AND CHECKED ONCE A RUN (feature 449 T205): each call of karo-gate.sh or karo-guard.sh walked its Rust sources to see whether to build, about 1,400 and 2,000 paths, and under the read recorder each path was a line of the suite's log - sync-with-main's run wrote 1,260,877 lines; with the fresh binaries named here a call skips the walk and hookrun.sh records the sources once a suite (an empty gate name, where its build failed, leaves every call to walk as before; the guard's is never empty here, the run having stopped above, 451 T449)"; \
	: "ITS karo-gate ANSWERS EVERY VERB OF THE RUN (499 T38): KARO_GATE_FRESH_ALL tells the launcher the fresh karo-gate is the run's, so an area's verb runs it, never a program of its own"; \
	export KARO_GATE_FRESH="$$(KARO_GATE_PRINT_FRESH=1 "$(TOOLS_AT)/scripts/gates/karo-gate.sh" 2>/dev/null </dev/null)" KARO_GUARD_FRESH="$$gfresh" KARO_GATE_FRESH_ALL=1 KARO_SUITE_BUILD=own; \
	: "THE TIER KEEPS EACH JOB'S PASS AS IT ENDS (S3465), by the programs the suites run on, so a promotion killed partway runs again only what had not passed; a suite named stands on none"; \
	export HOOKS_PROGRAMS="$$([ -z "$(HOOKS_OWN)" ] || [ -n "$(HOOKS_ALL)" ] || "$$root/tests/hooks/hookrun.sh" --programs "$$gfresh" "$$KARO_GATE_FRESH")" HOOKS_AFRESH="$(HOOKS_NAMED)"; \
	: "THIS TREE'S STORE OF RENDERED MESSAGES (feature 451 T281), under its own git directory: a green job writes it (hookrun.sh), the check below reads it"; \
	HOOKS_MESSAGES="$$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages store "$$root")"; export HOOKS_MESSAGES; [ -n "$$HOOKS_MESSAGES" ] || { echo "hooks-test: no store of rendered messages (karo-guard messages store $$root said nothing)" >&2; exit 1; }; \
	: "A SPLIT SUITE'S SHARDS ARE KEYED TOO (feature 451 T20, plan D17): deps seeds a guard's key from test-<name>.sh, which a split suite no longer has, so each shard is keyed as a name of its own and the suite's sha is its guard's key and its shards' keys hashed together - an edited shard reruns the suite"; \
	shards=$$(for f in "$$root"/tests/hooks/test-*.[0-9]*.sh; do [ -f "$$f" ] && basename "$$f"; done); \
	keys=$$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" deps --keys $$roster $$shards); \
	$(HOOKS_OWNED); \
	pairs=$$("$$root/tests/hooks/hookrun.sh" --jobs "$$root/tests/hooks" $$owned); \
	: "A NAME'S ROW IS FOUND BY THE SHELL ITSELF (535 T23): awk, basename, tee and mkdir were started some ten times for each of the names. row: the words after the name in a table of a row a line, empty where it has none; key_in: whether a stamp file holds a key"; \
	nl=$$(printf '\nx'); nl=$${nl%x}; row() { case "$$nl$$2" in *"$$nl$$1 "*) row="$$nl$$2"; row=$${row#*"$$nl$$1 "}; row=$${row%%"$$nl"*} ;; *) row= ;; esac; }; \
	key_in() { [ -f "$$2" ] || return 1; while read -r kin _; do [ "$$kin" != "$$1" ] || return 0; done < "$$2"; return 1; }; mkdir -p "$$gitdir/hooks-test"; \
	for h in $(HOOKS_ROSTER_PATHS); do \
	  : "A ROSTER PATH THE TREE LACKS IS NO GUARD (475 T03, repair r141): test-parts.3's fixture stubs no setup-dev-env or page-session, and each named roster addition turned it red as a guard without a test"; \
	  : "... BUT A NAME WITH A SUITE RUNS IT, FILE OR NONE (496 T31): passed over here, verify-wait-layout last ran on 2026-12-02 and makefile-layout never"; \
	  [ -e "$$h" ] || [ -f "$$root/tests/hooks/test-$${h##*/}" ] || continue; \
	  b=$${h##*/}; case $$b in test-*) continue ;; esac; case " $$seen " in *" $$b "*) continue ;; esac; seen="$$seen $$b"; \
	  t=test-$${b%.py}; case $$t in *.sh) ;; *) t=$$t.sh ;; esac; \
	  row "$$t" "$$pairs"; jobs=$$row; \
	  if [ "$$jobs" = "!" ]; then fail="$$fail $$b"; continue; fi; \
	  if [ -z "$$jobs" ]; then \
	    printf '\n\033[1mGUARD WITHOUT A TEST: %s has no tests/hooks/%s, nor its shards tests/hooks/%s.<k>.sh\033[0m\n' "$$b" "$$t" "$${t%.sh}"; \
	    printf 'A guard ships with its companion. Without one, nothing can tell whether it still\n'; \
	    printf 'fires - or whether it fires on correct work, which is the more expensive failure.\n\n'; \
	    fail="$$fail $$b"; continue; \
	  fi; \
	  : "A SUITE IS SKIPPED ONLY WITH ITS MESSAGES KEPT (feature 451 T170): the budget check reads each suite's last green renderings, so a suite with none reruns"; \
	  : "... AND KEPT AT THE KEY ITS STAMP HOLDS (feature 451 T281): the stamps are every worktree's, the store of renderings each tree's own (one store in the common git directory let a tree's run replace another's renderings, and judged a tree on a guard only another holds), so a skipped suite's renderings are the ones a green job left beside the stamp, named by its key (hookrun.sh), which messages gather copies into this tree's store after the fan-out"; \
	  stf="$$gitdir/hooks-test/$$b"; row "$$b" "$$traced"; st=$${row%% *}; \
	  if [ -n "$$st" ] && kept_at "$$st" && tier_at "$$st" && { [ "$$jobs" = "$$t" ] || [ "$$(awk -v k="$$st" '$$1 == k { $$1 = ""; print substr($$0, 2); exit }' "$$stf" 2>/dev/null)" = "$$jobs" ]; }; then skipped=$$((skipped+1)); printf '%s %s\n' "$$b" "$$st" >> "$$work/marks"; printf '%s %s\n' "$$b" "$$st" >> "$$work/held"; continue; fi; \
	  row "$$b" "$$keys"; sha=$${row%% *}; \
	  [ -n "$$sha" ] || sha=unkeyed-$$RANDOM; \
	  if [ "$$jobs" != "$$t" ]; then sha=$$( { echo "$$sha"; for j in $$jobs; do row "$$j" "$$keys"; [ -z "$$row" ] || echo "$${row%% *}"; done; } | sha256sum | cut -c1-16); fi; \
	  if [ -z "$(HOOKS_ALL)" ] && kept_at "$$sha" && tier_at "$$sha" && key_in "$$sha" "$$stf"; then skipped=$$((skipped+1)); printf '%s %s\n' "$$b" "$$sha" >> "$$work/marks"; printf '%s %s\n' "$$b" "$$sha" >> "$$work/held"; continue; fi; \
	  : "A SUITE PASSED STAYS PASSED ACROSS A LINT OR FORMAT FIX-UP (468 T24; the GM 2026-12-01: \"if all of our unit tests have passed, but there were linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests\"): a fix-up's attempt the lane tells to keep hooks (KARO_KEPT_ACROSS, its class table KEEPS) holds a suite green at its red attempt (hookrun.sh --across) at the key it was marked at, its rendering read for the messages check; the suite's own key is not kept for the fixed code, so its next run runs it (the full run stamps the area for its own attempt alone, below; repair r259, 526 T03); HOOKS_ALL stands on nothing"; \
	  if [ -z "$(HOOKS_ALL)" ] && [ -n "$${KARO_KEPT_ACROSS:-}" ] && ak=$$(HOOKS_REACHED="$$reached" "$$root/tests/hooks/hookrun.sh" --across "$$gitdir" "$$b") && kept_at "$${ak%% *}"; then across=$$((across+1)); set -- $$ak; printf 'hooks-test: %s kept across fix-up %s - green at attempt %s (key %s), not run again; no stamp kept for the fixed code, so the next landing gate runs it\n' "$$b" "$$2" "$$3" "$$1"; printf '%s %s\n' "$$b" "$$1" >> "$$work/held"; continue; fi; \
	  : "A HELD SUITE ASKED AT ITS KEY FIRST (464 T65 part 2): with HOOKS_OWN a suite whose hook did not change is not run, but one unchanged at its own key is counted as the full run counts it, so the run can tell whether every suite is green or unchanged - the one case it writes the hooks stamp"; \
	  if [ -n "$(HOOKS_OWN)" ]; then case "$$picked " in *" $$b "*) ;; *) unpicked=$$((unpicked+1)); printf '%s\n' "$$b" >> "$$work/held"; continue ;; esac; fi; \
	  printf '%s\n' "$$b" >> "$$work/held"; \
	  n=$$((n+1)); for j in $$jobs; do printf '%s %s %s\n' "$$b" "$$j" "$$sha" >> "$$work/todo"; done; \
	  [ "$$jobs" = "$$t" ] || printf '%s %s %s\n' "$$b" "$$sha" "$$jobs" >> "$$work/close"; \
	done; \
	"$$root/tests/hooks/hookrun.sh" --orphans "$$root/tests/hooks" $$owned || fail="$$fail suite-on-no-roster"; \
	: "THE LONGEST SUITES START FIRST (feature 449 T125): in roster order the run ended on idle-tests, 36 s started 19.6 s in; ordered by each suite's last seconds (hookrun.sh keeps them in .git/hooks-test/<suite>.s), a suite never timed first, the full run measured 52.4 s against 59.6 s (2026-11-12)"; \
	: "THE USER-LEVEL SELF-TEST RUNS BESIDE THE SUITES (feature 449 T122): run after the fan-out it added its 3.8 s to every full run alone, against a wall of about 35 s (2026-11-17); its pass, its failure and its stamp are read after the fan-out as before"; \
	: "EVERY SUITE'S WALL TIME BOUNDED (feature 469 T09): hookrun.sh bounds each suite at HOOKS_SUITE_TIMEOUT_S (test-sync-with-main.sh hung 77 minutes in a fixture's git push, 2026-12-01, and held the correctness tier and main); the user-level self-test, no suite of tests/hooks, runs under hookrun.sh --timed, bounded by its own green times as they are (S3331)"; \
	uh="$$HOME/.claude/hooks/test-missing-program-hook.sh"; mph=""; \
	uk=$$(cat "$$uh" "$$HOME/.claude/hooks/missing-program-hook.sh" 2>/dev/null | sha256sum | cut -c1-16); \
	if [ -f "$$uh" ] && [ -z "$(HOOKS_ALL)" ] && [ "$$(cat "$$gitdir/hooks-test/missing-program-hook" 2>/dev/null)" = "$$uk" ]; then skipped=$$((skipped+1)); \
	elif [ -n "$(HOOKS_OWN)" ] && [ -f "$$uh" ]; then unpicked=$$((unpicked+1)); \
	elif [ -f "$$uh" ]; then { "$$root/tests/hooks/hookrun.sh" --timed "$$gitdir" missing-program-hook "$$uh" > "$$work/missing-program-hook.log" 2>&1; echo $$? > "$$work/missing-program-hook.exit"; } < /dev/null & mph=$$!; fi; \
	if [ -s "$$work/todo" ]; then \
	  while read -r b t sha; do k=$${t%.sh}; k=$${k##*.}; case $$k in ''|*[!0-9]*) id=$$b ;; *) id=$$b.$$k ;; esac; printf '%s %s %s %s\n' "$$(cat "$$gitdir/hooks-test/$$id.s" 2>/dev/null || echo 9999)" "$$b" "$$t" "$$sha"; done < "$$work/todo" | sort -s -k1,1 -rn | cut -d' ' -f2- > "$$work/todo.sorted" && mv "$$work/todo.sorted" "$$work/todo"; \
	  mkdir -p "$$gitdir/hooks-test"; \
	  ns=$$(wc -l < "$$work/todo"); [ "$$ns" -gt $(HOOKS_JOBS) ] && ns=$(HOOKS_JOBS); pm=$$(( $(CPU_COUNT) / (ns > 0 ? ns : 1) )); \
	  [ "$$pm" -gt 8 ] && pm=8; [ "$$pm" -lt 1 ] && pm=1; export PARTS_MAX=$$pm; \
	  : "KILLED RUNNERS' LEFTOVERS SWEPT ONCE A RUN, BEFORE THE FAN-OUT (feature 451 T372): each job globbed the whole temp directory for them, 16.5 ms a suite under a /tmp of 5,443 entries, 4,051 suite runs on 2026-11-26; the jobs are told (--swept) and list nothing"; \
	  : "A FAILED SUITE'S WHOLE LOG OUTLIVES THE RUN (feature 451 T414): this work directory goes on exit, and with it the only copy of the red state-sync run's log of 2026-11-26, so hookrun.sh keeps each red job's log under the common git directory (karo-hooks-failed/), its name in the FAIL line below and in the suite's event line; the sweep bounds them to HOOKS_FAILED_KEEP, once, before any job keeps one"; \
	  : "A SIGNAL ENDS THE RUN WITH ITS SUMMARY, NOT WITHOUT IT (501 T77): lane-648's attempt 1 (2026-12-22 05:23:29Z) lost this recipe's shell to another session's pkill -f, whose pattern matched this text, and make said only Terminated with five suites red. The shell takes the signal once the fan-out ends, prints every red suite below, names those left with no verdict, and is red"; \
	  picking="suite-pick:$$since:$$(date +%s.%N):0"; \
	  trap 'signaled=1' TERM HUP INT; \
	  "$$root/tests/hooks/hookrun.sh" --sweep "$$gitdir"; xargs -P $(HOOKS_JOBS) -L1 -a "$$work/todo" "$$root/tests/hooks/hookrun.sh" --swept "$$work" "$$gitdir" || true; \
	  if [ -s "$$work/close" ]; then while read -r b sha js; do "$$root/tests/hooks/hookrun.sh" --close "$$work" "$$gitdir" "$$b" "$$sha" $$js; done < "$$work/close"; fi; \
	  stage=suite-checks; since=$$(date +%s.%N); \
	  : "EACH SUITE'S PHASE LINE, ONE CALL FOR ALL (feature 451 T153; the GM 2026-11-22: \"make the hook suites measure their time so they won't be missing\"): hookrun.sh leaves each job's span, and the one Phase writer writes them all in one process (one a suite cost 6.9 s for 57, 2026-11-20); they feed the task time breakdown (make task-time, 451 T243); --cases hands over each suite's slowest cases (S3366), and a gate built before it knew the word writes nothing and is asked without"; \
	  spans=$$(for f in "$$work"/*.span; do [ -f "$$f" ] || continue; read -r a b c < "$$f"; id=$${f##*/}; id=$${id%.span}; kl=$$(cat "$$work/$$id.kept" 2>/dev/null); printf 'suite:%s:%s:%s:%s%s ' "$$a" "$$b" "$$c" "$$id" "$${kl:+:$$kl}"; done); \
	  [ -z "$$spans" ] || "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure event-log phase --root "$$root" --src hooks --cases "$$work" $$picking $$spans >/dev/null 2>&1 \
	    || "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure event-log phase --root "$$root" --src hooks $$picking $$spans >/dev/null 2>&1 || true; \
	  for rc in "$$work"/*.rc; do \
	    [ -f "$$rc" ] || continue; \
	    b=$${rc##*/}; b=$${b%.rc}; \
	    if [ "$$(cat "$$rc")" != ok ]; then \
	      kl=$$(cat "$$work/$$b.kept" 2>/dev/null); printf '\n\033[1mHOOK TESTS FAILED: %s%s\033[0m\n' "$$b" "$${kl:+ (whole log kept: $$gitdir/$$kl)}"; sed 's/^/  /' "$$work/$$b.log"; fail="$$fail $$b"; \
	    fi; \
	  done; \
	  if [ -n "$${signaled:-}" ]; then \
	    unrun=$$(while read -r b t sha; do k=$${t%.sh}; k=$${k##*.}; case $$k in ''|*[!0-9]*) id=$$b ;; *) id=$$b.$$k ;; esac; [ -f "$$work/$$id.rc" ] || printf ' %s' "$$id"; done < "$$work/todo"); \
	    [ -z "$$mph" ] || kill "$$mph" 2>/dev/null; \
	    printf '\nhooks-test was ended by a signal: every red suite so far is above; with no verdict:%s\n' "$${unrun:- none}"; \
	    printf '\n\033[1mhooks-test FAILED:%s\033[0m\n\n' "$$fail ended-by-signal"; exit 1; \
	  fi; \
	fi; \
	: "EVERY SUITE HELD AT A KEPT KEY IS MARKED GREEN AT THE LANE'S ATTEMPT (468 T24), as a suite run green marks itself (hookrun.sh), so a fix-up's attempt can stand on it; nothing outside a lane attempt"; \
	[ -z "$${KARO_LANE_ATTEMPT:-}" ] || [ ! -s "$$work/marks" ] || "$$root/tests/hooks/hookrun.sh" --mark "$$gitdir" < "$$work/marks"; \
	if [ -n "$$mph" ]; then wait "$$mph"; \
	  if [ "$$(cat "$$work/missing-program-hook.exit" 2>/dev/null)" = 0 ]; then n=$$((n+1)); printf '%s' "$$uk" > "$$gitdir/hooks-test/missing-program-hook"; \
	  else kl=$$("$$root/tests/hooks/hookrun.sh" --keep "$$gitdir" missing-program-hook "$$work/missing-program-hook.log" 2>/dev/null); printf '\n\033[1mHOOK TESTS FAILED: missing-program-hook (user-level, %s)%s\033[0m\n' "$$uh" "$${kl:+ (whole log kept: $$gitdir/$$kl)}"; sed 's/^/  /' "$$work/missing-program-hook.log"; fail="$$fail missing-program-hook"; fi; \
	fi; \
	if ! "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check tool-signals; then fail="$$fail check-tool-signals"; fi; \
	if ! "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check rust-tooling --root "$$root"; then fail="$$fail rust-tooling"; fi; \
	: "NO SHELL FILE PIPES INTO AN EARLY-EXIT GREP (feature 451 T253): under pipefail the writer died of SIGPIPE when grep -q exited on its match, and a present line read absent - every suite and script, here where no unchanged suite skips it"; \
	if ! "$(TOOLS_AT)/scripts/gates/karo-gate.sh" check pipe-race --root "$$root"; then fail="$$fail pipe-race"; fi; \
	: "EVERY GUARD MESSAGE WITHIN ITS BUDGET (feature 451 T170; no review waited on, 534 T03): the suites' renderings against .tooling/logs/guard-messages.tsv"; \
	: "... IN THE FULL RUN ONLY (feature 462 T603; the GM 2026-11-29: \"Landing on main with an unchecked warning is indeed bad. I don't know whether or not we need to get it earlier than that\"): the message check was a review then, asked where the task review was (461 FR-012), so the correctness tier's HOOKS_OWN run skips it and the full run - make done, the develop-to-main promotion - asks it; three of the night's correctness-tier reds were this step alone"; \
	if [ -z "$(HOOKS_OWN)" ]; then \
	  if ! "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages gather "$$work/rendered" "$$HOOKS_MESSAGES" "$$work/held"; then fail="$$fail guard-messages-store"; fi; \
	  if ! "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages check "$$HOOKS_MESSAGES" "$$root/$(LOGS)/guard-messages.tsv"; then fail="$$fail guard-messages"; fi; \
	fi; \
	[ -z "$(HOOKS_OWN)" ] || "$$root/tests/hooks/hookrun.sh" --judged "$$work" "$$gitdir" "$$root" || fail="$$fail suites-owed-again"; \
	"$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure event-log phase --root "$$root" --src hooks "$$stage:$$since:$$(date +%s.%N):0" >/dev/null 2>&1 || true; \
	if [ -n "$$fail" ]; then printf '\n\033[1mhooks-test FAILED:%s\033[0m\n\n' "$$fail"; exit 1; fi; \
	: "THE CORRECTNESS TIER'S STAMP (464 T65 part 2; the session's ruling, the record silent: the algorithmically safe route): a HOOKS_OWN run writes the hooks stamp only where every suite ran green here or is unchanged at its own key, never with a changed suite unrun, and only where the guard-messages check is green too, asked without failing the run (462 T603 keeps that red to the full run); the stamp skips the full run at make done and the batch gate, the area's key naming each file by its path in the tree so the lane's tree reads the stamp the tier's tree wrote"; \
	if [ -n "$(HOOKS_OWN)" ]; then why=""; \
	  [ "$$unpicked" = 0 ] || why="$$unpicked suite(s) whose key moved but whose hook did not change since $(HOOKS_OWN) not run"; \
	  [ "$$across" = 0 ] || why="$$across suite(s) kept across a fix-up, not run on the fixed code"; \
	  if [ -z "$$why" ]; then { "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages gather "$$work/rendered" "$$HOOKS_MESSAGES" "$$work/held" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages check "$$HOOKS_MESSAGES" "$$root/$(LOGS)/guard-messages.tsv"; } > "$$work/messages.log" 2>&1 || why="the guard-messages check is red here - the full make hooks-test names it"; fi; \
	  [ ! -e "$$work/other-build" ] || why="run on develop's kept tools, other code than this tree's"; \
	  [ ! -e "$$work/moved" ] || why="$$moved"; \
	  [ -n "$$why" ] || "$(TOOLS_AT)/scripts/gates/karo-gate.sh" stamp --write hooks "$$ranat" || why="$$moved"; \
	  if [ -z "$$why" ]; then said="hooks area stamped: every suite green here or unchanged at its key, the guard-messages check green"; else said="no hooks stamp written: $$why"; fi; \
	  printf 'hooks-test: %s guard suites green, %s unchanged since they last went green, %s not run (%s); a red guard-messages check fails only the full make hooks-test, at make done and the develop-to-main promotion\n' "$$n" "$$skipped" "$$unpicked" "$$said"; else \
	: "BESIDE A SUITE KEPT ACROSS A FIX-UP THE FULL RUN STAMPS FOR ITS OWN ATTEMPT ALONE (repair r259, batch lane-216; 526 T03): the kept suite did not run on the fixed code, so the landing this run is part of reads the stamp and no later gate does, which runs hooks-test and that suite, its own key left unmarked; with no stamp at all, the landing's own make land refused the push it had just gated (35 suites kept across fix-up 5871c8ef87, 2026-12-05 20:38Z)"; \
	if [ -e "$$work/other-build" ]; then said="no hooks stamp written: run on develop's kept tools, other code than this tree's"; \
	elif [ -n "$$fail" ]; then :; \
	elif [ "$$across" != 0 ] && [ -z "$${KARO_LANE_ATTEMPT:-}" ]; then said="no hooks stamp written: $$across kept across a fix-up and not run on the fixed code, and no lane attempt named to stamp for"; \
	elif [ -e "$$work/moved" ] || ! "$(TOOLS_AT)/scripts/gates/karo-gate.sh" stamp --write hooks "$$ranat" $$([ "$$across" = 0 ] || echo --this-attempt); then said="no hooks stamp written: $$moved"; \
	elif [ "$$across" = 0 ]; then said="hooks area stamped"; \
	else said="hooks area stamped for attempt $$KARO_LANE_ATTEMPT alone, $$across kept across a fix-up and not run on the fixed code"; fi; \
	printf 'hooks-test: %s guard suites green, %s unchanged since they last went green (%s)\n' "$$n" "$$skipped" "$$said"; fi; \
	ran=$$(for s in "$$work"/*.s; do [ -f "$$s" ] && printf '%s %s\n' "$$(cat "$$s")" "$$(basename "$$s" .s)"; done | sort -rn | awk '{printf "%s%s %ss", (NR>1?", ":""), $$2, $$1}'); \
	[ -z "$$ran" ] || printf 'hooks-test: ran %s\n' "$$ran"

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
HOOKS_JOBS ?= $(shell [ "$(CPU_COUNT)" -lt 8 ] && echo "$(CPU_COUNT)" || echo 8)

# asked of the machine once a make, at its first use: each use started nproc again, seven of them in a run of hooks-test (535 T23)
ifeq ($(origin CPU_COUNT),undefined)
CPU_COUNT = $(eval CPU_COUNT := $(shell nproc 2>/dev/null || echo 8))$(CPU_COUNT)
endif

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
suite-lines:   ## [tests] where a guard suite's seconds go: each suite named, every shard of it, run alone with its cases one after another and timed line by line, the dearest cases, programs and lines printed and the whole tables written; asked before a slow suite is changed and again after (535 T04)   SUITE="<guard or shard> ..." [OUT=<a new directory>]
	@[ -n "$(SUITE)" ] || { echo 'usage: make suite-lines SUITE="<guard or shard> ..." [OUT=<a new directory>]' >&2; exit 2; }
	@out="$(OUT)"; [ -n "$$out" ] || out=$$(mktemp -d) || exit 1; exec bash "$(CURDIR)/tests/hooks/suite-lines.sh" "$$out" $(SUITE)

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
expected-suites: ## [tests] what each guard suite should take by what its cases must do, beside its least green time, and which are past their bar; with SUITE= those suites are estimated first, by two agents shown no time: a new suite, or a new kind of case, before the hand-in (535 T21)   [SUITE="<suite> ..." | SUITE=new]
	@exec bash "$(CURDIR)/tests/hooks/expected-suites.sh" $(if $(SUITE),ask $(filter-out new,$(SUITE)),table)

# THE SUITES ON NO ROSTER ALONE (S3498), which compiles and runs nothing: make builder-checks asks it, so that a builder meets the refusal
# make hooks-test would give at promotion.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
hooks-orphans: ## [tests] refuse a guard suite in tests/hooks/ that no name on the roster of make hooks-test runs, running no suite (S3498)
	@root=$$(git rev-parse --show-toplevel); \
	$(HOOKS_THEIRS); \
	$(HOOKS_ROSTER); \
	$(HOOKS_OWNED); \
	"$$root/tests/hooks/hookrun.sh" --orphans "$$root/tests/hooks" $$owned
