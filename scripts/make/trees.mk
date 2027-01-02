# The builder trees: taken, released, moved.

# PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
# PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
# PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
# THE BUILDER POOL (feature 451 T285, the GM 2026-11-26: "whatever tooling we use to create worktrees automatically enforces and
# performs the correct behavior"): a builder's worktree is one of the repository's standing pool (.worktrees/b1..b6), so its build cache is warm (a cold
# tree's first closing checks: 14-30 minutes against about one, 2026-11-26). `rust/gate/crates/task_tree/src/builder_tree.rs`; a hand
# `git worktree add` under the main checkout's .worktrees/ (or the old shape's clones directory), and the removal of a pool tree or its cache, are refused by `builder_pool_hooks`.
.PHONY: builder-tree builder-trees builder-tree-release builder-tree-adopt builder-tree-drop
builder-tree: export DISCARD := $(DISCARD)
builder-tree:   ## [project] a builder's worktree from the repository's standing pool: a free tree brought to the coordinator's tree's HEAD and held by the task, its path printed; none free, ONE more made up to the cap (the recorded builder count, make builders-set, default 4, plus the tiers' knob tree-spare, default 3, 499 T89), said to be cold, its guard built; make land releases it (feature 451 T285); a task whose own make builder-done commit is not yet carried has it applied onto the tree uncommitted, its next done superseding the ref (461 T09), and is refused, the make carry to run printed, only where that apply does not end verified (451 T398); every handout starts the repository's memory sampler where none runs, KARO_SAMPLER=0 for none (451 T274)   T=<task(s)> [F=<feature>] [DISCARD="<why a free tree's uncommitted work may go>"]
	@if [ -z "$(T)" ]; then printf 'make builder-tree: T=<task> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-tree take "$(T)" "$(or $(F),$(SPECIFY_FEATURE))"
builder-trees:  ## [project] the builder pool: each tree, the task holding it, since when, its build cache's size (feature 451 T285), LANDED beside a held tree whose work develop holds, with its release - scripts/sync-with-main.sh done releases such a tree after its push (461 T174) - and the lane's tree, held by lane, apart from the cap (461 T13); then each commit make builder-done kept that develop does not hold yet, waiting on the lane (451 T394; 461 T22, plan D8)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-tree list
builder-tree-release: export RELEASE_OK := $(RELEASE_OK)
builder-tree-release:  ## [project] free the pool tree a task holds, the tree and its build cache left in place - what make land does for a landed task (feature 451 T285); refused while its builder reads as at work there - a process standing in it, or a running agent's brief of the session naming it - and a tree so freed with its work still in it is held again by its own tasks past the memory and count gates (477 T554)   T=<task(s)> [F=<feature>] [RELEASE_OK="<why its builder is gone though it reads as at work>"]
	@if [ -z "$(T)" ]; then printf 'make builder-tree-release: T=<task> is required\n' >&2; exit 2; fi
	$(if $(RELEASE_OK),$(LOGESCAPE) RELEASE_OK "$$RELEASE_OK",@:)
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-tree release "$(T)" "$(F)"
builder-tree-adopt:  ## [project] a builder's worktree made before the pool joins it under its own name, its build cache as warm as it was (a rename chills it: 0.1 s to 66 s, 2026-11-26; feature 451 T285); the lane's tree (KARO_LANE_TREE, else the worktree .worktrees/land under the checkout, 463) joins as the lane's, held by the reserved holder lane - no handout takes it, the cap does not count it, a T= or a second lane refused - and the runner's karo-gate builder-tree lane brings it to origin/main at each batch's start, making it again at its path, its cache kept, when it is gone from disk (461 T13, T50)   TREE=<path> [T=<task holding it>] [F=<feature>]
	@if [ -z "$(TREE)" ]; then printf 'make builder-tree-adopt: TREE=<path> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-tree adopt "$(TREE)" "$(T)" "$(or $(F),$(SPECIFY_FEATURE))"
