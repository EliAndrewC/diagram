// A SHARED TOOLS' BUILD OF `develop` THAT FAILS OPENS ONE REPAIR (the GM, 2026-12-23: "as long as the act of a failing tool build after
// promotion notifies something, which then creates a, like, critical blocker task to fix things, then that's probably okay"). A builder
// and a promotion compile the changed crates alone, so a change that stops ANOTHER crate from compiling is first met when the shared tools
// are built of `develop`'s new tip (`scripts/hooks/lib/tool-refresh.sh`), which keeps the last good ones and stamps the tip `failed`.
//
// WHERE IT IS SEEN: the head of promotion's handouts ([`super::handouts`]), a thread beside its loop, every poll, whoever ran the build.
// That thread's next work is the pick, so a repair opened here is what it hands out next, and one closed here is handed to nobody.
//
// WHAT A POLL COSTS with nothing changed: the times of `failed` and `good/commit` and one small file, [`SEEN`], absent while the tools
// build. It holds those two times as last looked at, the repair, and whether the build is to be started again. The rest runs on a change.
//
// WHAT IS DONE:
// - FAILED FOR ITS CODE ([`by_code`]): one `integrate` entry `why` `develop`, the kind of develop's own red, and one `owed` line, left to
//   wake the session: the run list hands the entry out. While one is open, or handed in and not yet on `develop`, a later failing tip
//   joins it: its crates and its output are added, and the line owes nothing.
// - FAILED FOR A PASSING CAUSE (a process ended by a signal, no disk, no memory): no repair. The stamp, which would keep the tip from
//   being built again, is taken off after [`AGAIN`] and the build started again.
// - A GOOD BUILD SINCE: the repair is answered by a `moot` line and said. One a builder holds is left, as `moot/on_main.rs` leaves its
//   own, and closed at a later poll if that builder ends with nothing handed in.

use std::path::{Path, PathBuf};

use karo_gate_land_base::branches::short;
use karo_lane::lane_log::{ejected, write, MOOT};
use karo_lane::lane_wake::INFO;
use karo_lane::repair_type::TOOLS_BATCH;
use karo_queue::builder_queue::repairs::{self, INTEGRATE};
use serde_json::{json, Value};

use crate::tier::{self, DEVELOP_RED};
use crate::{ask, git, log, moot};

// The `owed` lines' `why`: how often this happens is their count (`docs/process/worktrees/part-4.md`).
// PROCESS: HOOK_AND_GUARD_BRANCH.failed_build_opens_repair
pub const WHY: &str = "tools-red";
// What was last looked at, in the lane's directory: the times of `failed` and `good/commit`, the repair, and `again` or nothing.
const SEEN: &str = "tools-red";
// How long a tip whose build failed for a passing cause waits before it is built again.
// PROCESS: GUESS
const AGAIN: std::time::Duration = std::time::Duration::from_secs(600);
// How many errors a line names before "+k more".
// PROCESS: GUESS
const NAMED: usize = 3;
// The words by which a program of the build says it was stopped or starved: cargo, rustc and its library in the first five; the linker, a
// program rustc starts and reports only as `linking with `cc` failed: exit status: 1`, in the rest - LLVM's or gcc's own `<program>: out
// of memory`, the GNU linker's `memory exhausted`, and `ld terminated with signal 6` from the gcc driver that ran it (main r708).
const PASSING: &[&str] = &[
    "signal: ",
    "No space left on device",
    "annot allocate memory",
    "memory allocation of",
    "couldn't create a temp dir",
    ": out of memory",
    "memory exhausted",
    " terminated with signal ",
];

// A failed build as its log tells it.
#[derive(Default)]
struct Failed {
    // What the refresh said of it: `did not build (cargo exit 101; <log>)`.
    why: String,
    // Its part of the log.
    words: String,
    // Each error with the file it names, and the `<crate> build` unit of each such file's crate.
    errors: Vec<String>,
    crates: Vec<String>,
}

fn first(file: &Path) -> String {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().next().unwrap_or_default().to_owned()
}

