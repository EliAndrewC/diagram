// PROCESS: `GM_REVIEW_AFTER_LANDING`
//
// `l7r-gate gm-review`: the GM's review after landing, behind `make gm-review`, `gm-question`, `gm-escalated`, `accept`, `gm-reviewed`
// and the push's `gm-questions` row.
//
// Work lands on main without waiting for the GM, so a feature lands with his review still open. This lists what waits on him: the
// questions escalation-check kept (his decisions), the ones still owed escalation-check (the session's to send), and the rows he may
// read and overturn (`listing.rs`, `explain`).
//
// New rows of `specs/open/features/<f>/gm-review.jsonl`, and the GM's box in `tasks.md` with them (`ensure_box`), are written here: the round arbiter's
// questions for the GM (`question`) and `make claims-known` (`add_row`) call it in process. Two others write there: a task's move copies
// its rows to the successor feature, and `make tick` ticks the box where no row waits.
//
// A refusal is `gm-review: refused - <why>`, a feature with no directory `gm-review: no specs/open/features/<f>* directory`, and any other failure (a
// row that is no JSON object, a write that failed) a `Traceback` line; each exits 1.

mod listing;
mod py;

pub use self::py::{Raised, R};

use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use fancy_regex::Regex;
use l7r_base::names::{key_of, STANDALONE};
use l7r_base::py_text::split;
use l7r_base::pyjson::dumps;
use l7r_gate_core::spec_dir;
use l7r_hooks::guards::house_style_hooks::americanize_record;
use l7r_records::features::{self, lookup};
use serde_json::{json, Map, Value};

use self::py::{get, has, py_int, py_str, read_text, text, wrote};
use super::reply;
use crate::Reply;

const ROWS: &str = "gm-review.jsonl";
const QUESTION: &str = "question";

const USAGE: &str = "    gm_review.py list                                   the held rows, and each feature's to-review rows counted
    gm_review.py list F                                 feature F's to-review rows, one line per reason
    gm_review.py explain [F [ROW]]                      what needs the GM; with F, each of its rows (or ROW) in full
    gm_review.py accept F FINDING REASON                a finding accepted with a reason: a to-review row
    gm_review.py reviewed F [ROW G]                     the GM has reviewed F's rows (GM_WORDS= in the environment: his words)
    gm_review.py reviewed-row F ROW                     the GM has reviewed row ROW of F alone
    gm_review.py question F TEXT SOURCE                 a question for the GM, owed escalation-check (feature 432)
    gm_review.py escalated F ROW KEEP|CUT REASON [LATER] escalation-check's verdict on question ROW of F (LATER: a kept row superseded)

";

// Where a run reads and writes: the repository (`root`, the working directory); the tree whose list of exempt features the closing
// check reads (the gate's own, `L7R_GATE_TREE`) and the implementation check it asks; the GM's words (`GM_WORDS`); and the width a
// listing is fitted to.
struct Ctx<'a> {
    root: &'a Path,
    tree: &'a Path,
    impl_check: super::closing::ImplCheck,
    words: &'a str,
    columns: &'a dyn Fn(usize) -> usize,
}

// A pattern the code itself writes (a feature's number is all it takes in), never one that fails to compile.
#[must_use]
fn re(p: &str) -> Regex {
    l7r_base::regex::build(p).unwrap_or_else(|_| unreachable!("a pattern of the code's own"))
}

// A feature's number, from its directory's name; the standalone tasks' home by their word.
fn num(d: &Path) -> R<String> {
    let name = name(d);
    let key = name.split('-').next().unwrap_or_default();
    if key == STANDALONE {
        return Ok(key.to_owned());
    }
    Ok(py_int(key)?.to_string())
}

// The last part of the path `d`, a `..` counted as a name; "" where it has none.
#[must_use]
pub fn name(d: &Path) -> String {
    match d.components().next_back() {
        Some(Component::Normal(n)) => n.to_string_lossy().into_owned(),
        Some(Component::ParentDir) => "..".to_owned(),
        _ => String::new(),
    }
}

