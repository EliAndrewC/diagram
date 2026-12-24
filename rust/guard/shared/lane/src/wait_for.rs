// The conditional waiter: a condition the coordinator can wait on (a task's line on `develop`, a hand-in landed on `origin/main`,
// a ref at or past a commit, a lane batch landed), read in one place ([`parse`], [`holds`]) so that `make wait-for`, `make owe`'s
// `WHEN=`, the owed list's Stop and prompt lines (the escalation guard's `owed.rs`) and the coordinator's watchdog ask the same
// rule.
//
// `make wait-for COND=<condition>`, run with `run_in_background`, is [`wait`]: it exits, and so the harness wakes the session,
// the moment its condition holds, and at once where it already holds as it starts. Without the reading at the start, a session
// would go on waiting for an event that had already happened, with nothing to tell it so.
//
// Every reading is of git refs and of the lane's and pool's logs under the git common directory (`git --git-dir=<common>`), so it
// works from any tree and from the lane's own. A poll costs a few git processes, or for `landed:` one for each hand-in that no
// `landed` line lists, and one read of each log it needs. The wait polls every [`POLL_S`] and gives up at [`CEILING_S`], saying
// so, which wakes the session to arm it again or drop it.

use std::fmt;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

use serde_json::Value;

use l7r_base::state::field;

// The forms a condition takes, as a refusal names them.
pub const FORMS: &str = "on-develop:<feature> T<n>[,T<n>...] (each task's line on develop), landed:<feature> T<n>[,T<n>...] (each task's hand-in on origin/main), ref:<ref> <commit> (the ref at or past the commit), batch:<lane batch> (the batch landed)";

// The branch a task's line is filed onto.
pub const DEVELOP: &str = "develop";
// The ref a hand-in lands on, as the lane reads it (`lane_wake`'s heartbeat).
pub const MAIN: &str = "origin/main";

// PROCESS: `NO_POLLING`
//
// GUESS knob (`L7R_WAIT_FOR_POLL_S` overrides): seconds between two readings of a condition. This is a background process the
// harness tracks, not a hook: 15 s keeps a wake within a quarter minute of its event at a few git processes a reading.
pub const POLL_S: u64 = 15;

// PROCESS: GUESS
//
// GUESS knob (`L7R_WAIT_FOR_CEILING_S` overrides; 0 is none): how long a wait runs before it gives up and says so. It equals the
// no-poll guard's ceiling on a file wait (`WAIT_CEILING_S`, 90 minutes), so a condition that never comes (a mistyped task) wakes
// the session once a ceiling rather than never.
pub const CEILING_S: u64 = 5400;

// A condition the waiter reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    // Each task's line (its box, open or ticked) is on [`DEVELOP`], in its feature's files, in either layout.
    OnDevelop { feature: String, tasks: Vec<String> },
    // Each task has a hand-in (a `done` line of the pool's log) that [`MAIN`] holds, or a `landed` line of the lane lists.
    Landed { feature: String, tasks: Vec<String> },
    // `name` is at or past `commit` (the commit is its ancestor, or it).
    Ref { name: String, commit: String },
    // The lane's batch landed (a `landed` line of the lane's log).
    Batch(String),
}

impl fmt::Display for Cond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OnDevelop { feature, tasks } => {
                write!(f, "on-develop:{feature} {}", tasks.join(","))
            }
            Self::Landed { feature, tasks } => write!(f, "landed:{feature} {}", tasks.join(",")),
            Self::Ref { name, commit } => write!(f, "ref:{name} {commit}"),
            Self::Batch(id) => write!(f, "batch:{id}"),
        }
    }
}

