// Develop's shared tools that do not build: one owed line and one repair for a failure of the code, a later failure joined to it, a good
// build closing it, and neither for a build that was killed or starved, which is built again. The tools'
// directory is a fixture's, and the clone's script a stand-in that records its call.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use karo_lane::lane_wake::{owes, take_unread_split};
use karo_queue::builder_queue::repairs;
use serde_json::{json, Value};

use super::super::handouts;
use super::super::tools_red::{look, WHY};
use super::{git, repo, Stand};
use crate::log;

const NOW: &str = "2026-12-24T01:00:00Z";
const CODE: &str = "warning: unused\n --> gate/crates/w/src/w.rs:1:1\nerror[E0425]: cannot find value `x`\n   --> gate/crates/lane/src/hold.rs:3:5\nerror: could not compile `karo_gate_lane` (lib) due to 1 previous error\n";
const KILLED: &str = "error: could not compile `karo_gate_lane` (lib)\n\nCaused by:\n  process didn't exit successfully: `rustc` (signal: 9, SIGKILL: kill)\n";
// a link that failed, as rustc says it round the linker's own words
const LINK: &str = "error: linking with `cc` failed: exit status: 1\n  = note: ";
const LINKED: &str =
    "\n\nerror: could not compile `karo_gate` (bin \"karo-gate\") due to 1 previous error\n";
const CHECK: &str = "failed karo-guard --self-check";
const CARGO: &str = "did not build (cargo exit 101; /t/build.log)";

struct World {
    dir: Stand,
    common: PathBuf,
    good: String,
    // how many ends of a build were written
    ends: Cell<u64>,
}

impl World {
    fn tools(&self) -> PathBuf {
        self.dir.path().join("tools")
    }

    fn look(&self) {
        let tools = self.tools().display().to_string();
        let env = |k: &str| (k == "KARO_TOOLS_DIR").then(|| tools.clone());
        look(&self.common, &env, NOW).unwrap();
    }

    // develop moved to a new commit of the tools' sources
    fn moved(&self, subject: &str) -> String {
        let at = self.dir.path();
        std::fs::create_dir_all(at.join("rust/gate")).unwrap();
        std::fs::write(at.join("rust/gate/x.rs"), subject).unwrap();
        git(at, &["add", "rust"]);
        git(at, &["commit", "-qm", subject]);
        git(at, &["branch", "-f", "develop"]);
        git(at, &["rev-parse", "HEAD"])
    }

    // its build failed, as the refresh leaves it
    fn fails(&self, tip: &str, words: &str, why: &str) {
        let t = &tip[..10];
        let log = self.tools().join("build.log");
        let before = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, format!("{before}l7r-tools: building develop's {t} from /c (z) with cargo c\n{words}l7r-tools: develop's {t} {why}, so it is kept off: the tools stay on develop's x (feature 464 T62)\n")).unwrap();
        self.ended("failed", tip);
    }

    // A build's end, `tip` in its file. The look tells one end from another by the file's time, and two real ones are minutes apart, so
    // each is written a second after the last, not within one tick of the file system's clock.
    fn ended(&self, file: &str, tip: &str) {
        let file = self.tools().join(file);
        std::fs::write(&file, format!("{tip}\n")).unwrap();
        self.ends.set(self.ends.get() + 1);
        age(&file, 60 - self.ends.get());
    }

    fn builds(&self, tip: &str) {
        self.ended("good/commit", tip);
        let _ = std::fs::remove_file(self.tools().join("failed"));
    }

    fn owed(&self) -> Vec<Value> {
        let mut lines = log::read(&self.common).to_vec();
        lines.retain(|l| l["event"] == "owed");
        lines
    }

    fn open(&self) -> Vec<String> {
        let open = repairs::open(&self.common);
        open.into_iter().map(|r| r.id).collect()
    }

    // one pool tree, held by the builder of `tasks`
    fn held(&self, tasks: &[&str]) {
        let tree = karo_text::builder_pool::Tree {
            tree: self.dir.path().join("b1"),
            feature: "main".to_owned(),
            tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
            since: NOW.to_owned(),
        };
        karo_text::builder_pool::write(&self.common, &[tree]).unwrap();
    }
}

// A clone whose shared tools are built of develop's tip.
fn world(tag: &str) -> World {
    let (dir, common) = repo(tag);
    let good = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["branch", "develop"]);
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(tools.join("good")).unwrap();
    let clone = karo_text::layout::Layout::from_common(&common).switch_home();
    std::fs::write(tools.join("on"), format!("{}\n", clone.display())).unwrap();
    std::fs::write(tools.join("build.log"), "").unwrap();
    let script = dir.path().join("scripts/hooks/lib/tool-source.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(script, "echo \"$1\" >> \"$2/looked\"\n").unwrap();
    let w = World {
        dir,
        common,
        good,
        ends: Cell::new(0),
    };
    w.builds(&w.good);
    w
}

