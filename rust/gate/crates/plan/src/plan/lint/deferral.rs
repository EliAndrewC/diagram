// The deferral's form: a `**Found and left?**` item that defers a defect states why it is not fixed in this task, the task it is filed as
// and the open task it lands before, and a fix of a class of defect says how every instance was found. A deferral with no order is one
// a plan review blocks a round on.
//
// The whole answer passes untouched when it opens with `none` (the template's `<none - ...>` placeholder among them), and an item when
// it says `fixed here` or `not a defect` (`docs/process/feature-work/part-2.md`) and names no task it is filed as or lands before. Every
// other item is a deferral and owes its three parts: one that says when it is mended ("before its tick", "before T<own> lands") is no
// exception.
//
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW`

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::lookup::{self, is_standalone, At, Folder, Missed};
use l7r_text::names::STANDALONE;

use super::super::sections::re;
use super::{has_label, shown};

// The answer: from the bold question to the next bold line, heading, comment or rule.
static ANSWER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?ms)^\*\*Found and left\?\*\*[ \t]*(.*?)(?=^\*\*[^*\n]+\*\*|^#|^<!--|^---|\z)")
});
static NONE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^\s*<?none\b"));
static BULLET: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^[-*] "));
// Item 12 of an Approach block, the fix (`Before any fix`), to the next numbered item, bold line, heading or comment.
static ITEM12: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?ms)^12\.\s+\*\*Before any fix\.?\*\*.*?(?=^\d+\.\s|^\*\*|^#|^<!--|\z)")
});
static BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*- \[([ xX])\] ([ST]\d+[a-z]?)\b"));
// An item fixed in the task. "not fixed here" is a deferral's reason, never a fix.
static FIXED: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?<!not )(?<!n't )\bfixed here\b"));
static NO_DEFECT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bnot a defect\b"));
// Why it is not fixed here: the words, then a colon, a dash, a parenthesis or a "because", and two words more.
static REASON: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bnot fixed (?:here|in this task)\b\s*(?:[:(;,-]|because\b|since\b|as\b)\s*[^\s.]+\s+[^\s.]+",
    )
});
// A task id, its feature's number before it where it is filed in another feature (`489 T16`).
const TASK: &str = r"(?:\d{3}\s+)?[ST]\d+[a-z]?";
static FILED: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\b(?:filed as|added to|folded into)\s+`?({TASK})\b"
    ))
});
// The order and its ids: "lands before T22", "lands before T07, T08 and T14", "lands before 489 T16".
static ORDER: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\blands\s+before\s+`?({TASK}`?(?:(?:\s*,\s*(?:and\s+)?|\s+and\s+)`?{TASK}`?)*)"
    ))
});
static ID: LazyLock<Regex> = LazyLock::new(|| re(TASK));
// A feature-qualified id's two halves: `489 T16`.
static QUALIFIED: LazyLock<Regex> = LazyLock::new(|| re(r"^(\d{3})\s+([ST]\d+[a-z]?)$"));
// A class of defect ("every writer", "each of the forms", "all the files"): the nouns a defect's class is named by, after each of
// the three openings ("each of the tests" names none). "every crate", "every test" and "every suite" name what a tool or a run covers,
// not a defect's reach ("`make format` formats every crate"), so they are left out.
static CLASS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bevery\s+(?:\w+\s+)?(?:writers?|readers?|forms?|files?|callers?|instances?|cop(?:y|ies)|sites?|guards?)\b|\b(?:each of|all(?: of)?) the\s+(?:\w+\s+)?(?:writers|readers|forms|files|callers|instances|copies|sites|guards)\b",
    )
});
static OBSERVED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bobserved\s+20\d\d-\d\d-\d\d\s*,\s*method:"));

// The feature's task boxes: each id filed in `tasks.md` or `tasks-done.md`, and those an unticked box of `tasks.md` holds; and its
// directory, whose number makes `477 T16` its own `T16` and whose tree holds another feature's boxes.
pub(super) struct Boxes {
    pub(super) filed: BTreeSet<String>,
    pub(super) open: BTreeSet<String>,
    dir: PathBuf,
}

// The boxes of `spec_dir`'s `tasks.md` and `tasks-done.md`, read once a call that holds its reads (`once::made`): the lint asks them for
// each block.
pub(super) fn boxes(spec_dir: &Path) -> Rc<Boxes> {
    super::super::once::made("task boxes", spec_dir, || read_boxes(spec_dir))
}