paperwork-tree:  ## [project] a paperwork dispatch's own tree (477 T656; the GM 2026-12-16: "shouldn't the orchestrator's work be able to always move forward immediately if what we're doing is just, like, filing stuff"): .worktrees/paperwork-<dispatch> made off staging's tip for ONE spec-cycle or spec-amend dispatch - no pool entry, no build cache (its gate runs the kept shared build, the coordinator's tree's only where none is kept), marked in its own git directory - its path printed for the dispatch's brief as its TREE; the dispatch commits there and files by make file-staged from there, so the coordinator's tree is never shared; refused outside the develop branch layout, with no staging, for a name not one path segment, or where it stands already   FOR=<dispatch>
	@if [ -z "$(FOR)" ]; then printf 'make paperwork-tree: FOR=<dispatch> is required, e.g. FOR=spec-cycle-481\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" paperwork-tree make "$(FOR)"
paperwork-tree-drop: export REASON := $(REASON)
paperwork-tree-drop:  ## [project] a paperwork dispatch's tree removed once the dispatch has reported (477 T656): refused while it holds work staging lacks - an uncommitted path, a commit staging lacks by content, a held filing's kept ref - naming make file-staged there; REASON="<two words or more>" drops it anyway   FOR=<dispatch> [REASON="<why>"]
	@if [ -z "$(FOR)" ]; then printf 'make paperwork-tree-drop: FOR=<dispatch> is required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" paperwork-tree drop "$(FOR)" $$REASON
paperwork-trees:  ## [project] the paperwork dispatches' trees standing (477 T656): each dispatch, its tree and since when
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" paperwork-tree list
builder-tree-drop: export REASON := $(REASON)
builder-tree-drop:  ## [project] the ONE way a pool tree and its build cache are removed but for the pool's own drop of a free, clean tree past the builder count (494 T61), the reason on the pool's log (feature 451 T285); the lane's tree too, refused while the lane's runner lives (make lane-stop first) or a batch of its log is open (make lane-start runs it to its landing or its stop) (461 T49)   TREE=<path or bare name, b9> REASON="<two words or more>"
	@if [ -z "$(TREE)" ]; then printf 'make builder-tree-drop: TREE=<path> and REASON="<why>" are required\n' >&2; exit 2; fi
	@$(UNBUILT) "$(TOOLS_AT)/scripts/gates/karo-gate.sh" builder-tree drop "$(TREE)"
# PROCESS: NO_MACHINE_PATH_IN_CODE.no_machine_constant
.PHONY: project-add
project-add:   ## [project] a project added to this running container, with no remake: its folder under the laptop's shared one where there is none, a link to it at its path (AT=, else /<NAME>), and its row in this tree's .settings/project/projects.toml, to be landed with your work; run again for a listed one, as after a remake that did not mount it, it makes the link, and links there the agent files and instructions that the tools gained since; refused where something else stands at the path; which other project is worked is that file's other=, changed by hand (F532.T42)   NAME=<project> [AT=<its path>] [FOLDER=<its folder's name>]
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" project-add "$$NAME" "$(AT)" "$(FOLDER)"
.PHONY: project-sample
project-sample:   ## [project] the sample project, a small Python program that has nothing to do with this one, added to this running container to try the tools on (F532.T36): a repository of tests/sample-project/ in the laptop's shared folder, its bare origin inside its .git, then its link and row as project-add makes them; run again it leaves the repository as it is and makes a lost link; refused where its folder holds anything else
	@"$(TOOLS_AT)/scripts/gates/karo-gate.sh" project-sample
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
.PHONY: running-build
running-build:   ## [project] the one build of the tools that every project's hooks and commands run: which it is, the newest good one, and the kept ones; while the tools' own project alone is worked it follows the newest good one by itself (S2946); TO= moves it, forward or back, and a build named by commit or by back is held till TO=newest; refused for a build that is not on develop, is not kept whole or does not start; with none named yet, develop's newest good build runs (F532.T33)   [TO=<commit>|newest|back]
	@"$(TOOLS_AT)/scripts/hooks/lib/tool-running.sh" "$(TO)"
