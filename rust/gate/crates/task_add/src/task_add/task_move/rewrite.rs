// The moved material rewritten: a moved task's line, plan section, review record and queue entry, renumbered and with every bare
// reference qualified, since a bare `T<n>` would read as the successor's own task of that number.
//
// A bare `T<n>` is qualified to its new reference where it moved, whichever successor took it, and to `<closing> T<n>` where it did not.
// A line or section that was moved into the closing feature by hand, and so opens with its old reference, `(470 T86)`, is qualified to
// that feature. One that this tool moved, `(moved from 470 T86)`, had every reference qualified then, so a bare one in it is the closing
// feature's. A qualified reference (`477 T241`, `477:T241`, `F477.T241`) is left as it is, and so is a decision id (`T621-D1`), which
// only the review record, and a heading that opens with it, renumbers.
//
// A WAIT IS KEPT IN THE FORM ITS READERS TAKE, bare ids of the task's own feature, or the task would start early. So `after T5` and
// `lands before T5` stay bare where that task went to the same successor ([`LEADS`]), and where it went to another the wait is written on
// the task that waits ([`crossing`]); a line's `(waits: T5 lands)` is written anew ([`box_line`]). A task's own file names what it waits on in its header, each by its whole id ([`own_file`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::lookup::{same_number, task_file};
use l7r_records::features::task_view::{MOVED_FROM, WAITS_ON};
use l7r_records::features::tasks::id_key;
use l7r_records::features::{task_file as header, waits};
use l7r_text::names::STANDALONE;
use l7r_text::py_text::is_task;
use serde_json::{json, Value};

use crate::re;

// A task reference not inside a word, not after `477:` or a plan unit's `#` (`plan:477-x#T5`), not a decision id (`T5-D1`); bare
// where [`bare_at`] says so.
static ID: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w:#])T\d+[a-z]?\b(?!-D\d)"));

// A standalone task's id, which is the project's own wherever it stands: not in a word or a longer reference, nor a file's name.
static ALONE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?<![\w:#./-])(?:standalone )?(S\d+)\b(?!-D\d|\.md)"));

// `text`, a standalone task's, with each standalone task it names that moved by its new reference; any other stays, its id the project's.
fn alone(text: &str, moved: &Moved) -> String {
    let new = |c: &fancy_regex::Captures| {
        let at = moved.get(&id_key(&c[1]));
        at.map_or_else(|| c[0].to_owned(), |(f, n)| said(f, n))
    };
    ALONE.replace_all(text, new).into_owned()
}

// Each standalone task `text` names, in a trigger or a file's name too.
pub(crate) fn alone_in(text: &str) -> Vec<&str> {
    let ids = text.split(|c: char| !c.is_ascii_alphanumeric());
    ids.filter(|w| l7r_text::py_text::is_standalone(w))
        .collect()
}

// Is the reference at byte `at` of `text` bare: not after a feature number and a space or hyphen (`477 T5`, `477-T5` as an ask's
// trigger names it), nor in a whole id (`F477.T5`)? A number that ends a word is no feature (`T4 T5`, `T05-T07`: the second bare too).
fn bare_at(text: &str, at: usize) -> bool {
    let before = &text[..at];
    if let Some(home) = before.strip_suffix('.') {
        let word = home.trim_end_matches(|c: char| c.is_ascii_digit());
        return word.len() == home.len() || !word.ends_with('F');
    }
    let Some(rest) = before.strip_suffix([' ', '-']) else {
        return true;
    };
    let word = rest.trim_end_matches(|c: char| c.is_ascii_digit());
    word.len() == rest.len() || word.ends_with(|c: char| c.is_alphanumeric() || c == '_')
}

// The bare task references of `text`, each its byte range and its id as written.
pub(crate) fn bare(text: &str) -> Vec<(std::ops::Range<usize>, &str)> {
    ID.find_iter(text)
        .map_while(Result::ok)
        .filter(|m| bare_at(text, m.start()))
        .map(|m| (m.range(), m.as_str()))
        .collect()
}

// A box line's earlier move by hand, its old reference first after the id and any leading tags: `- [ ] T07 (470 T86)`,
// `- [ ] T07 [bugfix] (470 T86)`.
static ORIGIN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^- \[[ xX]\] T\d+[a-z]?(?: \[[^\]\n]*\])* \((\d+) T\d+[a-z]?\)"));

// The words before a task's id that a reader of waits takes as one, where the id is bare (`builder_queue::readings`).
const LEADS: [&str; 2] = [AFTER, "lands before "];
const AFTER: &str = "after ";

