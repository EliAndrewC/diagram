// `l7r-gate reviews ledger-owed`: every pass of every check owes its row in the review ledger (feature 371; ported from
// `scripts/reviews/ledger_owed.py` by feature 449 T83, `ask:449-T83-scope`).
//
// WHY (the GM, 2026-10-10: *"a log of when our subagent checks find something that needs to be changed and when they don't, so that we
// can see how often they are paying off"*). The log is review ledger's measured table (`docs/records/review-ledger/`, its month files since 484 T04), and nothing made its rows get written:
// feature 328 ran 26 glyph checks and wrote none of their rows, rebuilt by hand at a batch's close. So every check's pass is logged when
// the agent returns (the guards' `checks::passes`, into `<git common dir>/check-passes.jsonl`, with its cost cells computed as `make
// review-cost` computes them), and a pass is ANSWERED by a measured row carrying its check and those same cells - the table copies its
// cost from `make review-cost`, never types it, so the cells identify the pass (two same-day rounds of one check on one subject are two
// passes with two costs).
//
// ```text
// ledger-owed [--log <jsonl>] [--ledger <md>]          list the unanswered passes, each with the row to add
// ledger-owed --write "<where the session recorded what it did>" [--session <sid>]
//                                                      append each unanswered pass's row, filled from the agent's own reply
//                                                      (the page-session runner, at each session's end)
// ledger-owed ... --brief                              the count, the first row and the command for the rest (a commit's notice)
// ledger-owed ... --refuse                             exit 1 while any is unanswered (the push)
// ledger-owed ... --refuse --landing <feature dir> --tasks "<ids>"
//                                                      `make land`'s first pass: an open task's plan review left to its landing
//                                                      (451 T147, `left.rs`), as `--refuse` alone leaves it at the push
// ledger-owed ... --refuse [--landing ... --tasks ...]  the lane's (`L7R_LANE_BATCH`, its tree, its batch open): only the batch's own
//                                                      tasks' passes refuse, the session's left to its own push (461 T122, `left/lane.rs`)
// ledger-owed ... --refuse --landing ... --tasks ...   a hand-in's (the ledger in the pool tree the registry holds for those tasks):
//                                                      only their passes refuse, the session's left to its own push (461 T124,
//                                                      `left/hand_in.rs`)
// ... --refuse --landing ... (or the lane's)           a row on `staging`'s tip answers its pass too: a landing writes none onto main,
//                                                      an owed one is filed onto `staging` (486 T09, `on_staging.rs`)
// ledger-owed --write-plan-reviews [--landing <feature dir> --tasks "<ids>"]
//                                                      append the row of each owed plan review that recorded its verdict (385 T72),
//                                                      but an open task's, its own landing's (451 T231, `left.rs`)
// ledger-owed --write specs/<feature dir>/ --landing <feature dir> --tasks "<ids>"
//                                                      the hand-in's write (486 T09, `land`'s `hand_in/rows.rs`): its own tasks'
//                                                      passes and the feature's traced ones,
//                                                      but another open task's, its own landing's (451 T305, `left.rs`)
// ledger-owed --write ... --by-hand                    `make ledger-owed WRITE=`: the landing's own rows refused (451 T105, below)
// ledger-owed --write ... [--subject <prompt head>] [--agent "<ids>"]
//                                                      only the passes named (`SUBJECT=`, `AGENT=`; 464 T87, `pick.rs`), the rest
//                                                      left owed for their own writes
// ledger-owed --write ... --commit "<message>"         the rows written committed alone onto HEAD's ledger, another cycle's
//                                                      uncommitted rows left in the tree (`COMMIT=`; 467 T42, `own_commit.rs`)
// ledger-passes                                        the settled passes as JSON (what `measure feature-report` costs, in process)
// ```
//
// Escape at the push: `LEDGER_ROWS_OK="<reason>"` in sync-with-main's environment, recorded in the bypass log.

mod left;
mod on_staging;
mod own_commit;
mod pick;
mod rows;
mod settle;
mod trace;

pub use left::Lane;
pub use settle::{line_key, settled, unanswered, RowKey, SETTLED};

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value};