fn read_boxes(spec_dir: &Path) -> Boxes {
    let mut out = Boxes {
        filed: BTreeSet::new(),
        open: BTreeSet::new(),
        dir: spec_dir.to_path_buf(),
    };
    for (name, live) in [("tasks.md", true), ("tasks-done.md", false)] {
        let text = if live {
            super::super::once::text(&spec_dir.join(name))
        } else {
            super::super::once::tasks_done(spec_dir)
        };
        for c in BOX.captures_iter(&text).map_while(Result::ok) {
            out.filed.insert(c[2].to_owned());
            if live && &c[1] == " " {
                out.open.insert(c[2].to_owned());
            }
        }
    }
    out
}

impl Boxes {
    // The feature number `dir` is named by (`477` of `477-capped`), or "".
    fn number(dir: &Path) -> &str {
        let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name.split_once('-').map_or("", |(n, _)| n)
    }

    // `id` as this feature reads it: a qualified id resolved through the task map (`l7r_records::features::moved`, `specs/task-map.tsv`
    // under the root of `dir`'s tree), so that a moved task's old `477 T241` reads as its `489 T07`; one that then stands
    // in this feature is bare (`477 T16` in feature 477 is `T16`), another feature's keeps its number, its space made one.
    fn canon(&self, id: &str) -> String {
        let Some(c) = QUALIFIED.captures(id).ok().flatten() else {
            // a standalone task's id is no feature's, wherever it is named
            let own = is_standalone(id) && Self::number(&self.dir) != STANDALONE;
            return if own {
                format!("{STANDALONE} {id}")
            } else {
                id.to_owned()
            };
        };
        let root = lookup::place_of(&self.dir).0;
        let (number, bare) = l7r_records::features::moved::resolve(&root, &c[1], &c[2]);
        if number == Self::number(&self.dir) {
            bare
        } else {
            format!("{number} {bare}")
        }
    }

