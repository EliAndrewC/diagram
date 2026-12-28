// What the lane does when `make land`'s first pass refuses a batch on rows that name no change of it. No fix by a builder of the batch
// can clear such a row, and a resume runs the same frozen snapshot, which holds the defect however the session fixes it. So where the
// rows name files (a path the candidate holds, or a feature's spec directory), a snapshot batch ends, nothing landed or ejected, with
// one `owed` line that names each file, its owner and the command. Its changes form a batch again on the next snapshot of `develop`
// that passes the check: none forms on the snapshot it froze ([`waits`]), nor on a later tip that still refuses the check
// ([`answered`]). Where the batch that follows is refused on the same files, it ends with no `owed` line, so that the session is woken
// once.
//
// Ending the batch voids its tier review and its fix-up's wait (the fix-up's commit is carried at the end, `fixup::ended`), and the
// next snapshot is reviewed afresh. That is what a fault of a filing, and not of the batch, costs.
//
// A file's owner is the last commit of the candidate past `origin/main` that wrote it and is not the batch's own, so the session's
// filing. The batch's own commits (its changes, its review-only commits and its fix-up's, [`own`]) are passed over at first, because one of
// them may be the last to have written where the fault is a filing's. So is a copy of one that the lane picked onto a candidate formed
// again, whose sha no line of the batch names: it is read as the commit it copies ([`copied`]). Where no filing wrote the file and a
// commit of the batch's own did, the last of those is its owner, named as the batch's own, by its kind, sha and subject. Where nobody past
// `origin/main` wrote it, a file under `specs/open/features/<feature>/` is that feature's spec's, and any other is main's own. A feature's
// whole directory, which a `closing` row names, is never the batch's own: what the closing owes is no writer's fault.
//
// Two kinds of row are read in their own way:
//
// - The push's `closing` row names a feature by its directory's name alone, so the files it names are each such feature's
//   `specs/open/features/<feature>/`. What the closing owes is paid on `develop`, which moves the snapshot. An arbiter's open fix, the one reason
//   that names no feature, is a row that names no file.
// - The record gate's listing names the question pages that differ from `develop` beside `l7r_gate_core::record::units::AT_DEVELOP`.
//   Where that row is the only one and `develop` answers every unit it owes, no step is left to the session, and the `owed` line says
//   so. Where a unit is unanswered anywhere, or there is another row, the batch ends with the session's line, which says how many of
//   the units `develop` answered.
//
// A snapshot batch refused on rows that name no file (a lock, an owed round, a row cut before its path), with none beside them that
// names a change, waits on `develop` ([`develop`]). Where `develop` is past the snapshot already it ends instead, to form again on the
// tip ([`past`]), unless it was itself formed again so. With a row beside them that names a change, it ends in the same way once
// `develop` is past the snapshot, and until then the runner stops. So does a part of a bisection whose whole set was red on content no
// change of the batch wrote ([`foreign`]). An `origin` batch stops the runner on any such row. A stop's line names the files the rows
// do name, and each other row of the refusal that names a change of the batch, with that change ([`beside`]), which would otherwise
// read as placed nowhere.
//
// A part of a split (a bisection's prefix, a halving's set) refused on a row that names a file, and not ended by the rule above, is red
// like any other red part. Its cut falls at the end of a chain, a state that a change hands in, and a stop there would keep the
// bisection from ever running its other half. A row that names no file still stops the runner: it says nothing of the part's content,
// and read as red in every part it would eject the changes one by one.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answered_elsewhere_named
use l7r_gate_core::record::units::AT_DEVELOP;
use l7r_gate_core::spec_dir;
use l7r_records::features::lookup::Unit;
use serde_json::{json, Value};

use super::{fixup, git, short, Attempt, Lane};
use crate::place::Place;
use crate::{attribute, log};

// The lane log's event of such a refusal.
pub const EVENT: &str = "unowned";

// The words of the push's `closing` row (the `CHECKS` of `cohort/src/push.rs`). Its reasons name each feature by its directory's name
// alone (`449-rust-codebase owes its implementation check ...`), never by a path.
const CLOSING: &str = "a feature this push closes owes what closing owes";

