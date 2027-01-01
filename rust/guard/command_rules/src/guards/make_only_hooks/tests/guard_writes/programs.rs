// The shell writes of `guard_writes` that a program makes or spells: a path in pieces, a word of a program, a program's command.

use super::reach::guarded;
use super::*;

// The Python patterns read a program's code, not its string literals: a program that writes a plan and whose replacement text quotes
// `open('Makefile','w')` inside a double-quoted string names a guard file without writing one. The same calls as code, a literal that is
// the path of the write, and a mention beside a real write stay refused.
#[test]
fn a_python_write_quoted_in_a_programs_string_is_no_guard_write() {
    let plan = "p='specs/open/features/451-time-retro-and-efficiency/plan.md'\ns=open(p).read()";
    let mut got = Vec::new();
    for body in [
        "s=s.replace('x', \"a probe, open('Makefile','w') inside\")",
        "s=s.replace('x', \"Path('Makefile').write_text('y') as text\")",
        "s=s.replace('x', \"m = 'Makefile'; open(m, 'w')\")",
        "s=s.replace('x', '''a probe, open(\"Makefile\",\"w\")''')",
        "s=s.replace('x', \"\"\"\nm = '.settings/switches.toml'\nm.write_text('y')\n\"\"\")",
        "s=s.replace('x', \"a \\\" open('Makefile','w')\")",
        "s=s.replace('x', 'y')  # not open('Makefile','w')",
    ] {
        let cmd = format!("python3 - <<'EOF'\n{plan}\n{body}\nopen(p,'w').write(s)\nEOF");
        got.push((v(&cmd), "ok", cmd));
    }
    for body in [
        "open('Makefile','w').write('x')",
        "open( \"Makefile\" , mode='w')",
        "from pathlib import Path\nPath('Makefile').write_text('x')",
        "m = 'Makefile'\nopen(m, 'w')",
        "m = '.settings/switches.toml'\nm.write_text('y')",
        "s=s.replace('x', \"open('Makefile','w')\")\nopen('Makefile','w').write(s)",
        // a string the line ends before it closes is read to the line's end, as Python reads it, and one the program never closes to its end
        "s='unclosed\nopen('Makefile','w')",
        "open('Makefile','w')\ns='''never closed",
    ] {
        let cmd = format!("python3 - <<'EOF'\n{plan}\n{body}\nEOF");
        got.push((v(&cmd), "guard-write", cmd));
    }
    let wrong: Vec<_> = got.iter().filter(|(v, want, _)| v != want).collect();
    assert_eq!(wrong, Vec::<&(String, &str, String)>::new());
}

// Would catch: a guard file written by a path in pieces, no text of the command holding it whole. The first is what S1363 ran on
// 2026-12-27, let through with no reason given.
#[test]
fn a_guard_files_path_in_pieces_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let py = |body: &str| v(&format!("cd /x && python3 - <<'E'\n{body}\nE"));
    const SUB: &str = "def sub(p,prs):\n    t=open(p).read()\n    for a,b in prs: t=t.replace(a,b)\n    open(p,'w').write(t)\nG='rust/guard/'\n";
    for call in [
        "sub(G+'command_rules/src/guards/gate_hooks.rs',[('a b','c')])",
        "for p in ['run_state/src/guards/measure_hooks.rs']: sub(G+p,[])",
        "for c in crates: sub(f'{G}{c}/src/lib.rs',[])",
        "sub('scripts/'+'make/gate.mk',[])",
        "for p in ['run_state/src/guards/measure_hooks.rs']: sub('rust/guard/%s' % p,[])",
        "for c in crates: sub('rust/guard/{}/src/lib.rs'.format(c),[])",
    ] {
        assert_eq!(py(&format!("{SUB}{call}")), "guard-write", "{call}");
    }
    for call in [
        "sub(G+'command_rules/src/guards/gate_hooks/tests.rs',[])",
        "print(open(G+'command_rules/src/guards/gate_hooks.rs').read()); sub('docs/a.md',[])",
        "sub('rust/gate/crates/'+'core/src/lib.rs',[])",
        "for c in crates: print(open('rust/guard/%s/src/lib.rs' % c).read()); sub('docs/a.md',[])",
        // the root this program holds is no value of another path's place, which would start that path over
        "for c in crates: sub('rust/gate/crates/{}/src/lib.rs'.format(c),[])",
        "for c in crates: sub(f'rust/gate/crates/{c}/src/lib.rs',[])",
    ] {
        assert_eq!(py(&format!("{SUB}{call}")), "ok", "{call}");
    }
    for cmd in [
        "cd rust/guard && sed -i s/a/b/ command_rules/src/guards/gate_hooks.rs",
        "cd rust/guard && python3 -c \"open('command_rules/src/lib.rs','w')\"",
        "G=rust/guard; sed -i s/a/b/ $G/command_rules/src/lib.rs",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    // a program that joins no guard file's path is not read for one by the directory it stands in
    let cmd = "python3 -c \"open('/tmp/'+'o','w').write(','.join(x))\"";
    assert_eq!(classify_at(cmd, "/x/rust/guard/shared/os/src"), "ok");
}

