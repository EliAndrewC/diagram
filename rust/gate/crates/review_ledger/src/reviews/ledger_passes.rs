// `karo-gate reviews ledger-owed`: every pass of every check owes its row in the review ledger.
//
// The ledger's measured table (`.tooling/logs/review-ledger/`) shows how often the checks find something that needs a change. A
// session writes no row unless something asks for it, and a check that found nothing is the easiest to forget. So the guards log
// every check's pass when its agent returns (`checks::passes`, into `<git common dir>/check-passes.jsonl`, with its cost cells),
// and this command says which logged passes have no row.
//
// A pass is answered by a measured row carrying its check and its cost cells. The table's cost is copied from `make review-cost`
// and never typed, so the cells tell two rounds of one check on one subject on the same day apart.
//
// ```text
// ledger-owed [--log <jsonl>] [--ledger <folder or .md>]
//                                           list the unanswered passes, each with the row to add
// ledger-owed ... --brief                   one line, the count and the commands (a commit's notice); with --refuse, the first row too
// ledger-owed --write "<where the session recorded what it did>" [--session <sid>]
//                                           append each unanswered pass's row, filled from the agent's own reply
// ledger-owed --write ... --by-hand         `make ledger-owed WRITE=`: leaves the rows that a hand-in or a filing writes
// ledger-owed --write ... [--subject <prompt head>] [--agent "<ids>"]
//                                           only the passes named; the rest stay owed (`pick.rs`)
// ledger-owed ... --before <YYYY-MM-DD>      only the passes dated before the day, listed, written or refused (`make ledger-owed
//                                           BEFORE=`, whose write takes every session's: `pick.rs`)
// ledger-owed --write ... --commit "<message>"
//                                           the rows written, committed alone onto HEAD's ledger (`own_commit.rs`)
// ledger-owed --write specs/open/features/<feature dir>/ --landing <feature dir> --tasks "<ids>"
//                                           a hand-in's write: the passes of its own tasks and those traced to the
//                                           feature, but none of another open task (`left.rs`)
// ledger-owed --write-plan-reviews [--landing <feature dir> --tasks "<ids>"]
//                                           append the row of each owed plan review that recorded its verdict, but
//                                           none of another open task (`left.rs`); with `--write` beside it, that
//                                           write follows in the same run, so the log and the ledger are read once
// ledger-owed ... --refuse [--landing <feature dir> --tasks "<ids>"]
//                                           exit 1 while any is unanswered: the push, or with --landing a landing's
//                                           first pass. Another open task's passes are left (`left.rs`). For the lane
//                                           (`left/lane.rs`) and a hand-in (`left/hand_in.rs`) only the passes of
//                                           their own tasks refuse. A row on `staging` answers its pass where the
//                                           lane or a landing asks (`on_staging.rs`). A push that is not the lane's
//                                           refuses on every pass, another open task's too.
// ledger-owed ... --refuse --filing         the session's own filing (`make file-staged MSG=`): exit 1 while a pass tied to
//                                           no open task has no row, here or on `staging`; the rest are left unsaid
// ledger-passes                             the settled passes as JSON
// ```
//
// The escape of the push and of the session's filing is `LEDGER_ROWS_OK="<reason>"` in its environment, each use recorded.

mod facts;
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

use karo_records::ledger::MEASURED_HEADING;
use serde_json::{Map, Value};

use super::ledger::raised;
use super::reply;
use crate::record::args::{parse, Spec};
use crate::Reply;

// One logged pass: its fields, every value a string, in the order the log wrote them.
pub type Pass = Map<String, Value>;

// The name a ledger write goes under in the usage log (`usage_log`). Hand-ins and `make ledger-owed` write rows without being asked
// for each, so a write is recorded as an automatic step, whose outcome `make tool-yield` reads.
const USAGE_LOG_TOOL: &str = "ledger-owed-write";
const LOG: &str = "check-passes.jsonl";