// Asserts HOOK_AND_GUARD_BRANCH.failed_build_opens_repair.
#[test]
fn a_compile_failure_is_owed_once_with_one_repair_ready_for_a_fresh_builder() {
    let w = world("tools-red");
    w.look();
    assert!(w.owed().is_empty());
    let bad = w.moved("a shared crate changed");
    w.fails(&bad, CODE, CARGO);
    // seen by the runner's handouts, and said once however often they look
    let tools = w.tools().display().to_string();
    let env = |k: &str| (k == "KARO_TOOLS_DIR").then(|| tools.clone());
    assert!(handouts(&w.common, &env, NOW).is_empty());
    w.look();
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    let attempt = format!("karo-lane/attempts/tools-{}.log", &bad[..10]);
    let attempt = w.common.join(attempt);
    let error = "error[E0425]: cannot find value `x` at rust/gate/crates/lane/src/hold.rs:3:5";
    assert_eq!(owed[0]["line"], format!("lane: develop's shared tools do not build at {}, so every session stays on {}'s: {error}; the build's log {} - repair r1 is filed: the runner hands it out ahead of every other pick, and closes it if a later develop builds first", &bad[..10], &w.good[..10], attempt.display()));
    assert_eq!(owed[0]["why"], WHY);
    assert_eq!(owed[0]["repair"], "r1");
    assert!(owes(&w.common));
    assert!(std::fs::read_to_string(&attempt).unwrap().contains(CODE));
    // its brief names the failure and its crate
    let ready = repairs::offer(&w.common, &[]).ready;
    assert_eq!(ready.len(), 1);
    let command = "make builder-brief CRATE=\"rust/gate/crates/lane\" REPAIR=r1";
    assert_eq!(ready[0].command(), command);
    let read = format!(
        "develop's shared tools' failed build {}: {error}; rust/gate/crates/lane build",
        attempt.display()
    );
    assert_eq!(ready[0].read(), read);
}

// Asserts HOOK_AND_GUARD_BRANCH.failed_build_opens_repair.
#[test]
fn a_second_failure_joins_the_open_repair_and_a_good_build_closes_it_but_not_under_its_builder() {
    let w = world("tools-joined");
    w.fails(&w.moved("bad"), CODE, CARGO);
    w.look();
    let _ = take_unread_split(&w.common);
    w.fails(&w.moved("worse"), "", CHECK);
    w.look();
    assert_eq!(w.open(), ["r1"]);
    let said = take_unread_split(&w.common);
    assert_eq!(said.len(), 1);
    let joined = "repair r1 open for an earlier failure, is joined";
    assert!(said[0].1 && said[0].0.ends_with(joined), "{said:?}");
    let r = repairs::open(&w.common).remove(0);
    assert!(r.units.contains(&CHECK.to_owned()));
    assert!(std::fs::read_to_string(&r.attempt).unwrap().contains(CHECK));
    // a killed build started again is no good one: the repair stays
    w.fails(&w.moved("killed"), KILLED, CARGO);
    age(&w.tools().join("failed"), 700);
    w.look();
    w.look();
    assert!(!w.tools().join("failed").exists());
    w.look();
    assert_eq!(w.open(), ["r1"]);
    let mended = w.moved("mended");
    w.builds(&mended);
    w.held(&["r1"]);
    w.look();
    assert_eq!(w.open(), ["r1"]);
    w.held(&[]);
    w.look();
    w.look();
    assert!(w.open().is_empty());
    let line = format!(
        "lane: develop's shared tools build at {}: repair r1 closed, no builder needed",
        &mended[..10]
    );
    assert_eq!(take_unread_split(&w.common), [(line, true)]);
}

