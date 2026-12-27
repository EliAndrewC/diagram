// PROCESS: `EXPENSIVE_RUN_NOT_REPEATED`
//
// `measure-hooks`: the expensive measurement is batched. A second `make done FULL=1` in a row with no engine edit and no commit
// between is refused once. A full gate within three hours of a green one is refused once too, unless a gate has gone red since:
// that run checks the fix. `MEASURE_OK` with a reason stands the guard aside.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::state::{field, session_file};
use l7r_hooks::protocol::{Answer, Event, Guard, OnPass};
use l7r_os::log::fire;
use l7r_os::session::Session;
use l7r_os::tool::ask_gate;
use l7r_text::shape::{strip_heredocs, strip_quotes};
use l7r_tree_walk::tree::written::written;
use l7r_tree_walk::tree::{realpath, walk};

// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls
// A make call that only prints its recipes: `-n` alone or in a cluster (`-sn`), `--dry-run`, `--just-print` or `--recon`, anywhere
// among its words (`make -C <tree> -n done`).
static DRY_RUN: std::sync::LazyLock<fancy_regex::Regex> = std::sync::LazyLock::new(|| {
    l7r_text::regex::build(
        r"\bmake\b[^;&|\n]*?\s(?:-[a-zA-Z]*n|--dry-run|--just-print|--recon)(?=\s|$)",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// `FULL=` with a value, among a call's words or before its make; an empty one is the plain gate, as the Makefile reads it.
static FULL: std::sync::LazyLock<fancy_regex::Regex> = std::sync::LazyLock::new(|| {
    l7r_text::regex::build(r#"(?:^|\s)FULL=["']?[^\s"']"#).unwrap_or_else(|e| unreachable!("{e}"))
});

pub const GUARD: Guard = Guard {
    name: "measure-hooks",
    events: &["PreToolUse", "status"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

// What one decision reads besides the event: the streak's file, its budget, the cadence, the clock and the tree's tools.
pub(crate) struct Seams {
    pub streak: PathBuf,
    pub budget: u64,
    pub cadence_s: i64,
    pub now: i64,
    pub tree: PathBuf,
}

// An environment variable read as a number, None where unset or not one.
fn number<T: std::str::FromStr>(k: &str) -> Option<T> {
    std::env::var(k).ok()?.parse().ok()
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let env = |k: &str| std::env::var(k).ok();
    let seams = Seams {
        streak: session_file(
            &event.input,
            env("MEASURE_STATE_DIR"),
            "/tmp/claude-measure",
            "measures",
        ),
        budget: number("MEASURE_BUDGET").unwrap_or(1),
        cadence_s: number("MEASURE_CADENCE_S").unwrap_or(10_800),
        now: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0)),
        tree: env("L7R_GUARD_TREE").map_or_else(
            || std::env::current_dir().unwrap_or_default(),
            PathBuf::from,
        ),
    };
    judge(event, session, &seams)
}

// The measurements in the streak since its last reset.
fn count(streak: &Path) -> u64 {
    std::fs::read_to_string(streak)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

fn reset(streak: &Path) {
    let _ = l7r_os::file_swap::put(streak, b"");
}

pub(crate) fn judge(event: &Event, session: &Session, s: &Seams) -> Vec<Answer> {
    if event.name == "status" {
        return vec![Answer::Print(format!(
            "measurements_since_reset={} budget={}",
            count(&s.streak),
            s.budget
        ))];
    }
    let ti = event
        .input
        .get("tool_input")
        .cloned()
        .unwrap_or(Value::Null);
    let cmd = field(&ti, "command");
    let shown: String = cmd.chars().take(200).collect();
    let log = |kind: &str, rule: &str| fire("measure", kind, &shown, rule, &event.input, session);
    if event.tool() != "Bash" {
        // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.streak_reset
        // an engine edit resets the streak; a test edit does not - writing one test and re-measuring is the loop this stops
        if is_engine(field(&ti, "file_path")) {
            reset(&s.streak);
        }
        return Vec::new();
    }
    // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.reasoned_escape
    match escape_or_refuse(cmd, "MEASURE_OK") {
        Escape::Escaped(why) => {
            fire(
                "measure",
                "escaped",
                &why,
                "measure-ok",
                &event.input,
                session,
            );
            reset(&s.streak);
            return Vec::new();
        }
        Escape::Refused(text) => {
            log("blocked", "MEASURE_OK-no-reason");
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.streak_reset
    if greedy_command(&event.input).contains("git commit") {
        reset(&s.streak);
        return Vec::new();
    }
    // the same edit made from the shell; the walk is asked only where a streak stands and the command names such a file
    let cwd = standing(event);
    if count(&s.streak) > 0
        && (cmd.contains(".rs") || cmd.contains("Cargo.toml"))
        && written(cmd, &cwd.to_string_lossy(), &home())
            .iter()
            .any(|p| is_engine(p))
    {
        reset(&s.streak);
    }
    let gates = gates(cmd, &cwd);
    for tree in gates.iter().filter_map(|g| g.tree.as_deref()) {
        if let Some(refused) = cadence(tree, s, &log) {
            return vec![refused];
        }
    }
    if gates.iter().any(|g| g.full) {
        return streak(event, s, &log);
    }
    Vec::new()
}

// Whether an edit of `path` makes the last figures stale: Rust source or a crate's manifest under `rust/`, whose every crate the gate
// measures, and no test code.
fn is_engine(path: &str) -> bool {
    let Some((_, inside)) = path.split_once("/rust/") else {
        return false;
    };
    let test = inside
        .split('/')
        .any(|part| part == "tests" || part == "tests.rs");
    let source = Path::new(inside).extension().is_some_and(|x| x == "rs");
    !test && (source || inside.ends_with("Cargo.toml"))
}

// Where the call's shell stands.
fn standing(event: &Event) -> PathBuf {
    Some(field(&event.input, "cwd"))
        .filter(|c| !c.is_empty())
        .map_or_else(
            || std::env::current_dir().unwrap_or_default(),
            PathBuf::from,
        )
}

fn home() -> String {
    l7r_text::env::opt("HOME").unwrap_or_default()
}

// One full gate a command runs: the directory it runs in, None where the command does not tell it, and whether it is `FULL=1`.
struct Gate {
    tree: Option<PathBuf>,
    full: bool,
}

// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls
// The full gates `cmd` runs, each read by its own words: a `make done` it runs, not one a comment names nor `make done-precheck`, and
// no dry run. The walk of the command finds each call and the directory its `cd`s and `-C`s put it in. A gate the walk does not open,
// inside a `bash -c` string, is read from the whole command, where the shell stands.
fn gates(cmd: &str, cwd: &Path) -> Vec<Gate> {
    let runs_done = |text: &str| l7r_base::make::invoked(text).iter().any(|t| t == "done");
    if !runs_done(cmd) {
        return Vec::new();
    }
    let full = |text: &str| FULL.is_match(text).unwrap_or(false);
    let calls: Vec<_> = walk(cmd, Some(&cwd.to_string_lossy()), "", &home())
        .targets
        .into_iter()
        .filter(|t| !t.redirect && runs_done(&t.head))
        .collect();
    if calls.is_empty() {
        let text = strip_heredocs(cmd);
        if DRY_RUN.is_match(&text).unwrap_or(false) {
            return Vec::new();
        }
        return vec![Gate {
            tree: Some(cwd.to_path_buf()),
            full: full(&text),
        }];
    }
    calls
        .into_iter()
        .filter(|t| !DRY_RUN.is_match(&strip_quotes(&t.head)).unwrap_or(false))
        .map(|t| Gate {
            full: full(&t.whole),
            // `make -C $X done` with an `$X` the walk does not know is placed in a directory `done`, which is none
            tree: t.path.map(PathBuf::from).filter(|p| p.is_dir()),
        })
        .collect()
}

// The command, read from the input's last `"command"` key to the input's last quote. Every later field is read with it, so a `git
// commit` named in a call's description resets the streak too. That reset is its one reader.
fn greedy_command(input: &Value) -> String {
    let raw = input.to_string().replace('\n', " ");
    let Some(key) = raw.rfind("\"command\"") else {
        return String::new();
    };
    let tail = raw[key + "\"command\"".len()..]
        .trim_start()
        .trim_start_matches(':')
        .trim_start();
    let Some(body) = tail.strip_prefix('"') else {
        return String::new();
    };
    body.rfind('"')
        .map_or_else(String::new, |end| body[..end].to_owned())
}

// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence
// The end, result and record of the last full gate that ran in the tree at `root`, from the store its clone's trees share: a record
// names its tree (`l7r-gate log run`), and one that names none is no tree's. An `already-verified` record is an earlier verdict reused
// with no run, so it is passed over.
fn last_gate(root: &Path) -> Option<(i64, String, String)> {
    let months = std::fs::read_dir(l7r_records::records::log_dir(
        root,
        l7r_records::records::RUN,
    ))
    .ok()?;
    let mut best: Option<(i64, String, String)> = None;
    let own = realpath(root);
    for f in months
        .filter_map(Result::ok)
        .filter_map(|m| std::fs::read_dir(m.path()).ok())
        .flatten()
        .filter_map(Result::ok)
    {
        let p = f.path();
        let Some(r) = std::fs::read_to_string(&p)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        else {
            continue;
        };
        let target = field(&r, "target");
        let Some(start) = parse_utc(field(&r, "utc")) else {
            continue;
        };
        if p.extension().is_some_and(|x| x == "json")
            && target == "done"
            && Path::new(field(&r, "tree")) == own
            && field(&r, "result") != "already-verified"
        {
            // the record's seconds, a number or a numeral
            let secs = r
                .get("seconds")
                .and_then(|v| {
                    v.as_f64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0.0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a run's seconds, far below an i64's reach"
            )]
            let end = start + secs as i64;
            if best.as_ref().is_none_or(|b| end > b.0) {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                best = Some((end, field(&r, "result").to_owned(), name));
            }
        }
    }
    best
}

// `YYYY-mm-ddTHH:MM:SSZ` as seconds since the epoch.
pub(crate) fn parse_utc(stamp: &str) -> Option<i64> {
    let b = stamp.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return None;
    }
    let num = |r: std::ops::Range<usize>| stamp[r].parse::<i64>().ok();
    let (year, month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let clock = num(11..13)? * 3600 + num(14..16)? * 60 + num(17..19)?;
    // days from the civil date (Howard Hinnant's algorithm), the inverse of `log::civil`
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some((era * 146_097 + day_of_era - 719_468) * 86_400 + clock)
}

// The work tree `cwd` stands in, and its git directory.
fn tree_of(cwd: &Path) -> (PathBuf, PathBuf) {
    let Some(root) = cwd
        .ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
    else {
        return (cwd.to_path_buf(), cwd.join(".git"));
    };
    let dot = root.join(".git");
    // a worktree's `.git` is a file naming its git directory
    let git = std::fs::read_to_string(&dot)
        .ok()
        .and_then(|t| t.strip_prefix("gitdir: ").map(|g| PathBuf::from(g.trim())))
        .map_or(dot, |g| if g.is_absolute() { g } else { root.join(g) });
    (root, git)
}

// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence
// A full gate run in `at` within the cadence of its tree's green one, refused once a green run.
fn cadence(at: &Path, s: &Seams, log: &dyn Fn(&str, &str)) -> Option<Answer> {
    let (root, git) = tree_of(at);
    let (end, result, id) = last_gate(&root)?;
    let age = s.now - end;
    // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_rerun_free
    let red = std::fs::metadata(git.join("gate-preflight-red"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let marker = s.streak.with_extension("measures.cadence");
    // the green runs already refused for, one a line: a session may gate two trees by turns
    let mut said = std::fs::read_to_string(&marker).unwrap_or_default();
    if result != "green" || age >= s.cadence_s || red > end || said.lines().any(|l| l == id) {
        return None;
    }
    said.push_str(&id);
    said.push('\n');
    let _ = l7r_os::file_swap::put(&marker, said.as_bytes()); // once per green run: re-issuing goes through
    log("blocked-cadence", "green-gate-cadence");
    Some(Answer::Refuse(format!(
        "BLOCKED (once): this tree's last full gate was GREEN {} min ago. Batch the expensive measurement; do not re-run it\n\
         after every small round of changes (GM 2026-10-08).\n\n\
         Do this instead, until the batch is done:\n \
         - after each fix: `make quick` (or `make rust-test CRATE=<the crate your change reaches>`) - seconds, never blocked\n \
         - after a map-changing fix: regenerate the maps it touches (`make map MAP=...`) and `make notes-census`\n \
         - claims: `make claims-owed` / `make claims-bundle` / impl-drift as you go - they are not the gate\n \
         - then ONE `make done` for the whole batch (feature 328: once per 4-5 waves, or before anything lands)\n\n\
         A run after a RED gate is not refused (that is fixing what it found). Re-issuing this command goes through.\n\
         (Escape: MEASURE_OK=\"<why: 2+ words, 8+ characters>\" in the command - a batch close, or a measurement a record needs.)\n",
        age / 60
    )))
}

// The second expensive measurement of a streak refused once; the first reminded, with the last runs' median.
fn streak(_event: &Event, s: &Seams, log: &dyn Fn(&str, &str)) -> Vec<Answer> {
    let n = count(&s.streak) + 1;
    // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once
    if n > s.budget {
        reset(&s.streak); // block ONCE - re-issuing goes straight through, so this cannot deadlock
        log("blocked", "streak-refused-once");
        return vec![Answer::Refuse(STREAK_REFUSAL.to_owned())];
    }
    // PROCESS: EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded
    // counted once the call has passed: a run another guard refused was not made, and its reminder was dropped with it
    let counted = Answer::OnPass(OnPass {
        apply: |with| {
            let file = with["file"].as_str().unwrap_or_default();
            let n = with["n"].to_string();
            let _ = l7r_os::file_swap::put(Path::new(file), n.as_bytes());
        },
        with: json!({"file": s.streak, "n": n}),
    });
    if n != 1 {
        return vec![counted];
    }
    log("reminded", "first-run-reminded");
    let cost = ask_gate(
        &s.tree,
        &l7r_base::kept_tree::files(&s.tree).join("scripts/gates/l7r-gate.sh"),
        &["measure", "gatecost", "done", "full"],
        "",
    );
    let line = if cost.ok() && !cost.out.is_empty() {
        format!(
            "The last runs of this measurement recorded a median of {} s. ",
            cost.out
        )
    } else {
        String::new()
    };
    let reminder = Answer::Notice(format!(
        "REMINDER (measure-hooks, once per batch of work): this is the expensive measurement. {line}The NEXT one in this streak is \
refused unless an engine edit or a git commit comes between - a test edit deliberately does not reset it, because writing one test \
and re-measuring is the loop this guard exists to stop (measured on feature 146: about an hour of re-deriving a coverage worklist \
the session already had). Work from the list instead: write the whole batch, run `make quick` or `make rust-test CRATE=...` between \
edits, and ask `make static` which lines no test reaches - its cover step lists them file by file, each crate's run again only when \
its inputs moved - and the commonest wrong answer is that the test covered the guard ABOVE the branch it was aimed at."
    ));
    vec![reminder, counted]
}

const STREAK_REFUSAL: &str = "BLOCKED: that is the second EXPENSIVE measurement in a row with no engine change and no commit between.

This is the expensive one; `make quick`, `make rust-test CRATE=` and `make static` are the cheap loop and are
never blocked, however often they run. Measured on feature 146: 20 full-gate runs, about an hour, almost all
of it re-deriving a coverage worklist the session already had written down.
(GUARD_EDIT_OK: feature 162 - the durations that used to be quoted here are gone rather than restated. A
number typed into a guard message in August is wrong in September and nothing tells anybody; `make audit`
and `l7r-gate measure gatecost` answer from the run log instead.)

Do this instead:
 - ASKING WHICH LINES A TEST REACHES? That is what the third run is usually for, and this is the slowest way
   to be told. `make static` lists, file by file, the lines no test reaches (its cover step, each crate run
   again only when its inputs moved; `make rust-test CRATE=<dir>` runs one crate's tests). It catches the commonest mistake this guard sees:
   a test that covers the guard ABOVE the branch it was aimed at (measured twice on feature 146, at ten
   minutes an answer).
 - You already know what the measurement will say. Work from the LIST, not from the run: write the whole
   batch of tests or fixes in one go.
 - Between edits run `make quick` (or `make rust-test CRATE=...`) - free, and it catches a broken test at once.
 - Measure ONCE when the batch is done. `CLAUDE.md`: \"Iterate on ONE artifact; run the full test bed exactly
   once, at the end.\"

(Escape: put MEASURE_OK in the command with a reason - a re-run after fixing a red the measurement itself
found, or a deliberate before/after pair for a record. An engine edit or a git commit resets this too.)
";

#[cfg(test)]
mod tests;
