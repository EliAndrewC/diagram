// A FIRST-PASS ROW ON FILES NO CHANGE HOLDS (feature 468 T11): a snapshot batch's first pass refused on rows naming no change of
// the batch, where those rows name files - a path the candidate holds, or a feature's spec directory - ENDS THE BATCH, nothing
// landed or ejected, with ONE `owed` line naming each file, its OWNER and the command, and the batch re-forms on `develop`'s next
// snapshot that passes the check ([`waits`]: no batch forms again on the snapshot it froze, nor on a later tip that refuses the
// check still, [`answered`], 494 T74). A file's owner is the last commit of the candidate past
// `origin/main` that wrote it and is none of the batch's own (its `batch` line's changes and review-only commits), so the
// session's filing - else, under `specs/<feature>/`, that feature's spec. WHY the batch's are passed over (477 T50): lane-256's
// a0bc8d71e1 (477 T36) wrote `specs/449-rust-codebase/noted.jsonl`, the last commit under the closing feature's directory, and
// would have been named the session's filing. The same files refusing the batch that follows say nothing new: its `landed` line
// alone (the session woken once).
//
// WHY: batches lane-63, lane-67 and lane-68 (2026-12-01) were refused so - spec-lint, the Affects check and the review gate, on
// specs the session filed - and each stopped the runner with no command named and nothing owed (89, about 60 and 3 minutes), each
// ended by the session's direct route; and a resume runs the frozen snapshot (`snapshot`'s doc, 464 T78), which holds the defect
// however the session fixes it. Ending the batch voids its tier review and its fix-up's wait (the fix-up's commit is carried at
// the end, `fixup::ended`); the next snapshot is reviewed afresh - the cost of a fix that is a filing's, not the batch's.
//
// A CLOSING THE PUSH REFUSES (477 T35): the push's `closing` row names a feature by its directory's name alone, so the files it
// names are each such feature's `specs/<feature>/`, its owner the filing that last wrote it - a closing that reached `develop`
// owing what closing owes (lane-254, 2026-12-07: 449's 5ddc212fa2, the runner stopped twice) ends the batch so, and its owes paid
// on `develop` move the snapshot the changes re-form on. An arbiter's open fix, the one reason naming no feature, still stops.
//
// A RECORD CHECK ANSWERED ONLY AT `develop`'S CONTENT (477 T127): the record gate's listing names the question pages that differ from
// `develop` beside `l7r_gate_core::record::units::AT_DEVELOP` (`owed`'s `record/owed/at_develop.rs`), so its row names files and the
// batch ends here; the `owed` line says the answer stands at develop's content and names no hand step - lane-280 (2026-12-07)
// stopped the runner on such a row at attempts 1-5, and the round arbiter's ruling `ask:lane-280-stale-originals` ended it by hand.
// Only where that row is the refusal's one row and every unit it owes is answered at develop (477 T138, the tier review of lane-283's
// finding f359): a unit unanswered anywhere, or another row, is still the session's, so the batch ends with the session's line,
// naming how many of the record gate's owed units develop answered beside the rest.
//
// STOPS AS BEFORE (the algorithmically easier route: what clears them is not known to move `develop`): a row naming no file (a
// lock, an owed round, a row its cut left pathless, as lane-63's), an `origin` batch - the stop line naming
// whatever files the rows do name, and each other row of the refusal that names a change of the batch, with that change ([`beside`],
// 477 T153: lane-292's stop line named its record row alone, and the push-checks row placed on 454 T17 was read as placed nowhere).
// But a snapshot batch so stopped once `develop` has moved past its snapshot ends, to re-form on its tip ([`past`], 477 T511), a
// re-formed one again and at a restart (477 T579) - and so is a bisection's part where its whole set was red on content no change of
// the batch wrote, as that red itself is before any bisection ([`foreign`], 497 T84).
//
// A PART OF A SPLIT (a bisection's prefix, a halving's set) refused so on a row naming a file, and not ended by the rule above, is that
// part's RED, never a stop (499 T35, the GM's words of lane-628): its cut is a chain's end, a state a change hands in, so the search
// reads it as it reads any red part. A row naming no file - a lock, an owed round - still stops: it says nothing of the part's content,
// and read red in every part it would eject the changes one by one (461 T15, T24). WHY: lane-628's first half was refused on
// spec-lint at attempts 4, 6, 8, 11 and 13, each stopping the runner, the bisection never running its other half.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::record::units::AT_DEVELOP;
use l7r_gate_core::spec_dir;
use l7r_records::features::lookup::Unit;
use serde_json::{json, Value};

use super::{git, short, Attempt, Lane};
use crate::place::Place;
use crate::{attribute, log};

// The lane log's event of such a refusal.
pub const EVENT: &str = "unowned";

// The push's `closing` row's refusal (`cohort/src/push.rs`'s `CHECKS`, the `closing` row): its reasons name each feature by its
// directory's name alone (`449-rust-codebase owes its implementation check ...`, `reviews::closing`'s reasons), never a path.
const CLOSING: &str = "a feature this push closes owes what closing owes";