// Would catch: a guard file written by a Perl, Ruby or Node program that joins its path from pieces, which passed with no reason until
// S2114; or a program refused that writes elsewhere, or only reads by a piece it computes.
#[test]
fn a_guard_files_path_in_pieces_of_another_language_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "perl -e 'my $G = \"rust/guard/\"; open(F, \">\", $G . \"os/src/a.rs\"); print F 1'",
        "perl -e '$G = \"rust/guard\"; open F, \">$G/os/src/a.rs\"'",
        "perl -e \"\\$G = 'rust/guard'; open(F, '>', \\\"\\$G/os/src/a.rs\\\")\"",
        "perl - <<'E'\nmy $G = '.settings/';\nfor my $n (@ARGV, 'switches.toml') { open(my $f, '>', \"$G$n\"); }\nE",
        "ruby -e 'G = \"rust/guard\"; File.write(\"#{G}/os/src/a.rs\", \"x\")'",
        "ruby - <<'E'\nG = 'rust/guard'\n%w[a b].each do |n|\n  File.open(\"#{G}/#{n}/src/a.rs\", 'w') { |f| f }\nend\nE",
        "node -e 'const g = \"rust/guard\"; fs.writeFileSync(`${g}/os/src/a.rs`, t)'",
        "node <<'E'\nconst g = 'rust/guard'\nfor (const n of names) {\n  const p = path.join(g, `os/src/${n}.rs`)\n  fs.writeFileSync(p, t)\n}\nE",
        "bash -c 'node -e \"fs.writeFileSync(\\\"Make\\\" + \\\"file\\\", t)\"'",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        "perl -e '$G = \"rust/gate/\"; open(F, \">\", $G . \"os/src/a.rs\")'",
        "perl -e '$G = \"rust/guard/\"; open(F, \"<\", \"$G$n/src/a.rs\"); print <F>'",
        "ruby -e 'G = \"rust/guard\"; ns.each { |n| puts File.read(\"#{G}/#{n}/src/a.rs\") }'",
        "node -e 'const g = \"rust/guard\"; names.map(n => fs.readFileSync(`${g}/${n}/src/a.rs`))'",
        "node -e 'process.chdir(\"/tmp\"); console.log(\"a\" + \"b\")'",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    // standing among the sources, a word it joins is no file there, and a file it joins is one
    let there = |cmd: &str| classify_at(cmd, "/x/rust/guard/shared/os/src");
    assert_eq!(there("perl -e 'print \"a\" . \"b\", \",\"'"), "ok");
    assert_eq!(
        there("perl -e 'open(F, \">\", \"a\" . \".rs\")'"),
        "guard-write"
    );
}

