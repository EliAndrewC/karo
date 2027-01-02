// Times three ways to find the listed words in the changed files: old (each word against all), now (by first letter), byte-wise.
use std::{collections::BTreeMap, fs, time::Instant};
fn main() {
    let words = fs::read_to_string("/tmp/534-t32-words").unwrap();
    let words: Vec<&str> = words.lines().collect();
    let files = fs::read_to_string("/tmp/534-t32-files").unwrap();
    let t = Instant::now();
    let texts: Vec<String> = files.lines().filter_map(|f| fs::read(format!("/karo/.worktrees/b1/{f}")).ok())
        .map(|b| String::from_utf8_lossy(&b).into_owned()).collect();
    println!("read {:?} {} MB", t.elapsed(), texts.iter().map(String::len).sum::<usize>() / 1_000_000);
    let mut by: BTreeMap<u8, Vec<&str>> = BTreeMap::new();
    for w in &words { by.entry(w.as_bytes()[0]).or_default().push(w); }
    let split = |t: &str, f: &dyn Fn(&str) -> bool| t.split('\n').map(|l| l.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| f(w)).count()).sum::<usize>();
    let old = |w: &str| words.iter().any(|b| w.eq_ignore_ascii_case(b));
    let now = |w: &str| by.get(&w.bytes().next().unwrap_or_default().to_ascii_lowercase()).is_some_and(|a| a.iter().any(|b| w.eq_ignore_ascii_case(b)));
    let part = |b: u8| !b.is_ascii() || b.is_ascii_alphanumeric() || b == b'_';
    let lens: Vec<Vec<&str>> = (0..=255u8).map(|c| words.iter().copied().filter(|w| w.as_bytes()[0] == c.to_ascii_lowercase()).collect()).collect();
    let bytewise = |t: &str| t.as_bytes().split(|b| !part(*b)).filter(|w| w.len() > 3 && {
        let a = &lens[w[0] as usize];
        if w.is_ascii() { !a.is_empty() && a.iter().any(|b| w.eq_ignore_ascii_case(b.as_bytes())) }
        else { std::str::from_utf8(w).unwrap().split(|c: char| !c.is_alphanumeric()&&c!='_').any(|x| now(x)) } }).count();
    for _ in 0..3 {
        let t = Instant::now(); let n: usize = texts.iter().map(|x| bytewise(x)).sum(); println!("byte {n} {:?}", t.elapsed());
        let t = Instant::now(); let n: usize = texts.iter().map(|x| split(x, &old)).sum(); println!("old {n} {:?}", t.elapsed());
        let t = Instant::now(); let n: usize = texts.iter().map(|x| split(x, &now)).sum(); println!("now {n} {:?}", t.elapsed());
    }
}
