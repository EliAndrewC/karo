// The Python literal reader by its own tests. The suites of make-only and gate-write judge it through their guards.

use std::path::Path;
use std::process::Command;

use super::{all_program_names, bound_literals, program_names, without_text, writes_computed};

mod bound;

// The variable naming the program a child run reads, as `tree/tests/builds.rs` has one for a command.
const CHILD: &str = "KARO_PROGRAM_BUILDS_OF";

// Each program and how many of the reader's patterns it builds, read as the event log reads it: every name, in the crate's
// directory, each an existing file. Here only a literal that names a file and stands in `open(` or `Path(` builds any, two for
// each: the pattern for the text before it and the one for the text after. All the rest is read by plain code and builds none: a
// program whose literals name no file or one only assigned, a `/` or a `join(` that joins no two literals, a triple-quoted text,
// a joined path, a function's calls, an argv list bound and run, and a literal a test reads.
const BUILDS: &[(&str, usize)] = &[
    ("s = (root / 'src' / 'lib.rs').read_text()", 0),
    ("old = ['Cargo.toml', '-x']\nsubprocess.run(old)", 0),
    ("if 'Cargo.toml' in s: pass", 0),
    ("print(1)", 0),
    ("print('def f(p):')", 0),
    (
        "root='src/'\ndef sub(p): open(root+p,'w').write('x')\nsub('lib.rs')",
        0,
    ),
    ("root='src/'\nopen(root+'lib.rs','w').write('x')", 0),
    ("import json\nprint(json.dumps({'k': 1}))", 0),
    (
        "print('/'.join(x).split('/'), a + '/' + b, p.join(\"read.sh\"))",
        0,
    ),
    ("p='nofile.rs'; s=open(p).read()\nopen(p,'w').write(s)", 0),
    (
        "p='Cargo.toml'; s=open(p).read()\nopen(p,'w').write(s.replace('a', 'b'))",
        2,
    ),
    ("open('Cargo.toml', 'w').write(s)", 2),
    ("Path('Cargo.toml').write_text(s)", 2),
    ("(Path('src') / 'lib.rs').write_text(s)", 0),
    ("s = \"\"\"x\"\"\"\nopen('Cargo.toml', 'w').write(s)", 2),
];

// A hook event is a process of its own and a pattern is built on its first use in it, so a program must build only the patterns
// its own text reaches.
#[test]
fn a_program_builds_only_the_patterns_it_reaches() {
    let dir = env!("CARGO_MANIFEST_DIR");
    if let Some(body) = std::env::var_os(CHILD) {
        let names = all_program_names(&body.to_string_lossy(), Some(dir), true, true, &|p| {
            Path::new(p).is_file()
        });
        let built = karo_text::regex::BUILT.lock().unwrap().clone();
        println!("T96 built {}", serde_json::to_string(&built).unwrap());
        println!("T96 names {}", serde_json::to_string(&names).unwrap());
        return;
    }
    for &(body, want) in BUILDS {
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tree::program::tests::a_program_builds_only_the_patterns_it_reaches",
                "--nocapture",
            ])
            .env(CHILD, body)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        let read = |key: &str| -> Vec<String> {
            let line = said.lines().find_map(|l| l.strip_prefix(key));
            assert!(line.is_some(), "{body}: the child said {said}");
            serde_json::from_str(line.unwrap_or_default()).unwrap()
        };
        let built = read("T96 built ");
        assert_eq!(built.len(), want, "{body} built {built:#?}");
        // what it names is what the reader names in this process
        let names = all_program_names(body, Some(dir), true, true, &|p| Path::new(p).is_file());
        assert_eq!(read("T96 names "), names, "{body}");
    }
}

fn rs(p: &str) -> bool {
    matches!(
        Path::new(p).extension().and_then(|e| e.to_str()),
        Some("rs" | "json" | "py" | "html")
    )
}