// What a run reads of its process, handed in so a test runs in a scratch tree.
pub struct Env {
    // The working directory: relative paths, and the git directory the log and the kept costs are found by.
    pub cwd: PathBuf,
    // The gate's own tree (`KARO_GATE_TREE`), whose usage log records a write.
    pub tree: PathBuf,
    // `$HOME`, for the default transcripts directory.
    pub home: String,
    // `KARO_CACHE_OFF` set to anything but "" or `0`: no kept costs are read or written.
    pub cache_off: bool,
    // `KARO_CLAIMS_SHEET`, unset by default.
    pub claims_sheet: Option<String>,
    // The lane's batch, feature and tasks (`left/lane.rs`).
    pub lane: Lane,
}

impl Env {
    // The process's own.
    #[must_use]
    pub fn of_process() -> Self {
        let cwd = std::env::current_dir().unwrap_or_default();
        Self {
            tree: std::env::var_os("KARO_GATE_TREE").map_or_else(|| cwd.clone(), PathBuf::from),
            cwd,
            home: std::env::var("HOME").unwrap_or_default(),
            cache_off: cache_off(std::env::var("KARO_CACHE_OFF").ok().as_deref()),
            claims_sheet: std::env::var("KARO_CLAIMS_SHEET").ok(),
            lane: Lane::of_process(),
        }
    }

    // An in-process caller's, run from `tree` as the command is from its working directory: the process's, but for `home`, which the
    // caller hands in, so that a test's scratch tree is never priced from the machine's own transcripts. The gate's own tree is `tree`
    // where `KARO_GATE_TREE` names none.
    #[must_use]
    pub fn in_tree(tree: &Path, home: &str) -> Self {
        let own = Self::of_process();
        Self {
            tree: std::env::var_os("KARO_GATE_TREE")
                .map_or_else(|| tree.to_path_buf(), PathBuf::from),
            cwd: tree.to_path_buf(),
            home: home.to_owned(),
            ..own
        }
    }

    // A path as the process would open it: a relative one under the working directory.
    fn at(&self, path: &str) -> PathBuf {
        self.cwd.join(py_path(path))
    }

    // The common git directory as git gives it for the working directory; "" where git says nothing.
    fn common_dir(&self) -> String {
        let mut ask = Command::new("git");
        ask.args(["rev-parse", "--git-common-dir"])
            .current_dir(&self.cwd);
        karo_os::spawn::output(&mut ask)
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_default()
    }

    // The pass log, under the common git directory (`.git` where git names none).
    fn default_log(&self) -> PathBuf {
        let out = self.common_dir();
        resolve(&self.at(if out.is_empty() { ".git" } else { &out })).join(LOG)
    }

    // Where the costed passes are kept; none with the cache off or outside a repository.
    fn kept_file(&self) -> Option<PathBuf> {
        if self.cache_off {
            return None;
        }
        let out = self.common_dir();
        (!out.is_empty()).then(|| resolve(&self.at(&out)).join(settle::SETTLED))
    }

    // Where Claude Code keeps its transcripts.
    fn default_root(&self) -> String {
        format!("{}/.claude/projects", self.home)
    }
}

// `KARO_CACHE_OFF` set to anything but "" or `0` turns the kept costs off.
fn cache_off(value: Option<&str>) -> bool {
    !matches!(value, None | Some("" | "0"))
}

// A path as written, its `.` components dropped, `.` for nothing.
fn py_path(text: &str) -> PathBuf {
    super::py_path(text)
}

// The real path of the longest prefix that exists, with the rest appended and `..` folded.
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

// A pass's field, "" where it has none.
fn text<'a>(p: &'a Pass, key: &str) -> &'a str {
    field(p, key).unwrap_or("")
}

// A pass's field, an error where it is missing.
fn required<'a>(p: &'a Pass, key: &str) -> Result<&'a str, String> {
    field(p, key).ok_or_else(|| format!("KeyError: '{key}'"))
}

// A cell with each run of whitespace made one space and none at its ends.
fn norm(cell: &str) -> String {
    karo_text::py_text::collapse(cell)
}

// A ledger row of these cells: each normalized, its pipes turned to slashes.
fn row_of(cells: &[String]) -> String {
    let inner: Vec<String> = cells.iter().map(|c| norm(c).replace('|', "/")).collect();
    format!("| {} |", inner.join(" | "))
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("usage: karo-gate reviews ledger-owed [--log LOG] [--ledger LEDGER] [--refuse] [--transcripts DIR] [--write WHERE] [--session SID] [--write-plan-reviews] [--by-hand] [--landing FEATURE] [--tasks IDS] [--subject HEAD] [--agent IDS] [--before DAY] [--filing] [--commit MESSAGE] [--brief]\nkaro-gate reviews ledger-owed: error: {why}\n"),
        2,
    )
}

