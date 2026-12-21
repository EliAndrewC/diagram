// THE ARCHIVE'S MERGE RULE (464 T133): two ticks on two branches each number their new parts after the parts they see
// ([`super::place`]: after the highest number either holds, 477 T383), so both make the same sequence number - their files
// apart (`093-T240-T240.md`, `093-T92-T92.md`), the index and the note conflicting. Resolved here, for a merge or a pick stopped on a feature's
// `archive/index.json` or `archive/INDEX.md`: the INCOMING side's parts (stage 3 - `origin/main` in every merge of main: the handout's
// base, the take into `staging`, the lane's prefix, the pulls) keep their names, since main has published them; each part the
// stopped side (stage 2) added, in a record where the incoming side added parts too, is renamed (`git mv`) to the next sequence
// after every part either side holds, its header line's `part <n>` with it; the index is the incoming side's with the stopped
// side's parts and tasks added under their new names, and the note is written again from it. A task both sides archived (ticked on
// both branches) keeps the incoming side's copy alone ([`merged`], 465 T05). A part of the SAME NAME both sides added (the same next
// number and task range, an add/add conflict on the part itself, its index sometimes merged clean) keeps the incoming side's copy at
// the name, and any task only the stopped side's copy holds is split out to the next number ([`split`], 465 T06).
//
// WHY: on 2026-11-30 the lane's tick on main (5d4de080dd: 461 T240, T193 as tasks-done 093 and 094) and the coordinator's tick of
// 461 T92 on staging (093) collided, so `origin/main` would not merge onto `develop` and no builder tree was handed out until the
// session renumbered T92's part 095 by hand (2901fef6cb), which this rule reproduces. A part's name is for a reader's eye; a tool
// finds a task by the index alone ([`super`]'s doc), so the rename moves nothing a tool reads but the index it rewrites.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use super::{git, io, note_text, pieces, strings, DIR, INDEX, NOTE, RECORDS, REVIEW};

// The rule's name, as a resolver reports it.
pub const RULE: &str =
    "the archive's merge: the incoming side's parts kept, the other's renumbered after them, both indexes";

// The feature directory, from the root, of a path in a feature's archive (its index, its note or a part), none for any other
// path. A part counts since 465 T06: two branches adding a part of one name leave that part unmerged too, the index sometimes not.
// Public for the fast track's merge on a tree (477 T372).
#[must_use]
pub fn feature_of(path: &str) -> Option<&str> {
    let read = crate::features::lookup::read(path)?;
    let (dir, _) = read.file.split_once('/')?;
    (dir == DIR).then_some(read.home)
}

// Whether `index` lists `part` among any record's parts: a part the merged index still names under its own name is the
// incoming side's (465 T06). Public for the fast track's merge on a tree (477 T372).
#[must_use]
pub fn listed(index: &Value, part: &str) -> bool {
    index["parts"]
        .as_object()
        .into_iter()
        .flatten()
        .any(|(_, ps)| strings(ps).iter().any(|p| p == part))
}

// The record a part's name is filed under (`tasks-done/003-T5-T5.md` -> `tasks-done.md`).
fn record_of(part: &str) -> &'static str {
    RECORDS
        .into_iter()
        .find(|r| {
            r.strip_suffix(".md")
                .is_some_and(|s| part.starts_with(&format!("{s}/")))
        })
        .unwrap_or(super::TASKS_DONE)
}

// A part's sequence number (`tasks-done/093-T92-T92.md` -> 93), 0 for a name with none; a tick numbers its parts after the highest
// (477 T383).
pub(super) fn seq(part: &str) -> usize {
    part.rsplit('/')
        .next()
        .and_then(|f| f.split('-').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

// Why git did not start: its error alone.
#[expect(
    clippy::needless_pass_by_value,
    reason = "map_err hands the error over by value"
)]
fn spawn_failed(e: std::io::Error) -> String {
    e.to_string()
}

// Run git in `root`: its stdout where it succeeds, none where it fails and `may_fail`, else an error naming the call.
fn run(root: &Path, args: &[&str], may_fail: bool) -> Result<Option<String>, String> {
    let said = git(root, args).map_err(spawn_failed)?;
    if said.status.success() {
        return Ok(Some(String::from_utf8_lossy(&said.stdout).into_owned()));
    }
    if may_fail {
        return Ok(None);
    }
    Err(format!(
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&said.stderr).trim()
    ))
}

// A part the stopped side added holding a task the incoming side archived too (465 T05): the part, those task ids, and whether they
// are all it holds (the part removed) or not (those tasks' pieces cut from it).
pub type Folded = (String, Vec<String>, bool);

