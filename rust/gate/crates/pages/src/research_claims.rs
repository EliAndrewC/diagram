// The research claims sign-up sheet, claimed and asked through one tool - never opened by hand:
//
// ```text
// karo-gate research-claims claim <questions> --feature N [--status S] [--release OWNER --why W]   make research-claim
// karo-gate research-claims query <questions>                                                     make research-claims
// karo-gate research-claims sweep                                 release every live claim of a finished feature, a line for each owner
// karo-gate research-claims move --to DIR [--then SWITCH] [--reown FROM=TO]   the sheet moved under its lock, the old sealed ([`moving`])
// ```
//
// WHY. Parallel research sessions share one sheet, the main checkout's: a session says which questions it is working on and checks that
// nobody else holds them. The sheet only grows, and what a session reads of it is carried on every later turn, so the tool reads it and
// answers in a few lines.
//
// A LINE is `<owner> | <feature> | <item> | <status> | <date>`; one written here names its questions as `Q=0060,0246`. A line names a
// question by any 4-digit number in its item, or by an old `<page>/<NNN>` or `<page> <NNN>` (`PAGE=<page> SECTION=<NNN>` too) mapped
// through `research/moved-303.json`, since the sheet still holds lines from before the questions were numbered.
//
// A claim is LIVE while it is the latest line of its owner naming that question and that line carries none of `done`, `released`,
// `landed`, `complete` or `withdrawn` after its owner. The whole line is read, since old lines put the word in the item or in a sixth
// field. A forgotten claim is released by a later line: by name with a reason, or by `sweep`, which writes one release line for each
// owner's live claims of a feature `make open-features` reads as closed, or as done with a review pending. A claim is never retired on a
// read by its feature's state, which would leave no line saying so.
//
// The OWNER is the tree's directory name, so a session cannot claim as another; another owner's stale claim is released only by name and
// with a reason (`--release OWNER --why`), which the line records. A claim is read, checked and appended under `flock` on `<sheet>.lock`.
// Output is one line per live claim the questions touch, and one summary line.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::{py_name, py_parent, splitlines};
use karo_text::py_text::strip;
use serde_json::Value;

use crate::{py_path, raised, reply, text};
use karo_gate_core::Reply;

// The sheet a cwd in no project reads, unless `KARO_CLAIMS_SHEET` names another; a tree reads its layout's.
pub const SHEET: &str = "/diagram/.worktrees/RESEARCH-CLAIMS.md";

// The sheet: `KARO_CLAIMS_SHEET` where it is set (an empty value is the directory `.`), else the layout's sheet seen from `cwd`
// (`karo_text::layout::shared_sheet`: the main checkout's, outside any repository the project's own, or [`SHEET`] where no project is found).
#[must_use]
pub fn sheet(var: Option<String>, cwd: &Path) -> PathBuf {
    let own = || karo_text::layout::shared_sheet(cwd).unwrap_or(SHEET.into());
    var.map_or_else(own, |v| py_path(&v))
}

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static RELEASED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(done|released|landed|complete|withdrawn)\b"));
// the same words where they open a status
static RELEASED_AT_START: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^\b(done|released|landed|complete|withdrawn)\b"));
static QNUM: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\d.])(\d{4})(?![\d])"));
// an old page name and the RUN of three-digit section numbers after it - `<page> 050 110 145`, `<page>/090 080`, or the PAGE= / SECTION=
// arguments: a line often names several sections of one page, and one read alone would lose the rest
static OLD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:PAGE=)?([a-z][a-z-]*(?:/[a-z][a-z-]*)?)((?:(?:/|\s+SECTION=|\s*,?\s+(?:and\s+)?)\d{3}(?![\d]))+)",
    )
});
static THREE: LazyLock<Regex> = LazyLock::new(|| re(r"\d{3}"));
static FOUR: LazyLock<Regex> = LazyLock::new(|| re(r"\d{4}"));
static OLD_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^(.+)/(\d{3})-"));
static NEW_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"questions/(\d{4})-"));

// Every match of `rx` in `text`, its group `g`.
fn all(rx: &Regex, text: &str, g: usize) -> Vec<String> {
    rx.captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(g).map(|m| m.as_str().to_owned()))
        .collect()
}

// One line of the sheet: its owner, feature, item, status, date and the line itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub owner: String,
    pub feature: String,
    pub item: String,
    pub status: String,
    pub date: String,
    pub line: String,
}

