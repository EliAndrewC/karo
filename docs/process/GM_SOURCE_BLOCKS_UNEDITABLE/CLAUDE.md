A session never edits the GM's own writing between his SOURCE markers

- `blocks_kept`: an Edit or a Write that leaves any block of the file changed or dropped is refused, judged against the file on
  disk, wherever the edit begins. Edit your own text beside a block and keep the block byte for byte.
- `shell_write_refused`: a Bash command that may change the standing text of a file holding a block is refused, and so is one that
  removes or moves a directory such a file lies in. An in-place `sed`, or a `perl` of plain `s` and `tr` commands, is tried on a
  copy and refused only where a block would change or the try cannot be made. An append (`>>`) and a git discard pass, and so do a
  scratch file under `/tmp` that no repository holds and your own copy of a repository in a scratch folder. A patch is judged by the files it names,
  one the command makes by `git diff`, `sed` over it or not, by what git says that diff takes, unless an earlier git command of the
  line brought another revision: run that one first, in a call of its own. For your own text in that file, the Edit tool always works.
- `block_bounds`: a block opens where `<!-- SOURCE: GM NOTES` stands at the start of a line, spaces before it allowed, and ends at
  the next `<!-- END SOURCE -->`. One with another opening before its closing, or with no closing after it, is left open: it is its
  opening line and the quoted (`>`) lines after it. The marker named in prose opens none, and a Rust source holds none.
- `own_text_outside`: what a session writes stands outside the markers.
- `gm_instruction_escape`: `SOURCE_EDIT_OK`, for a change to a block that the GM told you to make and no other case. In an Edit or
  a Write, `SOURCE_EDIT_OK: <what he told you>` in the new text, where one the replaced text already held does not count; in Bash,
  `SOURCE_EDIT_OK="<what he told you>"` before the command. It is read only where the call would be refused without it.
  The reason is two words or more and eight characters, else the call is refused; the use is recorded.