// The one GM-review box a feature carries, in the one form `l7r-gate open-features --holding` honors.
fn gm_box(d: &Path) -> R<String> {
    Ok(format!(
        "- [ ] GM review (make gm-reviewed F={}) [lands-open]",
        num(d)?
    ))
}

// The feature's rows, each line that parses; a line that does not is passed over, so that one broken line does not hide the rest.
fn rows(d: &Path) -> R<Vec<Value>> {
    let f = d.join(ROWS);
    if !f.is_file() {
        return Ok(Vec::new());
    }
    let t = read_text(&f)?;
    Ok(crate::record::py_lines(&t)
        .into_iter()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

// A row as its line of the file, non-ASCII text left as it is.
fn line(row: &Value) -> String {
    dumps(row, None, false) + "\n"
}

fn append(d: &Path, row: &Value) -> R<()> {
    let f = d.join(ROWS);
    let done = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&f)
        .and_then(|mut fh| fh.write_all(line(row).as_bytes()));
    wrote(&f, done)
}

fn write_rows(d: &Path, rs: &[Value]) -> R<()> {
    let f = d.join(ROWS);
    let done = std::fs::write(&f, rs.iter().map(line).collect::<String>());
    wrote(&f, done)
}

// Whether any row still waits on the GM, which is to say has no `reviewed`.
fn any_open(rs: &[Value]) -> R<bool> {
    for r in rs {
        if !has(r, "reviewed")? {
            return Ok(true);
        }
    }
    Ok(false)
}

// Appends `row` to the feature's `gm-review.jsonl` and adds the GM's review box with it; true when the box was added or reopened.
//
// # Errors
//
// The file cannot be written, its bytes or the feature's tasks are not UTF-8, a row is no JSON object, or the feature's name holds no
// number.
// PROCESS: GM_REVIEW_AFTER_LANDING.rows_by_tool
pub fn add_row(d: &Path, row: &Value) -> R<bool> {
    append(d, row)?;
    ensure_box(d)
}

// Adds the GM's review box to `tasks.md` when the feature has an open row and no box yet, or opens a ticked one again, whatever stands
// after its command; true when it did either. A feature with no `tasks.md` is given one that holds the box alone, which the state rule
// counts as no task (`gm_box_alone`). The standalone tasks' home is no feature and never closes, so it has no box: `make gm-review` lists
// its rows. `make task-move`, which copies rows whole, asks it of each successor.
//
// # Errors
//
// As [`add_row`].
// PROCESS: GM_REVIEW_AFTER_LANDING.box_follows_rows
pub fn ensure_box(d: &Path) -> R<bool> {
    if lookup::is_home_dir(d) || !any_open(&rows(d)?)? {
        return Ok(false);
    }
    let tasks = d.join("tasks.md");
    let text = if tasks.exists() {
        read_text(&tasks)?
    } else {
        "# Tasks\n\n## Tasks\n".to_owned()
    };
    let f = num(d)?;
    let has = |mark: &str| {
        re(&format!(
            r"(?m)^- \[{mark}\] (GM review \(make gm-reviewed F={f}\))"
        ))
    };
    if has(" ").is_match(&text).unwrap_or(false) {
        return Ok(false);
    }
    // a new row after the GM reviewed the rest opens his box again: a question carried into a closed feature must not sit behind a
    // ticked box
    let ticked = has("[xX]");
    if ticked.is_match(&text).unwrap_or(false) {
        let opened = ticked.replacen(&text, 1, "- [ ] $1").into_owned();
        wrote(&tasks, std::fs::write(&tasks, opened))?;
        return Ok(true);
    }
    let open = gm_box(d)?;
    let body = format!(
        "{}\n{open}\n      research: rendering\n      verify: the GM reviewed every row (make gm-review lists them)\n",
        text.trim_end_matches('\n')
    );
    wrote(&tasks, std::fs::write(&tasks, body))?;
    Ok(true)
}

// The time now in UTC, `YYYY-MM-DDTHH:MM:SSZ`.
fn utc_now() -> String {
    crate::record::repo::utc_now()
}

fn today() -> String {
    utc_now()[..10].to_owned()
}

// Writes a question for the GM as owed escalation-check, and gives its row number. The round arbiter asks it in process with the
// ruling's own time (`now`).
//
// # Errors
//
// A question under four words is refused; otherwise as [`add_row`].
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
// PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
pub fn question(d: &Path, question: &str, source: &str, now: Option<&str>) -> R<usize> {
    if split(question).len() < 4 {
        return Err(Raised::Refused(
            "a question for the GM is a sentence he can answer - four words or more".to_owned(),
        ));
    }
    // the question in the house style a JSON record takes, as `escalated`'s reason is
    let row = json!({"kind": QUESTION, "status": "owed", "question": americanize_record(question), "source": source,
                     "utc": now.map_or_else(utc_now, str::to_owned)});
    let n = rows(d)?.len();
    append(d, &row)?;
    ensure_box(d)?;
    Ok(n)
}

// The row `r` with the keys of `extra` set, a key it had keeping its place.
fn merged(r: &Value, extra: &[(&str, Value)]) -> R<Value> {
    let Value::Object(m) = r else {
        return Err(Raised::Trace(format!(
            "TypeError: 'dict' object expected, not {}",
            py_str(r)
        )));
    };
    let mut m: Map<String, Value> = m.clone();
    for (k, v) in extra {
        m.insert((*k).to_owned(), v.clone());
    }
    Ok(Value::Object(m))
}

// `make gm-escalated`: escalation-check's verdict on an owed question. KEEP holds it for the GM; CUT closes it, the reason kept on the
// row. A kept question the GM has not reviewed is his to answer, so it is cut only as superseded by a later question row of the same
// feature (`superseded_by`).
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
// PROCESS: GM_REVIEW_AFTER_LANDING.question_judged
// PROCESS: GM_REVIEW_AFTER_LANDING.kept_superseded
fn escalated(
    d: &Path,
    row: i128,
    verdict: &str,
    reason: &str,
    now: Option<&str>,
    superseded_by: Option<i128>,
) -> R<String> {
    let mut rs = rows(d)?;
    let n = name(d);
    let count = i128::try_from(rs.len()).unwrap_or(i128::MAX);
    let at = |i: i128| usize::try_from(i).unwrap_or(usize::MAX);
    let refused = |m: String| Err(Raised::Refused(m));
    let is_question =
        |r: &Value| -> R<bool> { Ok(get(r, "kind")?.and_then(Value::as_str) == Some(QUESTION)) };
    if !(0..count).contains(&row) || !is_question(&rs[at(row)])? {
        return refused(format!(
            "ROW={row} is no question of {n} - make gm-review lists the owed ones"
        ));
    }
    // escalation-check's words in the house style a JSON record takes: the push's check reads gm-review.jsonl as no prose file, so a
    // straight-quoted word is corrected here too
    let mut reason = americanize_record(reason);
    if let Some(later) = superseded_by {
        if verdict != "CUT" {
            return refused("SUPERSEDED_BY closes a question: VERDICT=CUT".to_owned());
        }
        if !(row < later && later < count && is_question(&rs[at(later)])?) {
            return refused(format!(
                "SUPERSEDED_BY={later} is no later question of {n} than ROW={row}"
            ));
        }
        let kept = get(&rs[at(row)], "status")?.and_then(Value::as_str) == Some("kept");
        if !kept || py::truthy(get(&rs[at(row)], "reviewed")?) {
            return refused(format!(
                "ROW={row} of {n} is {}: SUPERSEDED_BY closes a kept question the GM has not reviewed",
                status_str(&rs[at(row)])?
            ));
        }
        reason = format!("superseded by row {later}: {reason}");
    } else if get(&rs[at(row)], "status")?.and_then(Value::as_str) != Some("owed") {
        return refused(format!(
            "ROW={row} of {n} is already {} - a kept question the record overturned is closed with SUPERSEDED_BY=<its later row>",
            status_str(&rs[at(row)])?
        ));
    }
    if !matches!(verdict, "KEEP" | "CUT") {
        return refused("VERDICT is KEEP or CUT, escalation-check's".to_owned());
    }
    if split(&reason).len() < 2 {
        return refused("REASON is escalation-check's, two words or more".to_owned());
    }
    let when = now.map_or_else(utc_now, str::to_owned);
    let r = &rs[at(row)];
    rs[at(row)] = if verdict == "KEEP" {
        merged(
            r,
            &[
                ("status", json!("kept")),
                ("kept", json!(when)),
                ("escalation", json!(reason)),
            ],
        )?
    } else {
        merged(
            r,
            &[
                ("status", json!("cut")),
                ("escalation", json!(reason)),
                ("reviewed", json!(py::head(&when, 10))),
            ],
        )?
    };
    write_rows(d, &rs)?;
    Ok(if verdict == "KEEP" {
        format!(
            "question {row} of {n} KEPT - it is the GM's decision now: name it in this turn's final message as \"{}#{row}\" with the question",
            num(d)?
        )
    } else {
        format!("question {row} of {n} CUT - closed, not the GM's: {reason}")
    })
}

// The row's status for a message, `None` where the row has none.
fn status_str(r: &Value) -> R<String> {
    Ok(get(r, "status")?.map_or_else(|| "None".to_owned(), py_str))
}

// Records a finding as accepted with a reason: the work goes on, and the GM may overturn it after landing.
// PROCESS: GM_REVIEW_AFTER_LANDING.rows_by_tool
fn accept(d: &Path, finding: &str, reason: &str) -> R<Value> {
    if split(reason).len() < 2 {
        return Err(Raised::Refused(
            "REASON needs two words or more - the GM reads it".to_owned(),
        ));
    }
    let row = json!({"kind": "accepted", "finding": finding, "why": reason, "utc": utc_now()});
    append(d, &row)?;
    ensure_box(d)?;
    Ok(row)
}

// The words check every review shares: the GM's own, two words or more.
fn check_words(words: &str) -> R<()> {
    if !words.is_empty() && split(words).len() < 2 {
        return Err(Raised::Refused(
            "WORDS are the GM's own, two words or more".to_owned(),
        ));
    }
    Ok(())
}

// The first of the row's values under `keys` that is not empty, or "" where none is.
fn first_truthy(r: &Value, keys: &[&str]) -> R<Value> {
    for k in keys {
        let v = get(r, k)?;
        if py::truthy(v) {
            return Ok(v.cloned().unwrap_or_default());
        }
    }
    Ok(json!(""))
}

// The parts that are not empty, joined by ` - `; one that is no string is an error.
fn joined(parts: &[Value]) -> R<String> {
    let mut out = Vec::new();
    for p in parts.iter().filter(|p| py::truthy(Some(p))) {
        out.push(
            p.as_str()
                .ok_or_else(|| {
                    Raised::Trace("TypeError: sequence item: expected str instance".to_owned())
                })?
                .to_owned(),
        );
    }
    Ok(out.join(" - "))
}

// The refusal of an overturn whose row or feature is not one it can take.
const OVERTURN: &str = "OVERTURN=<row number> needs TO=<an open feature>";

// Refuses `to` as the feature an overturned row of `d` moves to: what the GM overturns is new work, and `d` has landed, so `to` is
// another feature, one the state rule reads as open.
// PROCESS: GM_REVIEW_AFTER_LANDING.overturn_moves_row
fn check_to(d: &Path, to: &Path) -> R<()> {
    let why = if name(d) == name(to) {
        "is the row's own feature"
    } else if features::state_given_vocabulary(to).map_err(Raised::Trace)? == "closed" {
        "is closed"
    } else {
        return Ok(());
    };
    Err(Raised::Refused(format!(
        "{OVERTURN}: {} {why} - name another, open one",
        name(to)
    )))
}

// The GM has reviewed `d`'s rows. Each is marked reviewed, and his box is ticked, through the closing check, since that may close the
// feature. With `overturn`, that one row becomes an open row of the feature `to` and only it is marked; the box is then ticked only
// where no other row still waits. `words` are the GM's, where a session marks the review for him after discussing it, and are kept on
// each row it marks.
// PROCESS: GM_REVIEW_AFTER_LANDING.review_recorded
// PROCESS: GM_REVIEW_AFTER_LANDING.overturn_moves_row
fn reviewed(ctx: &Ctx, d: &Path, overturn: Option<(i128, &Path)>) -> R<Vec<String>> {
    check_words(ctx.words)?;
    let mut rs = rows(d)?;
    let mut msgs = Vec::new();
    let today = today();
    if let Some((o, to)) = overturn {
        check_to(d, to)?;
        let count = i128::try_from(rs.len()).unwrap_or(i128::MAX);
        if !(0..count).contains(&o) {
            return Err(Raised::Refused(OVERTURN.to_owned()));
        }
        let at = usize::try_from(o).unwrap_or(usize::MAX);
        let r = &rs[at];
        let finding = format!(
            "overturned by the GM: {}",
            joined(&[
                first_truthy(r, &["why", "tooling_fix"])?,
                get(r, "note")?.cloned().unwrap_or(json!(""))
            ])?
        );
        let block = first_truthy(r, &["trigger"])?;
        let block = if py::truthy(Some(&block)) {
            block
        } else {
            get(r, "finding")?.cloned().unwrap_or(Value::Null)
        };
        let found = json!({"check": "gm-review", "file": name(d), "block": block, "finding": finding, "status": "open"});
        let f = to.join("found.jsonl");
        let done = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&f)
            .and_then(|mut fh| fh.write_all(line(&found).as_bytes()));
        wrote(&f, done)?;
        msgs.push(format!("row {o} overturned - an open row of {}", name(to)));
        // the overturned row alone is reviewed: the rest of the feature's rows still wait on the GM, who has not spoken of them
        rs[at] = merged(
            r,
            &[
                ("reviewed", json!(today)),
                ("overturned_to", json!(name(to))),
            ],
        )?;
        write_rows(d, &rs)?;
        if any_open(&rs)? {
            return Ok(msgs);
        }
    }
    let tasks = d.join("tasks.md");
    let text = if tasks.is_file() {
        read_text(&tasks)?
    } else {
        String::new()
    };
    let f = num(d)?;
    let last_box = re(&format!(
        r"(?m)^- \[ \] GM review \(make gm-reviewed F={f}\)"
    ));
    // the open boxes counted whole, with the parts a rolled-over tasks.md continues in and the tasks that are files; the GM's box itself stays in tasks.md
    let whole = features::task_view::open_tasks(d);
    // a feature with no task but the GM's box is not closed by its tick, so nothing is asked of it
    if last_box.is_match(&text).unwrap_or(false)
        && whole.matches("- [ ] ").count() == 1
        && !features::gm_box_alone(&features::tasks::all_text(d).map_err(Raised::Trace)?)
    {
        let why = close_reasons(ctx, d)?;
        if !why.is_empty() {
            return Err(Raised::Refused(format!(
                "the GM's box closes the feature, and: {}",
                why.join("; ")
            )));
        }
    }
    let mut out = Vec::with_capacity(rs.len());
    for r in &rs {
        let r = merged(r, &[])?; // a row that is no JSON object ends the command here, before any row is written
        let mut extra = vec![(
            "reviewed",
            get(&r, "reviewed")?
                .cloned()
                .unwrap_or_else(|| json!(today)),
        )];
        if !ctx.words.is_empty() && !has(&r, "reviewed")? {
            extra.push(("gm_words", json!(ctx.words)));
        }
        out.push(merged(&r, &extra)?);
    }
    write_rows(d, &out)?;
    // the box is ticked with or without its `[lands-open]`: some are written without it, and would stay open over rows marked reviewed
    let open_box = re(&format!(
        r"(?m)^- \[ \] (GM review \(make gm-reviewed F={f}\).*)$"
    ));
    if open_box.is_match(&text).unwrap_or(false) {
        let ticked = open_box.replacen(&text, 1, "- [x] $1").into_owned();
        wrote(&tasks, std::fs::write(&tasks, ticked))?;
    }
    msgs.push(format!("{} row(s) of {} reviewed", rs.len(), name(d)));
    Ok(msgs)
}

