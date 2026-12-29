// A FAILED TEST ASKED OF `develop` WHILE THE BATCH'S RUN GOES ON, and once more of the batch where `develop` passes it.
//
// - Promotion runs a failed test again at once, alone, and says so on a line of the attempt's file (`again.rs`). That file is looked at
//   while the checks run ([`beside`]): a test that failed twice gets its `failed` row in the lane's log at once, and `develop` is asked
//   those tests by name in a second tree with a build directory of its own ([`Second`]), so that the batch's build is not touched. The
//   answer is an `asked-develop` row: which tests passed there, which failed and which `develop` lacks. `after` is the minutes from the
//   failure to the answer, which should be under ten. Neither row is an `owed` one, so neither wakes anybody.
// - One crate is asked at a time, and the run's end waits for a question still going. A failure with no test named, a build's or a
//   crashed program's, is asked of the whole crate after the run (`red.rs`'s `probed`), in the second tree too.
// - `develop` holds a test and passes it: it is run once more on the batch, its own load gone, in the program that stands built
//   ([`left`]). It passes: its cause was in neither, so it is taken out of what `red.rs` reads, and reported as `again.rs` reports any
//   other test that passed. Where nothing else failed the batch is promoted. A test `develop` lacks is not run a third time: there its
//   pass says nothing.
// - The second tree's first build is made once, beside the runner's work ([`readied`]).
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop

use std::collections::BTreeSet;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use karo_lane_facts::builds_outside;
use serde_json::{json, Value};

use super::early::At;
use super::red::Snap;
use super::{again, leftover, line, untested, waited, Tier};
use crate::attribute::afresh::FRESH;
use crate::attribute::failed::failed;
use crate::attribute::Red;
use crate::log;

// What opens the line that answers for each test asked by name (`rust/gate/crates/rustc/src/rustc/only.rs`).
const BY_NAME: &str = "rust-checks: BY NAME ";

// How often the attempt's file is looked at in production.
// PROCESS: GUESS - half a second, against the minutes a question takes; a look reads what the file gained
pub const LOOK: Duration = Duration::from_millis(500);

// How many times what it held once built the second tree's build directory may hold, past which it is emptied and built again. No size
// of its own: 6 GB stood 4% above what 41 crates left on 2026-12-28, and a build that ends past the size is made at every start (S2216).
// PROCESS: GUESS - 2, about what the first tree's has grown to beside it
const GROWN: u64 = 2;

// How many of the last questions to `develop` name the crates the second tree is first built for.
// PROCESS: GUESS - 200, about a week's
const LAST: usize = 200;

// What a run says of a crate that failed one of its steps.
const FAILED_ON: &str = " FAILED on ";

const LOST: &str = "lane: the questions beside the run ended in a panic";

// Who uses the second tree now: a question, or its first build between two crates.
static TURN: Mutex<()> = Mutex::new(());

// The second tree, asked from a thread beside the run.
pub struct Second<'a> {
    // It brought to a commit, its path: `builder-tree check-develop` in production.
    pub tree: &'a (dyn Fn(&str) -> Result<PathBuf, String> + Sync),
    // One run in it, as the tier's own `make`.
    pub make: &'a (dyn Fn(&Path, &str, &Path) -> i32 + Sync),
    // How often the attempt's file is looked at.
    pub look: Duration,
}

// What a run answered for the tests `names` of the crate at `dir`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Answer {
    pub dir: String,
    pub names: Vec<String>,
    pub code: i32,
    pub minutes: f64,
    // its output
    pub said: String,
    pub passed: Vec<String>,
    pub failed: Vec<String>,
    pub lacking: Vec<String>,
}

impl Answer {
    // Whether the run judged the crate: it answered for its tests, passed, or says which step failed. A run that did not (a tool from
    // before `AGAIN=`, a `make` that was killed) is asked again of the whole crate, and never read as a red.
    pub fn judged(&self) -> bool {
        let named = [&self.passed, &self.failed, &self.lacking];
        self.code == 0 || named.iter().any(|n| !n.is_empty()) || self.said.contains(FAILED_ON)
    }
}

