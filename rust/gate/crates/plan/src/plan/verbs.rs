// The verbs that record: a verdict, the approach block, and the door two callers outside run.

use super::*;

pub(super) fn record_verb(words: &[String], root: &Path) -> crate::Reply {
    let dir = match dir_of(&words[1], root, "plan-verdict") {
        Ok(d) => d,
        Err(r) => return r,
    };
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let count = |v: &Value| v["decisions"].as_array().map_or(0, Vec::len);
    let read = if words[0] == "record-second" {
        rule_first::alone::Read::Second
    } else {
        rule_first::alone::Read::First
    };
    let kinds = rule_first::alone::mended::kinds;
    let done = match words[0].as_str() {
        "record" => parse_file(&words[2])
            .and_then(|r| record::record(&dir, &r, &words[4], None))
            .map(|out| {
                format!(
                    "plan-verdict: {} recorded for {name}, outside git ({} decision(s))\n{}",
                    out["verdict"].as_str().unwrap_or(""),
                    count(&out),
                    kinds(&out)
                )
            }),
        "record-task" | "record-task-second" => parse_file(&words[3])
            .and_then(|r| {
                if words[0] == "record-task" {
                    record::record_task(&dir, &words[2], &r, &words[5], None)
                } else {
                    second::record(&dir, &words[2], &r, &words[5])
                }
            })
            .map(|out| {
                format!(
                    "plan-verdict: {} recorded for {name} {} ({} decision(s))\n{}",
                    out["verdict"].as_str().unwrap_or(""),
                    words[2],
                    count(&out),
                    kinds(&out)
                )
            }),
        "record-rule" | "record-second" => parse_file(&words[3])
            .and_then(|r| rule_first::alone::record(&dir, &words[2], &r, &words[5], read))
            .map(|out| {
                let verdict = out["verdict"].as_str().unwrap_or("");
                format!(
                    "plan-verdict: {verdict} recorded for the process rule of {name} {}\n{}",
                    words[2],
                    kinds(&out)
                )
            }),
        _ => parse_file(&words[2])
            .and_then(|r| record::record_blocks(&dir, &r, &words[4], None))
            .map(|got| {
                let mut text = format!(
                    "plan-verdict: {} recorded for {} block(s) of {name}'s plan ({} decision(s))\n{}",
                    got["verdict"].as_str().unwrap_or(""),
                    got["blocks"].as_array().map_or(0, Vec::len),
                    count(&got),
                    kinds(&got)
                );
                for line in got["approach_owed"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    text += line;
                    text.push('\n');
                }
                text
            }),
    };
    done.map_or_else(|stop| stop_reply("plan-verdict", stop), said)
}

// `plan approach withdraw <feature> <task> <trigger>` (`make approach-withdraw`): the owing withdrawn, its reason `APPROACH_WHY` recorded
// by the tool as `DEFER_FORM_OK` is (the guard log and the bypass records), or the refusal.
// PROCESS: TASK_APPROACH_ANSWERED.misfiled_withdrawn
pub(super) fn approach_withdraw(
    words: &[String],
    root: &Path,
    env: defer::Env<'_>,
) -> crate::Reply {
    let why = env("APPROACH_WHY").unwrap_or_default().trim().to_owned();
    if !escape::enough(&why) {
        guard_log("blocked", &why, "APPROACH_WHY-no-reason");
        return fail("approach-withdraw: APPROACH_WHY needs a REASON, not just a value - two words and eight characters: why this owing was charged in error (461 T87)\n", 2);
    }
    let Some(dir) = resolve(&words[1], root) else {
        return fail(
            format!("approach-withdraw: no spec directory for {}\n", words[1]),
            1,
        );
    };
    match approach::withdraw(root, &dir, &words[2], &words[3]) {
        Ok(said_) => {
            let what = format!("{} {}", words[2], words[3]);
            defer::record_as(root, &dir, &what, &why, "approach-withdraw");
            said(said_ + "\n")
        }
        Err(why) => fail(format!("approach-withdraw: refused - {why}\n"), 1),
    }
}

pub(super) fn approach_verb(words: &[String], root: &Path, env: defer::Env<'_>) -> crate::Reply {
    if words.first().map(String::as_str) == Some("withdraw") && words.len() == 4 {
        return approach_withdraw(words, root, env);
    }
    let answer = match (words.first().map(String::as_str), words.len()) {
        (Some("owed"), 3) => {
            let why = resolve(&words[1], root).and_then(|d| approach::refusal(&d, root, &words[2]));
            let code = i32::from(why.is_some());
            crate::stamp::record_for(root, approach::USAGE_LOG_TOOL, if code == 0 { "passed" } else { "refused" });
            return reply(why.map_or(String::new(), |w| w + "\n"), String::new(), code);
        }
        (Some("ruled"), 2) => approach::ruled(root, &words[1], None),
        (Some("owe-in-flight"), 3) => approach::owe_in_flight(root, &words[1], &words[2], None),
        _ => return fail("usage: karo-gate plan approach owed <feature> <task> | ruled <trigger> | owe-in-flight <trigger> <part> | withdraw <feature> <task> <trigger> (APPROACH_WHY=\"<reason>\")\n", 2),
    };
    crate::stamp::record_for(root, approach::USAGE_LOG_TOOL, "passed");
    said(answer.map_or(String::new(), |m| m + "\n"))
}

// `karo-gate plan door bypass-record <root> <place> <why> [range]` is `plan-gate.sh`'s record of a push's `PLAN_REVIEW_OK`, with what the
// gate holds over `range`; `plan door active-task <root>` is the review-round guard's question (`review_round_hooks.rs`). These two callers
// run the binary; `make tick` and `make task-start` ask the plan gate in process.
pub(super) fn door(words: &[String]) -> crate::Reply {
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    match word(0) {
        "bypass-record" => {
            let root = Path::new(word(1));
            let held = words
                .get(4)
                .map(|range| Value::from(push_holds(root, range, environment("KARO_LANE_BATCH").as_deref())));
            bypass_record(root, word(2), word(3), held, None);
            said("")
        }
        "active-task" => {
            let (dir, task) = task::active_task(Path::new(word(1)));
            said(format!(
                "{}\n",
                json!([dir.map(|d| d.display().to_string()), task])
            ))
        }
        _ => fail(
            "usage: karo-gate plan door bypass-record <root> <place> <why> [range] | active-task <root>\n",
            2,
        ),
    }
}