// The paths `text` names (ANSI taken out; a leading `/` and a `:<line>` cut): each a file of `tree`, or under `specs/<feature>/`;
// and, in the push's closing row ([`CLOSING`]), each feature its reasons name, as `specs/<feature>/` (477 T35: lane-254's row named
// 449's closing, a filing on `develop`, by `449-rust-codebase` alone, so it named no file and the runner stopped).
pub(super) fn paths(tree: &Path, text: &str) -> Vec<String> {
    let text = attribute::plain(text);
    let mut out: Vec<String> = Vec::new();
    let split = |c: char| c.is_whitespace() || "|()[],;`'\"".contains(c);
    let closing = text.contains(CLOSING);
    // each refusal by its own words, and by its failing lines' files alone where it names any (494 T74, `attribute`'s doc)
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
        // where the feature stands, either layout (498 T03)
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

// The commits past `origin/main` that wrote `p` in `tree`, the last first, each `<sha>\t<subject>`.
fn written(tree: &Path, p: &str) -> String {
    let args = ["log", "--format=%H%x09%s", "origin/main..HEAD", "--", p];
    git(tree, &args).1
}

// What the refusal reads of the candidate (491 T05): the files each of the batch's changes writes, the commits that wrote a path
// ([`written`]), a commit's subject, and `develop`'s tip where it is past a snapshot ([`past::past`]).
struct Reads<'a> {
    each: &'a [(String, attribute::Change)],
    written: &'a dyn Fn(&str) -> String,
    subject: &'a dyn Fn(&str) -> String,
    past: &'a dyn Fn(&str) -> Result<Option<String>, String>,
}

// The owner of `p` (the module's doc): the last of the commits that wrote it (`written`) that is none of `batch`.
fn owner(p: &str, batch: &[String], written: &dyn Fn(&str) -> String) -> String {
    let said = written(p);
    let filed = said
        .lines()
        .filter_map(|x| x.split_once('\t'))
        .find(|(sha, _)| !batch.iter().any(|b| b == sha));
    if let Some((sha, subject)) = filed {
        return format!("the session's filing {} (\"{subject}\")", short(sha));
    }
    match spec_dir::feature_of(p) {
        Some((f, _)) => format!("feature {f}'s spec"),
        None => "main's own file".to_owned(),
    }
}

// `files` by owner, in the order first named: `<owner>: <path>, <path>; <owner>: ...`.
fn by_owner(files: &[String], batch: &[String], written: &dyn Fn(&str) -> String) -> String {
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

// Batch `id`'s own commits (its `batch` line's `changes` and review-only ones): never a file's owner (the module's doc).
fn of_batch(lines: &[Value], id: &str) -> Vec<String> {
    let Some(first) = lines
        .iter()
        .find(|x| x["event"] == "batch" && x["batch"] == id)
    else {
        return Vec::new();
    };
    ["changes", crate::lines::REVIEW_ONLY]
        .iter()
        .filter_map(|k| first[*k].as_array())
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

// Batch `id`'s changes alone (its `batch` line's `changes`, no review-only commit): what a row beside the stop may name (477 T153).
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

// A FILE SEVERAL CHANGES HOLD (468 T284, `attribute`'s `shared`): for each stopping md-size row of `rows` whose file two or more of
// the batch's changes (`each`) write, ` - <file> is held by <n> of the batch's changes, its growth theirs together: no one builder's
// to answer`; empty where none is - so the line's `naming no change` is not read as no change holding it.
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

// THE ROWS BESIDE A STOP (477 T153): each first-pass row of `reds` not among the stopping `rows` that names a file of a change of
// `changes` (`attribute::Red::row_naming`, read by the change's files alone), as ` - beside it, <row> names the batch's <sha>
// (<its subject's head>), routed to it once the row(s) naming no change clear`; empty where none does. WHY: lane-292 (2026-12-07)
// stopped on the record gate's pathless row while its push-checks row named 454 T17's `client.rs:25` and was placed on it, yet the
// stop line named the stopping row alone, and the session read T17's row as placed nowhere (the round arbiter's
// `ask:lane-292-record-gate`, the batch ended by hand).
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

// Whether a batch frozen at `d` ended so (the module's doc): no batch forms again there.
pub(super) fn waits(lane: &[Value], d: &str) -> bool {
    lane.iter().any(|x| x["event"] == EVENT && x["frozen"] == d)
}

// THE READER of a refusal (491 T05): what [`refused`] decides on, read of batch `id`'s candidate in `tree`; none where it is a split
// part's red.
//
// # Errors
//
// [`refused`]'s own.
pub(super) fn read(
    l: &Lane,
    (id, tree): (&str, &Path),
    n: (usize, bool),
    rows: &[String],
    output: (&str, &str),
) -> Result<Option<Attempt>, String> {
    let reads = Reads {
        each: &by_files(tree, &of_batch_changes(&log::read(l.common), id)),
        written: &|p| written(tree, p),
        subject: &|sha| git(tree, &["log", "-1", "--format=%s", sha]).1,
        past: &|d| past::past(l, d),
    };
    refused(l, (id, tree), n, rows, output, &reads)
}

// THE REFUSAL READ (the module's doc): batch `id`'s first pass at attempt `n`, in `tree`, refused on `rows` naming no change, its
// `output` and attempt file `at`, over `reads` - the batch's end line ([`Attempt::Unowned`], none where the batch before it ended on the same
// files), else none for a part of a split on rows naming files (`halving`: the part's red, 499 T35), else the runner stopped as before.
// Its steps: the rows read ([`Seen`]), then the batch not ended ([`not_ended`]) or ended ([`ended`]).
//
// # Errors
//
// The stop's own, or a line that could not be written.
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
        owners: by_owner(&files, &of_batch(&lines, id), reads.written),
        held: shared(&reds, reads.each, rows),
        files,
        whole: &whole,
        reds: &reds,
        lines: &lines,
    };
    // a part of a halving is read as its whole set's red was: one on content no change wrote ends the batch too (497 T84, [`foreign`])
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
    // the rows' md-size ones on a file several changes hold (468 T284's `shared`)
    held: String,
    // the rows' whole texts, the refusal's reds and the lane's lines
    whole: &'x [&'x str],
    reds: &'x [attribute::Red],
    lines: &'x [Value],
}

