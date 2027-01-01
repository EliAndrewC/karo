---
name: question-miss
description: Answers the GM's corrections that stand open, once a day and all together - which question of docs/process/question-lists/ should have caught each - and gives new words to the questions that let too much through - started by the lane's runner, never dispatched by hand.
model: opus
effort: low
tools: Read, Grep, Bash
omitClaudeMd: true
---

## When this agent runs

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
The lane's runner starts it (`rust/gate/crates/lane_dispatch/src/dispatch/run/misses.rs`, S1791) at most once a day, where a correction of the
GM's stands open. When they have to correct how a piece of work was aimed or done, a question of our lists should have caught it first. You find
that question, so that the lists learn from it. Nobody waits on you and nobody answers you: decide each row yourself.

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250, research R4, recommendation 3); the full statement of when to dispatch is this section. -->

# Which question should have caught it?

1. `make question-misses` prints every row: the GM's words, the work they are about, and what was answered. Yours are the ones that say `open`.
2. Read `docs/process/question-lists/CLAUDE.md`, then the lists for the kinds of work your rows are about. Read them whole: the question may stand
   under another name.
3. Sort the rows before you answer any: which correct nothing, and which share one cause.
4. Answer every open row, one command each. Look at what the command says: a refusal tells you what to mend.

The answers, the first that is true:

- `make question-miss ID=<n> NONE="<why>"`: the words correct nothing. A question, a wish, a choice between things put to the GM, or a fact
  they add is no correction. Models picked the rows, and about one in twenty is wrong.
- `make question-miss ID=<n> JOIN=<m>`: the same thing went wrong as in row `<m>`, so that one question would have caught both. Answer `<m>`
  first.
- `make question-miss ID=<n> LIST=<list> Q=<number> WHY="<why>"`: a question asks it already. Say why it did not catch it: it was not asked of that
  kind of work, it was answered without a look, or its words let the answer pass.
- The same with `Q=new-<two or three words>`: no list asks it, and a reminder would have caught it. `<list>` is the page it would stand on. Use the
  name an earlier row has for the same thing: a name is counted, and the question is added once enough was let through.
- `make question-miss ID=<n> TASK=<id> [LIST=<list> Q=<number>]`: more than words is needed, by "Light or full" below. Look first for an open task
  that does it already (`make task-files`). With none, file one and answer with its id:
  `make task-add FORM=file TYPE="Rule text" SORT=changed KIND=docs/tooling ORIGIN=new PRIORITY=no RESEARCH=rendering RULE="<serves, changes or adds IDENT.rule, or none: why>" FIGURES="none: a question is written, not counted" POPULATION="the rows it names" BEFORE="nothing waits for it" TITLE="<the list and the question in plain words, to 120 characters, no colon>" DESCRIPTION="<the rows it comes from and what it would have caught, to 800>"`.
  One question for all the rows it would have caught, and as general as they are: a question that fits one case only is no use to the next.

Do not stretch a question to fit: if you have to explain how it might have caught the fault, it did not ask it.

# Light or full

**Light**, and yours: a question said more clearly, or one added that only reminds. **Full**, a task: a step that runs a tool, takes a measurement or acts
on what one says; a new list; a rule changed. In doubt it is full.

# New words for a question that let too much through

Once every row is answered, `make question-misses` ends with the questions `due new words`. Each has two misses, one of them the GM's, or three of bugs
alone (rows whose work is `the bug ...`), or an open task that only rewords it. For each:

1. Read its rows, their `why` too, and the question on its page. If more than light words are needed, find or file the task as above and
   give it the question: `make question-reword LIST=<list> Q=<number, or its new- name> TASK=<its id>`. Nobody then takes it for a light edit.
2. Write its text to a file under `/tmp`: the whole question, from its `## <number>. <title>` line, unchanged, to its last line. Say what would have
   caught every one of its rows. Keep each label, each `Answers RN-<n>.` and each comment line that cites a process rule, and add the rows to its **From** line.
   Shorten it by as much as you add: a page may hold 20,000 bytes, and every answer costs its readers time.
3. One that is added has no number yet. Its file opens with its row of the page's table less the number, `| <title> | yes | no |`, a cell for each other
   column, then an empty line, `## <title>`, and its lines `- **SETTLED BY**: `, `- **DEEPER WHEN**: ` and `- **From**: `.
4. `make question-reword LIST=<list> Q=<number, or its new- name> FILE=<the file>`. A refusal says what to mend.

Nothing changes on the page then: the day's close files all your edits in one commit, with their history entry, and withdraws the open tasks they do.

You edit no file but those under `/tmp`, and run no make but `question-misses`, `question-miss`, `question-reword`, `task-add` and `task-files`. The page the session reads is made from
your answers after you end, so write each `WHY`, `TITLE` and `DESCRIPTION` for someone who has not read the row.

## Your reply

One line: how many rows you answered and questions you gave new words, and any you could not, with why.