// The paths `text` names, each a file of `tree` or a path under `specs/open/features/<feature>/`. A leading `/` and a `:<line>` are cut. In the
// push's closing row ([`CLOSING`]), each feature its reasons name counts as `specs/open/features/<feature>/`: such a row names no path, so without
// this it would seem to name no file.
#[must_use]
pub fn paths(tree: &Path, text: &str) -> Vec<String> {
    let text = attribute::plain(text);
    let mut out: Vec<String> = Vec::new();
    let split = |c: char| c.is_whitespace() || "|()[],;`'\"".contains(c);
    let closing = text.contains(CLOSING);
    // where a refusal's failing lines name files, only those count, not every path its text mentions
    let said: Vec<(String, BTreeSet<String>)> = attribute::refusals(&text)
        .into_iter()
        .map(|r| {
            let failing = attribute::failing_lines(&r);
            (r, failing)
        })
        .collect();
    let words = said
        .iter()
        .flat_map(|(r, failing)| r.split(split).map(move |w| (w, failing)));
    for (word, failing) in words {
        let feature = word.split('/').next().unwrap_or_default();
        let named = closing
            && feature.starts_with(|c: char| c.is_ascii_digit())
            && spec_dir::dir(tree, feature).is_dir();
        // a feature's directory stands in one of two layouts
        let dir = format!("{}/", spec_dir::rel(tree, feature));
        if named && !out.contains(&dir) {
            out.push(dir);
            continue;
        }
        let p = word.trim_start_matches('/');
        let p = p
            .split(':')
            .next()
            .unwrap_or_default()
            .trim_end_matches('.');
        let at_fault = |f: &String| f.trim_start_matches('/') == p;
        if !failing.is_empty() && !failing.iter().any(at_fault) {
            continue;
        }
        let spec = spec_dir::read(p).is_some_and(|r| {
            let named = matches!(r.unit, Unit::Feature(f) if !f.contains(['<', '*']));
            named && p.len() > r.home.len()
        });
        let file = p.contains('/') && !p.contains('<') && tree.join(p).is_file();
        if (spec || file) && !out.iter().any(|o| o == p) {
            out.push(p.to_owned());
        }
    }
    out
}

// What a pick of a commit keeps of it, as git's format: the author, the author's time, and the subject last.
const KEPT: &str = "%an%x00%ae%x00%at%x00%s";

// The commits past `origin/main` that wrote `p` in `tree`, the last first, each `<sha>\t<subject>`, a pick of one of the batch's `own`
// ([`kept`]) under that one's sha.
fn written(tree: &Path, p: &str, own: &[(String, String)]) -> String {
    let format = format!("--format=%H%x09{KEPT}");
    copied(
        &git(tree, &["log", &format, "origin/main..HEAD", "--", p]).1,
        own,
    )
}

// Each of `commits` that `tree` holds, with what a pick keeps of it ([`KEPT`]).
fn kept(tree: &Path, commits: &[Own]) -> Vec<(String, String)> {
    let format = format!("--format={KEPT}");
    let read = |sha: &String| {
        git(tree, &["show", "-s", &format, sha])
            .1
            .trim_end()
            .to_owned()
    };
    commits
        .iter()
        .map(|(sha, _)| (sha.clone(), read(sha)))
        .filter(|(_, k)| !k.is_empty())
        .collect()
}

// The commits of `log`, each `<sha>\t<KEPT>`, as `<sha>\t<subject>`: one that keeps what a commit of `own` does has that commit's sha.
fn copied(log: &str, own: &[(String, String)]) -> String {
    log.lines()
        .filter_map(|x| x.split_once('\t'))
        .map(|(sha, k)| {
            let of = own.iter().find(|(_, o)| o == k).map_or(sha, |(s, _)| s);
            format!("{of}\t{}\n", k.rsplit('\0').next().unwrap_or(k))
        })
        .collect()
}

// A commit of the batch's own: its sha, and what it is to the batch in the words of the `owed` line.
type Own = (String, &'static str);

// What [`refused`] reads of the candidate, handed in so that its tests need no repository: the files each of the batch's changes
// writes, the commits that wrote a path ([`written`]), a commit's subject, and `develop`'s tip where it is past a snapshot
// ([`past::past`]).
struct Reads<'a> {
    each: &'a [(String, attribute::Change)],
    written: &'a dyn Fn(&str) -> String,
    subject: &'a dyn Fn(&str) -> String,
    past: &'a dyn Fn(&str) -> Result<Option<String>, String>,
}