use super::ledger::raised;
use super::reply;
use crate::record::args::{parse, Spec};
use crate::Reply;

// One logged pass: its fields, every value a string (`{k: str(v)}`), in the order the log wrote them.
pub type Pass = Map<String, Value>;

// The name the ledger write is recorded under in the usage log (feature 406 T03, D162): landings and `make ledger-owed` write rows
// unasked, so each write is an automatic step whose outcome `make tool-yield` reads (the `usage_log` record of `ledger_owed._usage`).
const USAGE_LOG_TOOL: &str = "ledger-owed-write";
const LOG: &str = "check-passes.jsonl";

// What a run reads of its process, handed in so a test runs in a scratch tree.
pub struct Env {
    // The working directory: relative paths, and the git directory the log and the kept costs are found by.
    pub cwd: PathBuf,
    // The gate's own tree (`L7R_GATE_TREE`), whose usage log records a write, as the Python recorded into its script's tree.
    pub tree: PathBuf,
    // `$HOME`, for the default transcripts directory.
    pub home: String,
    // `L7R_CACHE_OFF` set to anything but `0`: no kept costs read or written.
    pub cache_off: bool,
    // `L7R_CLAIMS_SHEET`, unset by default.
    pub claims_sheet: Option<String>,
    // The lane's batch, feature and tasks (`L7R_LANE_BATCH`, `SPECIFY_FEATURE`, `L7R_LAND_TICKS`; 461 T122, `left/lane.rs`).
    pub lane: Lane,
}

impl Env {
    // The process's own.
    #[must_use]
    pub fn of_process() -> Self {
        let cwd = std::env::current_dir().unwrap_or_default();
        Self {
            tree: std::env::var_os("L7R_GATE_TREE").map_or_else(|| cwd.clone(), PathBuf::from),
            cwd,
            home: std::env::var("HOME").unwrap_or_default(),
            cache_off: cache_off(std::env::var("L7R_CACHE_OFF").ok().as_deref()),
            claims_sheet: std::env::var("L7R_CLAIMS_SHEET").ok(),
            lane: Lane::of_process(),
        }
    }

    // A path as the process would open it: a relative one under the working directory.
    fn at(&self, path: &str) -> PathBuf {
        self.cwd.join(py_path(path))
    }

    // `git rev-parse --git-common-dir` in the working directory, stripped; "" where git says nothing.
    fn common_dir(&self) -> String {
        Command::new("git")
            .args(["rev-parse", "--git-common-dir"])
            .current_dir(&self.cwd)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default()
    }

    // `default_log`: the pass log under the common git directory (`.git` where there is none).
    fn default_log(&self) -> PathBuf {
        let out = self.common_dir();
        resolve(&self.at(if out.is_empty() { ".git" } else { &out })).join(LOG)
    }

    // `_kept_file`: where the costed passes are kept, none with the cache off or outside a repository.
    fn kept_file(&self) -> Option<PathBuf> {
        if self.cache_off {
            return None;
        }
        let out = self.common_dir();
        (!out.is_empty()).then(|| resolve(&self.at(&out)).join(settle::SETTLED))
    }

    // `review_cost.DEFAULT_ROOT`.
    fn default_root(&self) -> String {
        format!("{}/.claude/projects", self.home)
    }
}

// `L7R_CACHE_OFF` set to anything but "" or `0` turns the kept costs off.
fn cache_off(value: Option<&str>) -> bool {
    !matches!(value, None | Some("" | "0"))
}

// `Path(text)` as pathlib reads it: `.` components dropped, `.` for nothing.
fn py_path(text: &str) -> PathBuf {
    super::py_path(text)
}

// `Path.resolve()`: the longest existing prefix's real path, the rest appended, `..` folded.
fn resolve(path: &Path) -> PathBuf {
    if let Ok(real) = path.canonicalize() {
        return real;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => resolve(parent).join(name),
        (Some(parent), None) => resolve(parent)
            .parent()
            .unwrap_or(Path::new("/"))
            .to_path_buf(),
        _ => path.to_path_buf(),
    }
}

