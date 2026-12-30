// What a root, a parameter and a test's words bind: the reader on programs that read and write through names.

use super::*;

// A real command, whole: a heredoc's program whose `sub` writes `root+path`, `root` being the module's literal.
const T92: &str = r###"printf '\nmod accept;\n' >> rust/gate/crates/plan/src/plan/record/tests.rs && python3 - <<'EOF'
import re
root='/karo/.clones/karo-backlog/rust/gate/crates/'
def sub(path, old, new, count=1):
    p=root+path; s=open(p).read()
    assert s.count(old)>=1, (path, old)
    s=s.replace(old,new,count); open(p,'w').write(s)
# step 1: the type only, HEAD's behavior kept
sub('plan/src/plan/record.rs', """/// Past the plan-round cap (feature 385 T16)""", """/// What an accept recorded (feature 451 T92): the blocks recorded CLEAR, the tasks whose verdict it now is, and whether its question was
/// the whole plan.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Accepted {
    pub blocks: Vec<String>,
    pub tasks: Vec<String>,
    pub whole: bool,
}

/// Past the plan-round cap (feature 385 T16)""")
sub('plan/src/plan/record.rs', """    when: Option<&str>,
) -> Result<Vec<String>, Stop> {
    let lines = std::fs::read_to_string(spec_dir.join("arbiter.jsonl"))""", """    when: Option<&str>,
) -> Result<Accepted, Stop> {
    let lines = std::fs::read_to_string(spec_dir.join("arbiter.jsonl"))""")
sub('plan/src/plan/record.rs', """    let _ = std::fs::write(spec_dir.join(RECORD), pretty(&out));
    Ok(sorted)
}""", """    let _ = std::fs::write(spec_dir.join(RECORD), pretty(&out));
    Ok(Accepted {
        blocks: sorted,
        tasks: Vec::new(),
        whole: true,
    })
}""")
sub('plan/src/plan.rs', """                Ok(named) => said(format!("arbiter-accept: {} block(s) of {}'s plan recorded CLEAR on {}\\n", named.len(),""", """                Ok(named) => said(format!("arbiter-accept: {} block(s) of {}'s plan recorded CLEAR on {}\\n", named.blocks.len(),""")
sub('plan/src/plan.rs', """pub fn arbiter_accept_listed(dir: &Path, trigger: &str) -> Vec<String> {""", """pub fn arbiter_accept_listed(dir: &Path, trigger: &str) -> Accepted {""")
sub('plan/src/plan.rs', """mod record;\n""", """mod record;\npub use record::Accepted;\n""")
sub('plan/src/plan/record/tests.rs', """    assert_eq!(named, ["## A", "preamble"]);""", """    assert_eq!(named.blocks, ["## A", "preamble"]);""")
sub('plan/src/plan/record/tests.rs', """    assert_eq!(arbiter_accept(&dir, asked, None).unwrap(), ["preamble"]);""", """    assert_eq!(arbiter_accept(&dir, asked, None).unwrap().blocks, ["preamble"]);""")
sub('plan/src/plan/tests.rs', """    assert!(super::arbiter_accept_listed(&root, "t").is_empty());""", """    assert!(super::arbiter_accept_listed(&root, "t").blocks.is_empty());""")
sub('arbiter/src/arbiter.rs', """                named.len()
            );""", """                named.blocks.len()
            );""")
EOF
git -C /karo/.clones/karo-backlog diff --stat -- rust/gate/crates/plan rust/gate/crates/arbiter"###;

// On a real command read as the event log reads it (the walk's program, resolved where it runs), each `sub(..)` call's path is
// placed on the module's `root`. Placed where the shell stands, it would name none of the files written. Make-only's reading,
// which fails closed, names both places.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_parameter_written_onto_a_module_root_is_placed_there() {
    let clone = "/karo/.clones/karo-backlog";
    let walk = crate::tree::walk_judged(T92, Some(clone), "", "/home/x");
    let found = walk
        .targets
        .iter()
        .find_map(|t| t.program.clone().zip(t.path.clone()));
    let (program, dir) = found.unwrap_or_default();
    let got = all_program_names(&program, Some(&dir), true, true, &rs);
    let files = [
        "plan/record.rs",
        "plan.rs",
        "plan/record/tests.rs",
        "plan/tests.rs",
    ];
    let mut want: Vec<String> = files
        .iter()
        .map(|f| format!("{clone}/rust/gate/crates/plan/src/{f}"))
        .collect();
    want.push(format!("{clone}/rust/gate/crates/arbiter/src/arbiter.rs"));
    assert_eq!(got, want);
    let closed = all_program_names(&program, Some(&dir), true, false, &rs);
    let here = format!("{clone}/plan/src/plan.rs");
    let both = closed.contains(&here) && closed.ends_with(&want);
    assert!(both, "{closed:?}");
}

