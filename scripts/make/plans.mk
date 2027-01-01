# The plan sections and their review, the round arbiter, the procedures.

# PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewer_records
plan-verdict:   ## [project] {internal} record a plan review - the reviewing SUBAGENT runs this; ARBITER=<trigger> applies the round arbiter's accept past the plan-round cap   F=243 FILE=<json> AS=spec-fidelity | F=<n> ARBITER=<trigger>
##  F=<feature>        the feature number or slug whose plan.md was reviewed
##  FILE=<json>        the reviewer's JSON: plan_sha256, decisions, verdict (feature 243 plan P3)
##  AS=spec-fidelity   who is recording - only the subagent may pass this, and nothing else distinguishes the shells
##  TASK=<id>          with AS=plan-review: the verdict on that task's section alone; READ=2 the second read of it, on Opus (S2609)
##  RULE=1          with TASK=, AS=rule-check: the verdict on that task's process rule; RULE=2 the second read of it, on Opus (S2592)
##  HANDFIX=<commit>   the verdict on the process rule of a fix made by hand (529 T03)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan $(if $(ARBITER),arbiter-accept "$(F)" "$(ARBITER)",$(if $(HANDFIX),hand-fix record "$(HANDFIX)",$(if $(BLOCKS),record-blocks "$(F)",$(if $(TASK),$(if $(RULE),$(if $(filter 2,$(RULE)),record-second,record-rule),$(if $(filter 2,$(READ)),record-task-second,record-task)) "$(F)" "$(TASK)",record "$(F)"))) "$(abspath $(FILE))" --as "$(or $(AS),main)")

# PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept
hand-fix:       ## [project] keep the answers of a fix made by hand to docs/process/hand-edit-checklist.md, each checked, in the git common directory: COMMIT=<commit> ANSWERS=<file>; its process rule judged once it has landed: COMMIT=<commit> DO=bundle prints the dispatch, DO=bundle-sum the one on its speed-up's sum (529 T03); DO=keep-landed keeps a landed small change the pass over develop let by (S3211)
	@if [ -z "$(COMMIT)" ] || [ -z "$(ANSWERS)$(DO)" ]; then printf 'make hand-fix: COMMIT=<commit> and ANSWERS=<file>, or COMMIT=<commit> DO=bundle\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan hand-fix $(if $(DO),"$(DO)" "$(COMMIT)",keep "$(COMMIT)" "$(abspath $(ANSWERS))")

.PHONY: speed-aims
speed-aims:     ## [performance] whether the sums of the speed-ups hold (S2303): COUNT=1 prints UNJUDGED, the percent of finished speed-ups whose sum nobody but its author judged, UNSOUND, how many passed ones a second reader refused, STOPPED, the percent refused for the line more than once, and JUDGED; DO=second prints what that reader is asked; SOUND="<ids>" UNSOUND="<ids>" keeps the answer
	@if [ -z "$(COUNT)$(DO)$(SOUND)$(UNSOUND)" ]; then printf 'make speed-aims: COUNT=1, DO=second, or SOUND="<ids>" UNSOUND="<ids>"\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan speed-aims $(if $(COUNT),count,$(if $(DO),"$(DO)",keep "$(SOUND)" "$(UNSOUND)"))

# PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase
.PHONY: feature-shape
feature-shape:  ## [project] the shape of a feature (its spec's **Shape**: line) and the phase it is in; GATE=1 ends the phase: its questions written into the feature's shape.md, refused while one is not answered, or while the last trial of an overhaul was slow or a cause of one is open, then the next phase (S1091, 538 T14)   F=<feature> [GATE=1]
	@if [ -z "$(F)" ]; then printf 'make feature-shape: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan shape "$(F)" $(if $(GATE),end,)

plan-delta:     ## [project] the review a plan owes since amendment 11: only its blocks changed since their CLEAR verdict, on a lean bundle (feature 375 FR-043); a found-and-left deferral without its form refused, escape DEFER_FORM_OK="<reason>" (451 T17); the push's spec lint over the feature's every changed file beside it (451 T527)   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make plan-delta: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan delta "$(F)"