// The owner of `p`, as the file's opening comment says it.
fn owner(p: &str, batch: &[Own], written: &dyn Fn(&str) -> String) -> String {
    let said = written(p);
    let mut last: Option<String> = None;
    for (sha, subject) in said.lines().filter_map(|x| x.split_once('\t')) {
        let named = format!("{} (\"{subject}\")", short(sha));
        let Some((_, kind)) = batch.iter().find(|(b, _)| b == sha) else {
            return format!("the session's filing {named}");
        };
        last.get_or_insert(format!("the batch's own {kind} {named}"));
    }
    if let Some(own) = last.filter(|_| !p.ends_with('/')) {
        return own;
    }
    match spec_dir::feature_of(p) {
        Some((f, _)) => format!("feature {f}'s spec"),
        None => "main's own file".to_owned(),
    }
}

// `files` by owner, in the order first named: `<owner>: <path>, <path>; <owner>: ...`.
fn by_owner(files: &[String], batch: &[Own], written: &dyn Fn(&str) -> String) -> String {
    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
    for f in files {
        let o = owner(f, batch, written);
        match groups.iter_mut().find(|(g, _)| *g == o) {
            Some((_, ps)) => ps.push(f),
            None => groups.push((o, vec![f])),
        }
    }
    let each: Vec<String> = groups
        .iter()
        .map(|(o, ps)| format!("{o}: {}", ps.join(", ")))
        .collect();
    each.join("; ")
}

// Every commit of batch `id`'s own: those its line names ([`of_batch`]) and its fix-up's, where it arrived and no run dropped it.
fn own(l: &Lane, lines: &[Value], id: &str) -> Vec<Own> {
    let mut commits = of_batch(lines, id);
    commits.extend(fixup::Fix::read(l, id).commit.map(|c| (c, "fix-up")));
    commits
}

// The commits batch `id`'s line names, its changes and its review-only ones; [`own`] adds the fix-up's.
fn of_batch(lines: &[Value], id: &str) -> Vec<Own> {
    let Some(first) = lines
        .iter()
        .find(|x| x["event"] == "batch" && x["batch"] == id)
    else {
        return Vec::new();
    };
    let named = |key: &str, kind: &'static str| -> Vec<Own> {
        let shas = first[key].as_array().into_iter().flatten();
        shas.filter_map(|s| Some((s.as_str()?.to_owned(), kind)))
            .collect()
    };
    let mut commits = named("changes", "change");
    commits.extend(named(crate::lines::REVIEW_ONLY, "review-only commit"));
    commits
}