// Each form of a root, a join and a write that the binding reads, placed, and each shape it leaves to the literal's own reading
// (in `/w`, under `placed`): a root the program computes or binds twice, a function defined twice, a `*args` parameter or
// argument, a parameter handed on or rebound to anything but its join, a read, another sink, a shadowed root, an f-string's
// expression, a join that mixes `+` and `/` or uses `//`, a method's call, a call of another function. A write that joins a root
// and literals alone, with no function, is placed as well, and a name in parentheses is the name.
const BINDS: &[(&str, &[&str])] = &[
    ("root='src/'\ndef edit(p, old, new): s=open(root+p).read(); open(root+p,'w').write(s)\nedit('a.rs', 'x', 'y')", &["/w/src/a.rs"]),
    ("root = '/r/'  # the crates\ndef sub(path, old, count=1):\n    p=root+path; s=open(p).read()\n\n    open(p, 'w').write(s)\nsub('b.rs', '')\nsub(path='c.rs', old='')\nx = 1", &["/r/b.rs", "/r/c.rs"]),
    ("R = Path('karo/')\ndef f(path):\n    p = R / path\n    p.write_text('x')\nf('x/b.py')\nf('/abs/d.py')", &["/w/karo/x/b.py", "/abs/d.py"]),
    ("R = pathlib.Path('/k')\ndef f(rel, *, mode):\n    open(os.path.join(R, rel), mode='a').write('x')\nf('e.json', mode=1)", &["/k/e.json"]),
    ("R = \"/r\"\ndef edit(rel, old):\n    p=f\"{R}/{rel}\"; s=open(p).read()\n    open(p,'w').write(s)\nedit('v.html', 'o')", &["/r/v.html"]),
    ("R = '/q'\ndef f(p, s):\n    Path(R, p).write_text(s)\n    (Path(R) / 'sub' / p).write_bytes(s)\n    return (R + '/' + p).write_text(s)\nf('g.rs', '')", &["/q/g.rs", "/q/sub/g.rs"]),
    ("root='t/'\ndef f(p):\n    p = root + p\n    open(p, 'x')\nf('h.rs')", &["/w/t/h.rs"]),
    ("def f(p, /, q): open('src/' + p, 'w'); open(f'{p}', 'w')\nf('i.rs', 1)", &["/w/src/i.rs"]),
    ("R = '/q'\ndef f(p): (R / Path(p)).write_text(s)\nf('j.rs')", &["/q/j.rs"]),
    ("r = pathlib.Path(sys.argv[1])\ndef sub(rel):\n    p = r/rel; p.write_text('x')\nsub('k1.rs')", &["/w/k1.rs"]),
    ("root='a/'\nroot='b/'\ndef f(p): open(root+p,'w')\nf('k2.rs')", &["/w/k2.rs"]),
    ("root='a/'\nfor root in xs: pass\ndef f(p): open(root+p,'w')\nf('k3.rs')", &["/w/k3.rs"]),
    // a root after `;` on a top-level line is a root
    ("x = 1; root = 'a/'\nR = 'a' + 'b'\nQ = Path('a', 'b')\ndef f(p): open(root+p,'w'); open(R+p,'w'); open(Q/p,'w')\nf('k4.rs')", &["/w/a/k4.rs"]),
    ("root='a/'\ndef f(p): open(root+p,'w')\ndef f(p): pass\nf('k5.rs')", &["/w/k5.rs"]),
    ("root='a/'\ndef f(*ps): open(root+ps,'w')\nf('k6.rs')", &["/w/k6.rs"]),
    ("root='a/'\ndef f(p): open(root+p,'w')\nf(*xs, 'k7.rs')", &["/w/k7.rs"]),
    ("root='a/'\ndef f(*, p): open(root+p,'w')\nf('k8.rs')", &["/w/k8.rs"]),
    ("root='a/'\ndef f(p): g(root + p)\nf('k9.rs')", &["/w/k9.rs"]),
    ("root='a/'\ndef f(p):\n    p = p.strip()\n    open(root+p,'w')\nf('l1.rs')", &["/w/l1.rs"]),
    ("root='a/'\ndef f(p):\n    q = root + p\n    q = q + 'x'\n    open(q,'w')\nf('l2.rs')", &["/w/l2.rs"]),
    ("root='a/'\ndef f(p): return open(root+p).read() + open(root+p, 'r').read()\nf('l3.rs')", &["/w/l3.rs"]),
    ("root='a/'\ndef f(p): os.open(root+p, 1); p.write_text(s); a.p.write_text(s); g(root+p).write_text(s)\nf('l4.rs')", &["/w/l4.rs"]),
    ("root='a/'\ndef f(root, p): open(root+p,'w')\nf('x', 'l5.rs')", &["/w/l5.rs"]),
    ("R='/r'\ndef f(p): open(f\"{R}/{p.upper()}\", 'w'); open(f\"{R}}}/{p}\", 'w'); open(f\"{R}/{p}}}\", 'w')\nf('l6.rs')", &["/w/l6.rs"]),
    ("R='/r'\ndef f(p): open(f\"{R}\" + \"{p}\", 'w'); open(f\"\", 'w'); open(fx + p, 'w'); open(f'{R}', 'w')\nf('l7.rs')", &["/w/l7.rs"]),
    ("R='/r'\ndef f(p): open(R + p / 'x', 'w'); open(R // p, 'w'); open((p), 'w'); open(Path(R) / 'x', 'w'); open(R / Path(p, 'b'), 'w')\nf('l8.rs')", &["/w/l8.rs"]),
    ("root='a/'\ndef f(p): open(root+p,'w')\nobj.f('l9.rs'); subf('m1.rs'); f ('a.json', 'x')", &["/w/a/a.json", "/w/l9.rs", "/w/m1.rs"]),
    ("root='a/'\n# def g(p): open(root+p,'w')\ndefine = 1\ndef x\ndef h(p) x\ndef f(p): open(root+p,'w')\ng('m2.rs'); f(", &["/w/m2.rs"]),
    ("root='a/'\ndef f(p): open(", &[]),
    ("def f(p", &[]),
    ("root='a/'\ndef f(p):\n    x = (1,\n2)\n    open(root+p, 'w')\n  \nf('m3.rs')", &["/w/a/m3.rs"]),
    ("root='a/'\nclass C:\n    def f(self, p):\n        open(root+p, 'w')\n    x = 1\nf(None, 'm4.rs')", &["/w/a/m4.rs"]),
    ("root='a/'\ndef f(p): open(root+p, 'w')\nf()\nf(p)\nf(\"it's\", 'x')", &[]),
    ("root='/a/'\ndef f(p): open(root + p, 'w')\nf('$HOME/x.rs'); f('{C}.rs')", &[]),
    ("root='a#b/'\ndef f(p): open(root + p, 'w')\nf('m5.rs')", &[]),
    ("root='/a/'\ndef f(p): open(root + p, 'w')\nf('m6.rs')\nopen('m6.rs', 'w')", &["/a/m6.rs", "/w/m6.rs"]),
    ("root='/a/'\ndef f(p): open(root + p, 'w')\nopen('m7.rs', 'w')\nf('m7.rs')", &["/a/m7.rs", "/w/m7.rs"]),
    ("root='/a/'\ndef f(p, q): open(root + p, 'w'); open(root + q, 'w')\nf('m8.rs', q='m9.rs')", &["/a/m8.rs", "/a/m9.rs"]),
    ("root='/a/'\ndef f(p):\n    \"\"\"open(root + p, 'w')\"\"\"\n    open(root + p, 'w')\nf('n1.rs')", &["/a/n1.rs"]),
    ("root='/a/'\ndef f(p): open(root + p, 'w')\nf('n2.py' 'x')", &["/w/n2.py"]),
    ("root='/c/'\nopen(root+'x1.rs','w').write(s)\n(Path(root) / 'x2.rs').write_text(s)\ns=open(root+'x3.rs').read()", &["/c/x1.rs", "/c/x2.rs"]),
    ("R='/c'\nopen(f\"{R}/x4.rs\", 'w'); open(f\"{R}\", 'w'); open(f\"{Q}/x5.rs\", 'w')", &["/c/x4.rs"]),
    ("root='/c/'\ndef f(root): open(root + 'y.rs', 'w')", &[]),
    ("x = 1\nopen(base + 'z.rs', 'w')", &[]),
    ("root='/c/'\np = root + 'x6.rs'\nopen(p, 'w')\nq = root + 'x7.rs'\nq = 1\nopen(q, 'w')", &["/c/x6.rs"]),
    ("root='/c/'\np = root + 'x8.rs'\ndef f(p): open(p, 'w')", &[]),
    // a top-level name in parentheses is the name
    ("root='/c/'\np = root + 'x9.rs'\n(p).write_text(s)\nq = Path(root, 'y1.rs')\nopen(( (q) ), 'w')", &["/c/x9.rs", "/c/y1.rs"]),
];