// The repository's top (`git rev-parse --show-toplevel` in `cwd`), else `.`.
fn root(cwd: &Path) -> PathBuf {
    let top = karo_gate_core::record::repo::git(cwd, &["rev-parse", "--show-toplevel"]);
    py_path(strip(&top))
}

// The main checkout the tree at `top` belongs to, as the layout resolver answers it - `/diagram` of a tree `/diagram/.worktrees/<role>`;
// the tree itself where no repository stands above it.
fn mirror(top: &Path) -> PathBuf {
    karo_text::layout::Layout::of(top).map_or_else(|| top.to_path_buf(), |l| l.main_checkout())
}

// (old page, old section number) -> the question's number, from `research/moved-303.json`; nothing where it cannot be read.
fn old_map(top: &Path) -> HashMap<(String, u32), String> {
    let read = std::fs::read(top.join("research/moved-303.json"))
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok());
    let mut out = HashMap::new();
    let Some(files) = read
        .as_ref()
        .and_then(|v| v.get("files"))
        .and_then(Value::as_object)
    else {
        return out;
    };
    for (old, new) in files {
        let new = new.as_str().unwrap_or("");
        let m = OLD_FILE.captures(old).ok().flatten();
        let n = NEW_FILE.captures(new).ok().flatten();
        if let (Some(m), Some(n)) = (m, n) {
            if let Ok(section) = m[2].parse() {
                out.insert((m[1].to_owned(), section), n[1].to_owned());
            }
        }
    }
    out
}

fn questions_of(item: &str, olds: &HashMap<(String, u32), String>) -> BTreeSet<String> {
    let mut found: BTreeSet<String> = all(&QNUM, item, 1).into_iter().collect();
    for caps in OLD.captures_iter(item).map_while(Result::ok) {
        let page = caps.get(1).map_or("", |m| m.as_str());
        let run = caps.get(2).map_or("", |m| m.as_str());
        for num in all(&THREE, run, 0) {
            if let Some(q) = num
                .parse()
                .ok()
                .and_then(|n: u32| olds.get(&(page.to_owned(), n)))
            {
                found.insert(q.clone());
            }
        }
    }
    found
}

// A line of the sheet, or None for a comment or a line of fewer than three cells.
#[must_use]
pub fn parse(line: &str) -> Option<Row> {
    let parts: Vec<&str> = line.split('|').map(strip).collect();
    if parts.len() < 3 || strip_start(line).starts_with('#') {
        return None;
    }
    let at = |i: usize| parts.get(i).map_or_else(String::new, |p| (*p).to_owned());
    Some(Row {
        owner: at(0),
        feature: at(1),
        item: at(2),
        status: at(3),
        date: at(4),
        line: line.trim_end_matches('\n').to_owned(),
    })
}

fn strip_start(text: &str) -> &str {
    text.trim_start_matches(karo_text::py_text::is_space)
}

// The number of every feature `make open-features` reads as closed, or as done with a review pending, in the main checkout's `specs/` and
// this tree's (`karo_records::features`, in process). A vocabulary that cannot be read, or a top with no gate script to run, retires
// nothing, and a directory whose state cannot be read is skipped: a claim is released only on an answer that is sure. The vocabulary is
// read once here, not again for each feature.
fn settled_features(top: &Path) -> BTreeSet<String> {
    use karo_records::features::{state_given_vocabulary, vocabulary};
    let mut roots: Vec<PathBuf> = vec![mirror(top).join("specs"), top.join("specs")];
    roots.dedup();
    let dirs: Vec<PathBuf> = roots
        .iter()
        // the features, open and closed
        .flat_map(|specs| karo_records::features::feature_dirs(specs))
        .filter(|d| {
            let n = py_name(d);
            n.len() >= 4
                && n.as_bytes()[..3].iter().all(u8::is_ascii_digit)
                && n.as_bytes()[3] == b'-'
        })
        .collect();
    if dirs.is_empty() || !runnable(&karo_os::kept_build::launcher(top)) || vocabulary(top).is_err()
    {
        return BTreeSet::new();
    }
    dirs.iter()
        .filter(|d| {
            state_given_vocabulary(d)
                .is_ok_and(|s| s == "closed" || s == "done - GM review pending")
        })
        .map(|d| py_name(d).split('-').next().unwrap_or("").to_owned())
        .collect()
}

// Whether a file is there to run: a file with an execute bit.
fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