// Would catch: a Perl edit of a test refused for a guard file its replacement text names, which no comment passed where the file was the
// root Makefile (S2055; the first three are commands of 2026-12-24 and 2026-12-26); or an edit of a guard file, or a program that opens one, let through.
#[test]
fn a_guard_file_named_in_a_perl_edits_text_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "perl -0pi -e 's|    let x = world\\(\"a\"\\);\\n|    put(&root, \"Makefile\", \"quick:\\\\n\\\\t\\@true\\\\n\");\\n| or die' rust/gate/crates/task_add/src/task_add/tests/e2e.rs",
        "cd /tmp; perl -0pi -e '\ns|(  \\]) \\{\\n(  put\\(&root, \"Makefile\", &format!\\(\"q\"\\)\\);\\n\\})|$1},\"]\"),(q{$2|;\n' /karo/x/tests/a.rs",
        "T=rust/guard/command_rules/src/guards/make_only_hooks/tests\nperl -0pi -e \"s|d=\\{\\{'tests':T\\+'/writes.rs','at':'Makefile'\\}\\}|d=[T+'/writes.rs','{HOOKS}.rs','Makefile']|; s/d\\['what'\\]/d[1]/; s/d\\['at'\\]/d[2]/\" $T/guard_writes.rs",
        "perl -pi -e 's|a|Path(\"Makefile\").write_text(y)|' tests/a.py",
        "perl -pi - a.md <<'E'\ns/a/'.settings\\/switches.toml'/;\nE",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    for cmd in [
        "perl -pi -e 's/a/\"b\"/' Makefile",
        "perl -pi -e 's/a/\"Makefile\"/' rust/guard/shared/os/src/log.rs",
        "perl -pi -e 's/a/b/; open(F, \">\", \"Makefile\")' a.md",
        "perl -pi -e 's/a/b/' a.md; python3 -c \"Path('Makefile').write_text(y)\"",
        "perl -pi -e 'BEGIN { @ARGV = (\"Makefile\") } s/a/b/' a.md",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
}

// Would catch: a joined path's refusal that its reason does not clear, however the join is spelled, or that a marker among the pieces
// clears.
#[test]
fn a_reason_clears_the_refusal_of_a_path_in_pieces() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = world("pieces");
    for path in [
        "G+'command_rules/src/lib.rs'",
        "f'{G}command_rules/src/lib.rs'",
        "Path(G) / 'command_rules/src/lib.rs'",
        "os.path.join(G, 'command_rules/src/lib.rs')",
        "'%scommand_rules/src/lib.rs' % G",
        "'{}command_rules/src/lib.rs'.format(G)",
    ] {
        let cmd = |text: &str| {
            format!("python3 -c \"G='rust/guard/'; open({path},'w').write('{text}')\"")
        };
        let marked = run(&cmd("# GUARD_EDIT_OK: a reason here"), &d);
        assert!(refused(&marked, "GUARD FILE written"), "{path}: {marked:?}");
        let given = format!("{} # GUARD_EDIT_OK: a reason here", cmd("x"));
        assert!(run(&given, &d).is_empty(), "{path}");
    }
}