// The binding's places, each `BINDS` program read as gate-write and the event log read it. Make-only, which fails closed, names
// every literal where the shell stands too.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_parameter_is_placed_by_each_form_and_fails_open_beside_them() {
    let wrong: Vec<_> = BINDS
        .iter()
        .copied()
        .map(|(body, want)| {
            (
                body,
                all_program_names(body, Some("/w"), true, true, &rs),
                want,
            )
        })
        .filter(|(_, got, want)| got != want)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    let body = BINDS[0].0;
    let closed = all_program_names(body, Some("/w"), true, false, &rs);
    assert_eq!(closed, ["/w/a.rs", "/w/src/a.rs"], "{body}");
    // the first a caller stops at: the bound write, the program's only one under `placed`
    let first = program_names(body, Some("/w"), true, true, &rs);
    assert_eq!(first.as_deref(), Some("/w/src/a.rs"), "{body}");
}

// A hook's path as make-only's guard file reads it in these tests: a `-hooks.sh` or the dispatcher.
fn hook(p: &str) -> bool {
    p.ends_with("-hooks.sh") || p.ends_with("/karo-guard.sh")
}

// A path joined by `/` and read whole, the join's parenthesis followed by `.read_text(` or `.read_bytes(`, is a read: its
// literals and its joined pairs alike, for make-only (which fails closed) and gate-write (`placed`). Without `reads` it is named.
// A write through a join, a join bound to a name, a join opened, a pair read on one line and written on another, and a tuple stay
// writes.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_read_through_a_join_is_a_read() {
    let read = "root = pathlib.Path('/c')\nhook = (root / 'scripts' / 'house-style-hooks.sh').read_text()\n\
                b = (root/\"scripts\"/\"x-hooks.sh\").read_bytes()\nc = pathlib.Path(root / 'scripts' / 'y-hooks.sh').read_text()";
    let closed = all_program_names(read, Some("/w"), true, false, &hook);
    assert!(closed.is_empty(), "{closed:?}");
    let placed = all_program_names(read, Some("/w"), true, true, &hook);
    assert!(placed.is_empty(), "{placed:?}");
    let unread = all_program_names(read, Some("/w"), false, false, &hook);
    let joined = "/w/scripts/house-style-hooks.sh".to_owned();
    assert!(unread.contains(&joined), "{unread:?}");
    let pair = "/w/scripts/a-hooks.sh".to_owned();
    for body in [
        "(root / 'scripts' / 'a-hooks.sh').write_text(s)",
        "p = root / 'scripts' / 'a-hooks.sh'\ns = p.read_text()",
        "f = open(root / 'scripts' / 'a-hooks.sh', 'w')",
        "s = (root / 'scripts' / 'a-hooks.sh').read_text()\n(root / 'scripts' / 'a-hooks.sh').write_text(s)",
        "(pathlib.Path('scripts') / 'a-hooks.sh').write_text(s)",
        "x = (root / 'scripts' / 'a-hooks.sh', 2).read_text()",
        "s = (root / 'scripts' / 'a-hooks.sh'\n).read_text()",
        "s = (root / 'scripts' / 'a-hooks.sh'",
    ] {
        let closed = all_program_names(body, Some("/w"), true, false, &hook);
        assert!(closed.contains(&pair), "{body}: {closed:?}");
    }
}