// A pass's field, none where the log wrote none.
fn field<'a>(p: &'a Pass, key: &str) -> Option<&'a str> {
    p.get(key).and_then(Value::as_str)
}

// A pass's field, "" where it has none (`p.get(key, "")`).
fn text<'a>(p: &'a Pass, key: &str) -> &'a str {
    field(p, key).unwrap_or("")
}

// `p[key]`, the Python's `KeyError` where it is missing.
fn required<'a>(p: &'a Pass, key: &str) -> Result<&'a str, String> {
    field(p, key).ok_or_else(|| format!("KeyError: '{key}'"))
}

// `re.sub(r"\s+", " ", cell).strip()`.
fn norm(cell: &str) -> String {
    l7r_base::py_text::collapse(cell)
}

// A ledger row of these cells: each normalized, its pipes turned to slashes.
fn row_of(cells: &[String]) -> String {
    let inner: Vec<String> = cells.iter().map(|c| norm(c).replace('|', "/")).collect();
    format!("| {} |", inner.join(" | "))
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("usage: l7r-gate reviews ledger-owed [--log LOG] [--ledger LEDGER] [--refuse] [--transcripts DIR] [--write WHERE] [--session SID] [--write-plan-reviews] [--by-hand] [--landing FEATURE] [--tasks IDS] [--subject HEAD] [--agent IDS] [--commit MESSAGE] [--brief]\nl7r-gate reviews ledger-owed: error: {why}\n"),
        2,
    )
}

// The ledger write recorded in the gate tree's usage log as an automatic step (`_usage`), by the one writer (feature 449 T129).
fn record_usage(env: &Env, outcome: &str) {
    l7r_base::usage::record(&env.tree, USAGE_LOG_TOOL, "step", outcome);
}

// The ledger opened to append, created as `open(..., "a")` creates it.
fn open_append(ledger: &Path) -> Result<std::fs::File, String> {
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(ledger)
        .map_err(|e| format!("{}: {e}", ledger.display()))
}

// One row appended: to the last file of its month where the ledger is the folder (484 T04, `l7r_records::ledger::folder`), else to
// the file named (a `.md`, as tests and a copy give it). Returns the file written.
fn write_row(ledger: &Path, row: &str) -> Result<PathBuf, String> {
    use std::io::Write as _;
    if ledger.extension().is_some_and(|e| e == "md") {
        open_append(ledger)?
            .write_all(format!("{row}\n").as_bytes())
            .map_err(|e| e.to_string())?;
        return Ok(ledger.to_path_buf());
    }
    l7r_records::ledger::folder::append(ledger, row, &l7r_records::attempts::today())
        .map_err(|e| format!("{}: {e}", ledger.display()))
}

// `ledger_owed.py`'s command line.
#[must_use]
pub fn cli(args: &[String], env: &Env) -> Reply {
    let specs = [
        Spec::value("--log"),
        Spec::value("--ledger"),
        Spec::flag("--refuse"),
        Spec::value("--transcripts"),
        Spec::value("--write"),
        Spec::value("--session"),
        Spec::flag("--write-plan-reviews"),
        Spec::flag("--by-hand"),
        Spec::value("--landing"),
        Spec::value("--tasks"),
        Spec::flag("--brief"),
        Spec::value("--subject"),
        Spec::value("--agent"),
        Spec::value("--commit"),
    ];
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let default_root = env.default_root();
    let opts = Opts {
        log: p.text("--log", ""),
        ledger: p.text("--ledger", l7r_records::ledger::folder::DIR),
        refuse: p.on("--refuse"),
        transcripts: p.text("--transcripts", &default_root),
        write: p.text("--write", ""),
        session: p.text("--session", ""),
        plan_reviews: p.on("--write-plan-reviews"),
        by_hand: p.on("--by-hand"),
        landing: p.text("--landing", ""),
        tasks: p.text("--tasks", ""),
        shown: if p.on("--brief") { 1 } else { usize::MAX },
        pick: pick::Pick::new(p.text("--subject", ""), p.text("--agent", "")),
        commit: p.text("--commit", ""),
    };
    if opts.pick.on() && opts.write.is_empty() {
        return usage("--subject and --agent filter a --write (464 T87)");
    }
    if !opts.commit.is_empty() && opts.write.is_empty() {
        return usage("--commit commits a --write's rows (467 T42)");
    }
    run(&opts, env).unwrap_or_else(|why| raised(String::new(), "ledger-owed", &why))
}