// Would catch: a program that writes a decision's `ident.json`, a guard file's path standing in it as text, refused as a write of that
// guard file. The first three are the shapes refused on 2026-12-24 (S1330).
#[test]
fn a_guard_file_named_in_the_data_a_program_writes_elsewhere_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    const HOOKS: &str = "rust/guard/command_rules/src/guards/make_only_hooks";
    let data = format!("import json\nT='{HOOKS}'\nd=[T+'/writes.rs','{HOOKS}.rs','Makefile']\n");
    let run = |write: &str| v(&format!("cd /x && python3 - <<'E'\n{data}{write}\nE"));
    for write in [
        "open('docs/process/A/ident.json','w').write(json.dumps(d,indent=2)+'\\n')",
        "p='docs/process/A/ident.json'; s=open(p).read()\ns=s.replace('\"tests\": []',json.dumps(d)); json.loads(s); open(p,'w').write(s)",
        "for i,w in [('A',1),('B',2)]:\n    p=f'docs/process/{i}/ident.json'; s=open(p).read()\n    open(p,'w').write(s+w)",
        "from pathlib import Path\nPath('docs/process/A/ident.json').write_text(json.dumps(d))",
        "def ed(p,a,b):\n    s=open(p).read(); assert a in s; open(p,'w').write(s.replace(a,b,1))\ned('docs/process/A/why.md','x',d[0])",
        "def fill(i,rows):\n    p='docs/process/'+i+'/ident.json'; open(p,'w').write(rows)\nfill('A',d[1])\nfill('B',d[1])",
    ] {
        assert_eq!(run(write), "ok", "{write}");
    }
    for write in [
        "open(d[1],'w').write('x')",
        "open('docs/process/A/ident.json','w').write('x'); open(d[2],'w').write('x')",
        "for i in ['A']: open(T+'/'+i,'w')",
        "def ed(p,s): open(p,'w').write(s)\ned('docs/process/A/why.md','x')\ned(d[1],'x')",
        "def ed(p,s): open(p,'w').write(s)\ned('docs/process/A/why.md','x')\ned(T+'/writes.rs','x')",
    ] {
        assert_eq!(run(write), "guard-write", "{write}");
    }
}

// Would catch: a guard's source written with no reason by a command that names only the rest of its path, the shell standing in
// `rust/guard` or going there from beside it. The program and the second `sed` are shapes the week's transcripts held on 2026-12-27.
#[test]
fn a_guards_source_named_from_where_the_shell_stands_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let py = |body: &str| format!("python3 - <<'E'\n{body}\nE");
    let edit = |path: &str| {
        py(&format!(
            "p='{path}'\ns=open(p).read()\nopen(p,'w').write(s)"
        ))
    };
    let sed = |path: &str| format!("sed -i s/a/b/ {path}");
    for (at, cmd, want) in [
        ("rust/guard", sed("command_rules/src/lib.rs"), "guard-write"),
        (
            "rust/guard/shared/hooks/src",
            sed("timing.rs"),
            "guard-write",
        ),
        ("rust/guard/shared", edit("lane/src/a.rs"), "guard-write"),
        ("rust/guard/shared/os/src", edit("log.rs"), "guard-write"),
        (
            "rust",
            format!("cd guard && {}", sed("session/src/lib.rs")),
            "guard-write",
        ),
        (
            "rust/gate",
            format!("cd ../guard && {}", sed("session/src/lib.rs")),
            "guard-write",
        ),
        (
            "",
            format!("cd rust && cd guard && {}", sed("session/src/lib.rs")),
            "guard-write",
        ),
        ("rust/guard", sed("command_rules/src/a/tests.rs"), "ok"),
        ("rust/guard", sed("command_rules/README.md"), "ok"),
        (
            "rust/guard/shared/os/src",
            "cat log.rs > /tmp/a".to_owned(),
            "ok",
        ),
        ("rust/guard/shared/os/src", edit("log/tests.rs"), "ok"),
        ("rust/gate", sed("src/lib.rs"), "ok"),
        ("rust/guards", sed("src/lib.rs"), "ok"),
    ] {
        assert_eq!(classify_at(&cmd, &format!("/x/{at}")), want, "{at}: {cmd}");
    }
}