// A literal in a list bound to a name whose every use is a subprocess's argv (`run(old, ...)`, or an element of what a `for`
// iterates whose variable is only run) is part of a command run, not a file written. The name's text in a string is text. After
// any other use the literal still counts: an element taken, the name in an f-string's placeholder, the name bound again, the list
// grown, the loop's variable written.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn an_argv_list_bound_to_a_name_and_run_is_a_command_run() {
    let ran = "old = ['/c/scripts/hooks/karo-guard.sh', '--only', 'readme-hooks', 'PreToolUse']\n\
               new = ['/k/scripts/hooks/karo-guard.sh', '--only', 'x']\n\
               a = subprocess.run(old, input=d, capture_output=True)\nprint({f'old={k[0]} new={k[1]}': v})\n\
               v = [subprocess.run(g, input=e) for g in (old, new)]\nsubprocess.check_output(new)";
    let closed = all_program_names(ran, Some("/w"), true, false, &hook);
    assert!(closed.is_empty(), "{closed:?}");
    let placed = all_program_names(ran, Some("/w"), true, true, &hook);
    assert!(placed.is_empty(), "{placed:?}");
    let unread = all_program_names(ran, Some("/w"), false, false, &hook);
    assert_eq!(unread.len(), 2, "{unread:?}");
    let list = "old = ['/c/scripts/hooks/karo-guard.sh', '--only']\n";
    for tail in [
        "open(old[0], 'w')",
        "print(f'{old}')\nsubprocess.run(old)",
        "old = ['x']\nsubprocess.run(old)",
        "old.append('y')\nsubprocess.run(old)",
        "subprocess.run(old + ['y'])",
        "for g in (old,):\n    open(g[0], 'w')",
    ] {
        let body = format!("{list}{tail}");
        let closed = all_program_names(&body, Some("/w"), true, false, &hook);
        assert_eq!(closed, ["/c/scripts/hooks/karo-guard.sh"], "{body}");
    }
}