// `ledger-passes`: `settled(distinct(load_passes(default_log())), kept_file=_kept_file())` as JSON - the passes `feature_report.py`
// read by this command until feature 449 T119 ported the report, which now asks [`passes`] in process; the command stays, the one
// view of the settled passes from the shell.
#[must_use]
pub fn passes_cli(args: &[String], env: &Env) -> Reply {
    if !args.is_empty() {
        return reply(
            String::new(),
            "usage: l7r-gate reviews ledger-passes\n".to_owned(),
            2,
        );
    }
    match passes(env) {
        Ok(ps) => reply(
            format!(
                "{}\n",
                Value::from(ps.into_iter().map(Value::Object).collect::<Vec<_>>())
            ),
            String::new(),
            0,
        ),
        Err(why) => raised(String::new(), "ledger-passes", &why),
    }
}

// The settled passes `ledger-passes` prints, which `l7r-gate measure feature-report` costs in process (feature 449 T119, where the
// Python ran this command).
//
// # Errors
//
// Where the pass log or a transcript cannot be read, as the command's raise.
pub fn passes(env: &Env) -> Result<Vec<Pass>, String> {
    settle::load_passes(&env.default_log())
        .map(|ps| settle::distinct(&ps))
        .and_then(|ps| {
            settle::settled(
                &ps,
                Path::new(&env.default_root()),
                env.kept_file().as_deref(),
            )
        })
}

// The command line, read.
struct Opts<'a> {
    log: &'a str,
    ledger: &'a str,
    refuse: bool,
    transcripts: &'a str,
    write: &'a str,
    session: &'a str,
    plan_reviews: bool,
    by_hand: bool,
    landing: &'a str,
    tasks: &'a str,
    // how many owed rows the listing shows: every one, or the first under `--brief` (a commit's notice, 451 T170)
    shown: usize,
    // the passes a write is filtered to (464 T87)
    pick: pick::Pick,
    // the message a write's own rows are committed under, alone (467 T42, `own_commit.rs`); "" for no commit
    commit: &'a str,
}