// The target that runs the tests `names` of the crate at `dir` alone, on no kept result.
fn by_name(dir: &str, names: &[String]) -> String {
    format!("rust-test CRATE={dir} AGAIN={} {FRESH}", names.join(","))
}

pub(super) fn minutes(began: Instant) -> f64 {
    (began.elapsed().as_secs_f64() / 0.6).round() / 100.0
}

// The tests `names` of the crate at `dir` asked in `tree`: `run` is given the target and gives its exit, its output appended to `attempt`.
pub(super) fn ask(
    tree: &Path,
    (dir, names): (&str, &[String]),
    attempt: &Path,
    run: &dyn Fn(&str) -> i32,
) -> Answer {
    let mut answer = Answer {
        dir: dir.to_owned(),
        names: names.to_vec(),
        ..Answer::default()
    };
    if !tree.join(dir).is_dir() {
        answer.lacking = names.to_vec();
        return answer;
    }
    let before = std::fs::metadata(attempt).map_or(0, |m| m.len());
    let began = Instant::now();
    answer.code = run(&by_name(dir, names));
    answer.minutes = minutes(began);
    answer.said = untested::output(attempt, usize::try_from(before).unwrap_or(0));
    let mut said = answer.said.lines().filter_map(|l| l.strip_prefix(BY_NAME));
    // a tree from before `AGAIN=` runs the whole crate and says no such line: its exit alone answers
    if let Some(r) = said.find_map(|l| serde_json::from_str::<Value>(l).ok()) {
        let of = |key: &str| again::names(&r, key).into_iter().map(str::to_owned);
        let (passed, failed) = (of("passed").collect(), of("failed").collect());
        let lacking = of("lacking").collect();
        (answer.passed, answer.failed, answer.lacking) = (passed, failed, lacking);
    }
    answer
}

// `asked` run in the second tree, brought to `develop` first, by whoever has the turn.
//
// # Errors
//
// The tree that could not be brought.
pub(super) fn in_second<R>(
    common: &Path,
    second: &Second,
    (develop, attempt): (&str, &Path),
    asked: &dyn Fn(&Path, &dyn Fn(&str) -> i32) -> R,
) -> Result<R, String> {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let tree = (second.tree)(develop)?;
    let run = |target: &str| {
        leftover::asked(common, target, attempt, &|| {
            (second.make)(&tree, target, attempt)
        })
    };
    Ok(asked(&tree, &run))
}

// The file `develop`'s answers for the batch `id` go into, beside its attempt's.
pub(super) fn develop_attempt(attempt: &Path, id: &str) -> PathBuf {
    attempt.with_file_name(format!("{id}-develop.log"))
}

// A crate's tests that failed twice, and when that was seen.
struct Twice {
    dir: String,
    names: Vec<String>,
    seen: Instant,
}

// What the threads beside a run read: the tier's own closures answer the runner's thread alone.
#[derive(Clone, Copy)]
struct Beside<'a> {
    common: &'a Path,
    id: &'a str,
    s: &'a str,
    d: &'a str,
    attempt: &'a Path,
    second: &'a Second<'a>,
}

// Set as it is dropped, so that a run that panics ends the look at its file too.
struct Ended<'a>(&'a AtomicBool);

impl Drop for Ended<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