// Would catch: a file named straight in an argv read as data though the program run writes it, as `sed -i` was (S2797); or a word that is
// data to what is run - a hook, a copy's source, a `sed` that prints, a git's argument, a mode's - counted as a file written.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn an_argv_whose_program_writes_the_file_it_names_is_a_write() {
    let named = |body: &str| {
        let closed = all_program_names(body, Some("/w"), true, false, &hook);
        !closed.is_empty()
    };
    let h = "'/c/scripts/hooks/karo-guard.sh'";
    let wrong: Vec<_> = [
        ("run(['sed', '-i', 's/a/b/', H])", true),
        ("run(['sed', '-n', '1p', H])", false),
        ("run(['sed', *flags, 's/a/b/', H])", true),
        (
            "run(['/usr/bin/perl', '-pi', '-e', 's/a/b/', H], check=True)",
            true,
        ),
        ("run(['perl', '-ne', 'print', H])", false),
        ("run(['cp', src, H])", true),
        ("run(['cp', H, d])", false),
        ("run(['cp', src, str(H)])", true),
        ("run(['tee', H if x else 'b'])", true),
        ("run(['truncate', '-s', '0', H,])", true),
        ("run(['rm', '-f', H])", true),
        ("run(['env', 'A=b', 'timeout', '5', 'mv', H, d])", true),
        ("run(['timeout', '5', H, 'pretool'])", false),
        ("run(['env', 'A=b', x + 'c', H])", false),
        ("run(['chmod', '+x', H])", false),
        ("run(['git', 'add', H])", false),
        ("run([tool, '-i', H])", false),
        ("run(['env', H", false),
        // past a wrapper's own options, as the walk reads them
        (
            "run(['timeout', '-k', '5', '10', 'sed', '-i', 's/a/b/', H])",
            true,
        ),
        (
            "run(['timeout', '--signal=KILL', '5', 'sed', '-i', 's/a/b/', H])",
            true,
        ),
        ("run(['env', '-i', 'sed', '-i', 's/a/b/', H])", true),
        ("run(['env', '-u', 'X', 'sed', '-i', 's/a/b/', H])", true),
        ("run(['nice', '-n', '5', 'sed', '-i', 's/a/b/', H])", true),
        ("run(['sudo', '-E', 'sed', '-i', 's/a/b/', H])", true),
        ("run(['stdbuf', '-oL', 'sed', '-i', 's/a/b/', H])", true),
        ("run(['ionice', '-c', '3', 'sed', '-i', 's/a/b/', H])", true),
        ("run(['nice', '-n', '5', 'cat', H])", false),
        (
            "run(['dd', 'if=x', 'of=/c/scripts/hooks/karo-guard.sh'])",
            true,
        ),
        (
            "run(['dd', 'if=/c/scripts/hooks/karo-guard.sh', 'of=/tmp/x'])",
            false,
        ),
        ("run(['dd', H])", false),
        // the list bound to a name, run and tested
        ("c = ['sed', '-i', 's/a/b/', H]\nrun(c)", true),
        ("c = ['cat', H]\nrun(c)", false),
        ("c = ['rm', H]\nfor g in (c, d):\n    run(g)", true),
        ("c = ['rm', H]\nif w in c: pass", false),
        // through a wrapper of the program's own
        (
            "f = lambda *a: run(['sed', '-i', *a])\nf('s/a/b/', H)",
            true,
        ),
        ("f = lambda *a: run(['sed', '-n', *a])\nf('1p', H)", false),
        ("x = 1\nf = lambda *a: run(a)\nf('rm', H)", true),
        ("f = lambda *a: run(a)\nf('cat', H)", false),
    ]
    .iter()
    .filter(|(body, writes)| named(&body.replace('H', h)) != *writes)
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