// The last failed build of `sha` in the tools' build log `text`: from the line that began it to the one that said it failed.
fn read(text: &str, sha: &str) -> Failed {
    let began = format!("l7r-tools: building develop's {} ", short(sha));
    let said = format!("l7r-tools: develop's {} ", short(sha));
    let from = text.rfind(&began).unwrap_or(text.len());
    let mut f = Failed::default();
    let mut error = None;
    for l in text[from..].lines() {
        f.words += l;
        f.words.push('\n');
        let end = l.strip_prefix(&said);
        if let Some((w, _)) = end.and_then(|r| r.split_once(", so it is kept off")) {
            w.clone_into(&mut f.why);
            break;
        }
        // a warning's file is no error's
        if l.starts_with("error") || l.starts_with("warning") {
            error = l.starts_with("error").then_some(l);
        } else if let Some(at) = l.trim_start().strip_prefix("--> ") {
            if let Some(e) = error.take() {
                // cargo names a file from the workspace's root, `rust/`
                f.errors.push(format!("{e} at rust/{at}"));
                let dir = at.split_once("/src/").map(|(d, _)| d);
                let unit = dir.map(|d| format!("rust/{d} build"));
                f.crates.extend(unit.filter(|u| !f.crates.contains(u)));
            }
        }
    }
    f
}

// Whether bash says in `line` that a program was ended by a signal: `<script>: line <n>: <pid> Killed ...`, or `Terminated` alone.
fn signalled(line: &str) -> bool {
    let pid = line
        .split_once(": line ")
        .and_then(|(_, rest)| rest.split_whitespace().nth(1));
    line.starts_with("Terminated ") || pid.is_some_and(|p| p.parse::<u32>().is_ok())
}

// Whether the build failed for its code: the compiler named an error in a file, or nothing was stopped or starved and either a program
// was made and does not run or an error was said. Everything else passes: a checkout or a copy that could not be made, a cargo ended by a
// signal, which says no error, a compiler or a program's own check killed.
fn by_code(f: &Failed) -> bool {
    let stopped = PASSING.iter().any(|p| f.words.contains(p)) || f.words.lines().any(signalled);
    let runs_not = f.why.starts_with("failed ") || f.why.starts_with("built no ");
    let error = f.words.lines().any(|l| l.starts_with("error"));
    !f.why.is_empty() && (!f.errors.is_empty() || !stopped && (runs_not || error))
}

// The entry a failing `tip` joins, and whether it is open: this module's open one, or its last where the hand-in that answers it is not on
// `tip` yet.
fn standing(common: &Path, tip: &str) -> Option<(Value, bool)> {
    let mut entries = crate::repairs::read(common);
    let batch = |e: &Value| e["batch"].as_str().unwrap_or_default().to_owned();
    entries.retain(|e| batch(e).starts_with(TOOLS_BATCH));
    let last = entries.pop()?;
    let id = last["repair"].as_str()?;
    if repairs::open(common).iter().any(|r| r.id == id) {
        return Some((last, true));
    }
    let lane = log::read(common);
    let coming = log::pool(common)
        .iter()
        .filter(|l| l["event"] == "done" && l["repair_of"] == id)
        .filter_map(|l| l["commit"].as_str())
        .any(|c| {
            let on = git::git(common, &["merge-base", "--is-ancestor", c, tip]).is_some();
            !on && !ejected(c, &lane)
        });
    coming.then_some((last, false))
}

// The failure `f` of `tip` said, and its repair opened or joined ([`standing`]): the repair.
fn failed(common: &Path, now: &str, tip: &str, good: &str, f: &Failed) -> Result<String, String> {
    let joined = standing(common, tip);
    let batch = format!("{TOOLS_BATCH}{}", short(tip));
    // a joined failure goes into the output its builder is told to read
    let dir = common.join(log::DIR).join(ask::ATTEMPTS);
    let attempt = joined
        .as_ref()
        .and_then(|(e, _)| e["attempt"].as_str().map(PathBuf::from))
        .unwrap_or_else(|| dir.join(format!("{batch}.log")));
    let before = std::fs::read_to_string(&attempt).unwrap_or_default();
    let text = format!(
        "{before}develop's {tip} {}\nwhat was promoted since the last good build: git log {good}..{tip} -- rust .cargo\n\n{}\n",
        f.why, f.words
    );
    tier::at(&dir, std::fs::create_dir_all(&dir))?;
    tier::at(&attempt, std::fs::write(&attempt, text))?;
    let mut what = f.errors[..f.errors.len().min(NAMED)].join("; ");
    if f.errors.is_empty() {
        what.clone_from(&f.why);
    } else if f.errors.len() > NAMED {
        what += &format!(" (+{} more)", f.errors.len() - NAMED);
    }
    let head = format!(
        "lane: develop's shared tools do not build at {}, so every session stays on {}'s: {what}; the build's log {}",
        short(tip),
        short(good),
        attempt.display()
    );
    let units = [vec![what], f.crates.clone()].concat();
    let mut v = json!({"id": batch, "snapshot": tip, "why": WHY});
    let (id, said) = if let Some((e, open)) = joined {
        v[INFO] = json!(true);
        let id = e["repair"].as_str().unwrap_or_default().to_owned();
        if open {
            crate::repairs::amend(common, &id, &units)?;
            (id, "open for an earlier failure, is joined")
        } else {
            (id, "handed in and not on develop yet, is waited for")
        }
    } else {
        let entry = write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch,
            why: DEVELOP_RED.to_owned(),
            units,
            attempt: attempt.to_string_lossy().into_owned(),
        };
        let id = write::file(common, now, &entry)?;
        (id, "is filed: the runner hands it out ahead of every other pick, and closes it if a later develop builds first")
    };
    v["line"] = json!(format!("{head} - repair {id} {said}"));
    v["repair"] = json!(id);
    tier::line(common, "owed", &v)?;
    Ok(id)
}