// `run`, the checks that can compile, and beside it each of its tests that failed twice asked of `develop` (the module's doc): what the
// run came to, and the answers. With no second tree nothing is asked here.
//
// # Errors
//
// A row that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.develop_asked_first
pub(super) fn beside<R>(
    t: &Tier,
    at: &At,
    run: impl FnOnce() -> R,
) -> Result<(R, Vec<Answer>), String> {
    let Some(second) = &t.second else {
        return Ok((run(), Vec::new()));
    };
    let b = Beside {
        common: t.common,
        id: at.id,
        s: at.s,
        d: at.d,
        attempt: at.attempt,
        second,
    };
    let ended = AtomicBool::new(false);
    let (tell, told) = mpsc::channel();
    std::thread::scope(|s| {
        let looking = s.spawn(|| looked(b, &ended, &tell).map(|()| drop(tell)));
        let asking = s.spawn(move || {
            let answers = told.iter().map(|twice| asked(b, &twice));
            answers.collect::<Result<Vec<_>, String>>()
        });
        let ran = {
            let _ended = Ended(&ended);
            run()
        };
        looking.join().unwrap_or_else(|_| Err(LOST.to_owned()))?;
        let answers = asking.join().unwrap_or_else(|_| Err(LOST.to_owned()))?;
        Ok((ran, answers.into_iter().flatten().collect()))
    })
}

// The attempt's file looked at until the run has `ended`: each test that failed twice gets its row, and is told on.
fn looked(b: Beside, ended: &AtomicBool, tell: &mpsc::Sender<Twice>) -> Result<(), String> {
    let mut read = 0;
    loop {
        // asked before the look, so that the last look reads all the run wrote
        let last = ended.load(Ordering::Acquire);
        for r in again::said(&gained(b.attempt, &mut read)) {
            let names = again::names(&r, "failed");
            if names.is_empty() {
                continue;
            }
            let dir = r["crate"].as_str().unwrap_or_default().to_owned();
            line(
                b.common,
                "failed",
                &json!({"id": b.id, "snapshot": b.s, "crate": dir, "tests": names, "attempt": b.attempt.to_string_lossy()}),
            )?;
            let names = names.into_iter().map(str::to_owned).collect();
            let seen = Instant::now();
            let _ = tell.send(Twice { dir, names, seen });
        }
        if last {
            return Ok(());
        }
        std::thread::sleep(b.second.look);
    }
}

// The whole lines `file` gained since `read` bytes of it were read, and `read` moved past them. A file cut shorter since, as a run made
// again for a lost drive leaves it (`super::run_command`), is read on from its new end.
fn gained(file: &Path, read: &mut u64) -> String {
    let mut bytes = Vec::new();
    let _ = std::fs::File::open(file).and_then(|mut f| {
        *read = f.metadata()?.len().min(*read);
        f.seek(SeekFrom::Start(*read))?;
        f.read_to_end(&mut bytes)
    });
    let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1);
    *read += whole as u64;
    String::from_utf8_lossy(&bytes[..whole]).into_owned()
}

// `develop` asked the tests `twice` in the second tree, and its row; none where the tree could not be brought or
// the run judged nothing, so that the question is asked again after the run. Such a row holds a `why` and no `after`: the minutes of a
// question that got no answer would read as an answer in time.
fn asked(b: Beside, twice: &Twice) -> Result<Option<Answer>, String> {
    let attempt = develop_attempt(b.attempt, b.id);
    let of = (b.d, attempt.as_path());
    let answer = in_second(b.common, b.second, of, &|tree, run| {
        ask(tree, (&twice.dir, &twice.names), &attempt, run)
    });
    let mut row = json!({"id": b.id, "snapshot": b.s, "develop": b.d, "crate": twice.dir, "tests": twice.names,
                         "attempt": attempt.to_string_lossy()});
    match &answer {
        Ok(a) => {
            row["code"] = json!(a.code);
            row["minutes"] = json!(a.minutes);
            row["passed"] = json!(a.passed);
            row["failed"] = json!(a.failed);
            row["lacking"] = json!(a.lacking);
            if a.judged() {
                row["after"] = json!(minutes(twice.seen));
            } else {
                row["why"] = json!("the run judged nothing");
            }
        }
        Err(why) => row["why"] = json!(why),
    }
    line(b.common, "asked-develop", &row)?;
    Ok(answer.ok().filter(Answer::judged))
}