// Why `d` may not close, from the closing check ([`super::closing`]).
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
fn close_reasons(ctx: &Ctx, d: &Path) -> R<Vec<String>> {
    let tools = super::closing::Tools {
        tree: ctx.tree,
        impl_check: ctx.impl_check,
    };
    super::closing::reasons(&tools, &spec_dir::root_of(ctx.root), &[d.to_path_buf()])
        .map(|mut found| found.each.pop().unwrap_or_default())
        .map_err(|e| Raised::Trace(format!("close_check.reasons raised:\n{e}")))
}

// Marks row `row` of `d` alone as reviewed. The GM's box is left as it is, even where no row still waits.
// PROCESS: GM_REVIEW_AFTER_LANDING.review_recorded
fn reviewed_row(ctx: &Ctx, d: &Path, row: i128) -> R<String> {
    check_words(ctx.words)?;
    let mut rs = rows(d)?;
    let count = i128::try_from(rs.len()).unwrap_or(i128::MAX);
    if !(0..count).contains(&row) {
        return Err(Raised::Refused(format!(
            "ROW={row}: {} has rows 0-{}",
            name(d),
            count - 1
        )));
    }
    let at = usize::try_from(row).unwrap_or(usize::MAX);
    let mut extra = vec![("reviewed", json!(today()))];
    if !ctx.words.is_empty() {
        extra.push(("gm_words", json!(ctx.words)));
    }
    rs[at] = merged(&rs[at], &extra)?;
    write_rows(d, &rs)?;
    let mut waiting = 0;
    for r in &rs {
        waiting += usize::from(!has(r, "reviewed")?);
    }
    Ok(format!(
        "row {row} of {} reviewed; {waiting} still wait on the GM",
        name(d)
    ))
}

