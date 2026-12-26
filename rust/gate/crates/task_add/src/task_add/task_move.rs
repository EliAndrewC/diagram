// PROCESS: FEATURE_TASK_CAP.moved_only_at_close
//
// `make task-move F=<closing> [TO="<successor> ..."]`: a closing feature's open tasks carried into its successors, so that the feature can
// close while its work goes on under new numbers. It is for a feature that is to be closed. One at its cap is not: it stays open and only
// stops taking tasks.
//
// WHAT IT CARRIES, each open task once ([`gather`]), in the lane's order ([`fill::units`]):
// - ITS LINE, under the successor's next id, the old reference first, `(moved from 477 T241)`, and every bare reference qualified
//   ([`rewrite`]);
// - ITS PLAN SECTION, renumbered and put at the end of the successor's plan.md; the old one stays as history;
// - or, where the task is A FILE OF ITS OWN, that file whole (`tasks/F477.T241.md`), under its new id and name with its header's waits
//   renamed and `moved-from: F477.T241` ([`rewrite::own_file`]): it holds what the line and the section do;
// - ITS REVIEW RECORD, under the new section's digest where it matched the old one, so that the plan gate finds a matching record and the
//   move asks for no second review; its block reviews the same way;
// - ITS QUEUE ENTRY, whole into one successor, its `waits=` qualified, a wait on a task already done dropped and said;
// - ITS RUN-LIST PLACE, HOLDS, PRIORITY AND THE GM'S MARK: every `<closing> T<n>` of `pool-hold.json`, `pool-priority.json` and
//   `pool-named.json` renamed;
// - ITS RULINGS, REVIEWS AND OWED REPAIRS ([`records`]);
// - A MAP LINE of `specs/task-map.tsv`, old to new with the date, by which a reader follows an old reference. A map that does not read,
//   or a line that would close a loop, is refused before the feature's files are written.
//
// THE FILL ([`fill`]): the successors are filled in turn, and while tasks remain a further one is claimed by `make claim`, with a copy of
// the first successor's request.md.
//
// TO THE STANDALONE TASKS (`TO=standalone`, 498 T12): a general feature's open tasks, each a file of its own, become `S<n>.md`. There is
// no cap; a task that a builder's tree or a waiting hand-in holds stays ([`held`]); and the old file, with its review, is taken out, since the
// map says where it went. [`layout`] is the one move of every feature to the new layout, which calls this for the general ones.
//
// ONE TASK (`T=<id> F=<feature|standalone> TO=<feature|standalone>`): [`one`]. The rest of its feature stays, and stays open.
//
// THE OLD BOX, every copy of it, is ticked `Withdrawn <date>: moved to <new>`, the form `features::withdrawn_box` reads; an old file is
// closed with the same words. Nothing is committed: the session files the move (`make file-staged`). The tasks' files are staged, the
// new ones and the closed, because that filing takes a new file under `specs/` only where it is staged.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::sha256;
use l7r_os::plan_text::{blocks, task_sections};
use l7r_records::features::archive::plan_parts;
use l7r_records::features::archive::{request, stage_paths, tasks_parts};
use l7r_records::features::lookup::{is_home_dir, place_of};
use l7r_records::features::task_view;
use l7r_records::features::tasks::{done_text, id_key};
use l7r_records::features::{moved, review_record, successors, TASK_CAP, TASK_FILL};
use l7r_text::py_text::is_task;
use serde_json::{json, Value};

use super::id::{count, next_id, next_standalone, reserve};
use crate::closing_report;
use crate::tick::{repo_root, spec_dir, Env};
use crate::{now_secs, raised, reply, utc_text, write_file, Reply};

pub(crate) mod fill;
pub(crate) mod gather;
pub mod layout;
pub(crate) mod one;
pub(crate) mod records;
pub(crate) mod rewrite;

use rewrite::Moved;

const USAGE: &str = "usage: make task-move F=<closing feature> [TO=\"<successor> ...\"] - the successors default to the closing spec's **Successors**: line\n       make task-move T=<task> F=<feature or standalone> TO=<feature or standalone> - that task alone\n";

// The map of moved tasks. It stands outside every feature directory, so that it is read whichever of them close.
// PROCESS: FEATURE_TASK_CAP.old_reference_followed
pub const MAP: &str = "specs/task-map.tsv";