// The tests of the crate at `dir` that failed twice in the output `whole`, each once; none where a build of the crate failed too, which
// names no test.
pub(super) fn twice(whole: &str, reds: &[Red], dir: &str) -> Vec<String> {
    let built = |r: &&Red| r.of_step("build") && r.probed_crates().iter().any(|c| c == dir);
    if reds.iter().any(|r| built(&r)) {
        return Vec::new();
    }
    let mut all: Vec<String> = Vec::new();
    for r in again::said(whole).iter().filter(|r| r["crate"] == dir) {
        for n in again::names(r, "failed") {
            if !all.iter().any(|a| a == n) {
                all.push(n.to_owned());
            }
        }
    }
    all
}

// What is left of a red snapshot once the tests that passed at last are taken out of it.
pub(super) struct Left {
    // the output without them
    pub attempt: PathBuf,
    // the checks still red
    pub red: Vec<String>,
    // the crates whose every failure is gone
    gone: Vec<String>,
}

impl Left {
    // The snapshot's `events` without the test runs of the crates whose every failure is gone.
    pub fn events(&self, events: Vec<Value>) -> Vec<Value> {
        let kept = |mut e: Value| {
            if e["step"] == "test" {
                if let Some(crates) = e["crates"].as_array_mut().filter(|c| !c.is_empty()) {
                    let gone = |c: &Value| {
                        let c = c.as_str().unwrap_or_default().trim_end_matches('/');
                        self.gone.iter().any(|g| g == c)
                    };
                    crates.retain(|c| !gone(c));
                    if crates.is_empty() {
                        return None;
                    }
                }
            }
            Some(e)
        };
        events.into_iter().filter_map(kept).collect()
    }
}

// The tests of `answers` that `develop` holds and passes, run once more on the snapshot (the module's doc); what is left of its red, none
// where no test passed. `quick` are its red checks that `develop` fails alike.
//
// # Errors
//
// A tree that could not be brought, or a row or a file that could not be written.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop
pub(super) fn left(
    t: &Tier,
    snap: &Snap,
    answers: &[Answer],
    quick: &[String],
) -> Result<Option<Left>, String> {
    let asked: Vec<&Answer> = answers.iter().filter(|a| !a.passed.is_empty()).collect();
    if asked.is_empty() {
        return Ok(None);
    }
    let whole = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let attempt = snap
        .attempt
        .with_file_name(format!("{}-third.log", snap.id));
    // `develop` may have been asked in this very tree
    let tree = (t.tree)(snap.s)?;
    let mut cleared: BTreeSet<(String, String)> = BTreeSet::new();
    for a in asked {
        let run = |target: &str| waited(t, &tree, target, &attempt);
        let ran = ask(&tree, (&a.dir, &a.passed), &attempt, &run);
        line(
            t.common,
            "asked-again",
            &json!({"id": snap.id, "snapshot": snap.s, "crate": a.dir, "tests": a.passed, "code": ran.code, "passed": ran.passed,
                    "failed": ran.failed, "minutes": ran.minutes, "attempt": attempt.to_string_lossy()}),
        )?;
        if !ran.passed.is_empty() {
            again::third(&attempt, &whole, &a.dir, &ran.passed)?;
        }
        cleared.extend(ran.passed.into_iter().map(|n| (a.dir.clone(), n)));
    }
    if cleared.is_empty() {
        return Ok(None);
    }
    let is = |dir: &str, name: &str| cleared.contains(&(dir.to_owned(), name.to_owned()));
    // the one check that runs the crates' tests is red no more where its output, read whole, holds no other failure
    let all = failed(&whole).is_some_and(|f| f.iter().all(|f| is(&f.dir, &f.name)));
    let slow: Vec<&String> = snap.red.iter().filter(|c| !quick.contains(c)).collect();
    let red = if all && slow.len() == 1 {
        quick.to_vec()
    } else {
        snap.red.to_vec()
    };
    let (text, gone) = without(&whole, &is);
    let at = snap.attempt.with_file_name(format!("{}-left.log", snap.id));
    crate::tier::at(&at, std::fs::write(&at, text))?;
    let tests: Vec<String> = cleared.iter().map(|(d, n)| format!("{d} {n}")).collect();
    line(
        t.common,
        "cleared",
        &json!({"id": snap.id, "snapshot": snap.s, "tests": tests, "red": red, "promotes": red.is_empty()}),
    )?;
    Ok(Some(Left {
        attempt: at,
        red,
        gone,
    }))
}