// Asserts HOOK_AND_GUARD_BRANCH.failed_build_opens_repair.
#[test]
fn a_failure_before_the_repair_s_hand_in_is_promoted_opens_no_second_one_and_one_after_it_does() {
    let w = world("tools-handed-in");
    let bad = w.moved("bad");
    w.fails(&bad, CODE, CARGO);
    w.look();
    // the fix is handed in on staging, and a develop without it fails
    let fix = w.moved("the fix");
    git(w.dir.path(), &["reset", "-q", "--hard", &bad]);
    let done = json!({"utc": NOW, "event": "done", "detail": "main r1", "commit": fix, "repair_of": "r1", "handed_in": true});
    let pool = w.common.join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{done}\n")).unwrap();
    assert!(w.open().is_empty());
    w.fails(&w.moved("promoted meanwhile"), CODE, CARGO);
    w.look();
    let last = w.owed().pop().unwrap();
    assert_eq!(last["repair"], "r1");
    assert_eq!(last["info"], true);
    assert!(w.open().is_empty());
    // the fix is on develop, which fails all the same: a repair of its own
    git(
        w.dir.path(),
        &["merge", "-q", "-s", "ours", "-m", "m", &fix],
    );
    let of = |c: &str| CODE.replace("lane/", c);
    let many = [CODE, &of("b/"), &of("c/"), &of("d/")].concat();
    w.fails(&w.moved("promoted with the fix"), &many, CARGO);
    w.look();
    assert_eq!(w.open(), ["r2"]);
    let line = w.owed().pop().unwrap()["line"].to_string();
    let more = "rust/gate/crates/c/src/hold.rs:3:5 (+1 more); the build's log";
    assert!(line.contains(more), "{line}");
}

fn age(file: &Path, secs: u64) {
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(secs);
    let f = std::fs::File::options().append(true).open(file).unwrap();
    f.set_modified(at).unwrap();
}

// Asserts HOOK_AND_GUARD_BRANCH.failed_build_opens_repair.
#[test]
fn a_killed_or_starved_build_opens_nothing_and_is_built_again_after_ten_minutes() {
    let w = world("tools-killed");
    let looked = w.dir.path().join("looked");
    let stamp = w.tools().join("failed");
    let tip = w.moved("starved");
    let link = |said: &str| format!("{LINK}{said}{LINKED}");
    // the build of 2026-12-24 that opened r708: its two signs apart, since either may come alone
    let (no_memory, aborted) = (
        link("LLVM ERROR: out of memory\n          Allocation failed"),
        link("collect2: fatal error: ld terminated with signal 6 [Aborted], core dumped"),
    );
    let exhausted = link("/usr/bin/ld: final link failed: memory exhausted");
    let starved = [
        (no_memory.as_str(), CARGO),
        (aborted.as_str(), CARGO),
        (exhausted.as_str(), CARGO),
        (KILLED, CARGO),
        ("", "did not build (cargo exit 137; /t/build.log)"),
        ("error: No space left on device (os error 28)\n", CARGO),
        ("", "could not be kept"),
        // a program made whose own check was killed, as bash says it
        ("/c/tool-refresh.sh: line 204: 1163408 Killed                  \"$tgt/tool/$b\" --self-check\n", CHECK),
        ("Terminated              \"$1/karo-guard\" --self-check\n", CHECK),
    ];
    for (secs, (words, why)) in (1..).zip(starved) {
        w.fails(&tip, words, why);
        age(&stamp, secs * 10);
        w.look();
        assert!(stamp.exists(), "{words}{why}");
        assert!(w.owed().is_empty() && w.open().is_empty(), "{words}{why}");
    }
    assert!(!looked.exists());
    age(&stamp, 700);
    // looked at as a new stamp, then found ten minutes old
    w.look();
    w.look();
    assert!(!stamp.exists());
    assert_eq!(std::fs::read_to_string(&looked).unwrap(), "check\n");
    assert!(w.owed().is_empty() && w.open().is_empty());
}

// Asserts HOOK_AND_GUARD_BRANCH.failed_build_opens_repair.
#[test]
fn an_error_placed_in_no_file_is_the_code_s_and_another_clone_s_tools_are_not_read() {
    let w = world("tools-unplaced");
    let words = "error: failed to parse manifest at `/t/src/rust/Cargo.toml`\n";
    w.fails(&w.moved("a manifest broken"), words, CARGO);
    let on = w.tools().join("on");
    let own = std::fs::read_to_string(&on).unwrap();
    std::fs::write(&on, "/elsewhere\n").unwrap();
    w.look();
    assert!(w.owed().is_empty());
    std::fs::write(&on, own).unwrap();
    w.look();
    assert_eq!(w.open(), ["r1"]);
}

// Asserts HOOK_AND_GUARD_BRANCH.failed_build_opens_repair.
#[test]
fn a_link_that_fails_for_a_symbol_is_the_code_s() {
    let w = world("tools-link");
    let words = format!("{LINK}rust-lld: error: undefined symbol: karo_x{LINKED}");
    w.fails(&w.moved("a symbol lost"), &words, CARGO);
    w.look();
    assert_eq!(w.open(), ["r1"]);
}