// Which of [`LEADS`] `before`, the text up to an id, ends with, as words of their own.
fn lead(before: &str) -> Option<&'static str> {
    LEADS.into_iter().find(|l| {
        let rest = before.strip_suffix(l);
        rest.is_some_and(|r| !r.ends_with(|c: char| c.is_alphanumeric() || c == '_'))
    })
}

// Where the move sends the closing feature's tasks: each moved id's key (`T241`) to its new feature number and id.
pub(crate) type Moved = BTreeMap<String, (String, String)>;

// Task `n` of the feature `f` as a text names it, `489 T07`; a standalone one by its id alone.
pub(crate) fn said(f: &str, n: &str) -> String {
    if f == STANDALONE {
        n.to_owned()
    } else {
        format!("{f} {n}")
    }
}

// The whole id of task `n` of the feature `f`, `F489.T07`; a standalone one's is `S118`.
pub(crate) fn whole_id(f: &str, n: &str) -> String {
    if f == STANDALONE {
        n.to_owned()
    } else {
        format!("F{f}.{n}")
    }
}

// The feature a moved line or section reads its bare references in: the origin its line names, else the closing feature.
pub(crate) fn origin(line: &str, closing: &str) -> String {
    ORIGIN
        .captures(line)
        .ok()
        .flatten()
        .map_or_else(|| closing.to_owned(), |c| c[1].to_owned())
}

// `text` with every bare reference qualified, as `from` reads them (the closing feature, or the origin of an earlier move):
// where `from` is the closing feature and the task moved, to its new reference; else to `<from> T<n>`. `to` is the successor the text
// goes to, in which a wait on a task that went there too stays bare ([`LEADS`]); "" for a text that keeps none.
pub(crate) fn qualify(text: &str, from: &str, to: &str, closing: &str, moved: &Moved) -> String {
    if from == STANDALONE {
        return alone(text, moved);
    }
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (at, id) in bare(text) {
        out += &text[last..at.start];
        let _ = match moved.get(&id_key(id)).filter(|_| from == closing) {
            Some((f, new)) if f == to && lead(&out).is_some() => {
                write!(out, "{new}")
            }
            Some((f, new)) => write!(out, "{}", said(f, new)),
            None => write!(out, "{from} {id}"),
        };
        last = at.end;
    }
    out + &text[last..]
}

// The box block `block` of `old`, its line and the lines under it, as the successor carries it: `new`, its feature and id, the old
// reference first, and the rest qualified. Its `(waits: T5 lands)` is written anew: the tasks that went to the same successor by their
// bare ids at the line's end, where the clause is read behind the old reference too; those that went to another as the tag
// `[waits-on: F489.T07]`, with those of `on`, its waits by [`crossing`]; one left behind is done, and is dropped.
pub(crate) fn box_line(
    block: &str,
    old: &str,
    new: (&str, &str),
    closing: &str,
    moved: &Moved,
    on: &[String],
) -> String {
    let (to, id) = new;
    let from = origin(block, closing);
    let head = format!("- [ ] {old}");
    let rest = block.strip_prefix(&head).unwrap_or(block);
    let (line, under) = rest.split_at(rest.find('\n').unwrap_or(rest.len()));
    // a tag an earlier move wrote stands before that move's old reference, and is taken up into this one's
    let open = line.trim_start().strip_prefix(WAITS_ON);
    let (tagged, line) = open
        .and_then(|l| l.split_once(']'))
        .unwrap_or_else(|| ("", line));
    let mut there = waited(tagged, closing, moved);
    there.extend(on.iter().cloned());
    let (mut said, mut clause) = (line.to_owned(), String::new());
    if let Some((left, named)) = waits::cut(line.trim_start()) {
        said = format!(" {left}");
        let mut here: Vec<&str> = Vec::new();
        for (_, (f, n)) in moved.iter().filter(|(key, _)| named(key)) {
            if f == to {
                here.push(n);
            } else {
                there.push(format!("F{f}.{n}"));
            }
        }
        if !here.is_empty() {
            let lands = if here.len() == 1 { "lands" } else { "land" };
            clause = format!(" (waits: {} {lands})", here.join(", "));
        }
    }
    let there = once(there);
    let tag = if there.is_empty() {
        String::new()
    } else {
        format!(" {WAITS_ON}{there}]")
    };
    let qualified = |text: &str| qualify(text, &from, to, closing, moved);
    format!(
        "- [ ] {id}{tag} (moved from {closing} {old}){}{clause}{}",
        qualified(&said),
        qualified(under)
    )
}

