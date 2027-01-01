// A shell's edit of a file holding a block, tried by the real `sed` and `perl` on a copy.

use super::{kept_by_edits, tried};
use karo_os::tempdir::TempDir;

const TEXT: &str =
    "ours (one)\n<!-- SOURCE: GM NOTES -->\nThe color of the sky.\n<!-- END SOURCE -->\nours too\n";

// Catches a session's own text held from `sed` and `perl` (2026-12-29T21:40:59Z), and a block changed by one that passes.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
// SLOW: it starts the real `sed` and `perl`, since what each makes of the text, and what `--sandbox` refuses, is what it holds
#[test]
fn a_shell_edit_is_judged_by_what_it_leaves_of_each_block() {
    let dir = TempDir::new("source-trial");
    let d = dir.path().to_string_lossy().into_owned();
    let doc = format!("{d}/doc.md");
    for f in ["doc.md", "other.txt"] {
        std::fs::write(dir.path().join(f), TEXT).unwrap();
    }
    let kept = |cmd: &str| kept_by_edits(&doc, cmd, &d, "");
    for cmd in [
        "sed -i 's/ours/mine/' doc.md",
        "sed -i 1d *.md && git add doc.md && git commit -qm x",
        "F=doc.md; sed -i.bak -E -e 's/^(ours) too/\\1/' $F",
        "perl -0pi -e 's/ours \\(one\\)\\n/mine `x`.\\n/' doc.md; make decide 2>&1 | tail -3",
        "sed -i s/ours/mine/ doc.md; perl -pi -e 's/mine/ours/' ./doc.md",
        // another file's edit is not tried on this one
        "sed -i d other.txt; sed -i s/ours/mine/ doc.md",
        // one that changes nothing
        "sed -i s/gone/mine/ doc.md",
    ] {
        assert!(kept(cmd), "{cmd}");
    }
    for cmd in [
        "sed -i s/sky/sea/ doc.md",
        "sed -i '/SOURCE/d' doc.md",
        "sed -i -n 1p doc.md",
        "perl -0777pi -e 's/ours.*sky/x/s' doc.md",
        // the first brings his words in reach of the second
        "sed -i s/ours/mine/ doc.md; sed -i '/mine/,$d' doc.md",
        "sed -i 's/ours/sky/e' doc.md",
        "sed -i 'w doc.md' doc.md",
        "sed -i 's/(/' doc.md",
        "sed -i \"s/ours/$(cat x)/\" doc.md",
        "sed -i -f x.sed doc.md",
        "perl -pi -e 's/ours/unlink \"doc.md\"/e' doc.md",
        "perl -pi -e 's/(ours)/$1{system(\"touch ran\")}/' doc.md",
        "perl -pi -e 's=>system(q(touch ran))==x;' doc.md",
        "PERL5OPT=-Mx perl -pi -e 's/ours/mine/' doc.md",
        // something else writes it too
        "sed -i s/ours/mine/ doc.md; cp x doc.md",
        "echo x > doc.md; sed -i s/ours/mine/ doc.md",
        "git checkout old -- doc.md; sed -i s/ours/mine/ doc.md",
        "python3 -c 'open(\"doc.md\",\"w\")'; sed -i s/ours/mine/ doc.md",
        "cat doc.md",
    ] {
        assert!(!kept(cmd), "{cmd}");
    }
    assert!(!dir.path().join("ran").exists());
    // a file gone, or holding none, is no one's to keep
    assert!(!kept_by_edits(
        &format!("{d}/gone.md"),
        "sed -i 1d gone.md",
        &d,
        ""
    ));
}

// Catches a perl program whose code the reading of its text let by, run by the guard: the mask alone stops it, and plain edits still pass.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
// SLOW: it starts the real `perl`, whose mask is what it holds
#[test]
fn perls_mask_alone_stops_code() {
    let dir = TempDir::new("source-trial-mask");
    let ran = dir.path().join("ran").to_string_lossy().into_owned();
    let perl = |switches: &[&str], code: &str| {
        let code = code.replace("RUN", &format!("system(q(touch {ran}))"));
        let args: Vec<String> = switches
            .iter()
            .chain(&["-e", &code])
            .map(|a| (*a).to_owned())
            .collect();
        tried("perl", &args, "an a\n")
    };
    for code in [
        "RUN",
        "s{(a)}{$1\\{RUN\\}}",
        "s=>RUN==x;",
        "s/a/RUN/e",
        "s/(??{RUN})/b/",
    ] {
        assert_eq!(perl(&["-p"], code), None, "{code}");
    }
    assert!(!std::path::Path::new(&ran).exists());
    for switches in [
        &["-p"][..],
        &["-lanp"],
        &["-0777p"],
        &["-Mutf8", "-CSD", "-p"],
    ] {
        let made = perl(switches, "s/(a)n/$1m/; tr/a/b/");
        let made = made.as_deref().map(str::trim_end);
        assert_eq!(made, Some("bm b"), "{switches:?}");
    }
}
