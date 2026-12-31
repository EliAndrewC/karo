# THE FACTORY'S TARGETS IN A TREE WITH NO MAKEFILE (F532.T57): a project that has none is worked by the same `make <target>` as any other. make reads
# this file before it looks for a Makefile, since the variable MAKEFILES names it: in every shell of the container
# (`scripts/container/setup-dev-env.sh`) and in every make our programs start (`kept_build::under_make`, rust/guard/shared/os).
# It does nothing where the folder holds a Makefile, as this project and any that includes ours by TOOLS_AT do, nor in a folder that is not the top
# of a work tree of a listed project (`any-tree.sh`): a test's scratch repository, or some package's build, goes on finding no target.
# A make started by a recipe, or by a script of ours, inherits the variable and so finds the targets again.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
ANY_TREE_AT := $(patsubst %/scripts/gates/any-tree.mk,%,$(lastword $(MAKEFILE_LIST)))
# out of the list again: a Makefile finds its own folder by the first name there, which every one after this file would read as ours
MAKEFILE_LIST := $(filter-out $(lastword $(MAKEFILE_LIST)),$(MAKEFILE_LIST))
ifeq ($(ANY_TREE_READ)$(wildcard GNUmakefile makefile Makefile)$(if $(wildcard .git),,no work tree),)
ifeq ($(shell "$(ANY_TREE_AT)/scripts/gates/any-tree.sh" 2>/dev/null),listed)
ANY_TREE_READ := 1
TOOLS_AT := $(ANY_TREE_AT)
export KARO_PROJECT_TREE := $(CURDIR)
# the project's own targets, where it names any (S2834)
ANY_TREE_PARTS := $(if $(wildcard scripts/make/project.mk),$(CURDIR),$(ANY_TREE_AT))/scripts/make/
include $(TOOLS_AT)/Makefile
endif
endif