// Any name with an extension, as gate-write's file test takes a file it does not find.
fn dotted(p: &str) -> bool {
    p.rsplit('/').next().is_some_and(|n| n.contains('.'))
}

// Under `placed` a literal a test reads is text: `'plan.md' in cmd`, `'static.log' not in t`, an element of what an `in` tests
// against (`w in {"e.g", ...}`), of a tuple `endswith` or `startswith` takes, or of a list, tuple or set bound to a name only
// tested or never used. The literals a `for` iterates and writes, directly or through a name, are still named.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
// Asserts HOOK_EVENTS_LOGGED.computed_write_counted.
#[test]
fn a_dotted_word_in_a_test_is_text() {
    let tests = "if 'plan.md' in cmd and 'static.log' not in t: pass\nAB = {\"e.g\", \"i.e\"}\n\
                 if w in {\"e.g\", \"i.e\"}: pass\nif s.endswith(('.log', '.out')): pass\n\
                 sub = [l for l in c if 'subprocess.run' in l]\nif \"gm-request.md\" in path: pass\n\
                 hook = [f for f in rest if f.startswith('src/lib.rs') and not f.endswith( 'x.py')]\nopen('/tmp/o.txt', 'w')";
    let placed = all_program_names(tests, Some("/w"), true, true, &dotted);
    assert_eq!(placed, ["/tmp/o.txt"], "{tests}");
    // make-only counts a tested literal only beside a write of a path the program computes, since the text tested may name where
    // that write lands; in a program that computes none it is text for make-only too
    let closed = all_program_names(tests, Some("/w"), true, false, &dotted);
    assert_eq!(closed, ["/tmp/o.txt"], "{tests}");
    let computed = format!("{tests}\nfor f in fs:\n    open(f, 'w')");
    let closed = all_program_names(&computed, Some("/w"), true, false, &dotted);
    assert!(closed.contains(&"/w/plan.md".to_owned()), "{closed:?}");
    for (body, want) in [
        (
            "for f in ['a.md', 'b.md']:\n    open(f, 'w')",
            &["/w/a.md", "/w/b.md"][..],
        ),
        (
            "AB = {'a.md'}\nfor f in AB:\n    open(f, 'w')",
            &["/w/a.md"],
        ),
        ("x = [open(f, 'w') for f in ['a.md']]", &["/w/a.md"]),
        ("if 'a.md' in s: open('a.md', 'w')", &["/w/a.md"]),
        ("if x[0] in ('a.md', 'b.md'): pass", &[]),
        (
            "for k, v in {'a.md': 1}.items():\n    open(k, 'w')",
            &["/w/a.md"],
        ),
    ] {
        let placed = all_program_names(body, Some("/w"), true, true, &dotted);
        assert_eq!(placed, want, "{body}");
    }
}

// A write of a path the program computes - a name, an f-string, a join holding a name, a method write on a name or on a receiver
// the reader cannot read (`a.b.write_text(s)`), a copy, a move or an extraction, a dotted `open` that writes - is told from a
// literal path, a `Path` of literals, a join of literals, a read, text, and no write. Gate-write counts a directory a program
// names only beside a computed one.
// Asserts HOOK_EVENTS_LOGGED.computed_write_counted.
#[test]
fn a_write_of_a_computed_path_is_told_from_a_literal_one() {
    let shapes = "R = pathlib.Path(\"research\")\np = R / path\np.write_text(t)";
    for body in [
        "p.write_text(s)",
        "p.write_bytes(b)",
        "open(f\"{M}/x\", \"w\")",
        "open(rf'{d}/x', 'w')",
        "open(out, 'w')",
        "open(out, mode='a')",
        "shutil.copy(a, 'karo/')",
        "shutil.copytree('a', d)",
        "os.replace(a, b)",
        "tarfile.open(t).extractall('karo')",
        "io.open(P, \"w\", encoding=\"utf-8\").write(s)",
        "io.open(P, mode='w').write(s)",
        "Path('a.md').open('w').write(s)",
        "(d / 'a.py').write_text('x')",
        "a.b.write_text(s)",
        shapes,
        "for p in pathlib.Path(\"karo\").rglob(\"*.py\"):\n    p.write_text(new)",
    ] {
        let computed = writes_computed(body);
        assert!(computed, "{body}");
    }
    for body in [
        "open('/tmp/o', 'w')",
        "open(r'/tmp/o', 'w')",
        "open(f'/tmp/o', 'wb')",
        "Path('a.md').write_text(s)",
        "pathlib.Path('a.md').write_bytes(b)",
        "(Path('a') / 'b.md').write_text(s)",
        "open(p)",
        "open(p, 'r')",
        "print(open('x').read())",
        "s = '''p.write_text(s)'''",
        "import sys",
        "s = io.open(P, encoding=\"utf-8\").read()",
        "z = gzip.open('/tmp/wax.gz').read()",
        "print(\"shutil.copy(a, b)\")",
    ] {
        let computed = writes_computed(body);
        assert!(!computed, "{body}");
    }
}