plan-section:   ## [project] print exactly a task's plan sections (its every own heading, a bundle heading naming it) from plan.md, or plan-done.md for an archived task; CITED=1 adds the sections they name by task id, one level - what a builder reads in place of grep or sed over the plan (451 T501); in a builder's tree T= and F= left out are the task it is held for   T=<task[,task]> or T=D<n> for a plan decision's section (461 T181), or STEP=<n> (a plan's "### Step <n>" unit) or HEADING="<a heading's opening text>" for that heading's section (474 T22) [F=<feature>, default SPECIFY_FEATURE] [CITED=1] [LISTS=1, the task's question lists alone, with what settles each question; a long print comes in parts, LISTS=2 the second]
	@if [ -z "$(or $(F),$(SPECIFY_FEATURE))" ] || [ -z "$(or $(T),$(STEP),$(HEADING))" ]; then printf 'make plan-section: T=<task[,task]> (or STEP=<n>, HEADING="<a heading'"'"'s opening text>") and F=<feature> (or SPECIFY_FEATURE) are required\n' >&2; exit 2; fi
	@: "READ UNBUILT (470 T83): a section is read, never judged, so it runs develop's shared tools build (KARO_GATE_TOOLS) where the tools are on, else the tree's own binary stale or not (KARO_GATE_STALE_OK), building only where the tree has none - its build waited ~3 min on a build slot pre-warm and make done held (474 T21's and 472 T19's builders, 2026-12-03)"
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan section "$(or $(F),$(SPECIFY_FEATURE))" "$(or $(T),$(if $(STEP),Step $(STEP),$(HEADING)))" $(if $(CITED),--cited,) $(if $(LISTS),"--lists$(if $(filter-out 1,$(LISTS)),=$(LISTS))",)

plan-archive:   ## [project] move a plan's finished sections (every task ticked, no review asked: the tick is the gate, 464 T141) into plan-done.md, which no review reads (feature 375 FR-044) - the tick does it; this runs it by hand   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make plan-archive: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan archive "$(F)"

archive-split:  ## [project] cut a feature's finished records into parts under specs/open/features/<feature>/archive/, with index.json and the reader's note INDEX.md: plan-done.md and tasks-done.md in parts of at most 20,000 bytes, whole task by whole task (a longer task cut at line breaks); rerunnable, a flat tail written since folded in; the tick folds plan-done.md and tasks-done.md on its own once archive/ stands or either is past 20,000 bytes   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make archive-split: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan split "$(F)"

request-split:  ## [project] cut a feature's request.md past the md-size bar into request/<nn>-<heading>.md parts, whole dated sections each, the GM's words never cut, request.md left the index the session appends after (477 T294); rerunnable, what was appended since moved into the next parts, staged   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make request-split: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan request-split "$(F)"

plan-split:     ## [project] roll a feature's plan.md past the md-size bar over: its oldest open task sections moved whole into specs/open/features/<feature>/plan/<nn>-<heading>.md parts, listed in plan.md where they stood, every plan reader (plan-section, plan-delta, decide, the tick, the push) reading them there (477 T238); rerunnable, staged   F=<feature>
	@if [ -z "$(F)" ]; then printf 'make plan-split: F=<feature> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan plan-split "$(F)"

arbiter-bundle: ## [project] what the round arbiter reads to rule on a tripwire or a round cap: the rounds marked new/repeated/reversing, the edits, the cascade, the oscillation (feature 375)   TRIGGER=<id the guard named> [OUT=<dir>]
	@if [ -z "$(TRIGGER)" ] && [ -z "$(BATCH)" ]; then printf 'make arbiter-bundle: TRIGGER=<the trigger the refusal named>, or BATCH=1 for every owed round trigger of this feature at once (TRIGGERS=<one of them> for another feature)\n' >&2; exit 2; fi
	$(if $(MISSING_OK),$(LOGESCAPE) MISSING_OK "$$MISSING_OK",@:)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter bundle $(if $(BATCH),--batch $(if $(TRIGGERS),--triggers "$(TRIGGERS)",),"$(TRIGGER)") --root "$$(git rev-parse --show-toplevel)" $(if $(OUT),--out "$(OUT)",) $(if $(MISSING_OK),--missing-ok "$$MISSING_OK",)

arbiter-ruled:  ## [project] {internal} record the round arbiter's ruling - the round-arbiter SUBAGENT runs this   TRIGGER=<id> FILE=<json> AS=round-arbiter  (or BATCH=1 FILE=<json> for a batch)
	@if [ -z "$(FILE)" ] || { [ -z "$(TRIGGER)" ] && [ -z "$(BATCH)" ]; }; then printf 'make arbiter-ruled: FILE= and TRIGGER= (or BATCH=1) are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter $(if $(BATCH),ruled-batch,ruled "$(TRIGGER)") "$(abspath $(FILE))" --as "$(or $(AS),main)"

arbiter-nit:  ## [project] answer an accepted unit again after the wording fix its ruling asked for   TRIGGER=<id> OLD="<words>" NEW="<words>"
	@if [ -z "$(TRIGGER)" ] || [ -z "$$OLD" ] || [ -z "$$NEW" ]; then printf 'make arbiter-nit: TRIGGER=, OLD= and NEW= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter nit "$(TRIGGER)" "$$OLD" "$$NEW"