// What a move is run with, apart so that a test can set it: the fill and the cap ([`TASK_FILL`] and [`TASK_CAP`] in the command), the
// date written on the map and the old boxes, the git common directory whose `pool-hold.json` is rewritten (none: no run list or hold),
// and how a further successor is claimed, from its slug to its new directory.
pub struct Settings<'a> {
    pub fill: usize,
    pub cap: usize,
    pub date: String,
    pub common: Option<PathBuf>,
    // The lane's open repair entries, the only ones [`records`] renames.
    pub open_repairs: Vec<l7r_queue::builder_queue::repairs::Repair>,
    // the ids' keys of the tasks that stay where they are
    pub stay: BTreeSet<String>,
    // one named task alone ([`one`]): whole into the one feature given, its old file taken out, the waits that name it renamed
    pub one: bool,
    pub claim: &'a dyn Fn(&str) -> Result<PathBuf, String>,
}

// The feature number of a spec directory `d` (`477` of `F477`).
pub(crate) fn number(d: &Path) -> String {
    dir_name(d).split('-').next().unwrap_or_default().to_owned()
}

// The name of a spec directory `d` (`477-x` of `F477`), as a repair entry's `feature` names it.
pub(crate) fn dir_name(d: &Path) -> String {
    d.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

// The slug of a further successor, the `n`-th after the first successor `first`: `lane-builder-followups-2` gives `-3`, `-4`; a slug with
// no number gives `-2`, `-3`.
pub(crate) fn further_slug(first: &Path, n: usize) -> String {
    let name = first
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let slug = name.split_once('-').map_or(name.as_str(), |(_, s)| s);
    let (base, at) = match slug.rsplit_once('-') {
        Some((b, k)) if !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit()) => {
            (b, k.parse().unwrap_or(1))
        }
        _ => (slug, 1),
    };
    format!("{base}-{}", at + n)
}

// `n` ids from `first` on, kept at its width (`T07` gives `T07`, `T08`).
fn ids_from(first: &str, n: usize) -> Vec<String> {
    let digits = first.trim_start_matches('T');
    let width = digits.len();
    let start: u128 = digits.parse().unwrap_or(1);
    (0..n as u128)
        .map(|k| format!("T{:0width$}", start + k))
        .collect()
}

// The closing feature's queue: its entry lines (no comment), each with its tasks.
fn queue_entries(d: &Path) -> Vec<(String, Vec<String>)> {
    std::fs::read_to_string(d.join("queue.txt"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let tasks = l
                .split(' ')
                .next()
                .unwrap_or_default()
                .split(',')
                .map(str::to_owned)
                .collect();
            (l.to_owned(), tasks)
        })
        .collect()
}

// The run list's tasks of feature `num`, in order (`477 T241:2` gives `T241`).
fn run_list(common: Option<&Path>, num: &str) -> Vec<String> {
    let text = common.and_then(|c| std::fs::read_to_string(c.join(l7r_lane::pool_hold::FILE)).ok());
    let v: Value = text
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null);
    v["run"]["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|n| n.strip_prefix(&format!("{num} ")))
        .map(|t| t.split(':').next().unwrap_or(t).to_owned())
        .collect()
}