// Every name once, in order - each single literal, then each joined pair - and the first alone.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn every_name_once_in_order_and_the_first() {
    let body =
        "p='a.rs'; open(p,'w')\nopen('a.rs', 'a')\nq = 'b.rs'\nos.path.join('dev', 'x.json')";
    assert_eq!(
        all_program_names(body, Some("/w"), true, false, &rs),
        ["/w/a.rs", "/w/b.rs", "/w/x.json", "/w/dev/x.json"]
    );
    assert_eq!(
        program_names(body, Some("/w"), true, false, &rs).as_deref(),
        Some("/w/a.rs")
    );
    // a hit the joined pairs alone give
    let joined = "(Path('dev') / 'y.json').write_text(s)";
    assert_eq!(
        program_names(joined, Some("/w"), true, true, &|p| p
            .ends_with("dev/y.json"))
        .as_deref(),
        Some("/w/dev/y.json")
    );
    assert_eq!(program_names("print(1)", Some("/w"), true, true, &rs), None);
}

// A literal every use of which is a read names nothing with `reads`; every one of them does without.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_literal_only_read_names_nothing() {
    let body = "open('r1.rs')\nopen('r2.rs', 'r')\nPath('r3.rs').read_text()\nrun(['x', 'r4.rs'])\nd = {'file_path': 'r5.rs'}\n\
                spec_from_file_location('m', 'r6.rs')\nopen('w.rs', 'w')";
    assert_eq!(
        all_program_names(body, Some("/w"), true, true, &rs),
        ["/w/w.rs"]
    );
    assert_eq!(
        all_program_names(body, Some("/w"), false, false, &rs).len(),
        7
    );
    // past the windows' 200 and 300 characters of context, each read from its own start
    let long = format!("{}open('r.rs')\nopen('w2.rs', 'w')", "x = 1\n".repeat(60));
    assert_eq!(
        all_program_names(&long, Some("/w"), true, true, &rs),
        ["/w/w2.rs"]
    );
}

// `placed` takes a literal that is a path where the shell stands: not an f-string's placeholder, not a tail on a computed base or a
// string method's text; a shell variable's text is never one; an absolute literal is itself, a relative one with no directory under
// `/`; triple-quoted text names nothing.
#[test]
fn placed_takes_a_literal_that_is_a_path_where_the_shell_stands() {
    let body = "open('{C}/x.py', 'w')\nopen(R + '/y.html', 'w')\ns.replace('z.rs', 'q')\nopen('$HOME/v.rs', 'w')";
    assert!(all_program_names(body, Some("/w"), true, true, &rs).is_empty());
    assert_eq!(
        all_program_names(body, Some("/w"), true, false, &rs),
        ["/w/{C}/x.py", "/y.html", "/w/z.rs"]
    );
    assert_eq!(
        all_program_names(
            "open('/abs/f.rs', 'w'); open('g.rs', 'w')",
            None,
            true,
            true,
            &rs
        ),
        // a relative literal with no directory is resolved under `/`, and `normpath` keeps two leading slashes, as Python's does
        ["/abs/f.rs", "//g.rs"]
    );
    assert!(all_program_names(
        "x = \"\"\"open('t.rs', 'w')\"\"\"",
        Some("/w"),
        true,
        false,
        &rs
    )
    .is_empty());
    // a joined pair whose second part is absolute is no path under the first: it lands where it names
    assert_eq!(
        all_program_names("(Path('a') / '/b.rs').touch()", Some("/w"), true, true, &rs),
        ["/b.rs"]
    );
}