// `main` after its arguments.
fn run(o: &Opts, env: &Env) -> Result<Reply, String> {
    let ledger = env.at(o.ledger);
    let log = if o.log.is_empty() {
        env.default_log()
    } else {
        env.at(o.log)
    };
    // the transcripts' directory as given, not joined to the working directory: the kept costs record each transcript's path under it
    // (`str(path)`), relative where it was
    let transcripts = py_path(o.transcripts);
    // one index of each agent's transcript, the costing's, asked again by whose a pass is and a plan review's reply (477 T322)
    let mut found = settle::Transcripts::new(&transcripts);
    let kept_file = env.kept_file();
    let passes = settle::distinct_owned(settle::costed(
        settle::load_passes(&log)?,
        &mut found,
        kept_file.as_deref(),
    )?);
    let text = if ledger.exists() {
        l7r_records::ledger::folder::read(&ledger)
            .map_err(|e| format!("{}: {e}", ledger.display()))?
    } else {
        String::new()
    };
    let owed = trace::told(settle::unanswered(&passes, &text)?, &mut found)?;
    // the ledger is `docs/records/review-ledger/` (484 T04; the one file `docs/records/review-ledger.md` from 484 T11,
    // `dev/review-ledger.md` before), so the repository is three up either way
    let repo = resolve(&ledger)
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let lane = o.refuse && env.lane.runs(&repo);
    let landing = landing_of(o, env, lane);
    // a landing's or the lane's refusal reads `staging`'s rows too: a row owed at landing is filed there, never onto main (486 T09)
    let owed = if o.refuse && (lane || !o.landing.is_empty()) {
        on_staging::still_owed(owed, &repo)?
    } else {
        owed
    };
    if o.plan_reviews {
        // an open task's plan review is its own landing's row (451 T231, `left.rs`): the push's write leaves it, the landing's
        // (`--landing --tasks`) writes its own tasks'; the note names only the plan reviews left, the check's own note the rest
        let reviews: Vec<Pass> = owed
            .iter()
            .filter(|p| field(p, "subject").is_some_and(|s| s.starts_with(rows::PLAN_REVIEW)))
            .cloned()
            .collect();
        let (kept, whose) = left::split(&reviews, &repo, &mut found, &landing);
        let made = rows::plan_review_rows(&kept, &mut found, &repo)?;
        if !made.is_empty() {
            for row in &made {
                write_row(&ledger, row)?;
            }
        }
        record_usage(env, outcome(made.is_empty()));
        return Ok(reply(
            format!(
                "ledger-owed: {} plan review row(s) written\n{}",
                made.len(),
                left::note(&whose)
            ),
            String::new(),
            0,
        ));
    }
    if !o.write.is_empty() {
        return write_owed(o, env, &owed, (&ledger, &repo), &mut found);
    }
    // every reader leaves an open task's pass to that task's landing or session (451 T147, T157, `left.rs`): the refusals, and since
    // 451 T231 the listing and a commit's notice, which named such rows as owed with "WRITE=", which refuses them
    let (kept, mut note) = kept_of(o, env, &owed, (&repo, &mut found), &landing, lane);
    let owed = if o.refuse {
        kept
    } else {
        // ...and a listing names a recorded plan review no landing is left to write as the next push's, never as WRITE='s (451 T105)
        let mut listed = Vec::new();
        let mut pushed = 0;
        let mut records = rows::Records::default();
        for p in kept {
            if rows::recorded_plan_review_in(&p, (&mut found, &mut records), &repo)? {
                pushed += 1;
            } else {
                listed.push(p);
            }
        }
        settle::keep_learned(&mut found, kept_file.as_deref());
        if pushed > 0 {
            let _ = writeln!(note, "ledger-owed: {pushed} recorded plan review row(s) the next filing writes (make file-staged's --write-plan-reviews, 486 T09; 451 T231)");
        }
        listed
    };
    if owed.is_empty() {
        return Ok(reply(note, String::new(), 0));
    }
    let mut said = format!("ledger-owed: {} check pass(es) have no row in docs/records/review-ledger.md's measured table - write them from each agent's reply: make ledger-owed WRITE=\"<where you recorded what you did>\"; or add each by hand, filling the ?s:\n", owed.len());
    // PROCESS: GUARD_MESSAGE_TERSE.list_capped
    // A COMMIT'S NOTICE IS THE COUNT, THE FIRST ROW AND THE COMMAND FOR THE REST (451 T170, `--brief`, the ledger guard's): every
    // row on each commit was 1,695 characters a notice, 122 times in the coordinator's session, up to 7,547, measured 2026-11-23. The
    // history the notice no longer says: `WRITE=` is feature 385 FR-019's, a row's cost cells (`make review-cost`) feature 371's.
    // `o.shown` is 1 under `--brief` (the notice's one row) and every row without it, by hand (`run`'s parse; 485 T125).
    let shown = &owed[..o.shown.min(owed.len())];
    for p in shown {
        said.push_str("  ");
        said.push_str(&rows::row_for(p));
        said.push('\n');
    }
    if shown.len() < owed.len() {
        let _ = writeln!(said, "  ... `make ledger-owed` lists all {}", owed.len());
    }
    said += "  (its cost cells: `make review-cost`; the push refuses until each pass has its row, or LEDGER_ROWS_OK=\"<reason>\")\n";
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
    Ok(if o.refuse {
        reply(note, said, 1)
    } else {
        reply(note + &said, String::new(), 0)
    })
}