// A failed crate's output in a run's: its head line, and up to the runner's next own line.
const HEAD: &str = "rust-checks: test FAILED on ";
const OURS: &str = "rust-checks: ";
const COUNT: &str = " crate(s) failed test";

// The output `whole` without the failed tests that `is` names, by crate and test, and the crates left with none. The reruns' own lines go
// too: each is reported from the attempt's file.
fn without(whole: &str, is: &dyn Fn(&str, &str) -> bool) -> (String, Vec<String>) {
    let (mut out, mut gone) = (String::new(), Vec::new());
    let mut lines = whole.lines().peekable();
    while let Some(l) = lines.next() {
        if l.starts_with(again::SAID) {
            continue;
        }
        let Some(dir) = l.strip_prefix(HEAD).map(str::trim) else {
            out.push_str(&recounted(l, gone.len()));
            continue;
        };
        let mut part: Vec<&str> = Vec::new();
        while let Some(l) = lines.next_if(|l| !l.starts_with(OURS)) {
            part.push(l);
        }
        let (text, some) = cut(&part, &|name| is(dir, name));
        if some {
            out.push_str(&format!("{l}\n{text}"));
        } else {
            gone.push(dir.to_owned());
        }
    }
    (out, gone)
}

// The line `l`, the runner's count of the failed crates less those `gone`; nothing where none is left.
fn recounted(l: &str, gone: usize) -> String {
    let count = l
        .strip_prefix(OURS)
        .and_then(|own| own.split_once(COUNT))
        .and_then(|(n, rest)| Some((n.parse::<usize>().ok()?, rest)));
    match count {
        Some((n, _)) if n <= gone => String::new(),
        Some((n, rest)) => format!("{OURS}{}{COUNT}{rest}\n", n - gone),
        None => format!("{l}\n"),
    }
}

// A crate's output `part` without the tests `is` names: their messages, their names on the lists, and their number on each result. Whether
// a failed test is left in it.
fn cut(part: &[&str], is: &dyn Fn(&str) -> bool) -> (String, bool) {
    let (mut out, mut some) = (String::new(), false);
    // whether the message being read is one that goes, and how many names went since the last result
    let (mut going, mut went) = (false, 0);
    for l in part {
        let head = l.strip_prefix("---- ");
        if let Some(name) = head.and_then(|h| h.strip_suffix(" stdout ----")) {
            going = is(name);
        } else if *l == "failures:" {
            going = false;
        } else if let Some(rest) = l.strip_prefix("test result: FAILED. ") {
            let count = rest.split("; ").find_map(|p| p.strip_suffix(" failed"));
            let count = count.and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
            let now = count.saturating_sub(went);
            some |= now > 0;
            (going, went) = (false, 0);
            if now > 0 {
                let (was, is) = (format!("; {count} failed"), format!("; {now} failed"));
                out.push_str(&format!("{}\n", l.replacen(&was, &is, 1)));
            }
            continue;
        } else if l.strip_prefix("    ").is_some_and(|n| !going && is(n)) {
            went += 1;
            continue;
        } else if l
            .strip_prefix("test ")
            .is_some_and(|r| r.strip_suffix(" ... FAILED").is_some_and(is))
        {
            continue;
        }
        if !going {
            out.push_str(l);
            out.push('\n');
        }
    }
    (out, some)
}