// `f` under `base`, a `.` part and a trailing slash dropped; an absolute `f` replaces the base.
fn py_join(base: &Path, f: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for c in Path::new(f).components() {
        match c {
            Component::CurDir => {}
            Component::RootDir => out = PathBuf::from("/"),
            other => out.push(other.as_os_str()),
        }
    }
    out
}

// A feature directory by number (`NNN-*`, the first in order) or by name; an error where there is none. A directory whose name opens
// with no feature's key is none: an empty `f` would else name `specs/` itself, and a row be written there, in no feature.
fn feature(root: &Path, f: &str) -> R<PathBuf> {
    let specs = root.join("specs");
    // a digit that is not ASCII, such as `²`, is taken for a number too, so that it is refused as a bad one
    let hit = if !f.is_empty()
        && f.chars()
            .all(|c| c.is_ascii_digit() || (c.is_numeric() && !c.is_ascii()))
    {
        // `matching` gives open and archived features alike
        let number = format!("{:03}", py_int(f)?);
        let mut hits = spec_dir::matching(root, &number);
        hits.sort_by_key(|d| spec_dir::name(d));
        hits.into_iter().next()
    } else {
        let named = spec_dir::dir(root, f);
        Some(if named.is_dir() {
            named
        } else {
            py_join(&specs, f)
        })
    };
    hit.filter(|d| d.is_dir() && !key_of(&name(d)).is_empty())
        .ok_or_else(|| Raised::Exit(format!("gm-review: no feature {f}")))
}