// A ledger write recorded in the gate tree's usage log as an automatic step.
fn record_usage(env: &Env, outcome: &str) {
    karo_base::usage::record(&env.tree, USAGE_LOG_TOOL, "step", outcome);
}

// The ledger file opened to append, created where it is missing.
fn open_append(ledger: &Path) -> Result<std::fs::File, String> {
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(ledger)
        .map_err(|e| format!("{}: {e}", ledger.display()))
}

// One row appended: to its month's last file where the ledger is the folder, else to the file named (a `.md`, as a test or a copy
// gives it). Returns the file written.
fn write_row(ledger: &Path, row: &str) -> Result<PathBuf, String> {
    use std::io::Write as _;
    if ledger.extension().is_some_and(|e| e == "md") {
        open_append(ledger)?
            .write_all(format!("{row}\n").as_bytes())
            .map_err(|e| e.to_string())?;
        return Ok(ledger.to_path_buf());
    }
    karo_records::ledger::folder::append(ledger, row, &karo_gate_core::record::bundle::today())
        .map_err(|e| format!("{}: {e}", ledger.display()))
}

// The command line of `ledger-owed`.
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
        Spec::value("--before"),
        Spec::flag("--filing"),
    ];
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let default_root = env.default_root();
    let opts = Opts {
        log: p.text("--log", ""),
        ledger: p.text("--ledger", karo_records::ledger::folder::DIR),
        refuse: p.on("--refuse"),
        transcripts: p.text("--transcripts", &default_root),
        write: p.text("--write", ""),
        session: p.text("--session", ""),
        plan_reviews: p.on("--write-plan-reviews"),
        by_hand: p.on("--by-hand"),
        landing: p.text("--landing", ""),
        tasks: p.text("--tasks", ""),
        shown: if p.on("--brief") { 1 } else { usize::MAX },
        told: p.on("--brief") && !p.on("--refuse"),
        pick: pick::Pick::new(p.text("--subject", ""), p.text("--agent", "")),
        commit: p.text("--commit", ""),
        before: p.text("--before", ""),
        filing: p.on("--filing"),
    };
    if opts.pick.on() && opts.write.is_empty() {
        return usage("--subject and --agent filter a --write (464 T87)");
    }
    if opts.filing && !opts.refuse {
        return usage("--filing says whose --refuse it is (502 T71)");
    }
    if !opts.commit.is_empty() && opts.write.is_empty() {
        return usage("--commit commits a --write's rows (467 T42)");
    }
    run(&opts, env).unwrap_or_else(|why| raised(String::new(), "ledger-owed", &why))
}