// question -> the live claims on it (the latest line of each owner naming it, carrying no released word), the owners in the order their
// first lines stand in.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.latest_line_live
fn live(lines: &[&str], top: &Path) -> BTreeMap<String, Vec<Row>> {
    let olds = old_map(top);
    let mut order: Vec<(String, String)> = Vec::new();
    let mut latest: HashMap<(String, String), Row> = HashMap::new();
    for line in lines {
        let Some(row) = parse(line) else {
            continue;
        };
        for q in questions_of(&row.item, &olds) {
            let key = (row.owner.clone(), q);
            if !latest.contains_key(&key) {
                order.push(key.clone());
            }
            latest.insert(key, row.clone());
        }
    }
    let mut out: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for key in order {
        let row = &latest[&key];
        let after_owner = row
            .line
            .split_once('|')
            .map_or(row.line.as_str(), |(_, r)| r);
        if RELEASED.is_match(after_owner).unwrap_or(false) {
            continue;
        }
        out.entry(key.1).or_default().push(row.clone());
    }
    out
}

// The rows of `held` on the questions `qs` that `keep` keeps, one for each line of the sheet: a line naming several questions is one
// claim.
fn distinct(
    held: &BTreeMap<String, Vec<Row>>,
    qs: &[String],
    keep: &dyn Fn(&Row) -> bool,
) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for r in qs
        .iter()
        .filter_map(|q| held.get(q))
        .flatten()
        .filter(|r| keep(r))
    {
        if let Some(at) = out.iter_mut().find(|o| o.line == r.line) {
            *at = r.clone();
        } else {
            out.push(r.clone());
        }
    }
    out
}

// The sheet's lines, none where it is no file.
fn read_lines(sheet: &Path) -> String {
    if sheet.is_file() {
        karo_records::features::read_text(sheet).unwrap_or_default()
    } else {
        String::new()
    }
}

// The sheet's lock held: `<sheet>.lock` opened (its directory made) and `flock`ed exclusively, until the file is dropped.
fn locked(sheet: &Path) -> Result<std::fs::File, String> {
    let lock = PathBuf::from(format!("{}.lock", text(sheet)));
    let fail = |e: std::io::Error| format!("{}: {e}", lock.display());
    std::fs::create_dir_all(py_parent(sheet)).map_err(fail)?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(&lock)
        .map_err(fail)?;
    let refused = format!("{}: flock failed", lock.display());
    karo_os::tool::flock(&file, "-x")
        .then_some(file)
        .ok_or(refused)
}

// `lines` written at the sheet's end, all of them or none, the sheet made where there is none. Every caller holds the sheet's lock, so
// what stands past the old end after a failed write is that write's own.
fn append(sheet: &Path, lines: &[String]) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", sheet.display());
    let body: String = lines.iter().flat_map(|l| [l.as_str(), "\n"]).collect();
    let mut fh = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(sheet)
        .map_err(fail)?;
    let end = fh.metadata().map_err(fail)?.len();
    fh.write_all(body.as_bytes())
        .map_err(|e| cut_back(&fh, end, &fail(e)))
}

// The failed write `e` with the sheet cut back to `end`, its length before it: a full disk can take some of the lines, and a release line
// without its reclaim, or half a line, would stand on the live sheet. Said where the cut fails too.
fn cut_back(fh: &std::fs::File, end: u64, e: &str) -> String {
    match fh.set_len(end) {
        Ok(()) => e.to_owned(),
        Err(also) => format!("{e}; part of the lines may stand on the sheet, not cut back: {also}"),
    }
}

// One release line for each owner's live claims of a feature `make open-features` reads as closed, or as done with a review pending,
// written once, so that the sheet itself says the claim ended.
//
// # Errors
//
// What the lock or the write raised.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.forgotten_swept
pub fn sweep(top: &Path, sheet: &Path, today: &str) -> Result<String, String> {
    let done = settled_features(top);
    let _lock = locked(sheet)?;
    let text = read_lines(sheet);
    let held = live(&splitlines(&text), top);
    let mut by_owner: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for (q, rows) in &held {
        for r in rows {
            let feat = feature_number(&r.feature);
            if !feat.is_empty() && done.contains(&feat) {
                by_owner
                    .entry((r.owner.clone(), feat))
                    .or_default()
                    .insert(q.clone());
            }
        }
    }
    let name = py_name(top);
    let lines: Vec<String> = by_owner
        .iter()
        .map(|((o, f), qs)| {
            let qs: Vec<&str> = qs.iter().map(String::as_str).collect();
            format!(
                "{o} | {f} | Q={} | released by {name}: feature {f} is closed (make open-features) | {today}",
                qs.join(",")
            )
        })
        .collect();
    append(sheet, &lines)?;
    let claims: usize = by_owner.values().map(BTreeSet::len).sum();
    Ok(format!(
        "research-claims sweep: {} release line(s) for {claims} claim(s) of closed features",
        lines.len()
    ))
}

