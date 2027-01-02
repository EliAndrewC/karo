// A GROWN PLACE GIVEN BACK (`slot/way.rs`): a build that has grown frees a token between two crates for a call that waits for its first
// or for a lowered memory limit,
// and the compile that gave it goes on once the build has one again. No broker's thread runs: a test asks each look.

use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_os::tempdir::TempDir;

use super::borrow::none;
use super::pool::{fifo_of, one_byte, pooled, reader};
use super::{world_at, World};
use crate::checks::scratch;
use crate::rustc::shared::one_path;
use crate::rustc::slot;
use crate::rustc::slot::pool::{self, Broker, Pool};
use crate::rustc::slot::way::{wrapper, Way, WRAPPER};

// A build of a pool of 13, 4 to 12 the common ones, on a first token, its fifo's reader standing for cargo.
struct Grown {
    pool: Pool,
    broker: Broker,
    cargo: File,
    go: File,
    mark: PathBuf,
    now: Duration,
    first: File,
    _dir: TempDir,
}

impl Grown {
    fn of(dir: TempDir) -> Self {
        Self::under(dir, None)
    }

    // The same, its count held to the memory limit of `cgroup`.
    fn under(dir: TempDir, cgroup: Option<PathBuf>) -> Self {
        std::fs::write(dir.join("compiler-places"), "13").unwrap();
        let pool = Pool {
            cgroup,
            ..Pool::of(&none, &dir, false).unwrap()
        };
        let first = pool.take_free().unwrap();
        let fifo = dir.join("jobserver-1-0");
        let end = pool::made(&fifo).unwrap();
        let way = Way::new(&fifo);
        assert!(way.is_some());
        Self {
            broker: Broker::new(pool.clone(), end, Duration::ZERO)
                .on(&first)
                .giving(way),
            cargo: reader(&fifo),
            go: reader(&fifo.with_extension("go")),
            mark: fifo.with_extension("yield"),
            now: Duration::ZERO,
            pool,
            first,
            _dir: dir,
        }
    }

    // A look two seconds after the last, `f` true after it; looked again up to the hang bound, since a child of another test may hold a lock's copy.
    fn until(&mut self, mut f: impl FnMut(&mut Self) -> bool) -> bool {
        karo_base::poll::until(karo_base::poll::HUNG, Duration::from_millis(2), || {
            self.now += Duration::from_secs(2);
            self.broker.look(self.now);
            f(self)
        })
    }

    // Cargo reads every token it is offered, till it holds `n`.
    fn grows(&mut self, n: usize) {
        let mut got = 0;
        assert!(self.until(|b| {
            got += b.cargo.read(&mut [0u8; 1]).unwrap_or(0);
            got == n
        }));
    }

    fn told(&mut self) -> bool {
        self.go.read(&mut [0u8; 1]).is_ok()
    }
}

// Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
// Catches a wide build that keeps every place while another waits for its first, and a compile that gave its place and is never told to go on.
#[test]
fn a_build_that_has_grown_frees_a_token_for_a_waiter_and_its_compile_goes_on_with_the_next_one_returned(
) {
    let mut b = Grown::of(scratch("way-gives"));
    // all nine common ones and the lane's two
    b.grows(10);
    assert!(b.pool.take_free().is_none());
    assert!(!b.mark.exists(), "nobody waits");
    let want = b.pool.want();
    assert!(b.until(|b| b.mark.exists()));
    assert!(b.pool.take_free().is_none(), "none before a compile gives");
    std::fs::remove_file(&b.mark).unwrap();
    let mut theirs = None;
    assert!(b.until(|b| {
        theirs = b.pool.take_free();
        theirs.is_some()
    }));
    assert_eq!(
        (b.broker.gave(), b.told()),
        (1, false),
        "the compile waits, look {:?}",
        b.now
    );
    // the next token cargo returns is that compile's, and no waiter's
    b.cargo.write_all(b"+").unwrap();
    assert!(b.until(Grown::told));
    assert!(b.pool.take_free().is_none());
    // the waiter gone, the mark is taken up again
    assert!(b.until(|b| b.mark.exists()));
    drop(want);
    assert!(b.until(|b| !b.mark.exists()));
    assert_eq!(b.broker.gave(), 1, "taken up is not given");
}

// Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
// Catches a waiting compile left behind cargo's own next one when the build grows again.
#[test]
fn a_token_the_build_grows_by_is_the_waiting_compile_s_before_cargo_is_offered_one() {
    let mut b = Grown::of(scratch("way-regrows"));
    b.grows(10);
    let want = b.pool.want();
    assert!(b.until(|b| b.mark.exists()));
    std::fs::remove_file(&b.mark).unwrap();
    let mut theirs = None;
    assert!(b.until(|b| {
        theirs = b.pool.take_free();
        theirs.is_some()
    }));
    drop((want, theirs));
    assert!(b.until(Grown::told));
    assert!(
        b.cargo.read(&mut [0u8; 1]).is_err(),
        "cargo is offered none"
    );
}

// Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
// Catches a build that stands still: its first token given away, or a compile left waiting when its build holds that one alone.
#[test]
fn a_build_on_its_first_token_alone_gives_none_and_a_compile_asked_before_goes_on_at_once() {
    let mut b = Grown::of(scratch("way-first"));
    b.grows(1);
    let want = b.pool.want();
    assert!(b.until(|b| b.mark.exists()));
    // the mark taken as the last further token comes back
    std::fs::remove_file(&b.mark).unwrap();
    b.cargo.write_all(b"+").unwrap();
    assert!(b.until(Grown::told));
    assert_eq!(b.broker.gave(), 0);
    assert!(b.until(|b| !b.mark.exists()));
    assert!(b.pool.take_free().is_some() && b.first.metadata().is_ok());
    drop(want);
}

// Asserts COMPILER_PLACES_SHARED.limit_lowers_places.
// Catches a build under way that goes on with every compiler it grew to after the memory limit is lowered, one that keeps or grows by a place
// within the lowered count while a first past it is held, and a compile left waiting once the limit is whole again.
#[test]
fn a_build_gives_back_what_it_grew_by_past_a_lowered_count_with_nobody_waiting() {
    let cg = scratch("way-limit-cgroup");
    let limit = |gib: u64| {
        std::fs::write(cg.join("memory.max"), (gib << 30).to_string()).unwrap();
    };
    limit(10);
    let mut b = Grown::under(scratch("way-limit"), Some(cg.to_path_buf()));
    b.grows(10);
    b.now += Duration::from_secs(2);
    b.broker.look(b.now);
    assert!(!b.mark.exists(), "within the count");
    limit(8);
    assert_eq!(b.pool.range().end, 4);
    let gives = |b: &mut Grown, n: usize| {
        assert!(b.until(|b| b.mark.exists()));
        std::fs::remove_file(&b.mark).unwrap();
        assert!(b.until(|b| b.broker.gave() == n));
    };
    // those past the count first, so the lane's two within it are held yet
    (1..=8).for_each(|n| gives(&mut b, n));
    assert!(b.pool.take_free().is_none(), "both of them");
    // its first, the fifth token, is past the count too
    (9..=10).for_each(|n| gives(&mut b, n));
    for _ in 0..3 {
        b.now += Duration::from_secs(2);
        b.broker.look(b.now);
    }
    assert!(!b.mark.exists() && !b.told(), "on its first alone");
    // none past the count held: it grows by the two within it, and by no more
    b.first = File::open("/dev/null").unwrap();
    (0..2).for_each(|_| assert!(b.until(Grown::told)));
    b.now += Duration::from_secs(2);
    b.broker.look(b.now);
    assert!(!b.mark.exists() && !b.told());
    limit(10);
    (0..8).for_each(|_| assert!(b.until(Grown::told)));
}

// Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
#[test]
fn a_joined_build_has_the_way_beside_its_fifo_and_takes_it_away_at_its_end() {
    let dir = scratch("way-joined");
    let p = Pool::of(&none, &dir, false).unwrap();
    let mut env = std::collections::BTreeMap::new();
    let joined = pool::join(&p, p.take_free().unwrap(), &mut env).unwrap();
    let fifo = fifo_of(&env);
    let _want = {
        assert_eq!(one_byte(&mut reader(&fifo)), Some(b'+'));
        p.want()
    };
    let mark = fifo.with_extension("yield");
    let laid = || {
        karo_base::poll::until(karo_base::poll::HUNG, Duration::from_millis(5), || {
            mark.exists()
        })
    };
    assert!(laid() && fifo.with_extension("go").exists());
    drop(joined);
    assert!(!mark.exists() && !fifo.with_extension("go").exists());
}

// Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
// Catches a wrapper that compiles on the token it gave back, one that waits when nothing asks it to or its broker is gone, and one that
// takes the mark for a question cargo asks the compiler.
#[test]
fn each_wrapper_takes_the_mark_and_compiles_once_it_is_told_to_go_on() {
    let dir = scratch("way-wrapper");
    for wrapper in [one_path(&dir, &dir).unwrap(), wrapper(&dir).unwrap()] {
        // written again by `install`: run as this process wrote it, it can be "Text file busy" while another test's fork holds it open
        let text = std::fs::read_to_string(&wrapper).unwrap();
        crate::write_executable(&wrapper, &text);
        takes_the_mark(&dir, &wrapper);
    }
}

fn takes_the_mark(dir: &Path, wrapper: &Path) {
    let started = |fifo: &Path, krate: &str| {
        let mut call = std::process::Command::new(wrapper);
        call.env(
            "CARGO_MAKEFLAGS",
            format!(
                "-j --jobserver-fds=fifo:{0} --jobserver-auth=fifo:{0}",
                fifo.display()
            ),
        );
        call.env("KARO_COMPILE_CACHE", "")
            .env("CARGO_CRATE_NAME", krate);
        call.arg("echo")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let fifo = dir.join(format!("jobserver-{}-0", std::process::id()));
    let (go, mark) = (fifo.with_extension("go"), fifo.with_extension("yield"));
    let mut told = pool::made(&go).unwrap();
    assert!(started(&fifo, "a").wait().unwrap().success(), "not asked");
    std::fs::write(&mark, "").unwrap();
    assert!(started(&fifo, "").wait().unwrap().success(), "no compile");
    assert!(mark.exists());
    let mut asked = started(&fifo, "a");
    assert!(karo_base::poll::until(
        karo_base::poll::HUNG,
        Duration::from_millis(2),
        || !mark.exists()
    ));
    assert!(asked.try_wait().unwrap().is_none(), "it waits");
    std::io::Write::write_all(&mut told, b"\n").unwrap();
    assert!(asked.wait().unwrap().success());
    // a pid past the kernel's most: that build's broker is gone
    let gone = dir.join("jobserver-99999999-0");
    std::fs::write(gone.with_extension("yield"), "").unwrap();
    assert!(started(&gone, "a").wait().unwrap().success());
    assert!(gone.with_extension("yield").exists());
}

// Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
// Catches a build that takes places and has no wrapper to give one back by (a coverage build), one whose cache's wrapper is taken from it, and
// a call whose tests would read the wrapper as theirs.
#[test]
fn a_call_that_only_compiles_joins_the_pool_with_a_wrapper_that_gives_way_unless_it_has_one() {
    let dir = scratch("way-every");
    let slots = pooled(&dir, 1);
    let world = World {
        slots,
        ..world_at(&dir, &dir.join("target"), "cargo".to_owned())
    };
    let wraps = |args: &[&str], had: Option<&str>| {
        let had = had.map(|w| ("RUSTC_WRAPPER".to_owned(), w.to_owned()));
        let mut env = had.into_iter().collect();
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let held = slot::around(&world, &args, &mut env);
        assert!(held.is_some());
        env.get("RUSTC_WRAPPER").cloned()
    };
    let ours = Some(dir.join(WRAPPER).display().to_string());
    assert_eq!(wraps(&["test", "--no-run"], None), ours);
    assert_eq!(wraps(&["clippy"], None), ours);
    assert_eq!(wraps(&["test"], None), None, "it runs tests");
    assert_eq!(wraps(&["check"], Some("w")), Some("w".to_owned()));
    // where it cannot be written the build goes on without
    std::fs::remove_file(dir.join(WRAPPER)).unwrap();
    std::fs::create_dir(dir.join(WRAPPER)).unwrap();
    assert_eq!(wraps(&["check"], None), None);
}