// The refs that hold a verdict recorded after a lane batch was frozen. `make gm-escalated` files onto staging and the correctness tier
// moves it to develop, and neither reaches a batch frozen before it, so a lane batch that carries the question as owed would be refused
// at every restart. Asking these two refs keeps the lane from having to form the batch again, and the verdict reaches main with
// develop's next snapshot.
const SETTLED_ON: [&str; 2] = ["refs/heads/develop", "refs/heads/staging"];

// Whether `later`, the same row of the same feature on a ref of [`SETTLED_ON`], settles `owed`: the same question, judged there.
// PROCESS: GM_REVIEW_AFTER_LANDING.owed_question_holds
fn settled(later: Option<&Value>, owed: &Value) -> bool {
    let field = |r: &Value, k: &str| r.get(k).cloned();
    later.is_some_and(|l| {
        field(l, "kind") == field(owed, "kind")
            && field(l, "question") == field(owed, "question")
            && (l.get("status").and_then(Value::as_str) != Some("owed")
                || l.get("reviewed").is_some())
    })
}

// The questions still owed escalation-check in the features this push changes: a feature does not land with one unjudged. What is
// changed is `specs/open/features/<f>/gm-review.jsonl` in the delta against the branch work is compared with, committed or not, or at a hand-in against the base it names
// (`l7r_gate_core::delta_base`). A question since judged on develop or staging is not owed ([`SETTLED_ON`]).
fn owed_in_delta(root: &Path) -> R<Vec<String>> {
    owed_in(root, &delta(root), &|reff, f| queue_on(root, reff, f))
}