// The words of `list`, what a task waits on by whole ids, each task of the closing feature by its new id where it moved. One left behind
// stays, since its whole id still finds it done.
pub(crate) fn waited(list: &str, closing: &str, moved: &Moved) -> Vec<String> {
    let words = list.split([',', ' ', '\t']).filter(|w| !w.is_empty());
    let new = |word: &str| {
        let ours = task_file(word).filter(|(f, _)| same_number(f, closing));
        // a standalone task's whole id is its own
        let own = ours.map(|(_, t)| t);
        let own = own.or_else(|| (closing == STANDALONE).then_some(word));
        let at = own.and_then(|t| moved.get(&id_key(t)));
        at.map_or_else(|| word.to_owned(), |(f, n)| whole_id(f, n))
    };
    words.map(new).collect()
}

// `ids` as a list, each once, in order.
pub(crate) fn once(ids: Vec<String>) -> String {
    let mut seen = BTreeSet::new();
    let kept: Vec<String> = ids.into_iter().filter(|i| seen.insert(i.clone())).collect();
    kept.join(", ")
}

// The waits that the words of the open tasks `open` say ([`LEADS`]) between two that now stand in different features, by where `moved` says
// each stands, one that stays among them, where bare words can say them no more: each waiting task's key, with the whole ids of those it waits on. `after T5` is a wait of the task that says it, and
// `lands before T5` one of T5's.
pub(crate) fn crossing(
    open: &[super::gather::Box],
    closing: &str,
    moved: &Moved,
) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for b in open.iter().filter(|b| origin_of(b, closing) == closing) {
        let own = header::split(&b.text).ok().filter(|_| b.own);
        let title = own.map_or_else(
            || b.text.lines().next().unwrap_or_default(),
            |(fields, _)| title_of(&fields),
        );
        for (at, id) in bare(title) {
            let (own, other) = (id_key(&b.id), id_key(id));
            let (waiter, on) = match lead(&title[..at.start]) {
                Some(AFTER) => (own, other),
                Some(_) => (other, own),
                None => continue,
            };
            if let Some((home, (f, n))) = moved.get(&waiter).zip(moved.get(&on)) {
                if home.0 != *f {
                    out.entry(waiter).or_default().push(whole_id(f, n));
                }
            }
        }
    }
    out
}

// The task `old`'s own file `whole` as the successor carries it, as `new`, its feature and id: its `id` the new one; each task of the
// closing feature in `waits-on` by its new id ([`waited`]), and after them `on`, its waits by [`crossing`]; `touches`, which names paths,
// as it is; every other field qualified; `moved-from` its old whole id, in place of an earlier one, which the task map keeps; and the text
// renumbered as a plan section is ([`section`]).
//
// # Errors
// Every fault that leaves its header unread.
pub(crate) fn own_file(
    whole: &str,
    old: &str,
    new: (&str, &str),
    closing: &str,
    moved: &Moved,
    on: &[String],
) -> Result<String, Vec<String>> {
    let (to, id) = new;
    let (fields, text) = header::split(whole)?;
    let from = file_origin(&fields, old, closing);
    let listed = fields.iter().filter(|(key, _)| *key == "waits-on");
    let mut waits: Vec<String> = listed
        .flat_map(|(_, value)| waited(value, closing, moved))
        .collect();
    waits.extend(on.iter().cloned());
    let mut out: Vec<(&str, String)> = Vec::new();
    for (key, value) in fields {
        let value = match key {
            "id" => whole_id(to, id),
            "touches" => value.to_owned(),
            "waits-on" | MOVED_FROM => continue,
            _ => qualify(value, &from, to, closing, moved),
        };
        out.push((key, value));
    }
    out.push(("waits-on", once(waits)));
    out.push((MOVED_FROM, whole_id(closing, old)));
    let fields: Vec<(&str, &str)> = out.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let text = section(text, old, new, &from, closing, moved);
    Ok(header::written(
        &fields,
        text.strip_prefix('\n').unwrap_or(&text),
    ))
}

// The feature the bare references of `old`'s own file are read in, its header's `fields`: as [`origin`] of the line it would have.
fn file_origin(fields: &[(&str, &str)], old: &str, closing: &str) -> String {
    origin(&format!("- [ ] {old} {}", title_of(fields)), closing)
}

fn title_of<'t>(fields: &[(&str, &'t str)]) -> &'t str {
    let title = fields.iter().find(|(key, _)| *key == "title");
    title.map_or("", |(_, value)| value)
}

// The feature the bare references of the open task `b` are read in, a line's or its own file's.
pub(crate) fn origin_of(b: &super::gather::Box, closing: &str) -> String {
    match header::split(&b.text).ok().filter(|_| b.own) {
        Some((fields, _)) => file_origin(&fields, &b.id, closing),
        None => origin(&b.text, closing),
    }
}