// The tasks the incoming side's index names for `record` that the base's did not: what it archived since the base. None for the
// review record, whose parts are JSON entries read later-over-earlier, so a second copy there is no duplicate line.
fn newly<'a>(base: &Value, theirs: &'a Value, record: &str) -> Vec<&'a String> {
    if record == REVIEW {
        return Vec::new();
    }
    let held = base["tasks"][record].as_object();
    theirs["tasks"][record]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(t, _)| t)
        .filter(|t| held.is_none_or(|h| !h.contains_key(*t)))
        .collect()
}

// The tasks the stopped side's index names `part` for.
fn held_in(ours: &Value, record: &str, part: &str) -> Vec<String> {
    ours["tasks"][record]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, named)| strings(named).iter().any(|p| p == part))
        .map(|(t, _)| t.clone())
        .collect()
}

// The stopped side's added parts of `record` that are a base part BOTH sides moved (499 T98): the base's part gone from both sides,
// and each side naming a part the base did not hold for exactly the base part's tasks. Such a part is the incoming side's copy under
// its own or another name, so it folds whole ([`Folded`]) and is never renumbered as a new part.
//
// WHY: on 2026-12-21 499 T89's hand-in carried its scratch commit (staging e69af5f49d's `061-T45-T45.md` renamed to 062 beside its
// own 061) onto staging c79d755cd3, which had renamed that same part to 062 beside 499 T85's 061. T45 stood in the base under 061,
// so the incoming side's index did not newly name it ([`newly`]), and staging's 062 was renumbered 064 beside the incoming 062:
// T45's box archived twice (2eec0663c0), spec-lint refusing `make plan-delta` and `make decide` until 499 T47 removed 064.
fn moved_both(base: &Value, ours: &Value, theirs: &Value, record: &str) -> Vec<String> {
    let had = strings(&base["parts"][record]);
    let mine = strings(&ours["parts"][record]);
    let theirs_parts = strings(&theirs["parts"][record]);
    let fresh = |side: &Value, parts: &[String]| -> Vec<(String, Vec<String>)> {
        parts
            .iter()
            .filter(|p| !had.contains(p))
            .map(|p| (p.clone(), sorted(held_in(side, record, p))))
            .collect()
    };
    let (ours_new, theirs_new) = (fresh(ours, &mine), fresh(theirs, &theirs_parts));
    let mut out = Vec::new();
    for gone in had
        .iter()
        .filter(|p| !mine.contains(p) && !theirs_parts.contains(p))
    {
        let tasks = sorted(held_in(base, record, gone));
        let alike = |held: &[String]| !tasks.is_empty() && held == tasks.as_slice();
        if theirs_new.iter().any(|(_, held)| alike(held)) {
            out.extend(
                ours_new
                    .iter()
                    .filter(|(_, held)| alike(held))
                    .map(|(p, _)| p.clone()),
            );
        }
    }
    out
}

// `v` sorted, for comparing two parts' task lists.
fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