// A joined pair whose first literal is itself a tail on a base the program computes (`home / '.claude' / 'settings.json'`,
// `Path(home, '.claude') / 'settings.json'`) lands under that base, not where the shell stands. So `placed` names nothing for it,
// as for a single tail, while make-only, which fails closed, still counts it by name. A pair rooted on a literal, or standing
// first, is named.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_pair_joined_onto_a_computed_root_is_unplaced() {
    for body in [
        "home = Path.home()\np = home / '.claude' / 'settings.json'\np.write_text(s)",
        "p = Path(home, '.claude') / 'settings.json'\np.write_text(s)",
        "p = d / 'a' / 'b.rs'\nopen(p, 'w')",
    ] {
        let placed = all_program_names(body, Some("/w"), true, true, &rs);
        assert!(placed.is_empty(), "{body}: {placed:?}");
        let closed = all_program_names(body, Some("/w"), true, false, &rs);
        assert!(closed.len() >= 2, "{body}: {closed:?}");
    }
    let rooted = "(Path('dev') / 'y.json').write_text(s)\nopen(os.path.join('a', 'b.rs'), 'w')";
    assert_eq!(
        all_program_names(rooted, Some("/w"), true, true, &rs),
        ["/w/dev/y.json", "/w/a/b.rs"]
    );
}

// Make-only, which fails closed, judges a pair, or a tail, joined onto a root by what that root is bound to. A temporary
// directory the program makes (`tempfile.mkdtemp()`, `gettempdir()`, `with TemporaryDirectory() as d`, through `Path(..)` and
// names bound once) is scratch, and a path on it names nothing. The home (`Path.home()`), a parameter, a root computed from the
// repository, a name bound twice or shadowed by a parameter, and a temporary directory made in a `dir=` of its own are all
// counted by name.
#[test]
fn a_join_onto_a_temporary_directory_names_nothing_for_make_only() {
    let settings = |p: &str| p.ends_with("/.claude/settings.json") || p.ends_with("/Makefile");
    let closed = |body: &str| all_program_names(body, Some("/w"), true, false, &settings);
    for body in [
        "import tempfile\nd = tempfile.mkdtemp()\n(Path(d) / '.claude' / 'settings.json').write_text(s)",
        "with tempfile.TemporaryDirectory(prefix='t-') as d:\n    p = Path(d) / '.claude' / 'settings.json'\n    p.write_text(s)",
        "t = Path(tempfile.gettempdir())\nr = t\np = r / '.claude' / 'settings.json'\np.write_text(s)",
        "from tempfile import mkdtemp\np = Path(mkdtemp()) / '.claude' / 'settings.json'\np.write_text(s)",
        "d = tempfile.mkdtemp()\np = Path(d, '.claude') / 'settings.json'\np.write_text(s)",
        "with open(x) as f, TemporaryDirectory() as d: (Path(d) / 'a' / 'Makefile').write_text(s)",
        "d = tempfile.mkdtemp(); (pathlib.Path(d) / 'Makefile').write_text(s)",
        "d = tempfile.mkdtemp()\np = Path(d, str(1), '.claude') / 'settings.json'\np.write_text(s)",
        "d = tempfile.mkdtemp()\nopen(os.path.join(d, 'a', 'Makefile'), 'w')",
    ] {
        assert_eq!(closed(body), Vec::<String>::new(), "{body}");
    }
    for body in [
        "home = Path.home()\np = home / '.claude' / 'settings.json'\np.write_text(s)",
        "def install(home):\n    (home / '.claude' / 'settings.json').write_text(s)",
        "ROOT = Path(__file__).resolve().parents[2]\n(ROOT / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\nd = os.getcwd()\n(Path(d) / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\ndef f(d):\n    (Path(d) / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp(dir='.')\n(Path(d) / '.claude' / 'settings.json').write_text(s)",
        "with tempfile.TemporaryFile() as d: (Path(d) / '.claude' / 'settings.json').write_text(s)",
        "for d in [tempfile.mkdtemp()]: (Path(d) / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\n(Path(d).parent / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\n(Path(d)/x/ '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\n(Path(*d) / '.claude' / 'settings.json').write_text(s)",
        "x = f(tempfile.mkdtemp(), '.claude') / 'settings.json'\nx.write_text(s)",
        "a = tempfile.mkdtemp()\nb = a\nc = b\ne = c\n(Path(e) / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\nopen(os.path.join('.claude', 'settings.json'), 'w')",
        "d = tempfile.mkdtemp()\nx = [d, '.claude' / 'settings.json']",
        "d = tempfile.mkdtemp()\nx = {} / '.claude' / 'settings.json'",
        // a comma at the top level, no bracket open before it: no call's argument
        "d = tempfile.mkdtemp()\nx = d, '.claude' / 'settings.json'",
        "d = tempfile.mkdtemp()\nx = d) / '.claude' / 'settings.json'",
        "d = tempfile.mkdtemp('x')\n(Path(d) / '.claude' / 'settings.json').write_text(s)",
    ] {
        assert_eq!(closed(body), ["/w/.claude/settings.json"], "{body}");
    }
    // an absolute part drops the root, in pathlib and `os.path.join` alike, so the write lands on the guard file itself
    for body in [
        "d = tempfile.mkdtemp()\n(Path(d) / '/w/.claude/settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\n(Path(d) / '/w/.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\nPath(d, '/w/.claude/settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\nopen(os.path.join(d, '/w/.claude/settings.json'), 'w')",
        "d = tempfile.mkdtemp()\nPath(d, '/w', 'Makefile').write_text(s)",
        "d = tempfile.mkdtemp()\nopen(os.path.join(d, '/w', 'Makefile'), 'w')",
    ] {
        let (named, at) = (closed(body), body.contains("Makefile"));
        let want = if at {
            "/w/Makefile"
        } else {
            "/w/.claude/settings.json"
        };
        assert_eq!(named, [want], "{body}");
    }
}