// Feature `f`'s queue as the ref `reff` holds it, None where it holds none.
fn queue_on(root: &Path, reff: &str, f: &str) -> Option<String> {
    let at = spec_dir::rel_at(root, reff, f);
    git_out(root, &["show", &format!("{reff}:{at}/{ROWS}")])
}

// `git <args>`'s whole output in `root`, or None where it failed.
fn git_out(root: &Path, args: &[&str]) -> Option<String> {
    l7r_base::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

// The paths the push changes, committed or not, against the base it is judged on.
fn delta(root: &Path) -> Vec<String> {
    let git = |args: &[&str]| git_out(root, args);
    let base = l7r_gate_core::delta_base::of(root);
    let mut paths: Vec<String> = Vec::new();
    if !base.is_empty() {
        paths.extend(
            git(&["diff", "--name-only", &base])
                .iter()
                .flat_map(|o| split(o))
                .map(str::to_owned),
        );
    }
    paths.extend(l7r_base::untracked::under(root, &[]));
    paths
}

// [`owed_in_delta`] over the `paths` changed, `on_ref` giving a feature's queue as a ref of [`SETTLED_ON`] holds it.
fn owed_in(
    root: &Path,
    paths: &[String],
    on_ref: &dyn Fn(&str, &str) -> Option<String>,
) -> R<Vec<String>> {
    let mut feats: Vec<String> = paths
        .iter()
        .filter(|p| p.ends_with(&format!("/{ROWS}")))
        .filter_map(|p| spec_dir::feature_of(p).map(|(f, _)| f.to_owned()))
        .collect();
    feats.sort();
    feats.dedup();
    let mut out = Vec::new();
    for f in feats {
        out.extend(owed_of(&f, &spec_dir::dir(root, &f), on_ref)?);
    }
    Ok(out)
}

// The questions of feature `f` still owed escalation-check in its rows at `d`, those a ref of [`SETTLED_ON`] judges left out.
// PROCESS: GM_REVIEW_AFTER_LANDING.owed_question_holds
fn owed_of(f: &str, d: &Path, on_ref: &dyn Fn(&str, &str) -> Option<String>) -> R<Vec<String>> {
    let later: Vec<Vec<Value>> = SETTLED_ON
        .iter()
        .filter_map(|reff| on_ref(reff, f))
        .map(|t| {
            t.lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        })
        .collect();
    let mut out = Vec::new();
    for (i, r) in rows(d)?.iter().enumerate() {
        if get(r, "kind")?.and_then(Value::as_str) == Some(QUESTION)
            && get(r, "status")?.and_then(Value::as_str) == Some("owed")
            && !has(r, "reviewed")?
            && !later.iter().any(|rs| settled(rs.get(i), r))
        {
            out.push(format!("{}#{i}: {}", num(d)?, text(r, "question")?));
        }
    }
    Ok(out)
}

// [`owed_of`] for the filing, which reads a copy of the feature directory at `d` in the clone at `root`: the push's own
// reading of a question owed, so a filing holds back what the push's `gm-questions` row would refuse.
//
// # Errors
// A row that does not read.
pub fn questions_owed(root: &Path, d: &Path) -> Result<Vec<String>, String> {
    owed_of(&name(d), d, &|reff, f| queue_on(root, reff, f)).map_err(|e| e.to_string())
}

// Each of `items` on its own line after `prefix`.
fn lines(prefix: &str, items: &[String]) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(prefix);
        out.push_str(item);
        out.push('\n');
    }
    out
}

