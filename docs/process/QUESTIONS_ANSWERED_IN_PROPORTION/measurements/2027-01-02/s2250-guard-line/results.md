# Which past small changes to guards would be asked for the Guard line (S2250)

Got on 2027-01-02 by running the new check over the 208 commits since 2026-12-22 that changed a guard's file and whose section, added by the
same commit, says `**Small change.**`. 17 of them hold a `**Guard.**` line. None was sampled.

| | first form (`first.txt`, all 208) | as built (`second.txt`) |
|---|---|---|
| asked | 25 | 16 |
| of them, holding the line already | 8 | 8 |
| of them, a new refusal with no line | 0 | 0 |
| of them, no new refusal | 17 | 8 |
| holding the line, not asked | 9 | 9 |

- **The eight asked for nothing new**, 4 in 100 of the 200 that added none, and half of those asked: a hyphenated word that is no rule's (S3732, S2655, S139, S1341), a
  rule handed to a `"passed"` entry (S2444), old entries given their names (S1363), and an old refusal given
  a name of its own (S1175, S1676), which the plan review found.
- **No small change added a refusal without its line**: the builders wrote all eight unasked.
- **The nine not asked** widened or narrowed a refusal under the name it had, or changed what a guard reads.
- **What `second.txt` covers**: the 25 asked at first and the nine. What changed between the two only takes names away, so the other 174 stay unasked.
- **Checked apart**: `count.py`, a second writing of the reading in Python, gives the same 16 over all 208.
- **Again**: `count.py <since>` prints the counts that the looks read. `replay.rs.txt` is the test the two lists were made by, put in
  `rust/gate/crates/plan/src/plan/small/guard/tests.rs` for one run.