// A path built of three or more literals is named whole: each literal joined by `/` to the next, and each literal argument of a
// `join(` to the next, also past an absolute or computed head. An absolute part starts the path again, as pathlib and
// `os.path.join` drop what stands before one, and an absolute head lands where it names, whatever its root.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_path_of_three_or_more_literals_is_named_whole() {
    let settings = |p: &str| p.ends_with("/.claude/settings.json");
    let closed = |body: &str| all_program_names(body, Some("/x"), true, false, &settings);
    for body in [
        "(Path(x) / '/w' / '.claude' / 'settings.json').write_text(s)",
        "open(os.path.join(x, '/w/.claude', 'settings.json'), 'w')",
        "open(os.path.join(x, '/w', '.claude', 'settings.json'), 'w')",
        "open(os.path.join(x, 'a', '/w', '.claude', 'settings.json'), 'w')",
        "d = tempfile.mkdtemp()\n(Path(d) / '/w' / '.claude' / 'settings.json').write_text(s)",
        "d = tempfile.mkdtemp()\nopen(os.path.join(d, '/w', '.claude', 'settings.json'), 'w')",
    ] {
        assert_eq!(closed(body), ["/w/.claude/settings.json"], "{body}");
    }
    let placed = |body: &str| all_program_names(body, Some("/w"), true, true, &rs);
    assert_eq!(
        placed("(Path('a') / 'b' / 'c.rs').write_text(s)"),
        ["/w/a/b/c.rs"]
    );
    assert_eq!(
        placed("open(os.path.join('a', 'b', 'c.rs'), 'w')"),
        ["/w/a/b/c.rs"]
    );
    // an absolute part past the first: the path starts again there, wherever the first stands
    assert_eq!(placed("(Path('a') / '/k' / 'c.rs').touch()"), ["/k/c.rs"]);
    assert_eq!(placed("(Path(x) / '/k' / 'c.rs').touch()"), ["/k/c.rs"]);
    assert_eq!(
        placed("(Path(x) / 'a' / '/k' / 'c.rs').touch()"),
        ["/k/c.rs"]
    );
    // a computed head still leaves a relative path unplaced, and a literal between two arguments that are not literals joins none
    assert!(placed("open(os.path.join(x, 'a', 'c.rs'), 'w')").is_empty());
    assert_eq!(
        all_program_names(
            "os.path.join('a', f('b'), 'c.rs')",
            Some("/w"),
            true,
            false,
            &rs
        ),
        ["/w/c.rs"]
    );
}

