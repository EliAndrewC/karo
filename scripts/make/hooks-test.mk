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
HOOKS_ROSTER_PATHS = $$root/scripts/hooks/*-hooks.sh $$root/scripts/gates/review-gate.sh $$theirs $$root/scripts/gates/plan-gate.sh $$root/scripts/gates/static-run.sh $$root/scripts/gates/review-tree.sh $$root/scripts/gates/karo-gate.sh $$root/scripts/sync-with-main.sh $$root/scripts/land-tooling.sh $$root/scripts/state-sync.sh $$root/scripts/container/setup-dev-env.sh $$root/scripts/git-hooks/pre-commit $$root/scripts/git-hooks/commit-msg $$root/scripts/git-hooks/post-checkout $$root/scripts/pages/page-session.sh $$root/scripts/hooks/karo-guard.sh $$root/tests/hooks/parts.sh $$(for s in layout-world project-tools verify-wait-layout makefile-layout check-tool-signals one-build guard-log karo-hook project-suites placed-cargo own-script tool-counts; do [ -f $$root/tests/hooks/test-$$s.sh ] && echo $$root/tests/hooks/$$s.sh; done) $$(find $$root/tests/hooks -maxdepth 1 -lname guard-shim.sh | sort)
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
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
hooks-test:    ## [tests] run every tests/hooks/test-*-hooks.sh, and prove each guard still has a companion; HOOKS_OWN=<rev> runs only the suites whose hook's own sources changed since its merge base with HEAD (karo-guard deps --own, 461 T182), and each suite HOOKS_NAMED names besides (499 T04), writing the hooks stamp only where every suite is green or unchanged at its key and the messages check green (464 T65); SUITE=<guard> runs that one guard's suite, every shard side by side, stamped at its key, and nothing else (477 T182); SUITE=<guard>.<k> runs its shard <k> alone (S3300)   [HOOKS_ALL=1] [HOOKS_OWN=<rev> [HOOKS_NAMED=<guard>,...]] [SUITE=<guard>]
	@$(if $(HOOKS_TEST_UNREAD),$(HOOKS_TEST_REFUSED),:)
	@root=$$(git rev-parse --show-toplevel); gitdir=$$(git rev-parse --path-format=absolute --git-common-dir); fail=""; n=0; skipped=0; unpicked=0; across=0; \
	: "A PROJECT WITH NO TOOLS OF ITS OWN (S2839; 532 FR-024): it holds suites and neither their runner nor their helpers, so they run in a world laid out for them, the tools' beside its own"; \
	[ -f "$$root/tests/hooks/hookrun.sh" ] || KARO_HOOKS_LOGS="$(LOGS)" exec "$(TOOLS_AT)/scripts/gates/project-suites.sh" "$$root" "$(SUITE)"; \
	: "SUITE=<guard> RUNS THAT ONE GUARD'S SUITE (477 T182): hooks-test took no SUITE=, so 484 T28's builder, briefed to run one suite with it, got '0 guard suites green, 74 unchanged' and nothing run; it runs as make guard-messages SUITE= runs it (hookrun.sh --suite: every shard, even at a stamped key, stamped green), its wordings left to that target"; \
	if [ -n "$(SUITE)" ]; then export KARO_SUITE_BUILD="$${KARO_SUITE_BUILD:-kept}"; st=$$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages store "$$root") && [ -n "$$st" ] || { echo "hooks-test: no store of rendered messages (karo-guard messages store $$root said nothing)" >&2; exit 1; }; \
	  exec "$$root/tests/hooks/hookrun.sh" --suite "$$gitdir" "$$st" "$(SUITE)" hooks-test; fi; \
	work=$$(mktemp -d); trap 'rm -rf "$$work"' EXIT; \
	: "WHAT RUNS BEFORE THE SUITES AND AFTER THEM IS LOGGED TOO (S3354), as suite-pick and suite-checks: 10 to 30 s each in promotions of 2026-12-31 that no step told"; \
	$(CPU_SPENT); cpu_spent; used=$$CPU_US; stage=suite-pick; since=$$(date +%s.%N); picking=; \
	: "A FULL RUN BY ITSELF TAKES THE TOOLS OF ITS TREE'S OWN CODE, AS make done DOES (534 T37, gate-tools.sh): left to each ask below, the newest kept build answered, and a batch develop had moved past got no hooks stamp. One inside make done has them already; a tier run (HOOKS_OWN) waits on no tool build"; \
	if [ -z "$(HOOKS_OWN)" ] && [ -z "$${KARO_GATE_FRESH_ALL:-}" ] && [ -f "$(TOOLS_AT)/scripts/gates/gate-tools.sh" ]; then \
	  "$(TOOLS_AT)/scripts/gates/gate-tools.sh" "$$root" "$$work/tools.env" kept || exit 1; [ ! -f "$$work/tools.env" ] || . "$$work/tools.env"; fi; \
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
	: "WHAT THE RUN DECIDES IS IN tests/hooks/hooks-pick.sh (535 T35), whose functions test-parts.3.sh asks with no make: which suites a tier run picks (tier_pick), what becomes of each name (suite_way), for whom the hooks stamp is written (stamp_for)"; \
	tools="$(TOOLS_AT)"; all="$(HOOKS_ALL)"; own="$(HOOKS_OWN)"; named="$(HOOKS_NAMED)"; . "$$root/tests/hooks/hooks-pick.sh"; \
	tier_pick "$${gfresh%/*}" || exit 1; \
	: "A REACH KEEP RUNS ONLY THE SUITES ITS FIX-UP'S PATHS SELECT (468 T203; the GM 2026-12-05: \"I feel like the rerun gate should be partial\"): the lane tells a fix-up's attempt hooks:reach, and the suites deps --own names over its commit's files - the hooks-changed reading - run, the rest stand on the red attempt's mark; a commit or a selection that does not read is '!', and every suite runs"; \
	reached=; case "$${KARO_KEPT_ACROSS:-}" in *"hooks:reach"*) git diff-tree -r --root --no-commit-id --name-only --no-renames "$${KARO_KEPT_ACROSS%% *}" > "$$work/reached" 2>/dev/null && reached=" $$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" deps --own "$$work/reached" $$roster | tr '\n' ' ') " || reached='!' ;; esac; \
	: "EACH SHARD OF A SPLIT SUITE HAS A TRACE OF ITS OWN (534 T31), named <guard>.<k> as its job is; hookrun.sh runs again the shards HOOKS_TRACED does not name"; \
	parts=$$(for f in "$$root"/tests/hooks/test-*.[0-9]*.sh; do [ -f "$$f" ] || continue; f=$${f##*/test-}; f=$${f%.sh}; echo "$${f%.*}.sh.$${f##*.}"; done); \
	traced=$$(if [ -z "$(HOOKS_ALL)" ]; then "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" trace fresh "$$gitdir" "$$root" $$roster $$parts 2>/dev/null; fi); \
	printf '%s\n' "$$traced" > "$$work/traced"; export HOOKS_TRACED="$$work/traced"; \
	mkdir -p "$$work/rendered"; export HOOKS_TIER="$(if $(HOOKS_OWN),1)"; \
	export HOOKS_SHIM="$$("$(TOOLS_AT)/scripts/hooks/karo-guard.sh" trace shim "$$gitdir" 2>/dev/null)" HOOKS_ROOT="$$root"; \
	: "THE LAUNCHERS' BINARIES BUILT AND CHECKED ONCE A RUN (feature 449 T205): each call of karo-gate.sh or karo-guard.sh walked its Rust sources to see whether to build, about 1,400 and 2,000 paths, and under the read recorder each path was a line of the suite's log - sync-with-main's run wrote 1,260,877 lines; with the fresh binaries named here a call skips the walk and hookrun.sh records the sources once a suite (an empty gate name, where its build failed, leaves every call to walk as before; the guard's is never empty here, the run having stopped above, 451 T449)"; \
	: "ITS karo-gate ANSWERS EVERY VERB OF THE RUN (499 T38): KARO_GATE_FRESH_ALL tells the launcher the fresh karo-gate is the run's, so an area's verb runs it, never a program of its own"; \
	: "ONE NAMED BY NO RUN OF THE SUITES IS ASKED ANEW (r833), as tests/hooks/fresh-gate.sh does: the lane's runner hands each command and builder the build it was itself started with, and the suites ran on that, with no sync-plan, while develop's had it"; \
	[ -n "$${KARO_GATE_FRESH_ALL:-}" ] || unset KARO_GATE_FRESH; \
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
	mkdir -p "$$gitdir/hooks-test"; \
	for h in $(HOOKS_ROSTER_PATHS); do \
	  : "A ROSTER PATH THE TREE LACKS IS NO GUARD (475 T03, repair r141): test-parts.3's fixture stubs no setup-dev-env or page-session, and each named roster addition turned it red as a guard without a test"; \
	  : "... BUT A NAME WITH A SUITE RUNS IT, FILE OR NONE (496 T31): passed over here, verify-wait-layout last ran on 2026-12-02 and makefile-layout never"; \
	  [ -e "$$h" ] || [ -f "$$root/tests/hooks/test-$${h##*/}" ] || continue; \
	  b=$${h##*/}; case $$b in test-*) continue ;; esac; case " $$seen " in *" $$b "*) continue ;; esac; seen="$$seen $$b"; \
	  t=test-$${b%.py}; case $$t in *.sh) ;; *) t=$$t.sh ;; esac; \
	  row "$$t" "$$pairs"; jobs=$$row; \
	  if [ "$$jobs" = "!" ]; then fail="$$fail $$b"; continue; fi; \
	  if [ -z "$$jobs" ] && rust_cases "$$b"; then continue; fi; \
	  if [ -z "$$jobs" ]; then \
	    printf '\n\033[1mGUARD WITHOUT A TEST: %s has no tests/hooks/%s, nor its shards tests/hooks/%s.<k>.sh\033[0m\n' "$$b" "$$t" "$${t%.sh}"; \
	    printf 'A guard ships with its companion. Without one, nothing can tell whether it still\n'; \
	    printf 'fires - or whether it fires on correct work, which is the more expensive failure.\n\n'; \
	    fail="$$fail $$b"; continue; \
	  fi; \
	  suite_way "$$b" "$$t" "$$jobs"; sha=$$at; \
	  case $$way in \
	    held) skipped=$$((skipped+1)); printf '%s %s\n' "$$b" "$$at" >> "$$work/marks"; printf '%s %s\n' "$$b" "$$at" >> "$$work/held"; continue ;; \
	    across) across=$$((across+1)); set -- $$ak; printf 'hooks-test: %s kept across fix-up %s - green at attempt %s (key %s), not run again; no stamp kept for the fixed code, so the next landing gate runs it\n' "$$b" "$$2" "$$3" "$$1"; printf '%s %s\n' "$$b" "$$1" >> "$$work/held"; continue ;; \
	    left) unpicked=$$((unpicked+1)); printf '%s\n' "$$b" >> "$$work/held"; continue ;; \
	  esac; \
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
	  cpu_said "$$used"; picking="suite-pick:$$since:$$(date +%s.%N):0::$$CPU_SAID"; \
	  trap 'signaled=1' TERM HUP INT; \
	  "$$root/tests/hooks/hookrun.sh" --sweep "$$gitdir"; xargs -P $(HOOKS_JOBS) -L1 -a "$$work/todo" "$$root/tests/hooks/hookrun.sh" --swept "$$work" "$$gitdir" || true; \
	  if [ -s "$$work/close" ]; then while read -r b sha js; do "$$root/tests/hooks/hookrun.sh" --close "$$work" "$$gitdir" "$$b" "$$sha" $$js; done < "$$work/close"; fi; \
	  cpu_spent; used=$$CPU_US; stage=suite-checks; since=$$(date +%s.%N); \
	  : "EACH SUITE'S PHASE LINE, ONE CALL FOR ALL (feature 451 T153; the GM 2026-11-22: \"make the hook suites measure their time so they won't be missing\"): hookrun.sh leaves each job's span, and the one Phase writer writes them all in one process (one a suite cost 6.9 s for 57, 2026-11-20); they feed the task time breakdown (make task-time, 451 T243); --cases hands over each suite's slowest cases (S3366), and a gate built before it knew the word writes nothing and is asked without"; \
	  spans=$$(for f in "$$work"/*.span; do [ -f "$$f" ] || continue; read -r a b c p < "$$f"; id=$${f##*/}; id=$${id%.span}; kl=$$(cat "$$work/$$id.kept" 2>/dev/null); printf 'suite:%s:%s:%s:%s:%s ' "$$a" "$$b" "$$c" "$$id" "$${kl:-$$p}"; done); \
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
	cpu_said "$$used"; "$(TOOLS_AT)/scripts/gates/karo-gate.sh" measure event-log phase --root "$$root" --src hooks "$$stage:$$since:$$(date +%s.%N):0::$$CPU_SAID" >/dev/null 2>&1 || true; \
	if [ -n "$$fail" ]; then printf '\n\033[1mhooks-test FAILED:%s\033[0m\n\n' "$$fail"; exit 1; fi; \
	messages_green() { { "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages gather "$$work/rendered" "$$HOOKS_MESSAGES" "$$work/held" && "$(TOOLS_AT)/scripts/hooks/karo-guard.sh" messages check "$$HOOKS_MESSAGES" "$$root/$(LOGS)/guard-messages.tsv"; } > "$$work/messages.log" 2>&1; }; \
	stamp_for; \
	[ "$$stamp" = none ] || "$(TOOLS_AT)/scripts/gates/karo-gate.sh" stamp --write hooks "$$ranat" $$([ "$$stamp" = all ] || echo --this-attempt) || { stamp=none; why="$$moved"; }; \
	stamp_said; \
	if [ -n "$(HOOKS_OWN)" ]; then printf 'hooks-test: %s guard suites green, %s unchanged since they last went green, %s not run (%s); a red guard-messages check fails only the full make hooks-test, at make done and the develop-to-main promotion\n' "$$n" "$$skipped" "$$unpicked" "$$said"; \
	else printf 'hooks-test: %s guard suites green, %s unchanged since they last went green (%s)\n' "$$n" "$$skipped" "$$said"; fi; \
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
expected-suites: ## [tests] what each guard suite should take by what its cases must do, beside its least green time, and which are past their bar; with READ= those suites alone, the form for a builder; with SUITE= those suites are estimated first, by two agents shown no time: a new suite, or a new kind of case, before the hand-in (535 T21)   [READ="<suite> ..." | SUITE="<suite> ..." | SUITE=new]
	@exec bash "$(CURDIR)/tests/hooks/expected-suites.sh" $(if $(READ),table $(READ),$(if $(SUITE),ask $(filter-out new,$(SUITE)),table))

# THE SUITES ON NO ROSTER ALONE (S3498), which compiles and runs nothing: make builder-checks asks it, so that a builder meets the refusal
# make hooks-test would give at promotion.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
hooks-orphans: ## [tests] refuse a guard suite in tests/hooks/ that no name on the roster of make hooks-test runs, running no suite (S3498)
	@root=$$(git rev-parse --show-toplevel); \
	$(HOOKS_THEIRS); \
	$(HOOKS_ROSTER); \
	$(HOOKS_OWNED); \
	"$$root/tests/hooks/hookrun.sh" --orphans "$$root/tests/hooks" $$owned