// The command line: the verbs in [`USAGE`], and `owed-check`, which the push's `gm-questions` row runs.
fn run(args: &[String], ctx: &Ctx) -> R<Reply> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let said = |s: String| Ok(reply(s, String::new(), 0));
    match (a.first().copied(), a.len()) {
        (Some("list"), 1 | 2) => said(listing::listing(ctx, a.get(1).copied().unwrap_or(""))?),
        (Some("explain"), 1..=3) => said(listing::explain(
            ctx,
            a.get(1).copied().unwrap_or(""),
            a.get(2).copied().unwrap_or(""),
        )?),
        (Some("accept"), 4) => {
            accept(&feature(ctx.root, a[1])?, a[2], a[3])?;
            said(
                "accept: recorded - a row the GM may read and overturn (make gm-review)\n"
                    .to_owned(),
            )
        }
        (Some("reviewed"), 2 | 4) => {
            let over = if a.len() == 4 {
                if a[3].is_empty() {
                    return Err(Raised::Refused(OVERTURN.to_owned()));
                }
                Some((py_int(a[2])?, feature(ctx.root, a[3])?))
            } else {
                None
            };
            let d = feature(ctx.root, a[1])?;
            let msgs = reviewed(ctx, &d, over.as_ref().map(|(o, to)| (*o, to.as_path())))?;
            said(lines("gm-reviewed: ", &msgs))
        }
        (Some("question"), 4) => {
            let d = feature(ctx.root, a[1])?;
            let n = question(&d, a[2], a[3], None)?;
            said(format!(
                "gm-question: row {n} of {} - owed escalation-check before it reaches the GM (make gm-escalated F={} ROW={n})\n",
                name(&d),
                num(&d)?
            ))
        }
        (Some("owed-check"), 1) => {
            let owed = owed_in_delta(ctx.root)?;
            if owed.is_empty() {
                return said(String::new());
            }
            let mut err = lines("gm-review: owed escalation-check - ", &owed);
            err += "gm-review: dispatch escalation-check on each, then make gm-escalated F=<n> ROW=<n> VERDICT=KEEP|CUT REASON=\"...\"\n";
            Ok(reply(String::new(), err, 1))
        }
        (Some("escalated"), 5 | 6) => {
            let later = match a.get(5) {
                Some(l) if !l.is_empty() => Some(py_int(l)?),
                _ => None,
            };
            let d = feature(ctx.root, a[1])?;
            let row = py_int(a[2])?;
            said(format!(
                "gm-escalated: {}\n",
                escalated(&d, row, a[3], a[4], None, later)?
            ))
        }
        (Some("reviewed-row"), 3) => {
            let d = feature(ctx.root, a[1])?;
            let row = py_int(a[2])?;
            said(format!("gm-reviewed: {}\n", reviewed_row(ctx, &d, row)?))
        }
        _ => Ok(reply(String::new(), USAGE.to_owned(), 2)),
    }
}