// A single absolute literal joined onto a base by `/`, or as a later argument of `Path(` or `join(`, lands where it names, since
// pathlib and `os.path.join` drop what stands before it. So `placed` names it whatever the base. After `+`, a string's
// concatenation (`R + '/x.html'`), it is a tail on a base the reader cannot see, and a relative tail names nothing either.
#[test]
fn an_absolute_literal_joined_onto_a_base_lands_where_it_names() {
    let placed = |body: &str| all_program_names(body, Some("/w"), true, true, &rs);
    for (body, want) in [
        ("(Path('a') / '/b.rs').touch()", "/b.rs"),
        (
            "(Path(x) / '/w/Makefile.rs').write_text(s)",
            "/w/Makefile.rs",
        ),
        ("p = d /\n  '/k/c.rs'\nopen(p, 'w')", "/k/c.rs"),
        ("open(os.path.join(x, '/k/c.rs'), 'w')", "/k/c.rs"),
        ("Path(x, '/k/c.rs').touch()", "/k/c.rs"),
    ] {
        assert_eq!(placed(body), [want], "{body}");
    }
    for body in [
        "open(R + '/k/c.rs', 'w')",
        "(Path(x) / 'c.rs').touch()",
        "open(os.path.join(x, 'c.rs'), 'w')",
    ] {
        assert!(placed(body).is_empty(), "{body}");
    }
}

// Programs holding each shape the reader's patterns read, and their near misses, with Unicode whitespace where `\s` stands.
const SHAPES: [&str; 10] = [
    "x.split('/'); '/'.join(p); a + '/' + b; p.join(\"read.sh\"); join('a'); join( 'a'\u{3000}, 'b'); 'a'/\"b\"; '' / 'b'; 'a' / ''; 'a b' / 'c'; join('a' 'b',",
    "x = os.path.join('dev', 'x.json')\n(Path('a') / 'b.rs').touch(); y = d / 'c.rs'; z = R + '/y.html'\njoin(  \"a\" ,'b') ; '\\n'.join(l)",
    "f == 'SOURCES.html' or f != \"x\"\nPath(RESEARCH_DIR, 'S.html'); os.path.join(base,\n  'k.rs')\nPath(a, b)('c'); g = 'd' ) \t/\n 'e'",
    "re.findall(r'summary.only', s); f.endswith('.html'); s.replace('a', 'b'); s.rstrip(u'x'); x.rsplit(b'y'); re.sub_2(\"z\"",
    "open('r1.rs')\nopen( 'r2.rs' , mode = 'rb' )\nPath('r3.rs') . read_bytes()\nsubprocess.run(['x', 'r4.rs'])\nPopen(\n  ['y', 'r5.rs'])",
    "d = {'file_path': 'r5.rs'}\nspec_from_file_location('m', 'r6.rs')\nopen('w.rs', 'w')\nshutil.copy('a.rs', 'b.rs'); os.remove('c.rs')",
    "x = \"\"\"open('t.rs', 'w')\"\"\"\ny = '''z \\''' q'''\nrun([a[0], 'v.rs']) ; check_output( [\n'w.rs'])",
    "open(\u{3000}'a.rs'\u{a0})\nPath(\u{2028}'b.rs'\u{85}).read_text()\nd[\"k-1\"]:\u{2003}'c.rs'\ns.strip(\u{a0}'d') + \u{3000}'e.rs'",
    "p='Cargo.toml'; s=open(p).read()\nopen(p,'w').write(s.replace('a', 'b'))\nPath('x.rs').write_text(s)",
    "json.dump(x, open('o.json', 'w')); f.write(\"q\"); os.open('z'); a.re.x('y'); re .y('z'); re.x y('w'); g(h), i('j')",
];

