`builder-done:carry` | The task's work, committed on a tip of staging that has since moved, is on the new tip instead.
`builder-done:carry:detach` | What a stopped hand-in needs in order to be resumed, the work and the base it was applied to, is on record.
`builder-done:carry:pick` | The task's work is applied onto the moved tip of staging, or the files where it conflicts there are named.
`builder-done:check:process-idents` | It is known that every process ident's directory is complete, its ident file well formed, its lists true to what the tree holds and every `PROCESS:` citation naming an ident that exists, or each that fails is refused with its fix.
`builder-done:commit` | The task's work, with what the hand-in wrote and ticked, is one commit on its base, under the hand-in's message.
`builder-done:end` | The task's work, confirmed to have passed the builder's checks as the tree holds it, is committed and on staging with its task ticked, its tree is freed and the builder is told what comes next, or the hand-in is refused or stopped with the reason and the way to resume it.
`builder-done:first-pass` | It is known from the applied work and its commit message that nothing the commit itself must answer for is missing (its tasks, its plan section, its procedure questions, its process decisions and its measurement records), or each thing missing is told with its fix.
`builder-done:found` | The tree holding the task's work is known from the registry of builders' trees.
`builder-done:keep` | The hand-in's commit is recorded as the task's work, the tree is freed unless it still holds other tasks, and the builder is told what was committed, what it owes and which task comes next.
`builder-done:keep:claims` | The claim checks that the task's commit owes are known.
`builder-done:keep:list` | The builder's closing message is made up, naming the commit, where it is kept, what became of the tree and what comes next.
`builder-done:keep:log` | The log of the builders' trees says the task was handed in, and with which commit.
`builder-done:keep:marks` | The handed-in tasks' start marks in the tree are ended, so they no longer hold up a landing.
`builder-done:keep:next` | The next task to dispatch is known, or that dispatching it is left to the lane.
`builder-done:keep:refs` | The task's commit is held under the task's name, and earlier commits that it replaces or that have already been carried are no longer held.
`builder-done:keep:release` | The builder's tree is free to be handed to another task.
`builder-done:lane-start` | The landing lane's runner is started, to take up what was handed in.
`builder-done:ready` | The commit the tree's work started from is known, and whether anything about the tree's state refuses a hand-in.
`builder-done:resume` | A hand-in that had stopped is taken up with the builder's resolutions kept, and applied onto the current base where that has moved.
`builder-done:settle` | The conflicts that the carry's rules can resolve are resolved and the work is staged, and it is known that no changed file holds a conflict marker or a log at an abandoned path, or the hand-in is refused naming the file.
`builder-done:swap` | Staging points at the hand-in's commit, or it is known that staging has moved or the move is refused.
`builder-done:tick` | The tasks that the commit completes are ticked and archived, any feature this closes or reopens is filed as such, and everything written is staged, or the tick is refused and its writes are undone.
`builder-done:tick:index` | The staged work as it stood before the tick is on record, so that a refused tick's writes can be undone.
`builder-done:tick:report` | A feature that the hand-in's ticks close has its closing report written.
`builder-done:tick:root` | The repository root that the task's tick applies to is known.
`builder-done:tick:stage` | All of the task's work in the tree is staged and its changed files are known, or it is known that there is nothing to hand in.
`builder-done:tick:tick` | One completed task's box is ticked, its note recorded and its lines archived, or the tick is refused with the reason.
`builder-done:write` | Everything the task's work moves (its feature's own files, the review ledger's rows, and the decisions' lists and claim rows) is written into the tree to match the work.
`builder-done:write:lists` | The `refs.json` of each decision the work touches matches the tree, and the claims index's rows for any unit the work moved follow it.
`builder-done:write:own` | The feature's own files are as the work leaves them: late notes unmarked, a conversion's close-out filed, closed or filled stubs dropped, oversize plan, task, request and row-index files split or sorted, and the make-targets page matching a changed Makefile.
`builder-done:write:rows` | The review ledger holds the rows for the task's reviews.
`building-programs:tool-build` | The program that writes the building programs from the building types' declarations is compiled from the tree's current sources.