// The owed passes a reader counts and the note of those it leaves (`left.rs`): a refusal that is the lane's (`lane`) or a hand-in's
// leaves the session's own passes to the session's own push too (461 T122, T124).
fn kept_of<'a>(
    o: &Opts,
    env: &Env,
    owed: &[Pass],
    (repo, transcripts): (&'a Path, &mut settle::Transcripts<'a>),
    landing: &left::Landing,
    lane: bool,
) -> (Vec<Pass>, String) {
    let hand_in = o.refuse && !lane && left::hand_in(repo, landing);
    if !(lane || hand_in) {
        let (kept, whose) = left::split(owed, repo, transcripts, landing);
        return (kept, left::note(&whose));
    }
    let (kept, whose, session) = left::split_lane(owed, repo, transcripts, landing);
    let said = if lane {
        left::lane_note(&env.lane.batch, session)
    } else {
        left::hand_in_note(landing, session)
    };
    (kept, left::note(&whose) + &said)
}

// The landing a run asks as: the one `--landing --tasks` name, else, for a refusal that is the lane's (461 T122, `left/lane.rs`) -
// the push, which names none - the batch's feature and tasks, as the lane's runner and the landing export them.
fn landing_of<'a>(o: &Opts<'a>, env: &'a Env, lane: bool) -> left::Landing<'a> {
    if lane && o.landing.is_empty() {
        return left::Landing {
            feature: &env.lane.feature,
            tasks: env.lane.ticks.split_whitespace().collect(),
        };
    }
    left::Landing {
        feature: o.landing,
        tasks: o.tasks.split_whitespace().collect(),
    }
}

// The usage log's outcome of a write: `unchanged` where it wrote nothing.
fn outcome(nothing: bool) -> &'static str {
    if nothing {
        "unchanged"
    } else {
        "changed"
    }
}

// A write by hand's passes sorted (451 T105, 461 T166; `write_owed` says why): those it writes, the recorded plan reviews it refuses,
// the open tasks it leaves passes to and how many it leaves. (Split from `write_owed` by lane-111's fix-up r159, clippy's 100-line
// bar.)
fn by_hand<'a>(
    mine: &[Pass],
    repo: &'a Path,
    transcripts: &mut settle::Transcripts<'a>,
) -> Result<(Vec<Pass>, usize, Vec<String>, usize), String> {
    let (mut kept, mut refused, mut left_to, mut left_passes) = (Vec::new(), 0, Vec::new(), 0);
    let none = left::Landing {
        feature: "",
        tasks: Vec::new(),
    };
    for (p, side) in left::sides(mine, repo, transcripts, &none) {
        if let left::Side::Left(whose) = side {
            left_passes += 1;
            if !left_to.contains(&whose) {
                left_to.push(whose);
            }
        } else if rows::recorded_plan_review(&p, transcripts, repo)? {
            refused += 1;
        } else {
            kept.push(p);
        }
    }
    Ok((kept, refused, left_to, left_passes))
}