// Each gate is a necessary condition: wherever its pattern matches - on the prefixes and suffixes of `SHAPES`, the windows the
// scans ask of them - the gated pattern matches too, and it answers alike where its pattern does not.
#[test]
fn each_gate_passes_wherever_its_pattern_matches() {
    use super::{
        ARGV_BEFORE, OPEN_AFTER, OPEN_BEFORE, PATH_AFTER, PATH_BEFORE, SPEC_BEFORE, TAIL_BEFORE,
        VALUE_BEFORE,
    };
    let gated = [
        (&OPEN_BEFORE, "open("),
        (&OPEN_AFTER, ")"),
        (&PATH_BEFORE, "Path("),
        (&PATH_AFTER, ")"),
        (&ARGV_BEFORE, "["),
        (&VALUE_BEFORE, ":"),
        (&SPEC_BEFORE, "spec_from_file_location(,"),
        (&TAIL_BEFORE, "/"),
    ];
    let mut matched = vec![0_usize; gated.len()];
    for body in SHAPES {
        // a word is cut at its ends and past its first letter alone: a cut further in reads as that one does
        let mut inside = 0;
        let deep = |c: char| {
            inside = if c.is_alphanumeric() { inside + 1 } else { 0 };
            inside > 2
        };
        let marks: Vec<(usize, char)> = body.char_indices().collect();
        let deep: Vec<bool> = marks.iter().map(|m| m.1).map(deep).collect();
        let cuts = marks.iter().zip(deep).filter(|(_, deep)| !deep);
        let cuts = cuts.map(|((i, _), _)| *i).chain([body.len()]);
        for text in cuts.flat_map(|i| [&body[..i], &body[i..]]) {
            for (n, (lazy, witness)) in gated.iter().enumerate() {
                let raw = lazy.on(witness).unwrap().is_match(text).unwrap();
                assert_eq!(lazy.is_match(text), raw, "pattern {n} on {text:?}");
                matched[n] += usize::from(raw);
            }
        }
    }
    // every pattern matched somewhere, so each gate was asked where it must pass
    assert!(matched.iter().all(|&m| m > 0), "{matched:?}");
}