// `ledger-passes`: the settled passes as JSON, the one view of them from the shell.
#[must_use]
pub fn passes_cli(args: &[String], env: &Env) -> Reply {
    if !args.is_empty() {
        return reply(
            String::new(),
            "usage: karo-gate reviews ledger-passes\n".to_owned(),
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

// The settled passes that `ledger-passes` prints; `karo-gate measure feature-report` reads them here in process.
//
// # Errors
//
// Where the pass log or a transcript cannot be read.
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
    // how many owed rows the listing shows: every one, or only the first under `--brief`
    shown: usize,
    // whether what is owed is told in one line: a commit's notice, `--brief` with no `--refuse`
    told: bool,
    // the passes a write is filtered to
    pick: pick::Pick,
    // the message a write's own rows are committed under, alone (`own_commit.rs`); "" for no commit
    commit: &'a str,
    // the day (`YYYY-MM-DD`) a pass must be dated before to be read at all; "" for every pass
    before: &'a str,
    // the refusal is the session's own filing's (`make file-staged MSG=`)
    filing: bool,
}

// `ledger-owed`, its arguments read; what the run learned of the owed passes' transcripts is kept for the next (`facts.rs`).
fn run(o: &Opts, env: &Env) -> Result<Reply, String> {
    let ledger = env.at(o.ledger);
    // the ledger is `.tooling/logs/review-ledger/`, so the repository is three up
    let repo = resolve(&ledger)
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_default();
    // the transcripts' directory as given, not joined to the working directory: the kept costs record each transcript's path as it
    // stands under this one, relative where this one is
    let transcripts = py_path(o.transcripts);
    // one index of each agent's transcript for the whole run, since listing them all takes most of its time
    let mut found = settle::Transcripts::with_facts(&transcripts, env.kept_file());
    let said = answered(o, env, (&ledger, &repo), &mut found);
    found.facts.keep();
    said
}

// The passes of the log that no row of the ledger answers.
fn still_owed(
    o: &Opts,
    env: &Env,
    ledger: &Path,
    found: &mut settle::Transcripts,
) -> Result<Vec<Pass>, String> {
    let log = if o.log.is_empty() {
        env.default_log()
    } else {
        env.at(o.log)
    };
    let kept_file = env.kept_file();
    let passes = settle::distinct_owned(settle::costed(
        settle::load_passes(&log)?,
        found,
        kept_file.as_deref(),
    )?);
    let text = if ledger.exists() {
        karo_records::ledger::folder::read(ledger)
            .map_err(|e| format!("{}: {e}", ledger.display()))?
    } else {
        String::new()
    };
    let owed: Vec<Pass> = settle::unanswered(&passes, &text)?
        .into_iter()
        .filter(|p| pick::dated_before(p, o.before))
        .collect();
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.no_ledger_no_write
    // The pass log is outside the tree, so with no ledger here every pass ever logged reads as owed. That happens where the ledger has
    // moved and this build or this tree is from the other side of the move; a write would record them all again in the wrong place.
    if text.is_empty() && !owed.is_empty() {
        return Err(format!("no review ledger at {}, so no pass can be told from one already recorded, and nothing was written: this build or this tree is from before the ledger moved, or after it - run it from a tree and a build of one age", ledger.display()));
    }
    trace::told(owed, found)
}

// What the run was asked, answered: the write of the rows, or the refusal, the listing or the notice of those owed.
fn answered<'a>(
    o: &Opts,
    env: &Env,
    (ledger, repo): (&Path, &'a Path),
    found: &mut settle::Transcripts<'a>,
) -> Result<Reply, String> {
    let owed = still_owed(o, env, ledger, found)?;
    let lane = o.refuse && env.lane.runs(repo);
    let landing = landing_of(o, env, lane);
    // a landing's, the lane's or a filing's refusal reads `staging`'s rows too: a row that a landing files goes there, never onto
    // main, and the session's tree can stand behind it
    let owed = if o.refuse && (lane || o.filing || !o.landing.is_empty()) {
        on_staging::still_owed(owed, repo)?
    } else {
        owed
    };
    let (owed, reviews_said) = if o.plan_reviews {
        let (left, said) = reviews_written(env, &owed, (ledger, repo), found, &landing)?;
        if o.write.is_empty() {
            return Ok(reply(said, String::new(), 0));
        }
        (left, said)
    } else {
        (owed, String::new())
    };
    if !o.write.is_empty() {
        let mut wrote = write_owed(o, env, &owed, (ledger, repo), found)?;
        wrote.stdout.insert_str(0, &reviews_said);
        return Ok(wrote);
    }
    // the refusal, the listing and a commit's notice all leave an open task's pass to that task (`left.rs`). A listing that named
    // such a row as owed would send the session to `WRITE=`, which refuses it.
    let (kept, mut note) = kept_of(o, env, &owed, (repo, found), &landing, lane);
    let owed = if o.refuse {
        kept
    } else {
        let (listed, said) = to_list(kept, repo, found, env)?;
        note += &said;
        listed
    };
    if o.told {
        return Ok(reply(told_line(o, owed.len()), String::new(), 0));
    }
    if owed.is_empty() {
        return Ok(reply(note, String::new(), 0));
    }
    let said = owed_lines(o, &owed);
    // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
    Ok(if o.refuse {
        reply(note, said, 1)
    } else {
        reply(note + &said, String::new(), 0)
    })
}

// The plan reviews' rows written, each one another open task's left to that task's own hand-in (`left.rs`): what they leave owed for a
// write beside them, and what is said. The note names only the plan reviews left, since the refusal's own note names the rest.
fn reviews_written<'a>(
    env: &Env,
    owed: &[Pass],
    (ledger, repo): (&Path, &'a Path),
    found: &mut settle::Transcripts<'a>,
    landing: &left::Landing,
) -> Result<(Vec<Pass>, String), String> {
    let reviews: Vec<Pass> = owed
        .iter()
        .filter(|p| field(p, "subject").is_some_and(|s| s.starts_with(rows::PLAN_REVIEW)))
        .cloned()
        .collect();
    let (kept, whose) = left::split(&reviews, repo, found, landing);
    let made = rows::plan_review_rows(&kept, found, repo)?;
    for row in &made {
        write_row(ledger, row)?;
    }
    record_usage(env, outcome(made.is_empty()));
    let said = format!(
        "ledger-owed: {} plan review row(s) written\n{}",
        made.len(),
        left::note(&whose)
    );
    let table = format!("{MEASURED_HEADING}\n{}\n", made.join("\n"));
    Ok((settle::unanswered(owed, &table)?, said))
}

// The passes a listing names, and the note of those it only counts.
fn to_list(
    kept: Vec<Pass>,
    repo: &Path,
    found: &mut settle::Transcripts,
    env: &Env,
) -> Result<(Vec<Pass>, String), String> {
    // a recorded plan review that is nobody's to hand in is written by the next filing, never by `WRITE=`, so the listing only
    // counts it
    let mut listed = Vec::new();
    let mut pushed = 0;
    let mut records = rows::Records::default();
    for p in kept {
        if rows::recorded_plan_review_in(&p, (&mut *found, &mut records), repo)? {
            pushed += 1;
        } else {
            listed.push(p);
        }
    }
    settle::keep_learned(found, env.kept_file().as_deref());
    let mut note = String::new();
    if pushed > 0 {
        let _ = writeln!(note, "ledger-owed: {pushed} recorded plan review row(s) the next filing writes (make file-staged's --write-plan-reviews, 486 T09; 451 T231)");
    }
    Ok((listed, note))
}

// A commit's notice of `n` owed passes, "" for none. It names neither a row nor the open tasks whose own landings write theirs: of
// 1,108 notices that did, 1.4% were acted on in the next turn.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.commit_told
fn told_line(o: &Opts, n: usize) -> String {
    if n == 0 {
        return String::new();
    }
    let day = before_words(o);
    format!("ledger-owed: {n} check pass(es) have no row in the review ledger: `make ledger-owed{day}` lists them, WRITE=\"<where you recorded what you did>\" writes them\n")
}

// ` BEFORE=<day>` where the run was given a day, for the command it names.
fn before_words(o: &Opts) -> String {
    if o.before.is_empty() {
        String::new()
    } else {
        format!(" BEFORE={}", o.before)
    }
}

// The lines that name the owed passes, their count first.
fn owed_lines(o: &Opts, owed: &[Pass]) -> String {
    let mut said = format!("ledger-owed: {} check pass(es) have no row in .tooling/logs/review-ledger/'s measured table - write them from each agent's reply: make ledger-owed WRITE=\"<where you recorded what you did>\"; or add each by hand, filling the ?s:\n", owed.len());
    // PROCESS: GUARD_MESSAGE_TERSE.list_capped
    // Under `--brief` a filing's refusal is the count, the first row and the command for the rest: every row at once would fill the
    // session's context.
    let shown = &owed[..o.shown.min(owed.len())];
    for p in shown {
        said.push_str("  ");
        said.push_str(&rows::row_for(p));
        said.push('\n');
    }
    if shown.len() < owed.len() {
        let day = before_words(o);
        let _ = writeln!(
            said,
            "  ... `make ledger-owed{day}` lists all {}",
            owed.len()
        );
    }
    said += "  (its cost cells: `make review-cost`; the push refuses until each pass has its row, or LEDGER_ROWS_OK=\"<reason>\")\n";
    said
}

// The owed passes a reader counts, and the note of those it leaves (`left.rs`):
// - a refusal that is the lane's or a hand-in's leaves the session's own passes too;
// - a filing's refusal counts the session's own alone;
// - any other refusal that names no landing is a push's, and leaves none: its note says whose rows other hand-ins write.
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
        // PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
        return match (o.refuse && landing.feature.is_empty(), o.filing) {
            (true, true) => (kept, String::new()),
            (true, false) => (owed.to_vec(), left::push_note(&whose)),
            (false, _) => (kept, left::note(&whose)),
        };
    }
    let (kept, whose, session) = left::split_lane(owed, repo, transcripts, landing);
    let said = if lane {
        left::lane_note(&env.lane.batch, session)
    } else {
        left::hand_in_note(landing, session)
    };
    (kept, left::note(&whose) + &said)
}