// The plan section `section` of `old` as the successor carries it, as `new`, its feature and id: each heading's leading id, `T5` or
// `F477.T5`, renumbered, every other bare reference qualified as its line's are (`from`).
pub(crate) fn section(
    section: &str,
    old: &str,
    new: (&str, &str),
    from: &str,
    closing: &str,
    moved: &Moved,
) -> String {
    let (to, id) = new;
    let qualified = |text: &str| qualify(text, from, to, closing, moved);
    let was = whole_id(closing, old);
    let forms = [(old, id.to_owned()), (was.as_str(), whole_id(to, id))];
    let line = |l: &str| {
        let title = l.trim_start_matches('#');
        let hashes = &l[..l.len() - title.len()];
        if hashes.is_empty() || !title.starts_with(' ') {
            return qualified(l);
        }
        let own = forms.iter().find_map(|(was, now)| {
            let after = title.trim_start().strip_prefix(was)?;
            (!after.starts_with(|c: char| c.is_ascii_alphanumeric())).then_some((now, after))
        });
        own.map_or_else(
            || qualified(l),
            |(now, after)| format!("{hashes} {now}{}", qualified(after)),
        )
    };
    section.split_inclusive('\n').map(line).collect()
}

// A review record of `old` carried as `new`'s. Where its digest was the old section's (`old_sha`) it goes under the new section's
// (`new_sha`), its decisions renumbered; where it was not, it keeps its digest, so that a stale review stays stale. A `moved_from` names
// the old reference and digest.
pub(crate) fn record(
    entry: &Value,
    old_ref: &str,
    old: &str,
    new: &str,
    old_sha: &str,
    new_sha: &str,
) -> Value {
    let mut out = entry.clone();
    let recorded = entry["section_sha256"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    if recorded == old_sha {
        out["section_sha256"] = json!(new_sha);
        if let Some(ds) = out["decisions"].as_array_mut() {
            let lead = format!("{old}-D");
            for d in ds {
                if let Some(n) = d["id"]
                    .as_str()
                    .and_then(|i| i.strip_prefix(&lead))
                    .map(str::to_owned)
                {
                    d["id"] = json!(format!("{new}-D{n}"));
                }
            }
        }
    }
    out["moved_from"] = json!({"task": old_ref, "section_sha256": recorded});
    out
}

// Task `n` of the feature `f` as a queue line of `to` waits on it: bare where it is `to`'s own.
pub(crate) fn waited_in(to: &str, f: &str, n: &str) -> String {
    if f == to {
        n.to_owned()
    } else {
        format!("{f}:{n}")
    }
}

// A queue entry `line` of the closing feature carried into successor `to`: its tasks renumbered, each `waits=` task qualified
// (`<feature>:T<n>`, bare where the same successor took it), one on a task of `left`, still open where it was, by its feature, a wait on a
// task done before the move dropped and said in `note=`, and the note's bare references qualified.
pub(crate) fn queue_entry(
    line: &str,
    to: &str,
    closing: &str,
    (moved, left): (&Moved, &Moved),
) -> String {
    let (head, note) = match line.find(" note=") {
        Some(at) => (&line[..at], Some(&line[at + " note=".len()..])),
        None => (line, None),
    };
    let mut dropped: Vec<String> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    for (i, w) in head.split(' ').enumerate() {
        if i == 0 {
            // a task of the entry left behind done is no task of the successor's: dropped
            let tasks: Vec<String> = w
                .split(',')
                .filter_map(|t| moved.get(&id_key(t)).map(|(_, n)| n.clone()))
                .collect();
            words.push(tasks.join(","));
        } else if let Some(waits) = w.strip_prefix("waits=") {
            let kept: Vec<String> = waits
                .split(',')
                .filter_map(|t| {
                    let (f, id) = l7r_text::names::own(closing, t);
                    if !is_task(id) {
                        return Some(t.to_owned());
                    }
                    if f != closing {
                        return Some(waited_in(to, f, id));
                    }
                    let key = id_key(id);
                    let at = moved.get(&key).or_else(|| left.get(&key));
                    if at.is_none() {
                        dropped.push(said(closing, id));
                    }
                    at.map(|(f, n)| waited_in(to, f, n))
                })
                .collect();
            if !kept.is_empty() {
                words.push(format!("waits={}", kept.join(",")));
            }
        } else {
            words.push(w.to_owned());
        }
    }
    let mut notes: Vec<String> = dropped
        .iter()
        .map(|t| format!("waits on {t} dropped: done at the move"))
        .collect();
    if let Some(n) = note {
        notes.insert(0, qualify(n, closing, to, closing, moved));
    }
    if !notes.is_empty() {
        words.push(format!("note={}", notes.join("; ")));
    }
    words.join(" ")
}
