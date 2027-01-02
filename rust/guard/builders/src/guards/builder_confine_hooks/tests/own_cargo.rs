// A script that any session runs is refused where its cargo meets neither check of ours that refuses a copy of the tools; a script whose cargo
// meets one and a script only named pass.

use std::path::Path;

use serde_json::json;

use super::super::own_cargo::found;
use super::{put, refusal, world};

// S2124's trial, its compile as it was written.
const TRIAL: &str = "#!/bin/bash\n# RUNS it\nS=$1\nRUSTC_WRAPPER=$S/rustc-yield CARGO_TARGET_DIR=$S/t-$n ~/.cargo/bin/cargo build --release -q --offline \"$@\"; c=$EPOCHREALTIME\n";

// Catches a script that compiles the tools past both checks let through, its refusal naming no way on, or that way refused in turn.
// Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
#[test]
fn a_script_whose_cargo_meets_neither_check_is_refused_naming_one_that_passes() {
    let w = world("own-cargo", &["T06"], "");
    let file = w.base.join("scratch/t.sh");
    let run = format!("bash {}", file.display());
    put(&file, TRIAL);
    // the main session is held to it as a builder is
    let said = w.ask("", "Bash", &json!({ "command": run }), &w.tree);
    let text = refusal(&said).expect("refused");
    assert!(text.contains(&file.display().to_string()), "{text}");
    assert!(text.contains("~/.cargo/bin/cargo build") && text.contains("Call plain `cargo`"));
    let reasoned = format!("BUILDER_CONFINE_OK=\"a stand-in cargo is run\" {run}");
    assert_eq!(refusal(&w.bash(&reasoned)), None);
    put(&file, &TRIAL.replace("~/.cargo/bin/cargo", "cargo"));
    assert_eq!(found(&run, &w.tree), None);
}

// Catches each other way past the checks: the mark of a place held, our wrapper dropped, the path under a name, Python's forms.
// Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
#[test]
fn each_way_past_the_checks_is_found_and_each_cargo_that_meets_one_passes() {
    // written and run by one call, so no file is there
    let judged = |by: &str, text: &str| {
        found(
            &format!("cat > {by} <<'Q'\n{text}\nQ\nbash t.sh; python3 -I t.py"),
            Path::new("/none"),
        )
        .is_some()
    };
    for (text, past) in [
        ("KARO_BUILD_SLOT_HELD=1 cargo build -p karo_gate", true),
        (
            "export KARO_BUILD_SLOT_HELD=\"1\"\ncargo +stable --config a=b -q test --release -p x",
            true,
        ),
        ("KARO_BUILD_SLOT_HELD=1 cargo test -p x -- --release", false),
        (
            "env -u CARGO_BUILD_RUSTC_WRAPPER $HOME/.cargo/bin/cargo b",
            true,
        ),
        (
            "unset X CARGO_BUILD_RUSTC_WRAPPER; /usr/local/bin/cargo run",
            true,
        ),
        (
            "env -i HOME=$HOME \"$HOME/.cargo/bin/cargo\" \\\n  build",
            true,
        ),
        (
            "C=\"$HOME/.cargo/bin/cargo\"\nRUSTC_WRAPPER= \"${C}\" build",
            true,
        ),
        (
            "export RUSTC_WRAPPER=x PATH=$HOME/.cargo/bin:$PATH\ncargo build",
            true,
        ),
        ("RUSTC_WRAPPER=x rustup run stable cargo build", true),
        (
            "~/.cargo/bin/cargo --config build.rustc-wrapper=x build",
            true,
        ),
        (
            "~/.cargo/bin/cargo build --config build.rustc-wrapper=x",
            true,
        ),
        // what meets a check, compiles nothing, or only asks of the names
        ("RUSTC_WRAPPER=x cargo build --release", false),
        ("RUSTC_WRAPPER=x scripts/gates/placed/cargo build", false),
        (
            "RUSTC_WRAPPER=x make scratch-build DIR=d CARGO=\"test\"",
            false,
        ),
        ("~/.cargo/bin/cargo build --release", false),
        ("RUSTC_WRAPPER=x ~/.cargo/bin/cargo metadata", false),
        (
            "RUSTC_WRAPPER=x ~/.cargo/bin/cargo --version; test -e y",
            false,
        ),
        (
            "unset KARO_BUILD_SLOT_HELD RUSTC_WRAPPER\n~/.cargo/bin/cargo build",
            false,
        ),
        ("KARO_BUILD_SLOT_HELD= cargo build", false),
        ("[ -z \"${KARO_BUILD_SLOT_HELD:-}\" ] && cargo build", false),
        (
            "export KARO_BUILD_SLOT_HELD=1\n: cargo test -p x; echo cargo build",
            false,
        ),
        ("env -i ./t; ~/.cargo/bin/cargo build", false),
        ("# RUSTC_WRAPPER=x\n~/.cargo/bin/cargo build", false),
        (
            "cat > a.md <<E\nKARO_BUILD_SLOT_HELD=1 cargo build\nE\n",
            false,
        ),
    ] {
        assert_eq!(judged("t.sh", text), past, "{text}");
    }
    for (text, past) in [
        (
            "env[\"KARO_BUILD_SLOT_HELD\"] = \"1\"\nrun([\"cargo\",\n \"build\"], env=env)",
            true,
        ),
        ("C = home + \"/.cargo/bin/cargo\"", false),
        (
            "C = '/h/.cargo/bin/cargo'\nrun([C, 'build'], env={'RUSTC_WRAPPER': 'x'})",
            true,
        ),
        (
            "s.replace('''KARO_BUILD_SLOT_HELD=1 cargo build''', '')",
            false,
        ),
    ] {
        assert_eq!(judged("t.py", text), past, "{text}");
    }
}