// The literals a call hands to a function that writes its parameter are spanned in the program's own text, also past a
// triple-quoted string before them. The function may write the parameter as given (`P`, `Path(P)`, a name bound once to it; a
// bound name in parentheses is the name) or joined onto a root or a literal (`Path(p, 'x')`), and the call may hand the literal
// by position or by keyword. There is no span for a parameter only read, one rebound to anything but its join, one the function
// writes as text, a write with no parameter, or a literal handed to a function that writes nothing.
#[test]
fn a_literal_a_function_writes_as_given_is_spanned() {
    let cases: [(&str, &[&str]); 11] = [
        ("def edit(p):\n    open(p, 'w').write('x')\nedit('a.py')", &["a.py"]),
        ("import pathlib\nx = \"\"\"a b\"\"\"\ndef edit(f, s):\n    pathlib.Path(f).write_text(s)\nedit('b.py', '/tmp/a')", &["b.py"]),
        ("def edit(path, old):\n    n = Path(path)\n    n.write_text(old)\nedit(old='x', path='c.py')", &["c.py"]),
        ("R = Path('karo')\ndef put(path):\n    p = R / path\n    p.write_text('x')\nput('d.py')", &["d.py"]),
        ("def show(p):\n    print(open(p).read())\nshow('e.py')", &[]),
        ("def edit(p):\n    p = p.strip()\n    open(p, 'w')\nedit('f.py')", &[]),
        ("def edit(p):\n    n = Path(p)\n    n = n.parent\n    open(n, 'w')\nedit('g.py')", &[]),
        ("def edit(p, s):\n    open(Path(p, 'x'), 'w').write(s)\nedit('h.py', 'i.py')", &["h.py"]),
        ("root = '/c/'\nopen(root + 'j.rs', 'w')\ndef f(p): pass\nf('k.rs')", &[]),
        ("def f(p, s):\n    n = Path(p); (n).write_text(s)\nf('l.py', 'x')", &["l.py"]),
        ("root = 'a/'\ndef f(p, s):\n    q = root + p\n    ( (q) ).write_text(s)\nf('m.py', 'x')", &["m.py"]),
    ];
    for (body, want) in cases {
        let got: Vec<&str> = bound_literals(body)
            .into_iter()
            .map(|(s, e)| &body[s..e])
            .collect();
        assert_eq!(got, want, "{body}");
    }
}

