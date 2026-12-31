# karo - the factory: the tools that file, build, check, review and land work

<!-- container-setup: scripts/container/setup-dev-env.sh -->
<!-- container-mounts: ../diagram:/diagram ../diagram/.cargo-cache:/home/agent/.cache/l7r-cargo-target ../diagram/.tools-cache:/home/agent/.cache/l7r-tools ..:/host-l7r-repo ~/.local/share/diagram-private:/home/agent/.config/l7r /mnt/ext:/ext:rslave -->
<!-- PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.caches_on_host_mount -->

This project is the process tooling that runs the work of other projects: the lane, the builders, the guards, the reviews. Its name and its three readings
are in `specs/open/features/532-factory-own-project/request.md`. What holds for any project is in the two files imported here:

@docs/instructions/any-session.md
@docs/instructions/main-session.md

The project it works on beside itself is the map project, `/diagram`: `.settings/project/projects.toml`. Nothing of the maps, their engine or their research is
kept here. Nothing under `/host-l7r-repo` is edited, committed or pushed from here, but in the folder there of a project worked on:
this one, and the one that list's `other` names. Such a place is held to the same rules by its folder as by its path.

## Folders

A folder's own `CLAUDE.md`, where it has one, says the rest.

- `.claude/` - Claude Code's settings and `agents/`: when you dispatch an agent or wire a hook.
- `.settings/` - the switches, knobs and policies the tools read: when a check or a target behaves by one.
- `.tooling/` - our templates and `affects.json`; `logs/`: the logs the tools write and read, the review ledger among them.
- `docs/` - `instructions/` (what sessions and builders are told at their start), `process/` (how the work is run, and why), `generated/`.
- `rust/` - `gate/` (`l7r-gate`, the checks and tools), `guard/` (the hook guards).
- `scripts/` - the shell behind the make targets and hooks.
- `specs/` - the features and the standalone tasks, a file each: when you work a task.
- `tests/` - the hook tests and the fixtures; a crate's own tests stand in the crate.

<!-- PROCESS: COORDINATOR_HANDOVER_NOTE.handover_by_hand -->
# Compact instructions

When this conversation is summarized:

- KEEP FIRST: every direction of the GM's still in force, in their own words, and every security or privacy limit word for word.
- Then keep: what is under way and what each part waits on, what the GM was last told and asked, and what is owed them.
- LEAVE OUT: what a command prints again (`make owed`, `make queue`, the designated list, a task's file), finished work, and how a command is
  typed where its help says it.
- The older directions are also in `docs/instructions/gm-standing.md`: name that file in the summary. A direction that is in no file is kept
  whole, and marked as in no file.
