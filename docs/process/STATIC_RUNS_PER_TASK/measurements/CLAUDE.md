- The guard log's `static-runs` rows, by rule and by day: the live ones are `~/.claude/guard-log/*.json`, the older ones
  `~/.claude/guard-log/archive/<date>.tar.gz`, about 30 days kept.
- `git log origin/develop`'s subjects opening with a task's id: the tasks landed over the same days. Only the count's own refusal
  names its task, so a share taken from the two is a bound from above, each row taken as a task of its own.
- `third-static` and `static-ok` are the count's rows, `closing-check-foreground` and `foreground-ok` the foreground rule's,
  `decide-before-check` the notice's (`decide-before-closing-checks` before S3375). `closing-checks-bare` and `closing-bare-ok` were the
  rows of a rule S3375 struck.
