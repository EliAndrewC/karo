# Which pages for the GM have a text form for models (S3380, 2026-12-31)

`bash both-forms.sh 2026-12-24T00:00:00Z`, before the change landed: every page under `karo-ttt-pages` and every `.settings/**/*.html.jinja` read.
What it printed is in `before.txt`.

Past cases: of the 80 pages that stand, 32 have no text form, all of `make ttt`, made from 2026-12-30T00:38Z to 15:33Z, before S3116 gave it one; `put`
would have refused each, its condition being that the text is empty. The other 48 have one (27 in a `.txt`, 21 in a `-source.txt`) and pass. This is read
from the files that stand beside each page, not from running `put` on them again.

The pages made for the GM, found by `git grep` for `.html"`, `<html` and `file://` in `rust/`, `scripts/` and `.settings/` and by a listing of the
shared git directory:

| page | who reads it | under the rule |
|---|---|---|
| `make ttt`, `karo-ttt-pages/` | the GM; a model reads `TEXT=` | yes, both forms before this work |
| `make promotion-report`, the same folder | the GM; a model reads `TEXT=` | yes, both forms before this work |
| `make validation-report` (F534.T09), `make usage-report` (S3379) | not built yet | yes, by the function they are to write their page with |
| the queue page, `karo-queue-page/index.html` | the GM; sessions opened it to edit it (`make bash-calls PATTERN=karo-queue-page`, since 2026-12-21, the newest six read) | no: no program of the tree makes it yet (S2252), and none was seen reading it for its figures |
| the pace pages, `karo-lane/pace-*.md` | the agent `pace-look` | no: written for a model, as markdown, with no page for the GM |
| `docs/generated/make-targets.html` | the GM; a model asks `make help` | no: a list of commands, no report |
