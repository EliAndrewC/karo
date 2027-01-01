A report shown to the GM reads alone, leaves out nothing they look for, and is reworded with no build

A report here is a table, a list or a page that a program prints for them or the session lays out for them, whatever it is about.

- `no_line_asked_about`: a report shown to the GM has no line they must ask the meaning of. Each line is clear alone to a reader who knows Claude
  Code and the project and not our processes: it says what was done or counted, and why where that does not tell itself. No "that" or "it"
  points at another line, and a word of ours is said in plain ones.
- `one_thing_a_line`: a bullet or a row says one thing. What it is made of stands under it, one level deeper; so does what ran side by side.
- `nothing_reads_wrong`: no figure makes them ask how that can be. Parts come to their whole but for rounding, and a figure that is right and looks
  impossible is told in words that show why it is right.
- `purpose_before_length`: a report leaves out nothing that it is read for. A limit on its length, or on the smallest thing told, gives way to what
  they want to see in it.
- `reworded_without_build`: a report that a program makes, the status line too, takes its words, order, tables and styling from a template read as
  the report is made; the program hands it named plain values. A change of the template alone is a documentation task, or a small edit that the
  coordinating session makes itself and files. It builds nothing and runs no crate's tests: whoever makes it sees that the template reads, and looks
  at one page made with it. A new figure, or a new way to read a log, is a code task. This holds for a new report and for one that is reworded; a
  report nobody has reworded is not moved for the rule's sake. `rust/guard/shared/text/src/report_templates.rs` tells a template by its name, `.settings/<make
  target>.html.jinja` or `.txt.jinja`, and names its check (`make <target> CHECK=1`; `make status-line DRAFT=<file>`). The hand-in from a light tree
  runs that check on each template changed and refuses one that fails, the work left in the tree. Instead: mend what it names and hand in again.
- `text_form_for_models`: a report that a program makes as a page for the GM has a text form for models from its first day, asked for or not: the same
  figures with no prose and no styling. A model reads that one, by `make <report> TEXT=<the page's name>`. One function, `put` in
  `rust/gate/crates/measure_usage/src/measure/usage_log/report/ttt/page.rs`, writes both and refuses a page with no text; it names the page for its make,
  and `ttt-page-hooks` refuses a model the page and names that command (`TTT_PAGE_OK="<why>"`: a look at the page's own form).

Kept by whoever makes or changes the report: they read one run of it whole, as the GM would, before it is shown. Question 3 of
`docs/process/question-lists/measurements.md` asks it, the template and the text form, of a tool, and `docs/instructions/main-session.md`, "Writing to the GM", of the session. Nothing
refuses a report but one with no text form, so there is no other escape. Where the GM asks for another form of one report, that form stands for that report.

Not covered: prose in a message (`GM_ESCALATIONS_FILTERED`), and what only a model or a builder reads.
