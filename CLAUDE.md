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

Every later turn reads the summary again, so it holds what no file does. Aim at 12,000 characters (a GUESS), and pass that before you lose a
direction, a limit or something owed.

- KEEP WHOLE, word for word: every security, privacy or safety limit; and every direction of the GM's still in force that stands in no file, marked
  `in no file`.
- KEEP SHORT: what is under way and what each part waits on; what the GM was last told and asked, with any message of theirs not yet answered; what is
  promised or owed them; what the session may not do now (a hold, a cap), in a line each.
- A DIRECTION THAT IS IN A FILE is named by the file alone, not repeated: a task by its id, a feature's `request.md`, and
  `docs/instructions/gm-standing.md`. That page holds, to 2026-12-31 4:30 PM ET: the caps, the holds (validation, research, map work, follow-ups), what is never
  deleted or stopped, mounts, how to work (causes, speed, trials, priority, no tool builds in builders), how to write to the GM, the TTT report, the
  status line's words. What a `CLAUDE.md` or a page it imports says is read at each start: leave it out.
- A direction marked `in no file` is written into `gm-standing.md` in the next turn that has time for it, and only then named by the file.
- "All user messages": only those since the last summary, a line each. Leave out the list that an earlier summary carried.
- LEAVE OUT: finished work and answered questions, figures already told, what a command prints again (`make owed`, `make queue`, `make goals`, the
  designated list, a task's file), how a command is typed where its help says it, scratch files no work under way needs,
  errors mended, and a next step said already.