// The plain read of a program's literals answers as the pattern `(['"])([^'"\s\\]+)\1` does. It is asked of each `SHAPES` program
// and each of its suffixes, of the near misses of quotes and backslashes, and of every character to U+3100 (every `White_Space`
// one among them), U+180E, U+200B and U+FEFF inside a literal, alone and beside a word.
#[test]
fn the_literals_are_what_the_literal_pattern_found() {
    let pattern = karo_text::regex::build(r#"(['"])([^'"\s\\]+)\1"#).unwrap();
    let found = |body: &str| -> Vec<(usize, String)> {
        pattern
            .captures_iter(body)
            .map_while(Result::ok)
            .filter_map(|c| c.get(2).map(|m| (m.start(), m.as_str().to_owned())))
            .collect()
    };
    let read = |body: &str| -> Vec<(usize, String)> {
        super::literals(body)
            .map(|(at, lit)| (at, lit.to_owned()))
            .collect()
    };
    let near = [
        "", "'", "\"", "''", "''a'", "'a''b'", "'a\"b'", "\"a'b\"", "'a\\'b'", "'a b'", "'''x'''",
        "'a'b'c'", "x'é'y", "'a\n'b'",
    ];
    for body in SHAPES
        .iter()
        .flat_map(|b| b.char_indices().map(|(i, _)| &b[i..]))
        .chain(near)
    {
        assert_eq!(read(body), found(body), "{body:?}");
    }
    let chars = (0..=0x3100_u32)
        .chain([0x180E, 0x200B, 0xFEFF])
        .filter_map(char::from_u32)
        // each blank or control character and its neighbors, every one of the first 256, and one in 61 of the rest
        .filter(|&c| {
            let n = u32::from(c);
            let blank = |n| char::from_u32(n).is_some_and(|c| c.is_whitespace() || c.is_control());
            !(256..=0x3100).contains(&n) || n % 61 == 0 || (n - 1..=n + 1).any(blank)
        });
    for c in chars {
        for body in [
            format!("'{c}'"),
            format!("x\"a{c}b\"'{c}"),
            format!("'{c}\"z'"),
        ] {
            assert_eq!(read(&body), found(&body), "U+{:04X}", u32::from(c));
        }
    }
}

// The joined runs hold every pair that a pattern for two joined literals, built here, reads: on each `SHAPES` program and each of
// its suffixes, each pair it matches is two literals next to each other in one run. Its matches do not overlap, so a run of three
// or more also holds pairs it never reads.
#[test]
fn the_runs_hold_every_pair_the_joined_pattern_read() {
    let pattern = karo_text::regex::build(
        r#"(?:\bjoin\(\s*(['"])([^'"\s\\]+)\1\s*,|(['"])([^'"\s\\]+)\3\s*\)?\s*/)\s*(['"])([^'"\s\\]+)\5"#,
    )
    .unwrap();
    let mut pairs = 0;
    for body in SHAPES
        .iter()
        .flat_map(|b| b.char_indices().map(|(i, _)| &b[i..]))
    {
        let runs = super::chains(body);
        for c in pattern.captures_iter(body).map_while(Result::ok) {
            let a = c.get(2).or_else(|| c.get(4)).map(|m| m.start());
            let b = c.get(6).map(|m| m.start());
            let held = runs.iter().any(|run| {
                run.windows(2)
                    .any(|w| Some(w[0].0) == a && Some(w[1].0) == b)
            });
            assert!(held, "{body:?}: {a:?} {b:?} in {runs:?}");
            pairs += 1;
        }
    }
    assert!(pairs > 0);
    let runs = super::chains("Path(x) / '/w' / '.claude' / 'settings.json'");
    assert_eq!(
        runs.iter()
            .map(|r| r.iter().map(|&(_, l)| l).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [["/w", ".claude", "settings.json"]]
    );
    // no run where `join(` ends a longer name, or nothing closes it
    for body in ["xjoin(d, 'a', 'b.rs')", "os.path.join(d, 'a', 'b.rs'"] {
        assert!(super::chains(body).is_empty(), "{body}");
    }
}

// The variable that makes a child run read the program.
const TRIPLE_CHILD: &str = "KARO_PROGRAM_TRIPLE_IN_TIME";

// A program writing a file, then a triple quote nothing later closes and forty escapes. A backtracking pattern for triple-quoted
// text would try 2^40 readings of it and hold every guard that reads the program past its time. The lone quote at the end lets
// the text also be read as an empty string and then a single-quoted one.
fn unclosed_triple() -> String {
    format!(
        "open('f.txt', 'w').write('x')\ns = '''it {} '",
        "\\n".repeat(40)
    )
}

#[test]
fn a_triple_quote_nothing_closes_is_read_in_time() {
    if std::env::var_os(TRIPLE_CHILD).is_some() {
        let names = all_program_names(&unclosed_triple(), Some("/w"), true, false, &|_| true);
        println!("T112 named {names:?}");
        return;
    }
    let name = "tree::program::tests::a_triple_quote_nothing_closes_is_read_in_time";
    let (passed, said) = crate::tree::tests::answers_in_time(name, TRIPLE_CHILD, 30);
    assert!(passed, "the program was not read in 30 s: {said}");
    let named = said.contains(r#"T112 named ["/w/f.txt""#);
    assert!(named, "{said}");
}

// The program's triple-quoted text is blanked as the pattern built here blanks it, on every text of up to 4 pieces over a triple
// of each quote, each quote alone, a backslash, a letter, a newline and a character of two bytes, and on the empty text.
#[test]
fn triple_quoted_text_is_blanked_as_the_pattern_blanked_it() {
    let pattern = r#"(?s)"""(?:\\.|(?!""").)*"""|'''(?:\\.|(?!''').)*'''"#;
    let pattern = karo_text::regex::build(pattern).unwrap();
    let pieces = ["\"\"\"", "'''", "\"", "'", "\\", "a", "\n", "é"];
    let texts = karo_os::testkit::texts_by(&pieces, 4);
    for text in &texts {
        let (scan, old) = (
            without_text(text),
            pattern.replace_all(text, "\"\"").into_owned(),
        );
        assert_eq!(scan, old, "{text:?}");
    }
}

// Catches a comparison counted as a binding (the root left unplaced) and an annotated rebinding missed (the root placed at its old
// value).
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_comparison_binds_nothing_and_an_annotated_assignment_binds() {
    let named = |body: &str| all_program_names(body, Some("/w"), true, true, &rs);
    for compared in ["root != 'x'", "root <= 'x'", "root >= 'x'"] {
        let body = format!("root = 'b/'\nassert {compared}\nopen(root + 'a.rs', 'w')");
        assert!(named(&body).contains(&"/w/b/a.rs".to_owned()), "{body}");
    }
    for rebound in ["root: str = 'b/'", "x = 1; root: 'list[str]' = 'b/'"] {
        let body = format!("root = 'c/'\n{rebound}\nopen(root + 'a.rs', 'w')");
        assert!(!named(&body).contains(&"/w/c/a.rs".to_owned()), "{body}");
    }
}

// Catches a wrapper rebound after a `;`, by a `def` or by a `for` still taken for bound once, its literals read as run.
// Asserts HOOK_EVENTS_LOGGED.program_writes_named.
#[test]
fn a_rebound_subprocess_wrapper_no_longer_passes() {
    let named = |rebind: &str| {
        let body =
            format!("git = lambda *a: subprocess.run(['git', *a])\n{rebind}\ngit('add', 'a.rs')");
        all_program_names(&body, Some("/w"), true, false, &rs)
    };
    assert!(named("x = 1").is_empty());
    for rebind in [
        "x = 1; git = print",
        "def git(*a): pass",
        "for git in fs: pass",
    ] {
        assert_eq!(named(rebind), ["/w/a.rs"], "{rebind}");
    }
}

// Catches a writer imported by name and called bare read as no computed write, and a method or another name taken for one.
// Asserts HOOK_EVENTS_LOGGED.computed_write_counted.
#[test]
fn a_writer_imported_by_name_is_a_computed_write() {
    for body in [
        "from shutil import copy2\ncopy2(a, d)",
        "from shutil import rmtree, copy\ncopy (a, d)",
        "from shutil import copy2 as cp\ncp(a, d)",
        "from shutil import (\n    move,\n)\nmove(a, d)",
        "from os import rename\nif x: rename(a, d)",
    ] {
        assert!(writes_computed(body), "{body}");
    }
    for body in [
        "from copy import deepcopy\ny = deepcopy(x)",
        "from shutil import copy\ny = d.copy()\nz = deepcopy(x)",
        "import copy\ny = copy.copy(x)",
        "from shutil import rmtree\ncopy(a)",
        "from os import path\npath(a)",
    ] {
        assert!(!writes_computed(body), "{body}");
    }
}

// Catches a literal bound by no plain assignment, or handed to a run that is not closed, taken for one only read.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_literal_that_cannot_be_told_as_read_is_not_taken_for_read() {
    for body in [
        "a[0] = 'd.rs'",
        "x = ';a = \"d.rs\"'",
        "n = 'd.rs'\nq = 'run(['; f(q, n, 1)",
        "n = 'd.rs'\nrun([x, n, 1)",
        "z = lambda: 0\nfor git in (run,):\n    git('d.rs')",
    ] {
        let read = super::uses::only_read(body, "d.rs", &Default::default());
        assert!(!read, "{body}");
    }
}

// Catches a list left open, or a pair joined into a path, ending the reading.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_list_left_open_and_a_joined_pair_are_read_past() {
    let pair = "open(os.path.join(('a', 'b'), 'd.rs'), 'w')";
    let got = all_program_names(pair, Some("/w"), true, true, &rs);
    assert!(got.iter().any(|n| n.ends_with("d.rs")), "{got:?}");
    // joins nested past the depth the reading goes to
    let deep = format!(
        "open({}'a'{} / 'd.rs', 'w')",
        "Path(".repeat(9),
        ")".repeat(9)
    );
    let _ = super::joined(&deep, Some("/w"), &rs);
    let open = "open('d.rs', 'w')\nx = [\ngit show";
    assert!(super::lands_elsewhere(open, "/w", &|_| false));
}
