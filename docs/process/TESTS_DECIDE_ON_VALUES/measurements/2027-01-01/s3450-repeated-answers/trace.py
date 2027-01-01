# adds the temporary trace of each git start (test, directory, words, answer's hash, callers) to spawn.rs and tool.rs
p='rust/guard/shared/os/src/spawn.rs'; s=open(p).read()
s=s.replace('''    SPAWNED.with(|n| n.set(n.get() + 1));
''','''    SPAWNED.with(|n| n.set(n.get() + 1));
    traced("S", cmd, b"", None);
''')
s=s.replace('''    let said = started.ended()?;
''','''    let said = started.ended()?;
    if ran { traced("A", cmd, b"", Some(&said)); }
''')
s=s.replace('''    let mut child = spawn(cmd)?;
    let writer''','''    let fed_in = input.clone();
    let mut child = spawn(cmd)?;
    let writer''')
s=s.replace('''    let _ = writer.map(std::thread::JoinHandle::join);
    done
''','''    let _ = writer.map(std::thread::JoinHandle::join);
    if let Ok(d) = &done { traced("A", cmd, &fed_in, Some(d)); }
    done
''')
s=s.replace('''#[cfg(test)]
mod tests;''','''pub fn traced(kind: &str, cmd: &Command, input: &[u8], out: Option<&Output>) {
    use std::hash::{Hash as _, Hasher as _};
    if cmd.get_program() != "git" { return; }
    let h = out.map_or(0, |o| { let mut h = std::collections::hash_map::DefaultHasher::new(); (&o.stdout, o.status.code()).hash(&mut h); h.finish() });
    let n = out.map_or(0, |o| o.stdout.len());
    let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
    let dir = cmd.get_current_dir().map(|d| d.display().to_string()).unwrap_or_default();
    let envs: Vec<_> = cmd.get_envs().map(|(k, v)| format!("{}={}", k.to_string_lossy(), v.unwrap_or_default().to_string_lossy())).filter(|e| !e.starts_with("GIT_CONFIG_PARAM") && !e.starts_with("GIT_OPTIONAL")).collect();
    let bt = if kind == "S" { std::backtrace::Backtrace::force_capture().to_string() } else { String::new() };
    let fr: Vec<&str> = bt.lines().filter_map(|l| l.trim().split_once(": ").map(|x| x.1)).filter(|f| f.contains("karo") && !f.contains("traced") && !f.contains("closure")).take(14).collect();
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let line = format!("{kind}\\t{t}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{h:x}\\t{n}\\t{}\\n", std::thread::current().name().unwrap_or("-"), dir, args.join("\\x1f").replace(['\\n','\\t'], "\\x1e"), String::from_utf8_lossy(input).replace(['\\n','\\t'], "\\x1e"), envs.join(" ").replace(['\\n','\\t'], " "), fr.join(" < "));
    if let Ok(mut f) = std::fs::File::options().create(true).append(true).open("/ext/builds/scratch/standalone-s3450-trace/trace.tsv") { let _ = f.write_all(line.as_bytes()); }
}

#[cfg(test)]
mod tests;''')
open(p,'w').write(s)
p='rust/guard/shared/os/src/tool.rs'; s=open(p).read()
s=s.replace('''        child.wait_with_output()
    });
    Ok(done''','''        child.wait_with_output()
    });
    if let Ok(d) = &done { crate::spawn::traced("A", &program, stdin.as_bytes(), Some(d)); }
    Ok(done''')
open(p,'w').write(s)