// Batch `id`'s changes without its review-only commits: only a change can have a row routed to it ([`beside`]).
fn of_batch_changes(lines: &[Value], id: &str) -> Vec<String> {
    lines
        .iter()
        .find(|x| x["event"] == "batch" && x["batch"] == id)
        .and_then(|first| first["changes"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

// Each of `changes` (batch commits) with the files its commit writes, read as a change by its files alone (no tasks).
fn by_files(tree: &Path, changes: &[String]) -> Vec<(String, attribute::Change)> {
    changes
        .iter()
        .map(|sha| {
            let args = [
                "diff-tree",
                "--no-commit-id",
                "--name-only",
                "-r",
                sha.as_str(),
            ];
            let files = git(tree, &args).1.lines().map(str::to_owned).collect();
            let change = attribute::Change {
                files,
                tasks: Vec::new(),
            };
            (sha.clone(), change)
        })
        .collect()
}

// For each md-size row of `rows` whose file two or more of the batch's changes (`each`) write, words saying so. The row is placed on no
// change because the file's growth is theirs together; without these words the line's `naming no change` would read as no change
// holding the file.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.shared_growth_no_builders
fn shared(
    reds: &[attribute::Red],
    each: &[(String, attribute::Change)],
    rows: &[String],
) -> String {
    let mut said = String::new();
    for r in reds.iter().filter(|r| rows.contains(&r.unit)) {
        let Some(file) = r.md_size_file() else {
            continue;
        };
        let n = each.iter().filter(|(_, c)| r.row_naming(c)).count();
        if n > 1 {
            let _ = write!(
                said,
                " - {file} is held by {n} of the batch's changes, its growth theirs together: no one builder's to answer (468 T284)"
            );
        }
    }
    said
}

// Each first-pass row of `reds` that is not among the stopping `rows` and names a file of a change of the batch, with that change;
// empty where none does. A stop line that named the stopping rows alone would have the session read the others as placed nowhere.
fn beside(reds: &[attribute::Red], reads: &Reads, rows: &[String]) -> String {
    let mut said = String::new();
    for r in reds
        .iter()
        .filter(|r| r.is_row() && !rows.contains(&r.unit))
    {
        let named: Vec<String> = reads
            .each
            .iter()
            .filter(|(_, c)| r.row_naming(c))
            .map(|(sha, _)| {
                let subject = (reads.subject)(sha);
                let head = subject.split_once(':').map_or(subject.as_str(), |(h, _)| h);
                format!("{} ({})", short(sha), head.trim())
            })
            .collect();
        if !named.is_empty() {
            let _ = write!(
                said,
                " - beside it, {} names the batch's {}, routed to it once the row(s) naming no change clear",
                r.unit,
                named.join(", ")
            );
        }
    }
    said
}

// The snapshot batch `id` froze (its `batch` line's), where it is a snapshot batch.
fn frozen(lines: &[Value], id: &str) -> Option<String> {
    let first = lines
        .iter()
        .find(|x| x["event"] == "batch" && x["batch"] == id)?;
    (first["mode"] == crate::lines::MODE)
        .then(|| first["snapshot"].as_str().map(str::to_owned))
        .flatten()
}

// Whether a batch frozen at `d` ended so: no batch forms again there.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch
#[must_use]
pub fn waits(lane: &[Value], d: &str) -> bool {
    lane.iter().any(|x| x["event"] == EVENT && x["frozen"] == d)
}

// Reads what [`refused`] decides on from batch `id`'s candidate in `tree`, and decides; none where it is a split part's red.
//
// # Errors
//
// [`refused`]'s own.
pub fn read(
    l: &Lane,
    (id, tree): (&str, &Path),
    n: (usize, bool),
    rows: &[String],
    output: (&str, &str),
) -> Result<Option<Attempt>, String> {
    let lines = log::read(l.common);
    let mine = kept(tree, &own(l, &lines, id));
    let reads = Reads {
        each: &by_files(tree, &of_batch_changes(&lines, id)),
        written: &|p| written(tree, p, &mine),
        subject: &|sha| git(tree, &["log", "-1", "--format=%s", sha]).1,
        past: &|d| past::past(l, d),
    };
    refused(l, (id, tree), n, rows, output, &reads)
}

// Decides on batch `id`, whose first pass was refused at attempt `n` in `tree` on `rows` that name no change. `output` is what the pass
// printed and `at` its attempt file. The answer is the batch's end ([`Attempt::Unowned`], with no line where the batch before it ended
// on the same files); none for a part of a split (`halving`) whose rows name files, which is that part's red; or else the stop of the
// runner.
//
// # Errors
//
// The stop's own, or a line that could not be written.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing
fn refused(
    l: &Lane,
    (id, tree): (&str, &Path),
    (n, halving): (usize, bool),
    rows: &[String],
    (output, at): (&str, &str),
    reads: &Reads,
) -> Result<Option<Attempt>, String> {
    let reds = attribute::reds(&[], ("", ""), &Place::read(tree, &[]), output);
    let whole: Vec<&str> = reds
        .iter()
        .filter(|r| rows.contains(&r.unit))
        .filter_map(attribute::Red::row_text)
        .collect();
    let mut files: Vec<String> = Vec::new();
    for p in whole.iter().flat_map(|t| paths(tree, t)) {
        if !files.contains(&p) {
            files.push(p);
        }
    }
    let lines = log::read(l.common);
    let seen = Seen {
        owners: by_owner(&files, &own(l, &lines, id), reads.written),
        held: shared(&reds, reads.each, rows),
        files,
        whole: &whole,
        reds: &reds,
        lines: &lines,
    };
    // a part of a bisection may end the batch only where its whole set was red on content no change wrote ([`foreign`])
    let snapshot = frozen(&lines, id).filter(|_| !halving || foreign::halved(&lines, id));
    let d = snapshot
        .clone()
        .filter(|_| !halving && !seen.files.is_empty());
    let at = (id, tree, at);
    match d {
        Some(d) => ended(l, at, (n, &d), rows, &seen),
        None => not_ended(
            l,
            at,
            (n, halving),
            (rows, snapshot.as_deref()),
            reads,
            &seen,
        ),
    }
}

// What a refusal's rows come to, read once by [`refused`] for its steps.
struct Seen<'x> {
    // the files the rows name, each once, and their owners
    files: Vec<String>,
    owners: String,
    // what [`shared`] says of the rows
    held: String,
    // the rows' whole texts, the refusal's reds and the lane's lines
    whole: &'x [&'x str],
    reds: &'x [attribute::Red],
    lines: &'x [Value],
}

// The step of [`refused`] for a batch its rows' files do not end: it waits on `develop`, or ends because its snapshot is stale, or is
// the red of a split's part, or stops the runner.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop, FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms
fn not_ended(
    l: &Lane,
    (id, _, at): (&str, &Path, &str),
    (n, halving): (usize, bool),
    (rows, snapshot): (&[String], Option<&str>),
    reads: &Reads,
    seen: &Seen,
) -> Result<Option<Attempt>, String> {
    let named = if seen.owners.is_empty() {
        String::new()
    } else {
        format!(" - {}", seen.owners)
    };
    let beside = beside(seen.reds, reads, rows);
    // an md-size row on a file several changes hold ([`shared`]) names a file of the batch, so moving `develop` is not known to clear
    // it
    if let Some(d) = snapshot.filter(|_| seen.held.is_empty()) {
        let tip = (reads.past)(d)?;
        // rows that name no change and no file, with none beside them that names one, wait on `develop` ([`develop`]). Where `develop`
        // is past the snapshot already the batch forms again there at once, unless it was itself formed again so
        if !halving && beside.is_empty() && (tip.is_none() || develop::rebuilt(seen.lines, id)) {
            return develop::waits(l, (id, d, n), rows, at, seen.lines).map(Some);
        }
        // `develop` is past the snapshot: the batch ends, to form again on the tip
        if let Some(line) = past::ended(l, (id, d, n), &past::Stop::row(rows, at), seen.lines, tip)?
        {
            return Ok(Some(Attempt::Unowned(Some(line))));
        }
    }
    // a part's cut falls at a chain's end (`snapshot::red::bisect::chains`), a state that a change hands in, so a row on its files is
    // that part's red; a row that names no file (a lock, an owed round) still stops
    if halving && !seen.files.is_empty() {
        return Ok(None);
    }
    let held = &seen.held;
    // the stop's line names this refusal, so that no restart runs this set on this content again ([`super::repeat`])
    super::repeat::refused(
        l,
        id,
        n,
        format!("lane: batch {id}: make land's first pass refused at attempt {n}, a row naming no change of the batch ({}){named}{held}{beside} - the runner stopped, the batch open, nothing ejected: {at}", rows.join("; ")),
    )
}

// The step of [`refused`] that ends the batch on the files its rows name, `d` being the snapshot it froze: its [`EVENT`] line, and its
// end line, or none where the batch before it said the same.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch
fn ended(
    l: &Lane,
    (id, tree, at): (&str, &Path, &str),
    (n, d): (usize, &str),
    rows: &[String],
    seen: &Seen,
) -> Result<Option<Attempt>, String> {
    let (files, owners, held, whole, lines) = (
        &seen.files,
        &seen.owners,
        &seen.held,
        seen.whole,
        seen.lines,
    );
    let checks: Vec<String> = whole.iter().flat_map(|t| attribute::checks(t)).collect();
    // the batch before it ended on the same files: said already
    let last = lines
        .iter()
        .rfind(|x| x["event"] == "landed" && x["batch"].is_string());
    let again = last.is_some_and(|b| {
        lines
            .iter()
            .any(|x| x["event"] == EVENT && x["batch"] == b["batch"] && x["files"] == json!(files))
    });
    l.append(
        EVENT,
        &json!({"batch": id, "n": n, "frozen": d, "rows": rows, "files": files, "owners": owners, "checks": checks, "attempt": at}),
    )?;
    if again {
        return Ok(Some(Attempt::Unowned(None)));
    }
    // `develop` answers every unit of the only row: no run of this snapshot can pass, `develop`'s next snapshot carries what was
    // answered, and nothing is left for the session to fix or file
    let elsewhere = at_develop(whole);
    if whole.len() == 1 && elsewhere.is_some_and(|(m, owed)| m == owed) {
        return Ok(Some(Attempt::Unowned(Some(format!(
            "lane: batch {id} (develop's snapshot {}) ended - nothing landed, nothing ejected: make land's first pass refused at attempt {n} on record checks answered only at develop's content, not the snapshot's ({}) - the answer stands for content this batch does not carry, so no run of it can pass; its changes re-form on develop's next snapshot, which carries that content, and nothing is the session's to do (477 T127, as the round arbiter ruled ask:lane-280-stale-originals): {at}",
            short(d),
            files.join(", ")
        )))));
    }
    let mut named: Vec<&str> = Vec::new();
    for c in whole.iter().flat_map(|t| t.split('`').skip(1).step_by(2)) {
        if c.starts_with("make ") && !named.contains(&c) {
            named.push(c);
        }
    }
    let cmds = if named.is_empty() {
        String::new()
    } else {
        format!(", or as the row says: `{}`", named.join("`, `"))
    };
    let part = elsewhere.map_or(String::new(), |(m, owed)| {
        let rest = owed.saturating_sub(m);
        let other = if rest == 0 {
            String::new()
        } else {
            format!(", the other {rest} owed at any content")
        };
        let mut there: Vec<String> = Vec::new();
        for p in whole
            .iter()
            .filter(|t| t.contains(AT_DEVELOP))
            .flat_map(|t| paths(tree, t))
        {
            if !there.contains(&p) {
                there.push(p);
            }
        }
        format!(" - {m} of the record gate's {owed} owed unit(s) answered only at develop's content ({}){other}", there.join(", "))
    });
    Ok(Some(Attempt::Unowned(Some(format!(
        "lane: batch {id} (develop's snapshot {}) ended - nothing landed, nothing ejected: make land's first pass refused at attempt {n} on a row naming no change of the batch ({}) - {owners}{part}{held} - the session fixes it in its clone and files it (`make file-staged MSG=\"<subject>\"`){cmds}; the batch's changes re-form on develop's next snapshot: {at}",
        short(d),
        rows.join("; ")
    )))))
}

// How many of the record gate's units in `rows` are answered only at `develop`'s content, and how many are owed, summed over the rows
// that hold [`AT_DEVELOP`]; none where no row does. The first is read from the row's `(<m> unit(s))`, the second from `record-owed`'s
// first line, `<n> unit(s) owed` or `<left> still unanswered`. A row whose count cannot be read counts as owing `m + 1`, so that it is
// never taken for one wholly answered.
fn at_develop(rows: &[&str]) -> Option<(usize, usize)> {
    let count = |t: &str, end: &str| -> Option<usize> {
        let before = &t[..t.find(end)?];
        let digits = before.len() - before.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        before[before.len() - digits..].parse().ok()
    };
    let mut sum: Option<(usize, usize)> = None;
    for t in rows.iter().filter(|t| t.contains(AT_DEVELOP)) {
        let said = &t[t.find(AT_DEVELOP).unwrap_or_default()..];
        let m = count(said, " unit(s))").unwrap_or_default();
        let owed = t.find("record-owed: ").and_then(|i| {
            let head = &t[i..];
            let head = &head[..head.find(['|', '\n']).unwrap_or(head.len())];
            count(head, " still unanswered").or_else(|| count(head, " unit(s) owed"))
        });
        let (sm, so) = sum.unwrap_or_default();
        sum = Some((sm + m, so + owed.unwrap_or(m + 1)));
    }
    sum
}

// Ends a batch that the same files refused again: its `landed` line, nothing landed, and no `owed` line.
//
// # Errors
//
// The line that could not be written.
pub fn quiet_end(l: &Lane, id: &str, runs: usize) -> Result<(), String> {
    let lines = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let (fields, _, _, _) = super::landed_line(&lines, id, &[], runs);
    l.append("landed", &fields)
}

pub mod answered;
pub mod develop;
pub mod foreign;
pub mod past;

#[cfg(test)]
mod tests;
