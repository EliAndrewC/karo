# The checklist for validation, tried on the practice run of 2026-12-31 (F537.T07, 2027-01-01)

Load this file when: you change a question of `docs/process/question-lists/review-validation.md`, or ask whether its reader can follow it.

`report.txt` is the text of `make validation-report SINCE=2026-12-31T00:00Z UNTIL=2027-01-01T12:00Z`, made by this task's own build; before it, the same hours said `0 moved main` and named no practice run. `page.md` was made by hand.
The agent was started twice, from the tree's root, with the project's hooks on and two tools alone:

    claude -p "The checklist is `validation`. The page is <page.md>. The report's text is <report.txt>. Answer as your instructions say." --agent process-review --model sonnet --effort low --output-format json --allowedTools Read,Grep

Both runs answered all seven, with the same word for each, and the same as the list's author had written down before. The figures of V2, V4, V5 and V6 were looked up in `report.txt` by hand and stand there. It is one report, so nothing is
known yet of a batch that moved `main`, nor of a day that holds both.

## Run 1: 16 s, 4 turns, tokens in 6, written to the cache 29650, read from it 8415, out 2219

- V1: UNTOLD the first note says no leg's start-to-finish time is that of a validation; practice run 2026-12-31 took 1 h 39 min (leg 1), 41 min 54 s (leg 2) and 34 min 51 s (leg 3), all with a red.
- V2: WRONG leg 2's lint held 17 min 10 s of 41 min 54 s (longest step in it 46.4 s, lint land_hand_in), and leg 3's suites held 12 min 52 s of 34 min 51 s (longest suite shell-check-hooks.sh, 6 min 20 s).
- V3: UNTOLD steps failed in all three legs and the report says that repair and again are not in its logs.
- V4: WRONG practice run 2026-12-31 did 1 h 39 min again on the same content, the largest suite karo-gate.sh.6 at 5 min 10 s (1 h 54 min more was done again after an edit).
- V5: WRONG leg 3's suites held 12 min 52 s and ran 13 min 11 s with only tools beside it for 18.3 s.
- V6: WRONG bare is 5 min 51 s of leg 3's 34 min 51 s, about 17 in 100, and the longest UNCOVERED line is 5 min 48 s.
- V7: FINE a practice run moves nothing

## Run 2: 18 s, 4 turns, tokens in 6, written to the cache 29650, read from it 8415, out 2655

- V1: UNTOLD a note says that no leg's time is that of a validation, the run having been split over two places; the legs of the 2026-12-31 practice run took 1 h 39 min, 41 min 54 s and 34 min 51 s, all with a problem.
- V2: WRONG lint held leg 2 for 17 min 10 s of 41 min 54 s (41%, longest step lint land_hand_in 46.4 s) and suites held leg 3 for 12 min 52 s of 34 min 51 s (37%, longest suite shell-check-hooks.sh 6 min 20 s), while lint held leg 3 for 12 min 2 s (35%) and fixes held leg 1 for 54 min 13 s of 99 min (55%, longest lint-joined 18 min 56 s, with a note that the lint fixer was stopped by hand after 45 minutes).
- V3: UNTOLD steps failed in all three legs and repair and again are not in the logs.
- V4: WRONG 251 steps, 1 h 39 min added up, were done again on the same content, the largest suite karo-gate.sh.6 at 5 min 10 s (after an edit: 1 h 54 min; the 22 min 50 s of needless compiles from another tree falls under the note on the clone).
- V5: WRONG lint in leg 1 held it for 26 min 42 s with coverage, the longest beside it, there for only 8 min 50 s of its 26 min 58 s, and lint in legs 2 and 3 and suites in legs 2 (7 min 50 s, nothing beside) and 3 (12 min 52 s, 18.3 s beside) also pass the bar.
- V6: WRONG bare was 5 min 51 s of 34 min 51 s in leg 3 (17%) and 5 min 4 s of 41 min 54 s in leg 2 (12%), the longest UNCOVERED line being 5 min 48 s in leg 3.
- V7: FINE a practice run moves nothing, and 0 validations moved main or ended without reaching it.