// The merged index of one feature, the stopped side's parts renamed (old name -> new name), and its parts folded ([`Folded`]), from
// the three sides' indexes.
//
// A TASK TICKED ON BOTH SIDES (465 T05): on 2026-12-01 464 T163, T166, T167 and T168 were each ticked by the session on `staging`
// and by the lane's tick on main, so each stood in two parts (`tasks-done/028-T163-T163.md` and `036-T163-T163.md`), and 464 T131's
// duplicate-id check held `develop` at check-387 to check-390 until the session removed the later parts by hand (bfc151cb1a). A
// task the incoming side's index newly names is its copy, kept, as its parts' names are; the stopped side's new part for it is
// removed, or, where that part holds other tasks too, those tasks alone stay in it. Folded here, not refused at the tick: the two
// ticks run in two trees on two branches, and neither can see the other's until this merge brings them together.
//
// Public for a merge with no working tree (477 T362, `land`'s fast track over `git merge-tree`), which applies the renames to its
// own tree.
#[must_use]
pub fn merged(
    base: &Value,
    ours: &Value,
    theirs: &Value,
) -> (Value, BTreeMap<String, String>, Vec<Folded>) {
    let mut out = theirs.clone();
    let mut renamed = BTreeMap::new();
    let mut folded: Vec<Folded> = Vec::new();
    for record in RECORDS.into_iter().chain([REVIEW]) {
        let had = strings(&base["parts"][record]);
        let mine = strings(&ours["parts"][record]);
        // a base part either side dropped (renamed away by an earlier merge's renumbering, or folded) is gone from the merged
        // index, as git's merge of the files leaves it gone (477 T381: merge 1c5a609aa4 kept `plan-done/097-T343-T343.md`, which
        // staging had renamed to 099, from the clone's side, an index entry with no file)
        let theirs_parts = strings(&theirs["parts"][record]);
        let dropped: Vec<String> = had
            .iter()
            .filter(|p| !mine.contains(p) || !theirs_parts.contains(p))
            .cloned()
            .collect();
        let mut parts: Vec<String> = theirs_parts
            .into_iter()
            .filter(|p| !dropped.contains(p))
            .collect();
        // a task left naming no part (its one part dropped: an eject's untick, 477 T380) leaves the index with it
        if let Some(tasks) = out
            .get_mut("tasks")
            .and_then(|t| t.get_mut(record))
            .and_then(Value::as_object_mut)
        {
            tasks.retain(|_, named| {
                let was = strings(named);
                let kept: Vec<String> = was
                    .iter()
                    .filter(|p| !dropped.contains(p))
                    .cloned()
                    .collect();
                let keep = was.is_empty() || !kept.is_empty();
                *named = json!(kept);
                keep
            });
        }
        let collide = parts.iter().any(|p| !had.contains(p));
        let mut next = parts.iter().chain(&mine).map(|p| seq(p)).max().unwrap_or(0);
        // a part of the same name both sides added (465 T06: the same next number and task range) counts as the stopped side's
        // too: its twice-ticked tasks fold into the incoming copy, which keeps the name, and any other task it holds is renumbered
        let added: Vec<&String> = mine.iter().filter(|p| !had.contains(p)).collect();
        let theirs_new = newly(base, theirs, record);
        let moved = moved_both(base, ours, theirs, record);
        for part in added {
            let holds = held_in(ours, record, part);
            // a base part both sides moved (499 T98): the incoming side's copy stands for it
            if moved.contains(part) {
                folded.push((part.clone(), holds, true));
                continue;
            }
            let twice: Vec<String> = holds
                .iter()
                .filter(|t| theirs_new.contains(t))
                .cloned()
                .collect();
            if !twice.is_empty() {
                let whole = twice.len() == holds.len();
                folded.push((part.clone(), twice, whole));
                if whole {
                    continue;
                }
            }
            let mut name = part.clone();
            if collide {
                next += 1;
                let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
                let rest = file.split_once('-').map_or(file, |(_, r)| r);
                name = format!("{dir}/{next:03}-{rest}");
                renamed.insert(part.clone(), name.clone());
            }
            parts.push(name);
        }
        if !parts.is_empty() {
            out["parts"][record] = json!(parts);
        }
        for (task, named) in ours["tasks"][record].as_object().into_iter().flatten() {
            let mut list = strings(&out["tasks"][record][task]);
            for p in strings(named) {
                if folded
                    .iter()
                    .any(|(f, ids, whole)| *f == p && (*whole || ids.contains(task)))
                    || dropped.contains(&p)
                {
                    continue;
                }
                let p = renamed.get(&p).cloned().unwrap_or(p);
                if !list.contains(&p) {
                    list.push(p);
                }
            }
            // a task whose every part here was dropped, and the incoming side names none, gets no empty entry
            if !list.is_empty() || strings(named).is_empty() {
                out["tasks"][record][task] = json!(list);
            }
        }
    }
    if let (Some(o), Some(m)) = (out.as_object_mut(), ours.as_object()) {
        for (k, v) in m {
            o.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    (out, renamed, folded)
}

// A part's `text` of `record` with the pieces owned by `ids` alone cut out (465 T05), its header line and what stands before its
// first piece kept.
fn strip(record: &str, text: &str, ids: &[String]) -> String {
    let (top, rest) = match text.split_once("\n\n") {
        Some((head, rest)) if head.starts_with("# ") && !head.contains('\n') => {
            (format!("{head}\n\n"), rest)
        }
        _ => (String::new(), text),
    };
    let (head, pieces) = pieces(record, rest);
    let mut out = top + &head;
    for (_, owns, body) in pieces {
        if !owns.iter().all(|t| ids.contains(t)) {
            out += &body;
        }
    }
    out
}

// A part's `text` with the pieces owned by `ids` alone cut out (465 T05), by its record's own pieces ([`strip`]). Public for the
// fast track's merge on a tree (477 T372).
#[must_use]
pub fn cut_from(part: &str, text: &str, ids: &[String]) -> String {
    strip(record_of(part), text, ids)
}

// The stopped side's part `part` of feature directory `d` folded ([`Folded`]): removed (`git rm`) where `whole`, else `ids`' pieces
// cut from it and staged; what was done, for the resolver's report.
fn fold_part(
    root: &Path,
    d: &str,
    part: &str,
    ids: &[String],
    whole: bool,
) -> Result<String, String> {
    let at = format!("{d}/{DIR}/{part}");
    if whole {
        run(root, &["rm", "-q", "--", &at], false)?;
    } else {
        // GUARD_EDIT_OK: 477 T717 a conflicted part is cut from the stopped side's copy, never a text with markers
        taken(root, &at)?;
        let path = root.join(&at);
        let text = io(Path::new(&at), std::fs::read_to_string(&path))?;
        io(
            Path::new(&at),
            std::fs::write(&path, cut_from(part, &text, ids)),
        )?;
        run(root, &["add", "--", &at], false)?;
    }
    Ok(format!("{part} ({}, ticked on both sides)", ids.join(", ")))
}

// A part's `text` with its header line's `part <seq of from>` made `part <seq of to>`, none where it has no such header.
#[must_use]
pub fn renumbered(text: &str, from: &str, to: &str) -> Option<String> {
    let was = format!(", part {} (", seq(from));
    let (head, body) = text.split_once('\n').unwrap_or((text, ""));
    (head.starts_with("# ") && head.contains(&was)).then(|| {
        let head = head.replacen(&was, &format!(", part {} (", seq(to)), 1);
        format!("{head}\n{body}")
    })
}

// A stopped side's part `at` that is itself unmerged (the incoming side holding another copy at its name, outside its index)
// resolved to the stopped side's copy and staged, so a `git mv` or a cut can run on it; a merged path left as it is. WHY (477
// T717): on 2026-12-17 477 T706's hand-in, its base moved four times, stopped on `git mv -- .../plan-done/482-T651-T684.md
// .../483-T651-T684.md failed: fatal: conflicted`, its scratch commit carrying an earlier base's copy of staging's rolled-over part.
// GUARD_EDIT_OK: 477 T717 fixing the archive rule's rename on a conflicted part; no guard weakened
fn taken(root: &Path, at: &str) -> Result<(), String> {
    if run(root, &["ls-files", "-u", "--", at], false)?.is_some_and(|u| !u.is_empty()) {
        run(root, &["checkout", "--ours", "--", at], false)?;
        run(root, &["add", "--", at], false)?;
    }
    Ok(())
}

// A part renamed in feature directory `d`'s archive (`git mv`), its header line's `part <old>` made `part <new>`, and staged.
fn rename(root: &Path, d: &str, from: &str, to: &str) -> Result<(), String> {
    let (a, b) = (format!("{d}/{DIR}/{from}"), format!("{d}/{DIR}/{to}"));
    // GUARD_EDIT_OK: 477 T717 fixing the archive rule's rename, which ran git mv on a conflicted part; no guard weakened
    taken(root, &a)?;
    run(root, &["mv", "--", &a, &b], false)?;
    let path = root.join(&b);
    let text = io(Path::new(&b), std::fs::read_to_string(&path))?;
    if let Some(text) = renumbered(&text, from, to) {
        io(Path::new(&b), std::fs::write(&path, text))?;
        run(root, &["add", "--", &b], false)?;
    }
    Ok(())
}

// A part of the same name both sides added (465 T06), the stopped side's copy (`HEAD`'s) written to `to` with `cut`'s pieces cut
// from it and its header renumbered, and staged; the name itself is left to the incoming side's copy ([`resolve`]'s sweep).
fn split(root: &Path, d: &str, from: &str, to: &str, cut: &[String]) -> Result<(), String> {
    let (a, b) = (format!("{d}/{DIR}/{from}"), format!("{d}/{DIR}/{to}"));
    let text = run(root, &["show", &format!("HEAD:{a}")], false)?.unwrap_or_default();
    let text = if cut.is_empty() {
        text
    } else {
        cut_from(from, &text, cut)
    };
    let text = renumbered(&text, from, to).unwrap_or(text);
    io(Path::new(&b), std::fs::write(root.join(&b), text))?;
    run(root, &["add", "--", &b], false)?;
    Ok(())
}

// Every feature's archive index and note among `unmerged` (repository-relative paths of the stopped merge or pick in `root`)
// resolved by the rule (the module's doc), written and staged: each path resolved, with what was done. A path of no archive is
// left to its caller.
//
// # Errors
// A side's index that is not JSON, or a git call or file write that fails.
pub fn resolve(root: &Path, unmerged: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut features: Vec<&str> = unmerged.iter().filter_map(|p| feature_of(p)).collect();
    features.dedup();
    let mut done = Vec::new();
    // a feature's flat done files, by their own rule (465 T13): the incoming side's entries kept, the stopped side's added after
    for p in unmerged {
        if let Some(what) = flat::resolve(root, p)? {
            done.push((p.clone(), what));
        }
    }
    for d in features {
        let at = format!("{d}/{INDEX}");
        let side = |n: u8| -> Result<Value, String> {
            run(root, &["show", &format!(":{n}:{at}")], true)?.map_or(Ok(json!({})), |t| {
                serde_json::from_str(&t).map_err(|e| format!("{at} (stage {n} is not JSON: {e})"))
            })
        };
        // a same-name part is judged by the incoming side's index (477 T428, as the fast track's `parts`): the merged one names
        // the stopped side's own unrenamed parts too, so a twice-archived part the incoming side never added went uncut
        let (index, theirs, renamed, folded) = if unmerged.contains(&at) {
            let theirs = side(3)?;
            let (index, renamed, folded) = merged(&side(1)?, &side(2)?, &theirs);
            (index, theirs, renamed, folded)
        } else {
            let index = side(0)?;
            (index.clone(), index, BTreeMap::new(), Vec::new())
        };
        let mut gone = Vec::new();
        let inside = format!("{d}/{DIR}/");
        // GUARD_EDIT_OK: 477 T717 a part moved or folded away is reported resolved, so the carry stops on nothing the rule settled
        // a stopped side's part the rule moved or folded away is resolved with the rest where it was unmerged (477 T717)
        let mut kept = Vec::new();
        for (part, ids, whole) in &folded {
            if listed(&theirs, part) {
                // a same-name part: the incoming copy stays at the name (the sweep below), the stopped side's split out
                gone.push(format!("{part} ({}, ticked on both sides)", ids.join(", ")));
            } else {
                gone.push(fold_part(root, d, part, ids, *whole)?);
                kept.push(format!("{inside}{part}"));
            }
        }
        for (from, to) in &renamed {
            if listed(&theirs, from) {
                let cut = folded
                    .iter()
                    .find(|(f, _, _)| f == from)
                    .map_or(&[][..], |(_, ids, _)| ids.as_slice());
                split(root, d, from, to, cut)?;
            } else {
                rename(root, d, from, to)?;
                kept.push(format!("{inside}{from}"));
            }
        }
        // each part still unmerged that the merged index names is a same-name part: the incoming side's copy kept (465 T06); one
        // the incoming side deleted keeps the stopped side's (477 T610: main's eject revert of 485 T141 deleted its part, which
        // develop held through repair r565, and the failed `checkout --theirs` aborted every develop-based handout); one with
        // neither side is left unmerged, its caller naming it as a stop
        for p in unmerged {
            let part = p.strip_prefix(&inside).filter(|_| *p != at);
            if let Some(part) = part.filter(|part| listed(&index, part)) {
                let why = if run(root, &["checkout", "--theirs", "--", p], true)?.is_some() {
                    "the incoming side's copy kept"
                } else if run(root, &["checkout", "--ours", "--", p], true)?.is_some() {
                    "the incoming side deleted it: the stopped side's copy kept"
                } else {
                    continue;
                };
                run(root, &["add", "--", p], false)?;
                kept.push(p.clone());
                gone.push(format!("{part} ({why})"));
            }
        }
        let dir = root.join(d);
        let pretty = serde_json::to_string_pretty(&index).unwrap_or_default() + "\n";
        io(Path::new(&at), std::fs::write(dir.join(INDEX), pretty))?;
        let feature = d.rsplit('/').next().unwrap_or(d);
        let note = format!("{d}/{NOTE}");
        let text = note_text(&dir, feature, &index);
        io(Path::new(&note), std::fs::write(dir.join(NOTE), text))?;
        run(root, &["add", "--", &at, &note], false)?;
        let moved: Vec<String> = renamed.iter().map(|(f, t)| format!("{f} -> {t}")).collect();
        let mut what = RULE.to_owned();
        if !gone.is_empty() {
            what = format!(
                "{what}; folded into the incoming side's {}",
                gone.join(", ")
            );
        }
        if !moved.is_empty() {
            what = format!("{what}; renumbered {}", moved.join(", "));
        }
        for p in [at, note].into_iter().chain(kept) {
            if unmerged.contains(&p) {
                done.push((p, what.clone()));
            }
        }
    }
    Ok(done)
}

// GUARD_EDIT_OK: 465 T13 the done files' merge, beside the archive's rule
pub mod flat;

#[cfg(test)]
mod tests;