// Would catch: a program that stands among a guard's sources and writes none of them refused for a word in it, read as a file of that
// directory; or a file it does write there no longer counted, its name made of a placeholder, a glob or a directory.
#[test]
fn a_word_of_a_program_is_no_file_of_the_directory_it_stands_in() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let own = "def put(p,t): open(p,'w').write(t)\n";
    for (body, want) in [
        ("put('a/tests.rs', ','.join(x))", "ok"),
        ("put('a/tests.rs', x.rstrip('\\n').split('\\n')[0])", "ok"),
        ("put('a/tests.rs', x.encode('utf-8'))", "ok"),
        ("put('log.rs', ','.join(x))", "guard-write"),
        ("for n in x: put(f'{n}', '')", "guard-write"),
        ("for n in glob('*'): put(n, '')", "guard-write"),
        ("for n in x: put('log/'+n, '')", "guard-write"),
    ] {
        let cmd = format!("python3 - <<'E'\n{own}{body}\nE");
        for at in ["src", "src/log"] {
            let at = format!("/x/rust/guard/shared/os/{at}");
            assert_eq!(classify_at(&cmd, &at), want, "{at}: {body}");
        }
    }
    // a directory on disk holds the files a program lists there, though the word alone is spelled like any other
    let d = world("words");
    let src = d.join("rust/guard/shared/os/src");
    std::fs::create_dir_all(src.join("inner")).unwrap();
    let asks = |word: &str| {
        let body = format!("for p in pathlib.Path('{word}').iterdir(): p.write_text('')");
        super::super::super::interp::program_names_guard(&body, src.to_str(), true)
    };
    let kept = super::super::super::interp::program_names_named("open(p,'w')", src.to_str());
    assert_eq!((asks("inner"), asks("outer"), kept), (true, false, false));
}

// Would catch: a script that only counts refused as a write of a make file it names, as S862's `count.py` was (S2340), with a comment
// or without; or the same script no longer refused once it writes that file.
#[test]
fn a_script_that_only_reads_writes_no_guard_file_it_names() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = world("counts");
    let script = d.join("count.py");
    let reads = "import subprocess, sys\ndef g(*a):\n    return subprocess.run(['git', '-C', sys.argv[1], *a], text=True).stdout\n\
        for line in open('/x/log'):\n    print('the files it moved', line.startswith(('scripts/make/a.mk', 'Makefile')))\n";
    let judged = |text: &str, note: &str| {
        std::fs::write(&script, text).unwrap();
        let cmd = format!(
            "timeout 170 python3 -I {} /x 2026-11-28{note}",
            script.display()
        );
        classify_at(&cmd, d.to_str().unwrap())
    };
    // the comment is taken, where a write of the project's Makefile would refuse it (`root-makefile-comment`)
    let note = " # GUARD_EDIT_OK: the script only reads";
    assert_eq!(judged(reads, ""), "ok");
    assert_eq!(judged(reads, note), "guard-edit-ok");
    for write in [
        "open('Makefile', 'w').write('x')",
        "p = 'scripts/make/a.mk'\nopen(p, 'a')",
        "subprocess.run(['sed', '-i', 's/a/b/', 'Makefile'])",
        "g('checkout', '--', 'Makefile')",
    ] {
        assert_ne!(judged(&format!("{reads}{write}\n"), ""), "ok", "{write}");
    }
}

