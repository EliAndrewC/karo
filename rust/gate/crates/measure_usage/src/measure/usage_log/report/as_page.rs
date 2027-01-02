// A REPORT AS A PAGE AND A SHORT TEXT, by two templates of `.settings/` ([`template`]): what the commands of such reports do alike. `make promotion-report`,
// `make validation-report` and `make usage-report` are of it; each hands its own values. The page is written, named and kept as that of `make ttt` is ([`super::ttt::page`]).
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::record::args::{parse_with, Spec};
use serde_json::Value;

use super::super::super::events::ts;
use super::super::super::reply;
use super::super::super::shared::{iso_of, since_of};
use super::super::secs;
use super::common_of;
use super::ttt::page;
use crate::Reply;

pub mod template;

// One such report.
pub struct Form {
    // Its make target, which is its word after `karo-gate measure` too.
    pub command: &'static str,
    // The names of its two templates.
    pub page: &'static str,
    pub text: &'static str,
    // What stands before the page's link.
    pub whole: &'static str,
}

// The stretch that `since` and `until` name at `now`.
pub fn span(since: &str, until: &str, now: u64) -> Result<(f64, f64), String> {
    let hi = if until.is_empty() {
        secs(now)
    } else {
        ts(until)?
    };
    let lo = ts(&since_of(since, secs(now))?)?;
    if lo >= hi {
        let (lo, hi) = (iso_of(lo), iso_of(hi));
        return Err(format!("SINCE={lo} is not before its end, {hi}"));
    }
    Ok((lo, hi))
}

// What a report's two templates gave: the text, and what either says of a form that did not read.
type Filled = (String, [Option<String>; 2]);

// Writes the report of `values` on `of` as a page and its text beside it: where the page is, its name, and what was written.
fn filled(
    form: &Form,
    root: &Path,
    common: &Path,
    (of, values): (&str, &Value),
) -> Result<((PathBuf, String), Filled), String> {
    let lane = common.join("karo-lane");
    let (said, of_page) = template::filled(root, &lane, form.page, values)?;
    let (text, of_text) = template::filled(root, &lane, form.text, values)?;
    let dir = page::dirs(root, common).swap_remove(0);
    let forms = page::Forms {
        page: &said,
        text: &text,
    };
    let at = page::put(&dir, (form.command, of), &forms)?;
    Ok((at, (text, [of_page, of_text])))
}

// Writes it as [`write`] does and says nothing: the page's name and its text, which another report takes in.
pub fn part(
    form: &Form,
    root: &Path,
    common: &Path,
    what: (&str, &Value),
) -> Result<(String, String), String> {
    let ((_, name), (text, _)) = filled(form, root, common, what)?;
    Ok((name, text))
}

// Writes the report of `values` on `of` as a page and its text beside it, and says what the command prints: the text down to its first empty
// line, `note` where the caller has one, then where the rest is.
pub fn write(
    form: &Form,
    root: &Path,
    common: &Path,
    what: (&str, &Value),
    note: Option<String>,
) -> Result<String, String> {
    let ((at, name), (text, [of_page, of_text])) = filled(form, root, common, what)?;
    let mut out = format!("{}\n", text.split("\n\n").next().unwrap_or_default());
    for note in [note, of_page, of_text].into_iter().flatten() {
        let _ = writeln!(out, "\n{note}");
    }
    let _ = writeln!(
        out,
        "\nFor a model, never the page: make {} TEXT={name}",
        form.command
    );
    let _ = writeln!(out, "\n{}: {}", form.whole, page::link(&at));
    Ok(out)
}

// The short text kept beside the page `name`.
fn kept(form: &Form, root: &Path, name: &str) -> Result<String, String> {
    let dirs = page::dirs(root, &common_of(root)?);
    let (name, found) = page::kept(&dirs, name);
    let command = form.command;
    let none = || {
        format!(
            "no page `{name}` is kept: make {command} SINCE= prints the name of the one it makes"
        )
    };
    found.ok_or_else(none)
}

// What makes a report in a tree, of the stretch its two words name.
pub type Run<'a> = &'a dyn Fn(&Path, (&str, &str)) -> Result<String, String>;

// The command of `form`: `[--root <tree>] --since <utc> [--until <utc>]`, which `run` answers, or `--text <page>`, or `--check`, what `faults`
// finds wrong with the files of the tree.
pub fn answer(
    form: &Form,
    args: &[String],
    faults: &dyn Fn(&Path) -> Vec<String>,
    run: Run,
) -> Reply {
    let run = |root: &Path, window: (&str, &str), _: &str| run(root, window);
    named(form, args, ("", faults), &run)
}

// What makes a report in a tree, of the stretch its two words name, or of what the last one does.
pub type Named<'a> = &'a dyn Fn(&Path, (&str, &str), &str) -> Result<String, String>;

// [`answer`], of a report that also tells `what`, by the name that `--run` gives.
pub fn named(
    form: &Form,
    args: &[String],
    (what, faults): (&str, &dyn Fn(&Path) -> Vec<String>),
    run: Named,
) -> Reply {
    let command = form.command;
    let [since, until, root, text, name] =
        ["--since", "--until", "--root", "--text", "--run"].map(Spec::value);
    let all = [since, until, root, text, Spec::flag("--check"), name];
    let more = usize::from(!what.is_empty());
    let p = match parse_with(args, &all[..5 + more], 0) {
        Ok(p) => p,
        Err(why) => {
            let one = if more == 1 {
                format!("--run <{what}> | ")
            } else {
                String::new()
            };
            let usage = format!("usage: karo-gate measure {command} [--root <tree>] {one}--since 24h|ISO [--until ISO] | --text <page> | --check\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    let root = Path::new(p.text("--root", "."));
    let said = if p.on("--check") {
        let faults = faults(root);
        if faults.is_empty() {
            Ok(format!("{command}: its two templates read and fill\n"))
        } else {
            Err(faults.join("\n"))
        }
    } else if p.text("--text", "").is_empty() {
        let window = (p.text("--since", "24h"), p.text("--until", ""));
        run(root, window, p.text("--run", ""))
    } else {
        kept(form, root, p.text("--text", ""))
    };
    match said {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(String::new(), format!("{command}: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests {
    // Catches a stretch with no end given not ending now.
    // Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
    #[test]
    fn a_stretch_with_no_end_ends_now() {
        let (lo, hi) = super::span("24h", "", 1_798_707_600).unwrap();
        assert_eq!((hi, hi - lo), (1_798_707_600.0, 86_400.0));
    }
}