// `--write`: each owed pass of the session (or, for a feature's specs directory, each traced to that feature) appended as a row
// filled from its agent's reply; its places are the ledger and its repository,
// `transcripts` the run's one index of them (502 T83: a session's write looked each of the 693 owed passes up among every session).
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
fn write_owed<'a>(
    o: &Opts,
    env: &Env,
    owed: &[Pass],
    (ledger, repo): (&Path, &'a Path),
    transcripts: &mut settle::Transcripts<'a>,
) -> Result<Reply, String> {
    let mut mine = Vec::new();
    // a filtered write's other passes stay owed for their own writes (464 T87, `pick.rs`)
    let mut outside = 0;
    for p in owed {
        if !o.pick.takes(p) {
            outside += 1;
        } else if o.session.is_empty() || rows::session_of(p, transcripts) == o.session {
            mine.push(p.clone());
        }
    }
    let feat = trace::feature_of(o.write);
    if let Some(num) = feat.as_deref().filter(|_| o.session.is_empty()) {
        // a page session's own passes are its feature's already
        let questions = trace::feature_questions(num, repo, env)?;
        // A LANDING'S WRITE IS ITS OWN TASKS' (451 T305, `left.rs`): another open task's pass is left to that task's landing though
        // the feature's trace reaches it, and its own tasks' pass is written though the trace does not; a write no landing asks
        // (`--landing` not given) is the trace's alone, as before
        let landing = left::Landing {
            feature: o.landing,
            tasks: o.tasks.split_whitespace().collect(),
        };
        let sides = if o.landing.is_empty() {
            mine.into_iter().map(|p| (p, left::Side::Unowned)).collect()
        } else {
            left::sides(&mine, repo, transcripts, &landing)
        };
        let mut kept = Vec::new();
        for (p, side) in sides {
            let written = match side {
                left::Side::Left(_) => false,
                left::Side::Own => true,
                left::Side::Unowned => trace::belongs(&p, num, &questions, repo, transcripts)?,
            };
            if written {
                kept.push(p);
            }
        }
        mine = kept;
    }
    // THE LANDING'S OWN ROWS, REFUSED BY HAND (451 T105): a recorded plan review's row is written by every push route itself
    // (`--write-plan-reviews`), so a session's `make ledger-owed WRITE=` that writes it first, uncommitted, has it written twice - a
    // landing alone writes it again in its worktree (measured 2026-11-21 at the T82-T101 landing: four rows on each side, the same four
    // passes with different `applied or filed as` cells, and the clone could not take the tip)
    let mut refused = 0;
    // ...AND ANOTHER OPEN TASK'S PASS, LEFT BY HAND (461 T166): the clone's pass log is every worktree's, so a write by hand in the
    // clone or in a builder's tree wrote a pass of a task open there - its plan review above all, whose verdict is in that task's tree,
    // not this one's record - and the task's own landing or hand-in wrote it again in its tree under its own `acted on` cell: 57 rows
    // of the ledger on 2026-11-29 (method: every measured row whose cells but `acted on` an earlier row holds), each counted twice by
    // `make review-yield` and `make review-census`. So a write by hand asks `left.rs` as the push's does and writes no row it leaves;
    // the row that stands is the one the task's own write gives.
    let (mut left_to, mut left_passes) = (Vec::new(), 0);
    if o.by_hand {
        (mine, refused, left_to, left_passes) = by_hand(&mine, repo, transcripts)?;
    }
    // each row written as it is made, so a row that raises leaves the ones before it, as the Python's `writelines` over a generator
    // did; each kept with the month file it went to (484 T04), which the commit takes
    let mut written = Vec::new();
    for p in &mine {
        let row = rows::filled_row(p, o.write, transcripts, repo)?;
        let file = write_row(ledger, &row)?;
        written.push((file, row));
    }
    let committed = if o.commit.is_empty() || written.is_empty() {
        String::new()
    } else {
        format!(
            "; committed as {}, those rows alone",
            own_commit::commit_each(&written, o.commit)?
        )
    };
    let left = owed.len() - outside - mine.len() - refused - left_passes;
    record_usage(env, outcome(mine.is_empty()));
    let whom = if o.session.is_empty() {
        feat.map_or_else(|| "every session".to_owned(), |n| format!("feature {n}"))
    } else {
        o.session.to_owned()
    };
    let tail = if left > 0 {
        format!("; {left} pass(es) not traced to it stay owed for the feature that ran them")
    } else {
        String::new()
    };
    let landing = if refused > 0 {
        format!("; {refused} plan review row(s) refused as the hand-in's own - its task's make builder-done writes them, or the next make file-staged where the task has no open line (--write-plan-reviews; 451 T231, 486 T09); written here, uncommitted, a hand-in alone writes them again (451 T105)")
    } else {
        String::new()
    };
    let open = if left_to.is_empty() {
        String::new()
    } else {
        format!(
            "; {left_passes} pass(es) left to their own landings and sessions ({}), which write their rows in their own trees (461 T166)",
            left_to.join(", ")
        )
    };
    let picked = if outside > 0 {
        format!("; {outside} pass(es) outside --subject/--agent stay owed for their own writes (464 T87)")
    } else {
        String::new()
    };
    Ok(reply(
        format!(
            "ledger-owed: {} row(s) written for {whom}{tail}{landing}{open}{picked}{committed}\n",
            mine.len()
        ),
        String::new(),
        0,
    ))
}

#[cfg(test)]
mod tests;