// Would catch: a held file written by the program a Python program runs passed, since its name was read as data (S2797); or a held file
// that program only reads or runs refused.
#[test]
fn a_held_file_a_subprocess_writes_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let wrong: Vec<_> = [
        (
            "subprocess.run(['sed','-i','s/a/b/','.claude/settings.json'])",
            true,
        ),
        (
            "c = ['cp', '/tmp/x', 'Makefile']\nsubprocess.run(c, check=True)",
            true,
        ),
        ("subprocess.check_call(['tee', 'Makefile'], stdin=f)", true),
        ("subprocess.run(['cp', 'Makefile', '/tmp/x'])", false),
        ("subprocess.run(['make', '-f', 'Makefile', 'help'])", false),
        (
            "subprocess.run(['sed', '-i', 's/a/b/', '/tmp/q/Makefile'])",
            false,
        ),
    ]
    .iter()
    .filter(|(body, writes)| {
        let cmd = format!("python3 - <<'EOF'\nimport subprocess\n{body}\nEOF");
        (v(&cmd) == "guard-write") != *writes
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

// Would catch: a held file written by a command that a Python program spells passed, since the file was no literal of its own (S2801); or
// such a command that writes none refused.
#[test]
fn a_held_file_a_program_s_command_writes_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = guarded("by-command");
    let here = d.to_str().unwrap();
    let wrong: Vec<_> = [
        ("os.system('sed -i s/a/b/ Makefile')", true),
        (
            "subprocess.run(['bash','-c','sed -i s/a/b/ Makefile'])",
            true,
        ),
        ("subprocess.run('sed -i s/a/b/ Makefile', shell=True)", true),
        ("subprocess.run(['rm','-r','scripts/make'])", true),
        (
            "subprocess.run(['cp','/tmp/rust.mk','-t','scripts/make'])",
            true,
        ),
        (
            "S='sed'\nsubprocess.run([S,'-i','s/a/b/','Makefile'])",
            true,
        ),
        (
            "subprocess.run([*pre,'sed','-i','s/a/b/','Makefile'])",
            true,
        ),
        (
            "def sh(c):\n    subprocess.run(c, shell=True)\nsh('rm -r scripts/make')",
            true,
        ),
        (
            "os.system(\"python3 -c \\\"open('Makefile','w')\\\"\")",
            true,
        ),
        ("os.system('cat Makefile')", false),
        ("os.system('cp Makefile /tmp/x')", false),
        ("subprocess.run(['cp','Makefile',to])", false),
        ("subprocess.run(['rm','-r','docs'])", false),
        (
            "subprocess.run('sed -i s/a/b/ Makefile', shell=True, cwd='/tmp/q')",
            false,
        ),
        ("d = tempfile.mkdtemp()\nos.system(f'cp /tmp/x {d}/Makefile')", false),
        ("d = tempfile.mkdtemp()\nos.system(f'echo x > {d}/Makefile')", false),
        ("d = tempfile.mkdtemp()\nos.chdir(d)\nos.system('echo x > Makefile')", false),
        ("d = tempfile.mkdtemp()\nsubprocess.run('git init && echo x > Makefile', shell=True, cwd=d)", false),
        ("os.system('echo x > Makefile')\nos.chdir(tempfile.mkdtemp())", true),
        ("os.chdir('docs')\nos.system('echo x > ../Makefile')", true),
        ("r = os.path.join(tempfile.mkdtemp(), 'repo')\nos.system(f'echo x > {r}/Makefile')", false),
        ("r = Path(tempfile.mkdtemp()) / 'repo'\nsubprocess.run('echo x > Makefile', shell=True, cwd=r)", false),
        ("d = tempfile.mkdtemp()\nd = tempfile.mkdtemp()\nos.system(f'echo x > {d}/Makefile')", false),
        ("print('sed -i s/a/b/ Makefile')", false),
    ]
    .iter()
    .filter(|(body, writes)| {
        let cmd = format!("python3 - <<'EOF'\nimport os, subprocess\n{body}\nEOF");
        (classify_at(&cmd, here) == "guard-write") != *writes
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    for (cmd, want) in [
        (
            "python3 -c \"import os; os.system('sed -i s/a/b/ Makefile')\"",
            "guard-write",
        ),
        (
            "bash -c 'python3 -c \"import os; os.system(\\\"rm -r scripts/make\\\")\"'",
            "guard-write",
        ),
        (
            "cd docs && python3 -c \"import os; os.system('sed -i s/a/b/ ../Makefile')\"",
            "guard-write",
        ),
        (
            "cd docs && python3 -c \"import os; os.system('rm a.md')\"",
            "ok",
        ),
        // a Perl, Ruby or Node program's commands too (S2812)
        (
            "perl -e 'system(\"sed -i s/a/b/ Makefile\")'",
            "guard-write",
        ),
        ("perl -e 'system(\"cat Makefile\")'", "ok"),
    ] {
        assert_eq!(classify_at(cmd, here), want, "{cmd}");
    }
}

// Would catch: a trailing comment passing a write of the Makefile that a Python program's command makes (S2801).
#[test]
fn no_comment_passes_a_makefile_a_program_s_command_writes() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = guarded("by-command-comment");
    let refused = |run: &str| {
        let cmd = format!("python3 -c \"import os; os.system('{run}')\" # GUARD_EDIT_OK: a reason of several words");
        let input = json!({"tool_input": {"command": cmd}, "cwd": d.to_str().unwrap()});
        let event = Event {
            name: "PreToolUse".to_owned(),
            input,
        };
        let ctx = Ctx {
            tree: d.to_path_buf(),
            here: d.to_path_buf(),
        };
        judge(&event, &Session::from_input(&event.input), &ctx)
            .iter()
            .any(|a| matches!(a, Answer::Refuse(text) if text.contains("no GUARD_EDIT_OK comment passes")))
    };
    assert!(refused("sed -i s/a/b/ Makefile"));
    assert!(!refused("sed -i s/a/b/ .claude/settings.json"));
}

// 451 T63: T58's heredoc of 2026-11-21T05:51:53Z, verbatim: it only reads, but its git log names its window by f-string options.
const T58_READ: &str = r##"python3 -I - <<'EOF'
import json,glob,subprocess,re,collections
from datetime import datetime
seen=set(); wide=[]
for f in glob.glob('.git/karo-events/*.jsonl'):
    for line in open(f,errors='replace'):
        if '"cover-build"' not in line: continue
        e=json.loads(line)
        if len(e.get('crates',[]))<24 or e['t0'] in seen: continue
        seen.add(e['t0']); wide.append(e)
wide.sort(key=lambda e:e['t0'])
gm=('rust/guard/src/guards/event_log_hooks','rust/guard/src/guards/house_style_hooks','rust/guard/src/guards/feature_approval_hooks','rust/guard/src/guards/set_down_hooks','rust/guard/src/guards/conflict_marker_hooks','rust/guard/src/suite_tools/pylex','rust/guard/src/protocol')
def istest(r): return bool(re.search(r'(^|/)tests(\.rs|/)',r))
prev=None; tally=collections.Counter(); secs=collections.Counter()
for w in wide:
    d=round((datetime.fromisoformat(w['t1'].replace('Z','+00:00'))-datetime.fromisoformat(w['t0'].replace('Z','+00:00'))).total_seconds())
    if prev is None: prev=w; continue
    out=subprocess.run(['git','-C','/karo','log','--format=@','--name-only',f'--since={prev["t0"]}',f'--until={w["t0"]}','--','rust/'],capture_output=True,text=True).stdout
    files=set(l for l in out.split('\n') if l.startswith('rust/'))
    gl=[f for f in files if f.startswith('rust/guard/') and not istest(f) and (f.startswith('rust/guard/src/shared') or f.startswith(gm))]
    gh=[f for f in files if f.startswith('rust/guard/src/') and not istest(f) and f not in gl]
    gt=[f for f in files if f.startswith('rust/guard/') and istest(f)]
    ga=[f for f in files if f.startswith('rust/gate/')]
    k=('guard-lib ' if gl else '')+('guard-hook ' if gh else '')+('guard-test ' if gt and not gl and not gh else '')+('gate ' if ga else '')
    k=k.strip() or 'nothing in rust/'
    tally[k]+=1; secs[k]+=d
    prev=w
for k in tally: print(k, tally[k], 'builds', secs[k], 's')
EOF
"##;

// Would catch a script that names guard directories and only reads taken for a guard write, and one whose git writes let by. That its
// f-string options are read as what they are is the walk's, held by `tree/py_c/tests.rs`.
#[test]
fn a_git_log_windowed_by_f_strings_is_a_read_and_one_writing_its_output_is_not() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    assert_eq!(v(&format!("cd /karo && {T58_READ}")), "ok");
    let writing = T58_READ.replace("--since=", "--output=");
    assert_eq!(v(&format!("cd /karo && {writing}")), "guard-write");
}