// What names nothing, for make-only and for gate-write and the event log (`placed`) alike: a directory bound alone to a name only
// read through an f-string or opened to read, a copy's source, an argument of a lambda wrapping a subprocess, and a tempfile's
// affix (for make-only only where the program writes no path it computes). What stays named: such a name written, joined, rebound
// or handed on, a copy's destination, an argument of a lambda that writes, and a literal a tempfile call takes in another keyword
// (`dir='run.d'`).
#[test]
fn t79s_three_names_are_reads() {
    // the names the shapes hold, as the guards' tests take a file: an f-string's text and a mode are no names here
    let names = [
        "/w/fx",
        "/w/scripts",
        "/w/a.py",
        "/w/run.",
        "/w/.json",
        "/w/run.d",
        "/w/.gitignore",
    ];
    let any = |p: &str| names.contains(&p);
    for body in [
        "FX = 'fx'\nd = json.load(open(f\"{FX}/x.json\"))\ne = open(f'{FX}/y.json', 'r').read()\nf = open(FX)",
        "FX = 'fx'\ns = Path(f'{FX}/a.json').read_text()\nprint('FX', f'{1}')",
        "shutil.copytree('scripts', d)\nshutil.copy('a.py', dst)",
        "t = tempfile.mkdtemp(prefix=\"run.\", dir=d)\nu = tempfile.mkstemp(suffix = '.json')",
        "git = lambda *a: subprocess.run(['git', *a], check=True)\ngit('-C', M, 'add', '.gitignore')",
        // a use more than 300 characters into the program, so the text before it is cut to its last 300
        &format!("FX = 'fx'\n{}d = open(f'{{FX}}/x.json').read()", "x = 1\n".repeat(60)),
    ] {
        for placed in [false, true] {
            let got = all_program_names(body, Some("/w"), true, placed, &any);
            assert!(got.is_empty(), "{body} placed={placed}: {got:?}");
        }
    }
    for (body, want) in [
        ("FX = 'fx'\nopen(f'{FX}/x.json', 'w')", "/w/fx"),
        ("FX = 'fx'\nshutil.rmtree(FX)", "/w/fx"),
        ("FX = 'fx'\nprint(1)", "/w/fx"),
        ("FX = 'fx'\nFX = 'b'\nopen(FX)", "/w/fx"),
        ("FX = 'fx' + s\nopen(FX)", "/w/fx"),
        (
            "FX = 'fx'\nd = open(f'{FX}/x.json').read() + f'{FX}'\nput(f'{FX}/y')",
            "/w/fx",
        ),
        ("shutil.copytree(d, 'scripts')", "/w/scripts"),
        ("w = lambda p: open(p, 'w')\nw('a.py')", "/w/a.py"),
        (
            "git = lambda *a: subprocess.run(['git', *a])\ngit = print\ngit('a.py')",
            "/w/a.py",
        ),
        (
            "def git(*a): subprocess.run(['git', *a])\ngit('a.py')",
            "/w/a.py",
        ),
        ("t = mkdtemp(dir='run.d')", "/w/run.d"),
        // a lambda beside a literal in no call: no wrapper reads it
        ("f = lambda: 0\nx = 'a.py'", "/w/a.py"),
    ] {
        let got = all_program_names(body, Some("/w"), true, true, &any);
        assert!(got.contains(&want.to_owned()), "{body}: {got:?}");
    }
}

// A single-quoted string that is not closed ends with its line, and the next line is code again, in both readers. A comment is
// blanked by the mask.
#[test]
fn an_unclosed_string_ends_at_its_line_and_a_comment_is_blank() {
    assert!(super::super::code("x = 'a b\ny = (1)").ends_with("\ny = (1)"));
    assert_eq!(
        super::super::parse::mask("x = 1 # (a)\ny"),
        "x = 1      \ny"
    );
}

// A literal that is an element of the list or tuple a `for` iterates, its variable bound nowhere else and every other use of it
// opened to read or read through `Path`, names nothing, beside a computed write too. Where the variable is written, rebound,
// handed on, never used or in an f-string's placeholder, or the list is wrapped in a call, the literal stays named.
#[test]
fn a_literal_a_for_iterates_only_to_read_is_a_read() {
    const T: &str = "/home/agent/.claude/projects/x.jsonl";
    let any = |p: &str| p == T;
    for body in [
        "for path in [\"/home/agent/.claude/projects/x.jsonl\"]: open(path)\njson.dump(out, open(\"t.json\",\"w\"))",
        "out = []\nfor p in ('/home/agent/.claude/projects/x.jsonl', 'b'):\n    for l in open(p, 'r'):\n        out.append(l)\n    s = Path(p).read_text()\nopen(o, 'w').write(str(out))",
        "rows = [l for p in ['/home/agent/.claude/projects/x.jsonl'] for l in open(p)]\nopen(o, 'w')",
    ] {
        for placed in [false, true] {
            let got = all_program_names(body, Some("/w"), true, placed, &any);
            assert!(got.is_empty(), "{body} placed={placed}: {got:?}");
        }
    }
    for body in [
        "for p in ['/home/agent/.claude/projects/x.jsonl']: open(p, 'w')",
        "for p in ['/home/agent/.claude/projects/x.jsonl']: shutil.rmtree(p)",
        "for p in ['/home/agent/.claude/projects/x.jsonl']: print(1)\nopen(o, 'w')",
        "for p in ['/home/agent/.claude/projects/x.jsonl']: open(p)\np = 'b'\nopen(o, 'w')",
        "for p in ['/home/agent/.claude/projects/x.jsonl']: open(p)\nput(f'{p}.bak')",
        "for p in sorted(['/home/agent/.claude/projects/x.jsonl']): open(p, 'w')",
        "for p in ['/home/agent/.claude/projects/x.jsonl']: open(p)\nfor p in ['c']: open(p, 'w')",
    ] {
        let got = all_program_names(body, Some("/w"), true, true, &any);
        assert!(got.contains(&T.to_owned()), "{body}: {got:?}");
    }
}
