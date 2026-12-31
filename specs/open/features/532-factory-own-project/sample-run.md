# F532.T37: the sample project worked by karo, 2026-12-31

Times are UTC. SHOWN is said only of what was seen.

## State at the start (16:57Z)
- Running build 8172e70ef4, `develop` at ef50642e8b7, `other = "karo-sample"`.
- /karo-sample: a link to /host-l7r-repo/karo-sample, detached at 82d1b64; no coordinator tree, no builder-pool.json, no karo-lane.
- karo at work: b1 F535.T01, b2 F532.T30, b3 S3326, b4 S3276, b5 S3328, b6 S3327.
- `make builder-trees` in the sample: "0 of 7 (the cap)", 4.3 s. `make queue`: "0 free to hand out", 4.8 s.

## Step 1: the build
- ef50642e8b7 was not kept at 16:58Z; its build had begun at 16:56:07Z.
- 17:00:57Z ef50642e8b7 built; develop had moved to 086b1718e1 (its one change: S3332.md, a task's file). 17:01:16Z `make running-build TO=newest`: running build is 086b1718e19d5a622700d0f39b3ea5c8cfcc6288. SHOWN.

## Making the coordinator's tree and the pool (not in the seven steps)
- `make layout-check STEP=trees` in the sample: refused by two preconditions about feature 463 and a migration.md of karo's. `make builder-tree-adopt TREE=.worktrees/coordinator T=coordinator`: refused ("a hold names its feature"); in the code the holder `coordinator` is reserved. No target makes it.
- By hand, 16:59Z: `git worktree add --detach .worktrees/coordinator develop`, and `.git/builder-pool.json` written with that one entry, held by `coordinator`.

## Step 2: a task of each at work
- 17:01:41Z to 17:01:50Z `make task-add` in the sample's coordinator tree: S1 "evenly --total prints what was spent in all before the payments", committed 7fc5796, staging cc0a88b, develop d54be99 at once; the sample's promotion runner started by itself (pid 2848347) and made .worktrees/check.
- 17:02Z to 17:05Z: karo's 6 of 6 builder places were taken, so S1 waited (one builder count for the two: `make builder-next` in the sample says "0 of 0 builders in flight").
- 17:09:27Z S2 filed in the sample (the planted red: a test that fails only in the tree named `check`), waiting on S1.

## Step 4: a fault of the tools filed from the sample
- 17:09:27Z to 17:10:01Z `make task-add FACTORY=1 F=standalone ...` in the sample's coordinator tree: S3335 filed in karo, on karo's `develop` at 5fd69af0cfa. Its details end "Found while working on the project `karo-sample`, on the build `086b1718e1` of the tools." NOT_BEFORE=2027-01-14 keeps builders off it. SHOWN.
- After it, karo's `develop` had moved twice (00c5fb53e3, 5fd69af0cf) and the running build stood at 086b1718e1. SHOWN.
- 17:16:29Z a karo place was free (S3328 ended 17:15:54Z). karo's runner asked the sample first (`run-handout`, 17:16:29Z, the sample having fewer at work), got "started 0: no pick", and gave the place to karo's S3336; the same at 17:17:59Z with S3341. S1 was ready both times. FAILED.
- Cause, read in the code: `fix_room` (rust/guard/shared/queue/src/builder_queue/idle.rs): "A pool that never made a Rust tree has no room". A new project's pool has no builder tree, so the runner never gives it a first builder.
- By hand, 17:19:28Z: `git worktree add --detach .worktrees/b1 develop`, then `make builder-tree-adopt TREE=.worktrees/b1` with no T=, which put b1 in the pool free.
- 17:23:15Z karo's b5 fell free and at 17:23:31Z S3340 took it; the sample was not asked between (its `run-handout` ran at 17:22:43Z and 17:23:53Z). Read in the code, not proved: `several.rs` asks the sample first, while no place is open, then karo's own pick takes some seconds, and a place that falls free in them goes to karo. S1 lost a turn to it.
- 17:31:25Z karo's S3339 took a place the same way.
- 17:36:51Z S3340 ended; 17:37:21Z S1 took the sample's b1, started by karo's runner through `run-handout` (move `run-dispatch`, 17:37:00Z). At that time karo held F535.T01, F532.T30, S3326, S3327, S3339 and repair r803 in its own registry. SHOWN: tasks of both held at once under one runner.
- 17:37:22Z, 17:37:32Z, 17:37:43Z S1's builder was started three times and ended at once, each time on stderr: "--agent 'builder' not found. Available agents: claude, Explore, general-purpose, Plan, statusline-setup, web-fetch". The runner's restart reviewer then ended the same way, and the tree stayed held. FAILED.
- Cause: a builder is started by the project's own .claude/agents/builder.md. The map project holds committed links to karo's agent files and docs/instructions; `make project-sample` makes none.
- By hand, 17:38Z: the same links made in the sample (30 agents, 7 of docs/instructions), commit ad34a36, answers kept by `make hand-fix`, filed by `make file-staged COMMITTED=1` with AUDIT_ENTRY_OK (its audit register asked an entry for each linked agent). Onto staging 17:38:3xZ.
- 17:39:07Z the sample's first promotion: check-1, snapshot ad34a36, 17 tests passed in the sample's check tree (`uv run ... scripts/check.py test`), develop moved a2b3d55 -> ad34a36, 0.5 min. Neither lint nor coverage ran at this step.
- 17:39:3xZ `make builder-tree-release T=S1`; the runner started S1 again at once.
- 17:39:42Z S1's builder at work in b1; 17:40:42Z handed in as 288263c on staging (evenly/__main__.py, tests/test_main.py, CLAUDE.md, S1.md closed), 20 tests passed, its report says nothing owed. SHOWN.
- 17:40:51Z the sample's landing runner, started by the hand-in, parked: "no lane's tree is in the pool - make builder-tree-adopt TREE=.../.worktrees/land". The tool names its own fix.
- 17:41:07Z the sample's check-2 green, 17:41:08Z `promoted` 288263c: S1 is on the sample's develop, 39 min 18 s after its filing began (17:01:50Z), most of it waiting for a place and the two faults above. SHOWN.
- karo tasks reached karo's develop in the same span: S3336 (082fd4dfa0, with r803 at 17:42:31Z).
- Landing on the sample's main: .worktrees/land made and adopted by hand 17:41:04Z, the lane's batch lane-1 ran 17:41:17Z to 17:41:27Z and landed nothing: push-checks, "check-process-idents: .claude/agents/builder-step-check.md:12 cites BUILDER_STEP_WEIGHED, which has no directory docs/process/BUILDER_STEP_WEIGHED/". The agents a builder is started from cite karo's process idents, and the push check reads them as the sample's own. FAILED.

## Step 3, the first direction shown: a red of karo's own, the sample goes on
- karo's repair r803 (check-5117 red in rust/guard/run_state test) was open 17:23:36Z to 17:42:31Z. In that time the sample promoted check-1 (17:39:07Z) and S1 (check-2, 17:41:08Z). SHOWN, with a real red and none planted.
- S2, which waits on S1, stayed "passed over - it waits on S1" from 17:41:08Z to 17:44Z though S1 was closed on develop: the pick reads the coordinator tree's own commit, which stood at ad34a36, and nothing moves that tree when no session works in it. `git checkout --detach develop` there by hand, and S2 was picked at once. (finding)
- 17:46:14Z S2 dispatched by karo's runner into the sample's b1.
## Step 3, the planted red (sample)
- 17:47:5xZ S2 handed in by its builder; check-3 snapshot 17:48:00Z, red 17:48:42Z (`. test`), repair r1 opened 17:48:50Z, its builder put in b1 at 17:48:59Z by the sample's runner with no hand of ours. 17:49:01Z `make lane-hold` in the sample (own lane) so that nothing more starts there.
- 17:49:49Z the repair handed on: tests/test_planted.py deleted (fd24170), check-3 green, develop moved. The sample mended its own planted red in 59 s with no hand. No karo landing fell in that minute (its last was 17:48:18Z), so the direction was not shown by r1; planted again as S3 with the lane held.
- 17:51:19Z karo's check-5118 landed on develop, 90 s after r1 was closed: a miss.
- S3 (the same red again) filed 17:50Z, started 17:51:52Z, handed in 17:53:50Z; check-4 red, repair r2 open 17:54:52Z, its builder in b1 17:55:01Z though the lane is held (the promotion's own runner starts a repair).

## Step 5: the link (SC-015)
- 17:55Z `ls -ld /karo-sample`: a link to /host-l7r-repo/karo-sample, made 15:09Z today in a container up since 2026-12-29; S1 was promoted there with no remake. SHOWN.
- `make -C /karo-sample builder-next` and `make -C /host-l7r-repo/karo-sample builder-next` gave the same answer, both the sample's (r2 in b1). SHOWN. After a remake: not tried.
- 17:55:39Z r2's builder stopped as the file's own words asked, the red left open until karo lands; notes kept.

## The landing on main, looked at further
- `karo-gate.sh check process-idents .` on the sample's develop: 197 problems, all from the linked agent and instruction files. With karo's docs/process linked in a scratch tree: 3027 problems, so linking that folder does not mend it. The same command read-only on /diagram: 407 problems, among them settings of its own that cite nothing, so its landing on main would most likely be refused too (not tried).
- With r2 open karo's develop took filings at 18:01:37Z and 18:02:07Z (76ea5191f1, c688f3cec8), and karo's builders were started as before.
- 17:59:34Z S3335 withdrawn by `make task-withdraw` and filed onto karo's staging.
- karo's check-5119 (snapshot 17:51:38Z) ended red at 18:20:29Z after 28.9 min, in the suites karo-gate.sh and sync-with-main.sh: repair r804 opened 18:20:34Z. So no task of karo's landed in that time, for a red of its own. A filing did, at 18:12:48Z (cb266d98d4), beside the two before it.
- r804's builder ran its fix through the checks once (18:3xZ to 18:5xZ) and it failed in escalation-hooks.sh, finished-run-hooks.sh and static-run.sh. r2 still open beside it.

## Step 7: the share of builders, 17:01Z to 18:59Z
- karo's starts in that time are in /karo/.git/karo-lane/lane.jsonl (`run-dispatch`, `dispatch`), 12 by 17:55Z. The sample's by 17:55Z: S1 four times (three died at once), S2, r1, S3, r2, so 5 real builders, never more than one at once, since it had one task ready at a time. The share under a full queue on both sides was therefore not seen.
- The sample's S1 waited 35 min 10 s from ready (17:01:50Z) to its first dispatch (17:37:00Z), S2 about 2 min from pickable, S3 under 2 min.

## Findings, worst first
1. Showstopper for a new project, blocks Python work until mended by hand: the agent files and builder instructions are not there. Every builder dies at its start, three times, and its restart reviewer too. Neither `project-sample` nor `project-add` makes the links. Mended in the sample by one commit of links.
2. Critical, blocks landing on main, not work up to develop: with those links in place `make land` is refused by check-process-idents (197 citations of karo's idents read as the sample's own). So the mend of 1 closes the way to main. Linking docs/process does not help (3027). The map project fails the same check with 407, of which some are its own.
3. Showstopper for a new project, one step round it: a pool with no builder tree gets no builder ("no pick"), since `fix_room` says it has no room; the first tree must be made by hand and adopted.
4. Major: no target makes a new project's coordinator tree, pool file or landing tree. `git worktree add` by hand for each, then `make builder-tree-adopt` (which refuses the coordinator's, so its pool entry was written by hand).
5. Major: where no session works in the project its coordinator tree stays behind develop, and a task that waits on another is never picked ("waits on S1", S1 long closed) until that tree is moved by hand.
6. Major: a repair that waits is not told to a person of the project: r2's "late" line at 18:39:56Z went to the sample's own log, which no session reads unless it looks there.
7. Minor: a place that falls free while karo's own pick runs goes to karo though the sample had a ready task (17:16Z to 17:31Z, five times; the order of the two picks read in the code, not proved).
8. Minor: `make quick` is always red in a project with no Makefile (make-docs), so each filing says so. `make task-add` asks for kinds, types and a rule of karo's own process.
9. Minor: the audit register asks an entry for each linked agent file (AUDIT_ENTRY_OK used).
- 19:07:17Z karo's repair r804 landed on develop (39d1615395 -> 2583a57592) and with it the builders' tasks S3323, S3327, S3334 and S3339. The sample's r2 had been open since 17:54:52Z. SHOWN: a planted fault in the sample held up nothing of karo.
- 19:07:4xZ the sample's lane released, to have r2 mended.
- 19:08Z `make builder-tree-release F=main T=r2` in the sample (its builder had ended and its tree stayed held); a new builder deleted the file, check-4 green, develop e83b1e3 at 19:11:59Z. The planted red is out.

## At the end, 19:13Z
- No karo code changed for the sample: the diff 086b1718e1..develop of rust, scripts, .settings and .tooling adds no line that names karo-sample, and no change to karo was made by this run but the filing and withdrawal of S3335. SHOWN.
- The running build is still 086b1718e1, though karo's develop moved to r804's landing. SHOWN.
- Starts of builders 17:01Z to 19:13Z: karo 24 (21 things), the sample 10, five tasks and repairs: S1 four times, S2, S3, r1, r2 three times).
- The sample's origin/main is still 82d1b64: nothing landed on main.
10. Minor: the sample's landing runner, declining its refused batch, wrote `rebuild` and `rebuilt` to lane.jsonl about every 6 s from 19:08Z to 19:13Z. The cause was not looked for. Its lane is held again by `make lane-hold` (19:13Z), lifted by `make lane-release`.

## Left standing in the sample
Trees coordinator, b1 (free), check, check-develop and land; the promotion runner (pid 2848347); the lane held; the links commit ad34a36; S1 to S3 closed on develop and waiting for validation.