// The landing a run asks as: the one `--landing --tasks` name. The lane's push names none, so there it is the batch's feature and
// tasks, from the lane's environment (`left/lane.rs`).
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

// The passes of a write by hand, sorted: those it writes, how many recorded plan reviews it refuses, the open tasks it leaves
// passes to, and how many it leaves. [`write_owed`] says why.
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

// Those of `mine` a write with no session takes: the passes of the landing's own tasks, and those traced to the feature `feat` that no
// other open task owns. A write with no `--landing` goes by the trace alone. A standalone hand-in names no feature to trace, so it
// takes its own tasks' passes and leaves every other to its own hand-in or the session.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only
fn traced<'a>(
    o: &Opts,
    env: &Env,
    mine: Vec<Pass>,
    feat: Option<&str>,
    repo: &'a Path,
    transcripts: &mut settle::Transcripts<'a>,
) -> Result<Vec<Pass>, String> {
    // a page session's own passes are its feature's already
    let questions = feat
        .map(|num| trace::feature_questions(num, repo, env))
        .transpose()?
        .unwrap_or_default();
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
        let written = match (side, feat) {
            (left::Side::Own, _) => true,
            (left::Side::Unowned, Some(num)) => {
                trace::belongs(&p, num, &questions, repo, transcripts)?
            }
            (left::Side::Left(_), _) | (left::Side::Unowned, None) => false,
        };
        if written {
            kept.push(p);
        }
    }
    Ok(kept)
}