// The first three consecutive digits in a feature cell, "" where there are none.
fn feature_number(feature: &str) -> String {
    THREE
        .find(feature)
        .ok()
        .flatten()
        .map_or_else(String::new, |m| m.as_str().to_owned())
}

// The questions a `Q=` names, sorted and distinct.
//
// # Errors
//
// It names none: the message the command ends with.
pub fn asked(spec: &str) -> Result<Vec<String>, String> {
    let qs: BTreeSet<String> = all(&FOUR, spec, 0).into_iter().collect();
    if qs.is_empty() {
        return Err(
            "research-claims: Q= names no question - give their numbers, e.g. Q=\"0060 0246\""
                .to_owned(),
        );
    }
    Ok(qs.into_iter().collect())
}

fn show(row: &Row) -> String {
    format!(
        "  {} | {} | {} | {} | {}",
        row.owner, row.feature, row.item, row.status, row.date
    )
}

// The live claims on `qs`: (1 when there are some, else 0; what is printed).
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.live_claims_printed
#[must_use]
pub fn query(qs: &[String], top: &Path, sheet: &Path) -> (i32, String) {
    let text = read_lines(sheet);
    let held = live(&splitlines(&text), top);
    let rows = distinct(&held, qs, &|_| true);
    if rows.is_empty() {
        return (
            0,
            format!("research-claims: no live claim on {}", qs.join(" ")),
        );
    }
    let mut out = format!(
        "research-claims: {} live claim(s) on {}:",
        rows.len(),
        qs.join(" ")
    );
    for r in &rows {
        let _ = write!(out, "\n{}", show(r));
    }
    (1, out)
}

// What a claim asks: its questions, feature and status, and the owner it releases with why.
pub struct Ask<'a> {
    pub qs: &'a [String],
    pub feature: &'a str,
    pub status: &'a str,
    pub release: &'a str,
    pub why: &'a str,
}

// A claim (or a release) appended under the lock: (0 recorded, 1 refused - another session holds one, 2 a release with no why; what is
// printed).
//
// # Errors
//
// What the lock or the write raised.
// PROCESS: LARGE_FILE_EDITED_BY_TOOL.claimed_under_lock
pub fn claim(ask: &Ask, top: &Path, sheet: &Path, today: &str) -> Result<(i32, String), String> {
    let owner = py_name(top);
    let qs = ask.qs.join(",");
    let _lock = locked(sheet)?;
    let text = read_lines(sheet);
    let held = live(&splitlines(&text), top);
    let line = if ask.release.is_empty() {
        let others = distinct(&held, ask.qs, &|r| r.owner != owner);
        if !others.is_empty() && !RELEASED_AT_START.is_match(ask.status).unwrap_or(false) {
            let mut out = format!(
                "research-claim: REFUSED - another session holds {} of these:",
                others.len()
            );
            for r in &others {
                let _ = write!(out, "\n{}", show(r));
            }
            out += "\n  if a claim is stale (its session gone), release it: make research-claim Q=<n> FEATURE=<f> RELEASE=<owner> WHY=\"<why>\"";
            return Ok((1, out));
        }
        format!(
            "{owner} | {} | Q={qs} | {} | {today}",
            ask.feature, ask.status
        )
    } else {
        if ask.why.is_empty() {
            return Ok((
                2,
                "research-claim: RELEASE=<owner> needs WHY=\"<why the claim is stale>\" - it is written on the line".to_owned(),
            ));
        }
        format!(
            "{} | {} | Q={qs} | released by {owner}: {} | {today}",
            ask.release, ask.feature, ask.why
        )
    };
    append(sheet, std::slice::from_ref(&line))?;
    Ok((0, format!("research-claim: recorded - {line}")))
}

const USAGE: &str = "usage: karo-gate research-claims [-h] [--feature FEATURE] [--status STATUS] [--release RELEASE] [--why WHY] [--to TO] [--then THEN] [--reown REOWN] {claim,query,sweep,move} [questions]\n";