// `text` read as a condition: None where it opens with none of the forms' words (a date, or a trigger in words, which
// `make owe`'s `WHEN=` also takes); `Some(Err)` naming the forms where it opens with one and does not follow it.
#[must_use]
pub fn parse(text: &str) -> Option<Result<Cond, String>> {
    let text = text.trim();
    let (kind, rest) = text.split_once(':')?;
    let words: Vec<&str> = rest
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|w| !w.is_empty())
        .collect();
    let bad = || Err(format!("`{text}` is no condition: {FORMS}"));
    let tasks = |words: &[&str]| -> Option<(String, Vec<String>)> {
        let (feature, ids) = words.split_first()?;
        let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
        let ok = l7r_base::names::is_key(feature)
            && !ids.is_empty()
            && ids
                .iter()
                .all(|t| t.strip_prefix(['T', 'S']).is_some_and(digits));
        ok.then(|| {
            (
                (*feature).to_owned(),
                ids.iter().map(|t| (*t).to_owned()).collect(),
            )
        })
    };
    Some(match kind.trim() {
        "on-develop" => tasks(&words).map_or_else(bad, |(feature, tasks)| {
            Ok(Cond::OnDevelop { feature, tasks })
        }),
        "landed" => {
            tasks(&words).map_or_else(bad, |(feature, tasks)| Ok(Cond::Landed { feature, tasks }))
        }
        // a ref holds slashes (`refs/heads/develop`, `origin/main`), so its words split at whitespace alone
        "ref" => match rest.split_whitespace().collect::<Vec<_>>()[..] {
            [name, commit]
                if commit.bytes().all(|b| b.is_ascii_hexdigit()) && commit.len() >= 7 =>
            {
                Ok(Cond::Ref {
                    name: name.to_owned(),
                    commit: commit.to_owned(),
                })
            }
            _ => bad(),
        },
        "batch" => match words[..] {
            [id] => Ok(Cond::Batch(id.to_owned())),
            _ => bad(),
        },
        _ => return None,
    })
}

// A git run against the common directory: its exit code (None where git did not start or was killed) and its output.
fn git(common: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    run("git", common, args)
}

// [`git`] by the program `program`, so a test can name one that cannot start.
fn run(program: &str, common: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let ran = l7r_base::spawn::output(
        Command::new(program)
            .arg("--git-dir")
            .arg(common)
            .args(args),
    );
    ran.map_or_else(
        |e| (None, String::new(), e.to_string()),
        |o| {
            let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_owned();
            (o.status.code(), text(&o.stdout), text(&o.stderr))
        },
    )
}

// Whether `commit` is `tip` or its ancestor: Err where git cannot say (an unknown name).
fn reaches(common: &Path, commit: &str, tip: &str) -> Result<bool, String> {
    match git(common, &["merge-base", "--is-ancestor", commit, tip]) {
        (Some(0), ..) => Ok(true),
        (Some(1), ..) => Ok(false),
        (_, _, err) => Err(format!(
            "git cannot say whether {tip} holds {commit}: {err}"
        )),
    }
}

fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// Whether `cond` holds under the git common directory `common`: `Some` the evidence where it does, None where not yet. Err where
// it cannot be read at all (a ref or commit git does not know).
//
// # Errors
//
// git did not start, or names an unknown ref or commit.
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
pub fn holds(common: &Path, cond: &Cond) -> Result<Option<String>, String> {
    match cond {
        Cond::OnDevelop { feature, tasks } => on_develop(common, feature, tasks),
        Cond::Landed { feature, tasks } => landed(common, feature, tasks),
        Cond::Ref { name, commit } => {
            let held = reaches(common, commit, name)?;
            let (_, tip, _) = git(common, &["rev-parse", name]);
            Ok(held.then(|| format!("{name} is at {}, at or past {}", short(&tip), short(commit))))
        }
        Cond::Batch(id) => Ok(batch_landed(common, id)),
    }
}