// `--write`: each owed pass of the session (every session's where none is named) appended as a row filled from its agent's reply;
// with no session and a feature's specs directory for the place, each pass traced to that feature.
// `transcripts` is the run's one index of them, as each pass looked up on its own would list every session again.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
fn write_owed<'a>(
    o: &Opts,
    env: &Env,
    owed: &[Pass],
    (ledger, repo): (&Path, &'a Path),
    transcripts: &mut settle::Transcripts<'a>,
) -> Result<Reply, String> {
    let mut mine = Vec::new();
    // a filtered write's other passes stay owed for their own writes (`pick.rs`)
    let mut outside = 0;
    for p in owed {
        if !o.pick.takes(p) {
            outside += 1;
        } else if o.session.is_empty() || rows::session_of(p, transcripts) == o.session {
            mine.push(p.clone());
        }
    }
    // a filter names its passes already, so the trace drops none of them
    let feat = trace::feature_of(o.write).filter(|_| !o.pick.on());
    if o.session.is_empty() && (feat.is_some() || !o.landing.is_empty()) {
        mine = traced(o, env, mine, feat.as_deref(), repo, transcripts)?;
    }
    // a recorded plan review's row is written by whatever hands in or files its task (`--write-plan-reviews`). Written here first,
    // uncommitted, it would be written again there under another `acted on` cell, and one of the two would have to be dropped at
    // the merge.
    let mut refused = 0;
    // ...and another open task's pass is left too. The pass log is shared by every worktree of the clone, so it holds passes of
    // tasks open in other trees, whose own hand-ins write their rows. Written here as well, one pass could stand in the ledger
    // twice, under two `acted on` cells.
    let (mut left_to, mut left_passes) = (Vec::new(), 0);
    if o.by_hand {
        (mine, refused, left_to, left_passes) = by_hand(&mine, repo, transcripts)?;
    }
    // each row is written as it is made, so an error in one leaves those before it; each is kept with the month file it went to,
    // which the commit takes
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
        match feat {
            Some(n) => format!("feature {n}"),
            None if o.landing.is_empty() => "every session".to_owned(),
            None => format!("{} {}", o.landing, o.tasks),
        }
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