// `l7r-gate gm-review <verb> ...` in `ctx`.
#[must_use]
fn cli_in(args: &[String], ctx: &Ctx) -> Reply {
    match run(args, ctx) {
        Ok(r) => r,
        Err(Raised::Refused(m)) => reply(String::new(), format!("gm-review: refused - {m}\n"), 1),
        Err(Raised::Exit(m)) => reply(String::new(), format!("{m}\n"), 1),
        Err(Raised::Trace(m)) => reply(
            String::new(),
            format!("Traceback (most recent call last):\n  l7r-gate gm-review\n{m}\n"),
            1,
        ),
    }
}

// `l7r-gate gm-review <verb> ...` in the working directory, with this process's environment. The caller hands in the closing check's
// implementation check, which lives in `claims`, a crate built on this one.
#[must_use]
pub fn cli(args: &[String], impl_check: super::closing::ImplCheck) -> Reply {
    let root = std::env::current_dir().unwrap_or_default();
    let tree = std::env::var_os("L7R_GATE_TREE").map_or_else(|| root.clone(), PathBuf::from);
    let words = std::env::var("GM_WORDS").unwrap_or_default();
    let ctx = Ctx {
        root: &root,
        tree: &tree,
        impl_check,
        words: l7r_base::py_text::strip(&words),
        columns: &py::columns,
    };
    cli_in(args, &ctx)
}

#[cfg(test)]
mod tests;
