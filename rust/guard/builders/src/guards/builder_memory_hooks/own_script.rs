// The way out for an agent whose own python or node script met the bound of `scripts/gates/placed/own-script`: the interpreter's error says
// that memory ran out, not that a bound did, nor how the same is read in less.

use serde_json::Value;

use karo_base::state::field;

// How a line opens in which each says that it was refused memory: python, node's heap, and a buffer of node's. A text that only names the
// error, a traceback's own line of code among them, has it elsewhere.
const SAID: [&str; 3] = [
    "MemoryError",
    "FATAL ERROR: ",
    "RangeError: Array buffer allocation failed",
];

// PROCESS: MEMORY_BOUGHT_WITH_TIME.own_script_bounded
pub(super) fn bounded(input: &Value) -> Option<String> {
    let command = input
        .get("tool_input")
        .map_or("", |given| field(given, "command"));
    if !["python", "node"].iter().any(|p| command.contains(p)) {
        return None;
    }
    let printed = crate::guards::last_run_hooks::red::printed(input);
    let met = |line: &str| SAID.iter().any(|s| line.starts_with(s));
    printed.lines().any(met).then(|| {
        "own-script: your script met the 1 GiB of memory a script of your own may hold, so that it cannot stop every container. Read by lines \
         (`for line in open(f)`, never `read()`, `readlines()` or a list of every record), keeping only what you count. What was said in the \
         sessions' transcripts: `make words-said PATTERN='<regex>' SINCE=<ISO UTC> [GM=1]`; the commands run there: `make bash-calls`."
            .to_owned()
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::decide;
    use karo_hooks::protocol::{Answer, Event};
    use karo_os::session::Session;

    // What is said after `command` ended with `given` of its output, in a session that holds no builder's tree.
    fn told(command: &str, given: &serde_json::Value) -> Vec<String> {
        karo_os::log::quiet();
        let mut input = json!({"tool_name": "Bash", "tool_input": {"command": command}});
        input
            .as_object_mut()
            .unwrap()
            .extend(given.as_object().unwrap().clone());
        let e = Event {
            name: "PostToolUse".to_owned(),
            input,
        };
        decide(&e, &Session::from_input(&e.input))
            .into_iter()
            .filter_map(|a| match a {
                Answer::Notice(text) => Some(text),
                _ => None,
            })
            .collect()
    }

    // Catches an agent left with a bare error and trying the same again, and one told so of an error it only read about.
    // Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
    #[test]
    fn a_script_that_met_its_bound_is_told_the_way_by_lines() {
        let python = "Traceback (most recent call last):\n  x = f.read()\nMemoryError\n";
        for (command, given) in [
            ("python3 - <<E", json!({"error": python})),
            (
                "python3 x.py || true",
                json!({"tool_response": {"stderr": python}}),
            ),
            (
                "node -e 1",
                json!({"error": "FATAL ERROR: Reached heap limit Allocation failed - JavaScript heap out of memory"}),
            ),
            (
                "node -e 1",
                json!({"error": "RangeError: Array buffer allocation failed"}),
            ),
        ] {
            let said = told(command, &given);
            assert_eq!(said.len(), 1, "{command}");
            assert!(said[0].contains("for line in open(f)") && said[0].contains("make words-said"));
        }
        assert!(told("cat notes", &json!({"tool_response": {"stdout": python}})).is_empty());
        let named = json!({"tool_response": {"stdout": "    if q.startswith('MemoryError') or 1:\nerror: JavaScript heap out of memory"}});
        assert!(told("python3 x.py", &named).is_empty());
    }
}
