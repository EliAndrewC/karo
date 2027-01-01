// A BUILDER STARTS NO ESTIMATE OF A SUITE (535 T40): `make expected-suites SUITE=<suite>` has two agents estimate the suite and writes its lines
// of `tests/hooks/expected-suites.tsv` anew, so a builder that typed it to read one suite's bar moved that bar. `READ=<suite>` only reads. Who
// asks decides and not the tree, for the session runs the estimate in a builder's tree for a new suite (535 T29). A `SUITE` exported on a line
// of its own is not read here.

use karo_base::make::{values_for_real, DIRS, POS};
use karo_text::regex::Lazy;
use karo_text::shape::{strip_heredocs, strip_quotes};

const TARGET: &str = "expected-suites";

// The script's own form, which the target runs.
static SCRIPT: Lazy = Lazy::new(
    |t| t.contains("expected-suites.sh"),
    || {
        let pattern = format!(r"{POS}(?:bash\s+)?{DIRS}expected-suites\.sh\s+ask((?:\s+[\w.-]+)*)");
        karo_text::regex::build(&pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
    },
);

// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
// The suites whose estimate `cmd` starts, as it names them; None where it starts none.
pub(crate) fn asked(cmd: &str) -> Option<String> {
    let suites = values_for_real(cmd, TARGET, "SUITE").into_iter();
    let read = values_for_real(cmd, TARGET, "READ");
    let given = |v: &Option<String>| v.as_ref().is_some_and(|v| !v.trim().is_empty());
    let made = suites.zip(read).find(|(s, r)| given(s) && !given(r));
    made.and_then(|(suite, _)| suite).or_else(|| {
        let clean = strip_quotes(&strip_heredocs(cmd));
        let found = SCRIPT.captures(&clean)?;
        Some(found.get(1)?.as_str().trim().to_owned())
    })
}

// The refusal of an estimate of `suites`, with the command that only reads them.
pub(crate) fn refusal(suites: &str) -> String {
    // `new` and no name are the suites with no line, which the whole table lists last
    let read = match suites {
        "" | "new" => format!("make {TARGET}"),
        named => format!("make {TARGET} READ=\"{named}\""),
    };
    format!(
        "BLOCKED (builder-confine): this starts two agents, which a builder may not, and writes the suite's expected time anew. To read it: `{read}`. Where a new suite or a new kind of case needs its lines, report `NOT met` and ask the session to run `make {TARGET} SUITE=<suite>` in your tree. A trial with a stand-in for claude: {}=\"<reason: 2+ words, 8+ characters>\" in the command.",
        super::TOKEN
    )
}