// What the command reads of its process.
pub struct Env {
    // The working directory, whose repository's top is the owner.
    pub cwd: PathBuf,
    // [`sheet`]: `KARO_CLAIMS_SHEET`, else the layout's.
    pub sheet: PathBuf,
    // The local date as `YYYY-MM-DD`, asked only by a write.
    pub today: fn() -> String,
    // The longest a move waits for the sheet's lock, in seconds: [`moving::HOLD_WAIT_S`].
    pub hold_wait: f64,
}

// `karo-gate research-claims claim|query|sweep|move ...`: a query exits 0 whether or not a claim is live; a claim 0, 1 refused, or 2 for a
// release with no why or a claim with no feature; a move 0 or 1 refused; `Q=` naming nothing 1; a command line that cannot be read 2.
#[must_use]
pub fn cli(args: &[String], env: &Env) -> Reply {
    use karo_gate_core::record::args::{parse_with, Spec};
    let usage = |why: &str| {
        reply(
            String::new(),
            format!("{USAGE}karo-gate research-claims: error: {why}\n"),
            2,
        )
    };
    let specs = [
        Spec::value("--feature"),
        Spec::value("--status"),
        Spec::value("--release"),
        Spec::value("--why"),
        Spec::value("--to"),
        Spec::value("--then"),
        Spec::value("--reown"),
    ];
    let p = match parse_with(args, &specs, 2) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let op = p.positional.first().map_or("", String::as_str);
    if op.is_empty() {
        return usage("the following arguments are required: op");
    }
    if !["claim", "query", "sweep", "move"].contains(&op) {
        return usage(&format!(
            "argument op: invalid choice: '{op}' (choose from claim, query, sweep, move)"
        ));
    }
    if op == "move" {
        let to = p.text("--to", "");
        if to.is_empty() {
            return usage("move needs --to <the directory the sheet moves into>");
        }
        let then = Some(p.text("--then", "")).filter(|t| !t.is_empty());
        let spec = p.text("--reown", "");
        let asked = match (!spec.is_empty()).then(|| moving::owners(spec)).transpose() {
            Ok(asked) => asked,
            Err(why) => return usage(&why),
        };
        // the tree's top and the date read only when a reown asks them
        let ctx = asked.map(|o| (o, root(&env.cwd), (env.today)()));
        let reown = ctx.as_ref().map(|((from, to), top, today)| moving::Reown {
            from,
            to,
            top,
            today,
        });
        return match moving::relocate(
            &env.sheet,
            &py_path(to),
            then,
            reown.as_ref(),
            env.hold_wait,
        ) {
            Ok((0, said)) => reply(format!("{said}\n"), String::new(), 0),
            Ok((code, said)) => reply(String::new(), format!("{said}\n"), code),
            Err(why) => raised("research-claims", String::new(), &why),
        };
    }
    if op == "sweep" {
        return match sweep(&root(&env.cwd), &env.sheet, &(env.today)()) {
            Ok(said) => reply(format!("{said}\n"), String::new(), 0),
            Err(why) => raised("research-claims", String::new(), &why),
        };
    }
    let qs = match asked(p.positional.get(1).map_or("", String::as_str)) {
        Ok(qs) => qs,
        Err(why) => return reply(String::new(), format!("{why}\n"), 1),
    };
    let top = root(&env.cwd);
    if op == "query" {
        return reply(
            format!("{}\n", query(&qs, &top, &env.sheet).1),
            String::new(),
            0,
        );
    }
    let feature = p.text("--feature", "");
    if !THREE.is_match(feature).unwrap_or(false) {
        return reply(
            String::new(),
            "research-claim: FEATURE=<number> is required - the feature the work belongs to\n"
                .to_owned(),
            2,
        );
    }
    let ask = Ask {
        qs: &qs,
        feature,
        status: p.text("--status", "in progress"),
        release: p.text("--release", ""),
        why: p.text("--why", ""),
    };
    match claim(&ask, &top, &env.sheet, &(env.today)()) {
        Ok((0, said)) => reply(format!("{said}\n"), String::new(), 0),
        Ok((code, said)) => reply(String::new(), format!("{said}\n"), code),
        Err(why) => raised("research-claims", String::new(), &why),
    }
}

pub mod moving;

#[cfg(test)]
mod tests;