// Catches a script reached otherwise than by its path as the first word, and one that is named and not run.
// Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
#[test]
fn a_script_is_read_wherever_the_call_runs_it_from() {
    let dir = karo_os::tempdir::TempDir::new("own-cargo-run");
    let at = dir.path().display().to_string();
    let plain = "~/.cargo/bin/cargo build\n";
    put(&dir.path().join("t.sh"), TRIAL);
    put(&dir.path().join("plain.sh"), plain);
    put(
        &dir.path().join("outer.sh"),
        "cd \"$(dirname \"$0\")\"\nS=.\nbash $S/t.sh\nbash outer.sh\n",
    );
    put(
        &dir.path().join("lib.sh"),
        &format!("go() {{ {} }}\n", "KARO_BUILD_SLOT_HELD=1 cargo build;"),
    );
    put(&dir.path().join("scripts/gates/karo-gate.sh"), TRIAL);
    for (cmd, past) in [
        (format!("cd {at} && timeout 100 ./t.sh > o 2>&1"), true),
        (format!("S={at}; bash \"$S/t.sh\" 3"), true),
        (format!("cd {at} && bash outer.sh"), true),
        (format!("cd {at} && . lib.sh"), true),
        (format!("nohup {at}/t.sh > o & echo"), true),
        (format!("setsid nice -n 19 {at}/t.sh"), true),
        (format!("if a; then A=1 exec {at}/t.sh; fi"), true),
        (format!("rm -f {at}/t.sh"), false),
        (format!("RUSTC_WRAPPER=x bash {at}/plain.sh"), true),
        (
            format!("S={at}; cat > $S/new <<'E'\n{TRIAL}E\nbash $S/new"),
            true,
        ),
        (
            format!("cat > {at}/t.sh <<'E'\n{plain}E\nbash {at}/t.sh"),
            false,
        ),
        (format!("cat > {at}/new.sh <<'E'\n{TRIAL}E\nls"), false),
        (format!("bash {at}/plain.sh"), false),
        (format!("bash {at}/gone.sh"), false),
        (format!("bash {at}/scripts/gates/karo-gate.sh"), false),
        (format!("sed -n 1,9p {at}/t.sh"), false),
        ("ls".to_owned(), false),
    ] {
        assert_eq!(found(&cmd, Path::new("/none")).is_some(), past, "{cmd}");
    }
}