// Every string of `v` (and every key) naming a moved task as `<closing> T<n>` (or `<closing> T<n>:<depth>`) renamed to its new one.
fn renamed(v: &Value, closing: &str, moved: &Moved) -> Value {
    let name = |s: &str| -> Option<String> {
        let rest = s.strip_prefix(&format!("{closing} "))?;
        let (id, tail) = rest
            .split_once(':')
            .map_or((rest, None), |(a, b)| (a, Some(b)));
        let (f, n) = moved.get(&id_key(id)).filter(|_| is_task(id))?;
        Some(tail.map_or_else(|| format!("{f} {n}"), |t| format!("{f} {n}:{t}")))
    };
    match v {
        Value::String(s) => json!(name(s).unwrap_or_else(|| s.clone())),
        Value::Array(a) => Value::Array(a.iter().map(|x| renamed(x, closing, moved)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| {
                    (
                        name(k).unwrap_or_else(|| k.clone()),
                        renamed(x, closing, moved),
                    )
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

// The map's text with each `(old, new)` added, or why it cannot be. The map is read as it stands, each line is asked whether it would
// close a loop, and the new text is read again, so that the move never writes a map its readers cannot read.
fn mapped(map: &str, lines: &[(String, String)], date: &str) -> Result<String, String> {
    let mut moves = moved::parse(map)?;
    let mut out = map.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    for (old, new) in lines {
        let line = format!("{old}\t{new}\t{date}\n");
        let m = moved::parse(&line)?.remove(0);
        if moved::would_loop(&moves, &m.from, &m.to) {
            return Err(format!("{MAP}: {old} -> {new} would close a loop"));
        }
        moves.push(m);
        out += &line;
    }
    moved::parse(&out)?;
    Ok(out)
}

// The digest a block is recorded under: its text without the archive's marker lines.
fn block_sha(body: &str) -> String {
    let kept: String = body
        .split_inclusive('\n')
        .filter(|l| !l.starts_with("<!-- plan-archive: "))
        .collect();
    sha256::hex(kept.as_bytes())
}

// Whether `recorded` is the digest `sha` gives `text`, or gives it with one line end or two after it: the section of a task's own file
// ends in one where it stands last in the plan and in two once another file's follows, its words the same.
fn is_of(recorded: &str, text: &str, sha: fn(&str) -> String) -> bool {
    let said = text.trim_end();
    [text, &format!("{said}\n"), &format!("{said}\n\n")]
        .iter()
        .any(|t| sha(t) == recorded)
}

// The plan text `p` with `add` after it, a blank line between.
fn appended(p: &str, add: &str) -> String {
    let sep = ["", "\n", "\n\n"][usize::from(!p.is_empty() && !p.ends_with("\n\n"))
        + usize::from(!p.is_empty() && !p.ends_with('\n'))];
    format!("{p}{sep}{add}")
}

// `text` with `boxes` (each a box block) put before its GM review box, or at its end.
fn with_boxes(text: &str, boxes: &str) -> String {
    match text.find("\n- [ ] GM review") {
        Some(at) => format!("{}{boxes}{}", &text[..=at], &text[at + 1..]),
        None if text.is_empty() || text.ends_with('\n') => format!("{text}{boxes}"),
        None => format!("{text}\n{boxes}"),
    }
}

// The files a further successor `d` starts with: the first successor's request.md with its `request/` parts, and empty tasks, plan
// and queue for the move to fill.
fn started(d: &Path, first: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(first.join(request::REQUEST)).unwrap_or_default();
    write_file(&d.join(request::REQUEST), text.as_bytes())?;
    for part in request::parts(first) {
        let to = d.join(request::DIR);
        let copied = std::fs::create_dir_all(&to)
            .and_then(|()| std::fs::copy(&part, to.join(part.file_name().unwrap_or_default())));
        copied.map_err(|e| format!("{}: {e}", part.display()))?;
    }
    let tasks = format!("# Tasks - feature {}, a further successor claimed by make task-move (489 D9)\n\n## Tasks\n", number(d));
    write_file(&d.join("tasks.md"), tasks.as_bytes())?;
    write_file(
        &d.join("plan.md"),
        format!("# Implementation Plan: feature {}\n\n", number(d)).as_bytes(),
    )?;
    write_file(&d.join("queue.txt"), b"")
}

// What the move has settled before it writes: the closing feature's number, its boxes, its queue, the units and where each goes.
struct Settled {
    closing: String,
    found: gather::Found,
    queue: Vec<(String, Vec<String>)>,
    units: Vec<Vec<String>>,
    dirs: Vec<PathBuf>,
    shares: Vec<Vec<usize>>,
    taken: Vec<Vec<(String, String)>>,
    moved: Moved,
    // the open tasks that stay, each where it stands
    left: Moved,
    // the waits between two features, by the key of the task that waits ([`rewrite::crossing`])
    crossing: BTreeMap<String, Vec<String>>,
}

// The closing feature's plan as the move reads it, its tasks' own files with it: its task sections, its blocks and its review record.
struct OldPlan {
    sections: BTreeMap<String, String>,
    blocks: BTreeMap<String, String>,
    review: Value,
}

// The move of `d` into `to` settled: every box gathered, the units filled into the named successors and those it claims, and every new
// id taken before any text is rewritten, so that a reference to a task which another successor took is qualified to it.
fn settle(d: &Path, to: &[PathBuf], s: &Settings) -> Result<Settled, String> {
    let closing = number(d);
    let mut found = gather::gather(d, &done_text(d).unwrap_or_default());
    let all = found.open.clone();
    found.open.retain(|b| !s.stay.contains(&id_key(&b.id)));
    let staying = all.iter().filter(|b| s.stay.contains(&id_key(&b.id)));
    let left: Moved = staying
        .map(|b| (id_key(&b.id), (closing.clone(), b.id.clone())))
        .collect();
    let home = to.first().is_some_and(|t| is_home_dir(t));
    if home {
        let lines = found.open.iter().filter(|b| !b.own);
        found.refused.extend(lines.map(|b| {
            let (file, line, id) = (&b.file, b.line, &b.id);
            format!("{file}:{line}: {id} is a line, and only a task that is a file of its own becomes a standalone one")
        }));
    }
    if !found.refused.is_empty() {
        let named = found.refused.join("\n  ");
        return Err(format!(
            "task-move: refused, nothing written - a box it cannot place (489 D8):\n  {named}"
        ));
    }
    let open: Vec<String> = found.open.iter().map(|b| b.id.clone()).collect();
    let queue = queue_entries(d);
    let entries: Vec<Vec<String>> = queue.iter().map(|(_, t)| t.clone()).collect();
    let units = fill::units(&open, &run_list(s.common.as_deref(), &closing), &entries);
    let shares = if home || s.one {
        Ok(vec![(0..units.len()).collect()])
    } else {
        let held: Vec<usize> = to.iter().map(|t| count(t)).collect::<Result<_, _>>()?;
        fill::assign(&units, &held, fill::limit(s.fill, s.cap))
    };
    let shares = shares.map_err(|e| format!("task-move: refused, nothing written - {e}"))?;
    let mut dirs: Vec<PathBuf> = to.to_vec();
    for k in to.len()..shares.len() {
        let first = to.first().ok_or("task-move: no successor named")?;
        let dir = (s.claim)(&further_slug(first, k - to.len() + 1))?;
        started(&dir, first)?;
        dirs.push(dir);
    }
    let mut moved: Moved = BTreeMap::new();
    let mut taken: Vec<Vec<(String, String)>> = Vec::new();
    for (dir, share) in dirs.iter().zip(&shares) {
        let olds: Vec<String> = share.iter().flat_map(|u| units[*u].clone()).collect();
        let news = match olds.len() {
            0 => Vec::new(),
            n if home => {
                let first = next_standalone(&place_of(dir).0, dir);
                let first: usize = first[1..].parse().unwrap_or(1);
                (first..first + n).map(|k| format!("S{k}")).collect()
            }
            n => ids_from(&next_id(dir)?, n),
        };
        for (o, n) in olds.iter().zip(&news) {
            moved.insert(id_key(o), (number(dir), n.clone()));
        }
        taken.push(olds.into_iter().zip(news).collect());
    }
    let mut stands = left.clone();
    stands.extend(moved.clone());
    let crossing = rewrite::crossing(&all, &closing, &stands);
    Ok(Settled {
        crossing,
        closing,
        found,
        queue,
        units,
        dirs,
        shares,
        taken,
        moved,
        left,
    })
}

// The move of the closing feature at `d` into `to` (its named successors, in order): what it printed, or why it stopped; only an
// error that says `refused, nothing written` comes before the features' records are changed.
pub fn run(root: &Path, d: &Path, to: &[PathBuf], s: &Settings) -> Result<String, String> {
    let refused = |e: String| format!("task-move: refused, nothing written - {e}");
    let map = root.join(MAP);
    let was = std::fs::read_to_string(&map).unwrap_or_default();
    moved::parse(&was).map_err(refused)?;
    let m = settle(d, to, s)?;
    let map_lines: Vec<(String, String)> = m
        .dirs
        .iter()
        .zip(&m.taken)
        .flat_map(|(dir, pairs)| {
            pairs
                .iter()
                .map(|(o, n)| (rewrite::said(&m.closing, o), rewrite::said(&number(dir), n)))
        })
        .collect();
    let text = mapped(&was, &map_lines, &s.date).map_err(refused)?;
    let plan = plan_parts::full(d);
    let old = OldPlan {
        sections: task_sections(&plan),
        blocks: blocks(&plan).into_iter().map(|(k, b, _)| (k, b)).collect(),
        review: review_record::value(d).unwrap_or_default(),
    };
    let mut out = String::new();
    for k in 0..m.dirs.len() {
        carry_into(&m, &old, k, &mut out)?;
    }
    let copied = records::copied(d, &m.dirs, &m.moved)?;
    ticked(d, &m.found, &m.moved, &s.date)?;
    let taken_out = s.one || to.first().is_some_and(|t| is_home_dir(t));
    closed(d, &m.found, &m.moved, (&s.date, taken_out))?;
    unqueued(d, &m.moved, &m.left)?;
    if taken_out {
        unreviewed(d, &m.moved)?;
    }
    let mut repaired = 0;
    if let Some(common) = &s.common {
        // the run list and the holds, the priority's list and the GM's marks name their tasks alike
        use l7r_lane::pool_hold;
        for file in [
            pool_hold::FILE,
            pool_hold::run::PRIORITY_FILE,
            pool_hold::named::FILE,
        ] {
            let path = common.join(file);
            let names: Value = std::fs::read_to_string(&path)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default();
            if !names.is_null() {
                write_file(
                    &path,
                    format!("{}\n", renamed(&names, &m.closing, &m.moved)).as_bytes(),
                )?;
            }
        }
        l7r_lane::lane_log::write::edited(common, &mut |t: &str| {
            let (new, n) =
                records::repairs_text(t, &dir_name(d), &s.open_repairs, &m.moved, &m.dirs);
            repaired = n;
            new
        })?;
    }
    write_file(&map, text.as_bytes())?;
    if s.one {
        one::settled(root, d, &m, &mut out)?;
    }
    let n = map_lines.len();
    let staged = match m.found.open.iter().filter(|b| b.own).count() {
        0 => "nothing staged".to_owned(),
        n => format!("the {n} moved as files staged, old and new"),
    };
    let _ = writeln!(
        out,
        "task-move: {n} tasks moved, {copied} ruling and review lines copied, {repaired} open repairs renamed, {MAP} written - nothing committed, {staged}"
    );
    Ok(out)
}

// The task `b`'s own file written into the successor `dir` as `new`, its number and the task's id there, waiting on `on` beside what its
// header says; its name there, for [`staged`].
fn put_file(
    dir: &Path,
    b: &gather::Box,
    new: (&str, &str),
    m: &Settled,
    on: &[String],
) -> Result<String, String> {
    let text = rewrite::own_file(&b.text, &b.id, new, &m.closing, &m.moved, on)
        .map_err(|why| format!("{}: {}", b.file, why.join("; ")))?;
    let mut name = format!("{}.md", rewrite::whole_id(new.0, new.1));
    if !is_home_dir(dir) {
        name = format!("{}/{name}", tasks_parts::DIR);
    }
    let at = dir.join(&name);
    let folder = at.parent().unwrap_or(dir);
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    write_file(&at, text.as_bytes())?;
    Ok(name)
}

// The files `names` of `dir` staged by one call of git, which writes the whole index again at each: the move of 739 tasks to the standalone
// ones made two calls for each of their files (498 T12).
fn staged(dir: &Path, names: &[String]) -> Result<(), String> {
    if names.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    stage_paths(dir, &names)
}

// The `k`-th successor's share written into it - each task's box and section or its own file, its review record and queue entry, its ids
// reserved - its lines said on `out`.
fn carry_into(m: &Settled, old: &OldPlan, k: usize, out: &mut String) -> Result<(), String> {
    let (dir, pairs) = (&m.dirs[k], &m.taken[k]);
    if pairs.is_empty() {
        return Ok(());
    }
    let (num, closing) = (number(dir), &m.closing);
    let (mut boxes, mut new_plan) = (String::new(), String::new());
    let (mut froms, mut files) = (Vec::new(), Vec::new());
    let feature = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let was = review_record::value(dir).unwrap_or(json!({}));
    let mut rec = was.clone();
    rec["feature"] = json!(feature);
    for (o, n) in pairs {
        let b = m
            .found
            .open
            .iter()
            .find(|b| &b.id == o)
            .ok_or("task-move: a gathered box went missing")?;
        let new = (num.as_str(), n.as_str());
        let from = rewrite::origin_of(b, closing);
        let on = m.crossing.get(&id_key(o)).map_or(&[][..], Vec::as_slice);
        if b.own {
            files.push(put_file(dir, b, new, m, on)?);
        } else {
            boxes += &rewrite::box_line(&b.text, o, new, closing, &m.moved, on);
            if let Some(sec) = old.sections.get(o) {
                new_plan += &rewrite::section(sec, o, new, &from, closing, &m.moved);
            }
        }
        froms.push(from);
        let _ = writeln!(
            out,
            "task-move: {} -> {}",
            rewrite::said(closing, o),
            rewrite::said(&num, n)
        );
    }
    staged(dir, &files)?;
    let tasks = std::fs::read_to_string(dir.join("tasks.md")).unwrap_or_default();
    if !boxes.is_empty() {
        write_file(&dir.join("tasks.md"), with_boxes(&tasks, &boxes).as_bytes())?;
    }
    if !new_plan.is_empty() {
        let p = std::fs::read_to_string(dir.join("plan.md")).unwrap_or_default();
        write_file(&dir.join("plan.md"), appended(&p, &new_plan).as_bytes())?;
    }
    // the reviews after the sections: each is recorded under its section's digest as the successor's whole plan now reads
    let now = task_sections(&plan_parts::full(dir));
    for (pair, from) in pairs.iter().zip(&froms) {
        reviewed(&mut rec, (old, &now), pair, (from, &num, closing), &m.moved);
    }
    review_record::store(dir, &was, &rec)?;
    let mut q = std::fs::read_to_string(dir.join("queue.txt")).unwrap_or_default();
    if !q.is_empty() && !q.ends_with('\n') {
        q.push('\n');
    }
    for u in &m.shares[k] {
        let entry = m
            .queue
            .iter()
            .find(|(_, t)| t.iter().any(|x| m.units[*u].contains(x)));
        if let Some((line, _)) = entry {
            let _ = writeln!(
                q,
                "{}",
                rewrite::queue_entry(line, &num, closing, (&m.moved, &m.left))
            );
        }
    }
    if !q.is_empty() {
        write_file(&dir.join("queue.txt"), q.as_bytes())?;
    }
    for (_, n) in pairs {
        reserve(dir, n)?;
    }
    Ok(())
}

// Task `o`'s review record and block reviews carried into `rec` as `n`'s: `plans` are the closing feature's plan and the successor's
// sections as they now read, `how` the origin its block headings are rewritten by, the successor's number and the closing feature's.
fn reviewed(
    rec: &mut Value,
    plans: (&OldPlan, &BTreeMap<String, String>),
    (o, n): &(String, String),
    how: (&str, &str, &str),
    moved: &Moved,
) {
    let ((old, now), (from, to, closing)) = (plans, how);
    let Some((was, now)) = old.sections.get(o).zip(now.get(n)) else {
        return;
    };
    let hex = |text: &str| sha256::hex(text.as_bytes());
    let old_ref = rewrite::said(closing, o);
    if let Some(entry) = old.review["tasks"].get(o) {
        let recorded = entry["section_sha256"].as_str().unwrap_or_default();
        let was = if is_of(recorded, was, hex) {
            recorded.to_owned()
        } else {
            hex(was)
        };
        rec["tasks"][n] = rewrite::record(entry, &old_ref, o, n, &was, &hex(now));
    }
    let new_blocks: BTreeMap<String, String> =
        blocks(now).into_iter().map(|(k, b, _)| (k, b)).collect();
    for (key, entry) in old.review["blocks"].as_object().into_iter().flatten() {
        let new_key = rewrite::section(key, o, (to, n), from, closing, moved);
        let Some(body) = new_blocks.get(&new_key).filter(|_| new_key != *key) else {
            continue;
        };
        let mut e = entry.clone();
        let was = entry["sha256"].as_str().unwrap_or_default();
        if old
            .blocks
            .get(key)
            .is_some_and(|b| is_of(was, b, block_sha))
        {
            e["sha256"] = json!(block_sha(body));
        }
        e["moved_from"] = json!({"task": old_ref, "sha256": was});
        rec["blocks"][new_key.as_str()] = e;
    }
}

// Every copy of each moved box, in every file it stands in, ticked as moved.
fn ticked(d: &Path, found: &gather::Found, moved: &Moved, date: &str) -> Result<(), String> {
    let files: BTreeSet<&str> = found
        .copies
        .values()
        .flatten()
        .filter(|b| !b.own)
        .map(|b| b.file.as_str())
        .collect();
    for file in files {
        let path = d.join(file);
        // a file the gather read, so one gone since (a race with a hand edit) is written back empty
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let new: String = text
            .split_inclusive('\n')
            .map(|l| {
                let to = l7r_records::features::tasks::line_id(l)
                    .filter(|_| l.starts_with("- [ ] "))
                    .and_then(|id| moved.get(&id_key(id)));
                match to {
                    Some((f, n)) => {
                        let body = l.trim_end_matches('\n');
                        let end = &l[body.len()..];
                        format!(
                            "- [x]{} Withdrawn {date}: moved to {f} {n}{end}",
                            &body["- [ ]".len()..]
                        )
                    }
                    None => l.to_owned(),
                }
            })
            .collect();
        write_file(&path, new.as_bytes())?;
    }
    Ok(())
}

// Each moved task that is a file of its own closed in `d` as moved on the date `how` gives, as `make task-withdraw` closes one; or, where
// `how` says so, taken out, since the map says where it went.
fn closed(
    d: &Path,
    found: &gather::Found,
    moved: &Moved,
    (date, taken_out): (&str, bool),
) -> Result<(), String> {
    let files = task_view::of_dir(d);
    let mut gone = Vec::new();
    for file in files.iter().filter(|f| f.open) {
        let id = task_view::own_id(file);
        let own = found.open.iter().any(|b| b.own && b.id == id);
        if let Some((f, n)) = moved.get(&id_key(id)).filter(|_| own) {
            if taken_out {
                let at = task_view::on_disk(d, file);
                std::fs::remove_file(&at).map_err(|e| format!("{}: {e}", at.display()))?;
                let name = at.strip_prefix(d).unwrap_or(&at);
                gone.push(name.to_string_lossy().into_owned());
                continue;
            }
            let said = format!("{date}: moved to {f} {n}");
            task_view::close(d, file, &[(task_view::WITHDRAWN, &said)])?;
        }
    }
    staged(d, &gone)
}

// The reviews of the moved tasks taken out of `d`'s record: they went with their tasks.
fn unreviewed(d: &Path, moved: &Moved) -> Result<(), String> {
    let was = review_record::value(d).unwrap_or_default();
    let mut rec = was.clone();
    let Some(tasks) = rec["tasks"].as_object_mut() else {
        return Ok(());
    };
    tasks.retain(|id, _| !moved.contains_key(&id_key(id)));
    review_record::store(d, &was, &rec)
}

// PROCESS: FEATURE_TASK_CAP.general_to_standalone
//
// The keys of the tasks of feature `num` that a builder's tree of the pool or a hand-in waiting on the lane holds, by the git common
// directory `common`: another feature's task is named `<feature>:T<n>` there.
pub(super) fn held(common: &Path, num: &str) -> BTreeSet<String> {
    let trees = l7r_text::builder_pool::read(common);
    let lane = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let trees = trees.iter().map(|t| (&t.feature, &t.tasks));
    let waiting = lane.waiting().iter().map(|h| (&h.feature, &h.tasks));
    let mut out = BTreeSet::new();
    for (feature, tasks) in trees.chain(waiting) {
        let own = feature.split('-').next().unwrap_or_default();
        for task in tasks {
            let (f, id) = task.split_once(':').unwrap_or((own, task));
            if f == num {
                out.insert(id_key(id));
            }
        }
    }
    out
}

// The closing feature's queue without the tasks the move carried: an entry of theirs is taken out, or keeps the tasks of `left` it names.
fn unqueued(d: &Path, moved: &Moved, left: &Moved) -> Result<(), String> {
    let path = d.join("queue.txt");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    let kept: String = text
        .split_inclusive('\n')
        .filter_map(|l| {
            let tasks = l.split([' ', '\n']).next().unwrap_or_default();
            let named = |of: &Moved| -> Vec<&str> {
                let all = tasks.split(',');
                all.filter(|t| of.contains_key(&id_key(t))).collect()
            };
            if l.starts_with('#') || named(moved).is_empty() {
                return Some(l.to_owned());
            }
            let stay = named(left);
            (!stay.is_empty()).then(|| format!("{}{}", stay.join(","), &l[tasks.len()..]))
        })
        .collect();
    write_file(&path, kept.as_bytes())
}

// A further successor claimed by `make claim` from the repository at `root`: the directory it made.
fn claim_in(root: &Path, slug: &str) -> Result<PathBuf, String> {
    let gate = root.join("scripts/gates/l7r-gate.sh");
    let out = std::process::Command::new(&gate)
        .args(["claim", "--", slug])
        .current_dir(root)
        .output()
        .map_err(|e| format!("{}: {e}", gate.display()))?;
    // where `make claim` made it, in either layout of `specs/`
    let made = l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with(&format!("-{slug}")))
        });
    made.ok_or_else(|| {
        format!(
            "make claim SLUG={slug} made no directory: {}",
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

// `l7r-gate task-move <closing> [<successor> ...]`, or `--one <task> <from> <to>`, from `cwd`.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

pub(crate) fn cli_with(args: &[String], cwd: &Path, env: Env) -> Reply {
    let Some(feature) = args.first() else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    let root = repo_root(cwd);
    if feature == one::WORD {
        return one::cli(&args[1..], &root, env);
    }
    let Some(d) = spec_dir(&root, feature) else {
        return reply(
            String::new(),
            format!(
                "task-move: no single feature {feature} under {}\n",
                root.display()
            ),
            2,
        );
    };
    let named: Vec<String> = if args.len() > 1 {
        args[1..]
            .iter()
            .flat_map(|a| a.split_whitespace().map(str::to_owned))
            .collect()
    } else {
        successors(&std::fs::read_to_string(d.join("spec.md")).unwrap_or_default())
    };
    let mut to = Vec::new();
    for n in &named {
        match spec_dir(&root, n) {
            Some(t) => to.push(t),
            None => {
                return reply(
                    String::new(),
                    format!("task-move: no single feature {n} for the successor {n}\n"),
                    2,
                )
            }
        }
    }
    if to.is_empty() {
        return reply(String::new(), format!("task-move: {feature} names no successor - TO=\"<successor> ...\", or its spec's **Successors**: line\n{USAGE}"), 2);
    }
    let mut locks = Vec::new();
    for t in std::iter::once(&d).chain(&to) {
        match super::lock(&root, t, env) {
            Ok(held) => locks.push(held),
            Err(refused) => return refused,
        }
    }
    let claim = |slug: &str| claim_in(&root, slug);
    let common = l7r_text::layout::common_dir(&root);
    let open_repairs = common
        .as_deref()
        .map_or_else(Vec::new, l7r_queue::builder_queue::repairs::open);
    let s = Settings {
        fill: TASK_FILL,
        cap: TASK_CAP,
        date: utc_text(now_secs())[..10].to_owned(),
        open_repairs,
        stay: match &common {
            Some(common) if to.iter().any(|t| is_home_dir(t)) => held(common, &number(&d)),
            _ => BTreeSet::new(),
        },
        common,
        one: false,
        claim: &claim,
    };
    finished(&root, &d, answered(run(&root, &d, &to, &s)), env)
}

// The feature at `d` closed where the move `moved` made took its last open task away ([`closing_report::finish`]), said after the move's own
// words. The move stands whatever the closing comes to.
fn finished(root: &Path, d: &Path, mut moved: Reply, env: Env) -> Reply {
    if moved.code != 0 {
        return moved;
    }
    let home = env("HOME").unwrap_or_default();
    match closing_report::finish(root, d, &|t, f| closing_report::write(t, f, &home)) {
        Ok(said) => moved.stdout += &said,
        Err(why) => {
            moved.stderr = format!(
                "task-move: the move stands; whether {} closes could not be settled - {why}\n",
                dir_name(d)
            );
            moved.code = 1;
        }
    }
    moved
}

// How a move that fills no second successor claims one.
pub(crate) fn unclaimed(slug: &str) -> Result<PathBuf, String> {
    Err(format!(
        "no successor {slug} is claimed: this move has one place to go"
    ))
}

// What a move printed, or why it stopped, as the command answers.
fn answered(ran: Result<String, String>) -> Reply {
    match ran {
        Ok(out) => reply(out, String::new(), 0),
        Err(e) if e.starts_with("task-move: refused") => reply(String::new(), format!("{e}\n"), 2),
        Err(e) => raised("task-move", String::new(), "", &e),
    }
}

#[cfg(test)]
mod tests;
