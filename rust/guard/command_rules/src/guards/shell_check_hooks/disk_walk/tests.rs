// The whole-disk rule's readings: the searches it refuses, and what it must pass.

use std::path::Path;

use super::{over_known, whole_disk};

fn said(cmd: &str) -> String {
    whole_disk(cmd, Path::new("/karo")).unwrap_or_default()
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_search_over_the_whole_container_is_refused() {
    for cmd in [
        "find / -name \"karo_gate_reviews-*\"",
        "find / -name \"karo_tree_walk-*\" -type f -perm -u+x -mmin -30",
        "find / -not -path '/proc/*' -name x 2>/dev/null",
        "find -L / /karo -name x",
        "find 2> /dev/null / -name x",
        "find // \\( -name a -o -name b \\)",
        "find /* -name x",
        "find / -maxdepth 3 -name x",
        "find / -maxdepth",
        "bfs / -name x",
        "/usr/bin/find / -name x",
        "du -sh /",
        "du -d 1 / | sort -h",
        "du -x --max-depth 1 /",
        "grep -rn pat /",
        "grep -R --include='*.rs' -e pat /",
        "grep --recursive -m 3 pat /etc /",
        "egrep -rA3 pat /",
        "rg pat /",
        "rg --max-depth=3 pat /",
        "rg --files /",
        "rg -- -pat /",
        // where it stands in a command
        "cd /tmp && find / -name x",
        "ls | xargs -n 1 echo; find / -name x | head -1",
        "p=$(find / -name x | head -1); echo $p",
        "echo \"at $(find / -name x)\"",
        "timeout 60 find / -name x",
        "nice -n 19 sudo -u root env A=b find / -name x",
        "for i in 1 2; do find / -name $i; done",
        "if find / -name x; then echo y; fi",
        // the shell standing in the root
        "cd / && find . -name x",
        "cd / && find -name x",
        "cd / && grep -r pat",
        "cd / && (cd /tmp; ls) && du -sh *",
    ] {
        assert!(said(cmd).contains("walks the whole container"), "{cmd}");
    }
    assert!(whole_disk("find . -name x", Path::new("/")).is_some());
    let named = said("timeout 9 bfs / -name x");
    assert!(named.contains("this `bfs` walks"), "{named}");
    assert!(named.contains("~/.cache/l7r-cargo-target/<tree>/debug/deps/<crate>-*"));
}

// Catches a refusal that leaves out a place the refused searches looked for, or prints a doubled brace or a broken line for one.
// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn the_refusal_names_each_place_the_walks_looked_for() {
    let named = said("find / -name lane.jsonl");
    for place in [
        "`~/.cache/l7r-cargo-target/<tree>/{tool,debug}/`",
        "`~/.cache/l7r-tools/good/`",
        "`find /karo/.git -maxdepth 3 -name '<name>'`; the hooks', `~/.claude/guard-log/`",
        "`ls /tmp/claude-*/*/*/tasks/<id>.output`",
        "`make archive-find KEY=<key>`",
        "`/karo/.tooling/{source-archive,page-cache}/<its first 2>/<hash>`",
    ] {
        assert!(named.contains(place), "{place}: {named}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_search_of_a_folder_a_shallow_one_and_a_mention_pass() {
    for cmd in [
        "find /karo/rust -name x",
        "find /tmp -maxdepth 1",
        "find / -maxdepth 2 -name x",
        "find / -maxdepth 1",
        "find . -name x",
        "find -name x",
        "find /karo -path / -prune",
        "find \"$d/\" -name x",
        "du -sh /karo",
        "du -sh",
        "ls /",
        "rg pat",
        "rg -d 1 pat /",
        "rg --max-depth 2 pat /",
        "rg pat /karo",
        "grep pat /",
        "grep -r / docs",
        "grep -r pat",
        "grep -r pat - docs",
        "cat x | grep pat",
        // the shell back out of the root
        "cd / && cd /tmp && find . -name x",
        "(cd / && ls) && find . -name x",
        "cd; find . -name x",
        // a mention
        "echo 'find / -name x'",
        "git commit -m \"no more find / walks\"",
        "git commit -F - <<'EOF'\nfind / -name x\nEOF",
        "grep -n 'find / -name' docs/a.md",
        "ls  # find / -name x",
        "echo find",
        "A=find",
    ] {
        assert_eq!(said(cmd), "", "{cmd}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_pkill_of_a_find_by_its_command_line_is_refused() {
    for cmd in [
        "pkill -f \"find / -name karo\"",
        "pkill -9 -f '^find /'",
        "pkill --signal KILL --full '[f]ind / -name'",
        "pkill -u agent -f find",
    ] {
        assert!(said(cmd).contains("runs `find` as `bfs`"), "{cmd}");
    }
    for cmd in [
        "pkill -f '^bfs / -name x'",
        "pkill -f findutils",
        "pkill find",
        "pkill -f",
        "echo \"pkill -f 'find /'\"",
    ] {
        assert_eq!(said(cmd), "", "{cmd}");
    }
}

// Catches a search refused that could run over the known folders, one run over them with its tests or the rest of its command changed, and
// the same words changed in a text.
// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_find_of_the_root_runs_over_the_known_folders() {
    let over = |cmd: &str| over_known(cmd, Path::new("/karo"));
    let known = "/karo/.git /karo/.tooling /tmp ~/.claude ~/.cache/l7r-tools ~/.cache/l7r-cargo-target -maxdepth 4";
    for (cmd, now) in [
        ("find / -name x", "find @ -name x"),
        (
            "find / -xdev -maxdepth 8 -name x; find /t -maxdepth 8",
            "find @ -xdev -name x; find /t -maxdepth 8",
        ),
        (
            "ls a; find / \\( -name a -o -name b \\) -print 2>/dev/null | head; cat c",
            "ls a; find @ \\( -name a -o -name b \\) -print 2>/dev/null | head; cat c",
        ),
        (
            "p=$(find / -path /proc -prune -o -name x -print); timeout 9 bfs / ! -name y",
            "p=$(find @ -path /proc -prune -o -name x -print); timeout 9 bfs @ ! -name y",
        ),
    ] {
        let (got, told) = over(cmd).unwrap_or_default();
        assert_eq!(got, now.replace('@', known), "{cmd}");
        assert!(whole_disk(&got, Path::new("/karo")).is_none(), "{cmd}");
        assert!(
            told.contains("searched /karo/.git /karo/.tooling /tmp ") && told.contains("4 levels")
        );
    }
    for cmd in [
        "echo 'find / -name x'; find / -name x",
        "find / /karo -name x",
        "find -L / -name x",
        "find /",
        "du -sh /",
        "cd / && find . -name x",
        "find / -name x; grep -rn pat /",
    ] {
        assert!(over(cmd).is_none(), "{cmd}");
    }
}
