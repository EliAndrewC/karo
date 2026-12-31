# The question list for the session when the work runs out

Load this file when: a line woke you that opens `lane: out of work`, or you are about to tell the GM that nothing is left to do.

Written on 2026-12-31 at the GM's word (S3310): "look and see whether or not we actually did do all of the tasks that accomplished those
goals". They have not gone through it. No task carries it: it is for the session.

<!-- PROCESS: POOL_TREES_KEPT_BUSY.out_of_work_checked -->

An empty queue does not show that the work is done. On 2026-12-31 a goal's one task waited all night on a task that was in no list here.

`make goals` prints each goal in the GM's words, how one sees that it is reached, its open tasks by what keeps them, and what those wait on.
Answer the four for each goal that is not marked reached, from the listing and one look at the thing itself.

1. **Is it reached?**
   - **SETTLED BY**: the thing itself, by the goal's "reached when": the command run, the page opened, the sample built. A ticked box shows
     only that a task was closed.
   - **DEEPER WHEN**: it is reached in part. Then the goal is open, and question 2 is about the rest.
2. **Which open tasks does it still need, and is any needed piece in no task?**
   - **SETTLED BY**: the listing, beside the goal's request and spec (`specs/open/features/<feature>/`): what they ask for that is neither
     seen in question 1 nor in an open task.
   - **DEEPER WHEN**: no task or feature is named for the goal. Then search the open titles (`make designate GOAL="<words>"`).
3. **What does each of those wait on, and can that wait end by itself?**
   - **SETTLED BY**: the listing's reason, followed to its end. A wait ends by itself only where the last thing it waits on can start, is at
     work, or has a date that will come.
   - **DEEPER WHEN**: it is a hold: who set it, and is its reason still true? Or it is another project's task: is it at work there?
4. **What starts it?** One of these for each, done now:
   - a wait that cannot end: mend the task's `waits-on`, or do what it waited for;
   - a piece in no task: file it (`make task-add`), and name it for the goal (`make goals GOAL= BY= SEEN=`);
   - a task passed over because it is not on the list: `make designate ADD="<task>"`, where a session may add it
     (`POOL_TREES_KEPT_BUSY.designated_for_a_goal`);
   - a hold of the session's own whose reason is gone: `make pool-hold CLEAR=1 TASKS="<task>"`;
   - a hold of the GM's: ask them once, with what you would do and why. Never lift it yourself.

Then write it down, each goal by its number:

    make goals ANSWER="1: reached, <what you saw>; 2: open, <what it needs and what you started>"

It prints what to tell the GM. A goal reached is told as reached. A notice that work runs short, if it has not gone out before, waits for this answer and ends with it.