// The tasks' lines on [`DEVELOP`]: one `git grep` over the feature's files, in either layout (its tasks.md, its parts and its
// archive) for a column-0 box of each id, open or ticked.
fn on_develop(common: &Path, feature: &str, tasks: &[String]) -> Result<Option<String>, String> {
    let ids = tasks.join("|");
    let pattern = format!(r"^- \[[ xX]\] ({ids})( |$)");
    let specs = l7r_records::features::spec_dir::pathspecs_of(feature);
    let mut args = vec!["grep", "-h", "-o", "-E", &pattern, DEVELOP, "--"];
    args.extend(specs.iter().map(String::as_str));
    let (code, out, err) = git(common, &args);
    if !matches!(code, Some(0 | 1)) {
        return Err(format!("{DEVELOP}'s task lines cannot be read: {err}"));
    }
    let found = |t: &String| {
        out.lines()
            // the id is the first word past the box's `]`, whether `[ ]` or `[x]`
            .any(|l| {
                l.split_once(']')
                    .and_then(|(_, id)| id.split_whitespace().next())
                    == Some(t.as_str())
            })
    };
    let (_, tip, _) = git(common, &["rev-parse", DEVELOP]);
    Ok(tasks.iter().all(found).then(|| {
        format!(
            "{feature} {} on {DEVELOP} (at {})",
            tasks.join(", "),
            short(&tip)
        )
    }))
}

// A `landed:` condition reads the pool's log and the lane's, which run to megabytes, and the owed list's prompt line and Stop ask
// every open item's condition in turn. So each read is kept ([`read_once`]) for the process while its file's size and time stand;
// without that, a handful of such items costs the prompt seconds.
thread_local! {
    // PROCESS: NONE - one process's reads, each with its file's size and time when it was read.
    static READ: std::cell::RefCell<Vec<Kept>> = const { std::cell::RefCell::new(Vec::new()) };
}

// One read kept: its file, its tokens, the file's size and time when read, and the lines it gave.
struct Kept {
    file: std::path::PathBuf,
    tokens: Vec<String>,
    stamp: Option<(u64, std::time::SystemTime)>,
    lines: Rc<Vec<Value>>,
}

// `file`'s lines holding one of `tokens` (`lane_log::lines_with`), read again only where the file's size or time moved since this
// process last read them.
fn read_once(file: &Path, tokens: &[&str]) -> Rc<Vec<Value>> {
    let meta = std::fs::metadata(file).ok();
    let stamp = meta.and_then(|m| Some((m.len(), m.modified().ok()?)));
    let same = |k: &Kept| {
        k.file == file
            && k.tokens
                .iter()
                .map(String::as_str)
                .eq(tokens.iter().copied())
    };
    READ.with_borrow_mut(|kept| {
        if let Some(k) = kept.iter().find(|k| same(k) && k.stamp == stamp) {
            return Rc::clone(&k.lines);
        }
        let lines = Rc::new(crate::lane_log::lines_with(file, tokens));
        kept.retain(|k| !same(k));
        kept.push(Kept {
            file: file.to_path_buf(),
            tokens: tokens.iter().map(|t| (*t).to_owned()).collect(),
            stamp,
            lines: Rc::clone(&lines),
        });
        lines
    })
}

// The lane log's lines a `landed` condition reads: its `landed` and `eject` lines.
fn lane_lines(common: &Path) -> Rc<Vec<Value>> {
    let log = l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG);
    read_once(&log, &["\"landed\"", "\"eject\""])
}

// The lane log's `landed` lines.
fn landed_lines(common: &Path) -> Vec<Value> {
    lane_lines(common)
        .iter()
        .filter(|l| field(l, "event") == "landed")
        .cloned()
        .collect()
}