    // Whether `id` (canonical) is open, where it is filed: a bare id in this feature's boxes, a qualified one in the boxes of the
    // feature of its number, wherever that stands in this one's tree. Not filed: why. A feature in the closed folder, or closed by its
    // Status line (`l7r_records::features::closed_by_status`, the read `make task-add`'s refusal makes), has its tasks read no more: an id there that
    // the map moves nowhere is refused.
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_formed`
    fn state(&self, id: &str) -> Result<bool, &'static str> {
        const NOWHERE: &str = "is filed in no tasks.md or tasks-done.md";
        let Some((number, bare)) = id.split_once(' ') else {
            return if self.filed.contains(id) {
                Ok(self.open.contains(id))
            } else {
                Err(NOWHERE)
            };
        };
        let root = lookup::place_of(&self.dir).0;
        let found = lookup::feature(At::Tree(&root), number).map_err(|missed| match missed {
            Missed::Many(..) => "has a feature number that more than one directory carries",
            _ => NOWHERE,
        })?;
        let other = root.join(&found.path);
        if found.folder == Some(Folder::Closed)
            || l7r_records::features::closed_by_status(&other).unwrap_or(false)
        {
            return Err("is in a closed feature, moved by no line of specs/task-map.tsv");
        }
        let theirs = boxes(&other);
        if theirs.filed.contains(bare) {
            Ok(theirs.open.contains(bare))
        } else {
            Err(NOWHERE)
        }
    }
}

// The task ids `text` names, joined, where it names some and none is open in its feature's boxes; None where one is, or it names none
// (a filing checklist's last answer).
pub(in super::super) fn none_open(spec_dir: &Path, text: &str) -> Option<String> {
    let boxes = boxes(spec_dir);
    let ids: Vec<&str> = ID
        .find_iter(text)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .collect();
    let open = |id: &&str| boxes.state(&boxes.canon(id)) == Ok(true);
    (!ids.is_empty() && !ids.iter().any(open)).then(|| ids.join(", "))
}

// Each item of each found-and-left answer that is not `none`: (its start, its end, its text) in `section`. An answer's `- ` or `* ` items
// each, and its words before the first; an answer with no list, one item.
fn items(section: &str) -> Vec<(usize, usize, &str)> {
    let mut out = Vec::new();
    for c in ANSWER.captures_iter(section).map_while(Result::ok) {
        let Some(body) = c.get(1) else { continue };
        if NONE.is_match(body.as_str()).unwrap_or(false) {
            continue;
        }
        let mut cuts: Vec<usize> = BULLET
            .find_iter(body.as_str())
            .map_while(Result::ok)
            .map(|m| body.start() + m.start())
            .collect();
        cuts.insert(0, body.start());
        cuts.push(body.end());
        for pair in cuts.windows(2) {
            let text = &section[pair[0]..pair[1]];
            let lead = text.len() - text.trim_start().len();
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                let start = pair[0] + lead;
                out.push((start, start + trimmed.len(), trimmed));
            }
        }
    }
    out
}

// Whether an item says it is fixed in the task, or no defect.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_formed`
fn not_deferred(item: &str) -> bool {
    let hit = |p: &Regex| p.is_match(item).unwrap_or(false);
    hit(&FIXED) || hit(&NO_DEFECT)
}

// A deferral's ids: the ones it is filed as, and the ones it lands before.
fn ids(item: &str) -> (Vec<String>, Vec<String>) {
    let filed = FILED
        .captures_iter(item)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    let order = ORDER
        .captures_iter(item)
        .map_while(Result::ok)
        .flat_map(|c| {
            ID.find_iter(&c[1])
                .map_while(Result::ok)
                .map(|m| m.as_str().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    (filed, order)
}

// The deferrals of `section`: (span, text, filed ids, order ids).
type Deferral<'s> = ((usize, usize), &'s str, Vec<String>, Vec<String>);

fn deferrals<'s>(section: &'s str, boxes: &Boxes) -> Vec<Deferral<'s>> {
    let canon = |ids: Vec<String>| ids.iter().map(|id| boxes.canon(id)).collect::<Vec<_>>();
    items(section)
        .into_iter()
        .map(|(a, z, text)| {
            let (filed, order) = ids(text);
            ((a, z), text, canon(filed), canon(order))
        })
        // an item naming a task it is filed as or lands before defers, whatever else it says: a paragraph holding a deferral and a
        // note of no defect is judged as the deferral
        .filter(|(_, text, filed, order)| {
            !filed.is_empty() || !order.is_empty() || !not_deferred(text)
        })
        .collect()
}

// Every found-and-left item that defers without its reason, its task id or its order, whose order names its own id, or whose ids
// name no filed task: (its span, what it lacks and its words) - the timeless half, which `make plan-delta` runs too.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_formed`
pub(super) fn unformed(section: &str, boxes: &Boxes) -> Vec<((usize, usize), String)> {
    let mut out = Vec::new();
    for (span, text, filed, order) in deferrals(section, boxes) {
        let mut lacks: Vec<String> = Vec::new();
        if !REASON.is_match(text).unwrap_or(false) {
            lacks.push("no reason".to_owned());
        }
        if filed.is_empty() {
            lacks.push("no task id".to_owned());
        }
        if order.is_empty() {
            lacks.push("no order".to_owned());
        }
        let mut faults = vec![lacks.join(", ")];
        faults.retain(|f| !f.is_empty());
        if let Some(id) = order.iter().find(|o| filed.contains(o)) {
            faults.push(format!("orders nothing: it lands before its own id {id}"));
        }
        let mut seen = BTreeSet::new();
        for id in filed.iter().chain(&order) {
            if let Err(why) = boxes.state(id) {
                if seen.insert(id) {
                    faults.push(format!("{id} {why}"));
                }
            }
        }
        if !faults.is_empty() {
            out.push((span, format!("[{}] {}", faults.join("; "), shown(text))));
        }
    }
    out
}

// Every deferral whose task id or "lands before" id names a task filed but not OPEN - `make decide`'s half, judged once, at the
// decision, since a task open then may rightly close before the section is read again.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_open`
pub(super) fn closed(section: &str, boxes: &Boxes) -> Vec<((usize, usize), String)> {
    let mut out = Vec::new();
    for (span, text, filed, order) in deferrals(section, boxes) {
        let shut: BTreeSet<&String> = filed
            .iter()
            .chain(&order)
            .filter(|id| boxes.state(id) == Ok(false))
            .collect();
        if !shut.is_empty() {
            let named: Vec<String> = shut
                .into_iter()
                .map(|id| format!("{id} is not an open task"))
                .collect();
            out.push((span, format!("[{}] {}", named.join("; "), shown(text))));
        }
    }
    out
}

// Every found-and-left item and item 12 ("Before any fix") naming a class of defect with no `observed <date>, method: ...` line
// (or a `measured <date> (<method>)` label).
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.class_fix_shown`
pub(super) fn class_unlabeled(section: &str) -> Vec<((usize, usize), String)> {
    let mut units: Vec<(usize, usize, &str)> = items(section);
    units.extend(ITEM12.find_iter(section).map_while(Result::ok).map(|m| {
        (
            m.start(),
            m.start() + m.as_str().trim_end().len(),
            m.as_str().trim_end(),
        )
    }));
    units
        .into_iter()
        .filter(|(_, _, text)| {
            CLASS.is_match(text).unwrap_or(false)
                && !OBSERVED.is_match(text).unwrap_or(false)
                && !has_label(text)
        })
        .map(|(a, z, text)| ((a, z), shown(text)))
        .collect()
}

#[cfg(test)]
mod tests;