// `develop`'s `tip` builds: the repair `id`, where it is still open, answered moot and said. False while a builder holds it.
fn closed(common: &Path, now: &str, tip: &str, id: &str) -> Result<bool, String> {
    let held = karo_text::builder_pool::read(common);
    if held.iter().any(|t| t.tasks.iter().any(|k| k == id)) {
        return Ok(false);
    }
    if let Some(r) = repairs::open(common).into_iter().find(|r| r.id == id) {
        let why = format!("develop's shared tools build at {}", short(tip));
        let moot = json!({"utc": now, "event": MOOT, "repair_of": id, "moot": why, "batch": r.batch, "units": r.units});
        moot::append(common, &moot)?;
        let line = format!("lane: {why}: repair {id} closed, no builder needed");
        let v = json!({"id": r.batch, "snapshot": tip, "why": WHY, "repair": id, "closed": true, "line": line, INFO: true});
        tier::line(common, "owed", &v)?;
    }
    Ok(true)
}

// One look at `now` (the module's doc). Nothing where the shared tools are another clone's or none, as a test's fixture finds them.
//
// # Errors
//
// A line, an entry or a file that could not be written.
pub fn look(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Result<(), String> {
    let home = || PathBuf::from(env("HOME").unwrap_or_default()).join(".cache/l7r-tools");
    let tools = env("KARO_TOOLS_DIR").map_or_else(home, PathBuf::from);
    let (stamp, built) = (tools.join("failed"), tools.join("good/commit"));
    let dir = common.join(log::DIR);
    let file = dir.join(SEEN);
    let time = |f: &Path| std::fs::metadata(f).and_then(|m| m.modified()).ok();
    let red = time(&stamp);
    let seen = std::fs::read_to_string(&file).unwrap_or_default();
    if red.is_none() && seen.is_empty() {
        return Ok(());
    }
    let times = (format!("{red:?}"), format!("{:?}", time(&built)));
    let mut was = seen.lines();
    let mut part = || was.next().unwrap_or_default();
    let (was_red, was_good, id, again) = (part(), part(), part(), part());
    let same = was_good == times.1 && (red.is_none() || was_red == times.0);
    let age = red.and_then(|t| t.elapsed().ok()).unwrap_or_default();
    let due = !again.is_empty() && age >= AGAIN;
    if same && !due {
        return Ok(());
    }
    let clone = karo_text::layout::Layout::from_common(common).switch_home();
    if first(&tools.join("on")) != clone.to_string_lossy() {
        return Ok(());
    }
    if same {
        let _ = std::fs::remove_file(&stamp);
        karo_gate_land_base::tools_look::check(common);
        return Ok(());
    }
    let good = first(&built);
    if red.is_none() {
        if closed(common, now, &good, id)? {
            tier::at(&file, std::fs::remove_file(&file))?;
        }
        return Ok(());
    }
    let tip = first(&stamp);
    let text = std::fs::read(tools.join("build.log")).unwrap_or_default();
    let f = read(&String::from_utf8_lossy(&text), &tip);
    let (id, again) = if by_code(&f) {
        (failed(common, now, &tip, &good, &f)?, "")
    } else {
        (id.to_owned(), "again")
    };
    let text = format!("{}\n{}\n{id}\n{again}\n", times.0, times.1);
    tier::at(&dir, std::fs::create_dir_all(&dir))?;
    tier::at(&file, std::fs::write(&file, text))
}