// THE BATCH NOT ENDED ([`refused`]'s step): it waits on `develop`, or ends past a stale snapshot, or is a split's part's red, or the
// runner stops.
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
    // an md-size row on a file several changes hold (468 T284's `shared`) names a file of the batch: refused as today
    if let Some(d) = snapshot.filter(|_| seen.held.is_empty()) {
        let tip = (reads.past)(d)?;
        // A ROW NAMING NO CHANGE AND NO FILE OF A SNAPSHOT BATCH, no row beside it naming one, waits on develop (477 T151,
        // [`develop`]) - but one whose develop is past its snapshot already re-forms there at once (497 T62), where it was not
        // itself re-formed so
        if !halving && beside.is_empty() && (tip.is_none() || develop::rebuilt(seen.lines, id)) {
            return develop::waits(l, (id, d, n), rows, at, seen.lines).map(Some);
        }
        // A STOP ON A STALE SNAPSHOT (477 T511, [`past`]): develop past the snapshot, the batch ended to re-form on its tip
        if let Some(line) = past::ended(l, (id, d, n), &past::Stop::row(rows, at), seen.lines, tip)?
        {
            return Ok(Some(Attempt::Unowned(Some(line))));
        }
    }
    // A PART OF A SPLIT IS RED, NEVER A STOP (499 T35): its cut is a chain's end (`snapshot::red::bisect::chains`), a state a
    // change hands in, so a row on its files is that part's red; a row naming no file (a lock, an owed round) still stops
    if halving && !seen.files.is_empty() {
        return Ok(None);
    }
    let held = &seen.held;
    // 499 T36: the refusal named on its stop, so no restart runs this set on this content again ([`super::repeat`])
    super::repeat::refused(
        l,
        id,
        n,
        format!("lane: batch {id}: make land's first pass refused at attempt {n}, a row naming no change of the batch ({}){named}{held}{beside} - the runner stopped, the batch open, nothing ejected: {at}", rows.join("; ")),
    )
}

// THE BATCH ENDED ([`refused`]'s step) on the files its rows name, `d` the snapshot it froze: its [`EVENT`] line, and its end line -
// none where said already.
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
    // A RECORD CHECK ANSWERED ONLY AT DEVELOP'S CONTENT (477 T127, the module's doc): no run of this snapshot can pass, and develop's
    // next snapshot carries what was answered - nothing for the session to fix or file; only where it is the one row and every unit
    // it owes is so (477 T138)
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

// The record gate's units in `rows` (477 T138): those answered only at `develop`'s content (`owed`'s `at_develop::said`, its
// `(<m> unit(s))`) and those owed (`record-owed`'s first line, `<n> unit(s) owed`, or its `<left> still unanswered`), summed over
// the rows naming [`AT_DEVELOP`]; none where no row does. A row whose count cannot be read owes `m + 1`, never read as all answered.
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

// The end of a batch the same files refused again (the module's doc): its `landed` line alone, nothing landed.
//
// # Errors
//
// The line that could not be written.
pub(super) fn quiet_end(l: &Lane, id: &str, runs: usize) -> Result<(), String> {
    let lines = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let (fields, _, _, _) = super::landed_line(&lines, id, &[], runs);
    l.append("landed", &fields)
}

pub(super) mod answered;
pub(super) mod develop;
pub(super) mod foreign;
pub(super) mod past;

#[cfg(test)]
mod tests;