// Each task's hand-in held by [`MAIN`] (ancestry) or listed by a `landed` line; a task with several hand-ins (a repair's) holds
// where any one does. An ejected hand-in (`lane_log::ejected`) has not landed, though main's ancestry keeps it beside its revert.
fn landed(common: &Path, feature: &str, tasks: &[String]) -> Result<Option<String>, String> {
    let pool = read_once(&common.join(l7r_base::names::POOL_LOG), &["\"done\""]);
    let hand_ins = crate::lane_log::hand_ins(&pool);
    let listed: Vec<String> = landed_lines(common)
        .iter()
        .filter_map(|l| l.get("landed").and_then(Value::as_array).cloned())
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    let log = lane_lines(common);
    let mut said = Vec::new();
    for t in tasks {
        let commits: Vec<&str> = hand_ins
            .iter()
            .filter(|h| h.owned().iter().any(|(f, id)| f == feature && id == t))
            .map(|h| h.commit.as_str())
            .filter(|c| !crate::lane_log::ejected(c, &log))
            .collect();
        let mut on = None;
        for c in commits {
            if listed
                .iter()
                .any(|l| l.starts_with(c) || c.starts_with(l.as_str()))
                || reaches(common, c, MAIN)?
            {
                on = Some(c);
                break;
            }
        }
        let Some(c) = on else {
            return Ok(None);
        };
        said.push(format!("{feature} {t} ({})", short(c)));
    }
    Ok(Some(format!("landed on {MAIN}: {}", said.join(", "))))
}

// The batch's `landed` line, said.
fn batch_landed(common: &Path, id: &str) -> Option<String> {
    let lines = landed_lines(common);
    let line = lines.iter().find(|l| field(l, "batch") == id)?;
    let n = |k: &str| line.get(k).and_then(Value::as_array).map_or(0, Vec::len);
    Some(format!(
        "batch {id} landed at {} ({} landed, {} ejected)",
        field(line, "utc"),
        n("landed"),
        n("ejected")
    ))
}

// An owed item's condition, where its `when` is one, and whether it holds now: the evidence where it does. A `when` that is no
// condition, or one that cannot be read, holds nothing.
#[must_use]
pub fn row_holds(common: &Path, row: &Value) -> Option<String> {
    let cond = parse(field(row, "when"))?.ok()?;
    holds(common, &cond).ok().flatten()
}

// [`POLL_S`] and [`CEILING_S`], or their knobs.
#[must_use]
pub fn knobs() -> (u64, u64) {
    let read = |name: &str, or: u64| {
        l7r_base::env::opt(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(or)
    };
    (
        read("L7R_WAIT_FOR_POLL_S", POLL_S),
        read("L7R_WAIT_FOR_CEILING_S", CEILING_S),
    )
}

// What a wait ended with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ended {
    // The condition holds: its evidence, and whether it held already as the wait started.
    Holds { evidence: String, at_once: bool },
    // The ceiling passed first: the seconds waited.
    Ceiling(u64),
    // It could not be read as the wait started.
    Unreadable(String),
}

// The wait: reads `cond` at once and then every `poll` seconds (`sleep` sleeps them, `now` is the clock in seconds), until it
// holds or `ceiling` seconds (0: none) have passed. A reading that fails after the first is taken as not yet, since a git run may
// meet a ref being updated; the first one failing ends the wait, since the condition names something git does not know.
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
pub fn wait(
    common: &Path,
    cond: &Cond,
    (poll, ceiling): (u64, u64),
    now: &dyn Fn() -> u64,
    sleep: &dyn Fn(u64),
) -> Ended {
    let start = now();
    match holds(common, cond) {
        Err(e) => return Ended::Unreadable(e),
        Ok(Some(evidence)) => {
            return Ended::Holds {
                evidence,
                at_once: true,
            }
        }
        Ok(None) => {}
    }
    loop {
        let waited = now().saturating_sub(start);
        if ceiling > 0 && waited >= ceiling {
            return Ended::Ceiling(waited);
        }
        sleep(poll.max(1));
        if let Ok(Some(evidence)) = holds(common, cond) {
            return Ended::Holds {
                evidence,
                at_once: false,
            };
        }
    }
}

#[cfg(test)]
mod tests;