arbiter-fix-done:  ## [project] the round arbiter's tooling fix is MADE: what was built and its test (feature 379); LAND= lands its files first, TICK= ticks the task after; a fix in rust/ committed with its task takes LANDING= instead, pending until that task's hand-in ticks it (451 T182, 486 T16), the task's feature named by F= or LANDING=<feature>:<Txx> (never the ruling's, unless the task is its), a task already ticked settling the fix at once, its done row naming the tick (477 T250) - a builder, who commits nothing by hand, hands it in with make builder-done ARBITER_FIX= (461 T144)   ID="<trigger> [<trigger> ...]" NOTE="<what was built>" TEST=<its test> [LAND="<the fix's files>"] [F=<feature> TICK=<Txx>] | [LANDING=<Txx>|<feature>:<Txx> FILES="<the fix's files>" F=<the task's feature>]
	@if [ -z "$(ID)" ] || [ -z "$$NOTE" ] || [ -z "$(TEST)" ]; then printf 'make arbiter-fix-done: ID=, NOTE= and TEST= are required\n' >&2; exit 2; fi
	@if [ -n "$(TICK)" ] && [ -z "$(F)" ]; then printf 'make arbiter-fix-done: TICK= ticks a task of F=<feature> - name the feature\n' >&2; exit 2; fi
	@if [ -n "$(LANDING)" ] && [ -n "$$LAND$(TICK)" ]; then printf 'make arbiter-fix-done: LANDING= leaves the fix pending until the hand-in of $(LANDING) ticks it - drop LAND= and TICK=\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(if $(LAND),set -f && "$(TOOLS_AT)/scripts/land-tooling.sh" $$LAND $(TEST) && set +f && git fetch -q origin &&,) $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter fix done "$(ID)" "$$NOTE" "$(TEST)"$(if $(LANDING), --landing "$(LANDING)" --files "$$FILES"$(if $(F), --feature "$(F)",),)$(if $(TICK), && $(MAKE) --no-print-directory tick F="$(F)" T="$(TICK)",)

# PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first
arbiter-ask: export ARBITER_WHY = $(WHY)
arbiter-ask: export ARBITER_REVIEW = $(REVIEW)
arbiter-ask:  ## [project] put a PROCESS question (a cap, a waiver, a stuck choice of route) to the round arbiter before the GM (feature 379)   SUBJECT=<short id> WHY="<the question>" [FILES="<the measurements it cites>"] [REVIEW=spec|plan|claims:<key>;<key>: an accept then stands as that review's verdict, 409; claims' since 2026-10-24] [F=<feature>: the feature it is filed and ruled under, its open fix holding that feature's ticks, where SUBJECT names none (477 T379)]
	@if [ -z "$$SUBJECT" ] || [ -z "$$ARBITER_WHY" ]; then printf 'make arbiter-ask: SUBJECT= and WHY= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter bundle --check-ask "$$ARBITER_WHY" --evidence "$$FILES" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter ask "$$SUBJECT" "$$ARBITER_WHY" "$$ARBITER_REVIEW"$(if $(F), --feature "$(F)",) && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter bundle "ask:$$SUBJECT" --root "$$(pwd)" --evidence "$$FILES"

arbiter-fix-declined:  ## [project] the round arbiter's tooling fix OVERHAULS a process: declined, never filed - a question for the GM owed escalation-check (features 379, 432)   ID=<trigger> REASON="<why>"
	@if [ -z "$(ID)" ] || [ -z "$$REASON" ]; then printf 'make arbiter-fix-declined: ID= and REASON= are required\n' >&2; exit 2; fi
	@cd "$$(git rev-parse --show-toplevel)" && $(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" arbiter fix declined "$(ID)" "$$REASON"

decide:         ## [project] the spec-fidelity dispatch that rules on one task's plan section before its checks (feature 375); a found-and-left deferral without its reason, filed task and order, or naming no open task, refused, escape DEFER_FORM_OK="<reason>" (451 T17); T=a,b,c decides a bundle's one section in one dispatch (451 T141); the push's spec lint over the feature's every changed file beside it (451 T527); in a builder's tree T= and F= left out are the task it is held for   F=375 T=T13 (or T=T13,T14,T15)
	@if [ -z "$(F)" ] || [ -z "$(T)" ]; then printf 'make decide: F=<feature> and T=<task id> are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" plan decide "$(F)" "$(T)"