// The second tree's build directory, its path and how large it is; none where it is not there.
fn size_kib(cache: &Path) -> Option<u64> {
    let said = karo_os::tool::ask(
        Path::new("/"),
        "du",
        &["-skD", &cache.to_string_lossy()],
        "",
    );
    said.out.split_whitespace().next()?.parse().ok()
}

// The crates of the last questions to `develop`, each once.
fn crates(lane: &[Value]) -> Vec<String> {
    let of = |l: &&Value| l["event"] == "probe" || l["event"] == "asked-develop";
    let mut all: Vec<String> = Vec::new();
    for l in lane.iter().rev().filter(of).take(LAST) {
        if let Some(c) = l["crate"].as_str().filter(|c| !all.iter().any(|a| a == c)) {
            all.push(c.to_owned());
        }
    }
    all
}

// The second tree built for the crates `develop` was lately asked about, once: a file in the lane's directory says it was, and
// how many KiB its build directory `cache` then held. Past [`GROWN`] times that the directory is emptied and built again. A file with no size, one from
// before 2026-12-28, is given the directory's own as it is found. A crate's tests are built by asking it for a test no crate has. The turn is given
// up after each crate, so that a question waits for one crate's build at the most. An error is said in the lane's log and ends it; the
// runner's next start tries again.
//
// # Errors
//
// A tree that could not be brought, or a file that could not be written.
fn built(common: &Path, second: &Second, cache: &Path) -> Result<(), String> {
    let dir = common.join(log::DIR);
    let done = dir.join("develop-built");
    if let Ok(held) = std::fs::read_to_string(&done) {
        let Some(now) = size_kib(cache) else {
            return Ok(());
        };
        let Ok(held) = held.trim().parse::<u64>() else {
            return crate::tier::at(&done, std::fs::write(&done, now.to_string()));
        };
        if now <= held * GROWN {
            return Ok(());
        }
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        crate::tier::at(&done, std::fs::remove_file(&done))?;
        crate::tier::at(cache, builds_outside::removed(cache))?;
    }
    let crates = crates(&log::read(common));
    if crates.is_empty() {
        return Ok(());
    }
    let attempt = dir.join(crate::ask::ATTEMPTS).join("develop-built.log");
    let to = attempt.parent().unwrap_or(&dir);
    crate::tier::at(to, std::fs::create_dir_all(to))?;
    crate::tier::at(&attempt, std::fs::write(&attempt, ""))?;
    let began = Instant::now();
    let none = ["none::none".to_owned()];
    for c in &crates {
        let of = (karo_gate_land_base::branches::DEVELOP, attempt.as_path());
        in_second(common, second, of, &|tree, run| {
            ask(tree, (c, &none), &attempt, run)
        })?;
    }
    let kib = size_kib(cache);
    line(
        common,
        "develop-built",
        &json!({"crates": crates, "minutes": minutes(began), "kib": kib, "attempt": attempt.to_string_lossy()}),
    )?;
    let held = kib.map(|k| k.to_string()).unwrap_or_default();
    crate::tier::at(&done, std::fs::write(&done, held))
}

// [`built`], as the runner starts it on a thread of its own: `second`'s runs take an ordinary compiler place, `caches` is the root of the
// build directories.
pub fn readied(common: &Path, second: &Second, caches: &Path) {
    let tree = karo_text::layout::Layout::from_common(common)
        .role_tree(karo_text::builder_pool::CHECK_DEVELOP);
    let cache = karo_text::builder_pool::cache(caches, &tree);
    if let Err(why) = built(common, second, &cache) {
        let _ = line(common, "develop-built", &json!({"why": why}));
    }
}

#[cfg(test)]
mod tests;
