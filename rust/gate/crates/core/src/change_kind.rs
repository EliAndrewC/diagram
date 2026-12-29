// THE KIND OF CHANGE A TASK MAKES. How many follow-ups a landed change leaves behind says little until it is read by the kind
// of change it was. So `make task-add KIND=<kind>/<domain>` writes `[kind: <kind>/<domain>]` on the filed line, after its
// leading tags, and `make pre-review-figures` counts the follow-ups of each landed change under the kind of its own tasks,
// beside the overall figure.
//
// THE KINDS are few on purpose, each with the follow-ups a landed change of it is expected to leave ([`KINDS`]): a change to a
// rule many parts rely on is expected to leave work behind, a local fix next to none. THE DOMAINS split the tooling (the lane,
// builders, guards, reviews) from the map engine (the settlements, buildings, research and their pages), whose rates are read
// apart.
//
// A FOLLOW-UP COUNTS UNDER ITS PARENT: a box a change's own diff adds (filed by its builder), and a tier review's finding on it
// that is carried as a task, are counted under the kind of the change that caused them, never their own. The follow-up's own
// tag counts its own follow-ups when it lands in turn, so a carried finding is filed tagged ([`carried`]).
//
// The tag's reading and writing, the kinds and their follow limits live in the shared crate ([`karo_os::change_kind`]), since
// the pool's policy reads them there and the shared crate cannot build on this one. They are re-exported here beside the
// readers of the tasks files ([`lines`], [`carried`]).

use std::collections::BTreeMap;
use std::path::Path;

pub use karo_os::change_kind::{follow, of, parse, tagged, Kind, Tag, DOMAINS, FORM, KINDS, OPEN};
use karo_records::features::tasks::id_key;

// Every task of feature `feature` under `root` as a line - each task's file, and the ones ticked while a task was a line, in its `tasks.md`,
// `tasks-done.md` and the archive's `tasks-done/` parts - by its id's key (`T07` read as `T7`), a task on two lines read by the one
// carrying a tag.
// PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
#[must_use]
pub fn lines(root: &Path, feature: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    // wherever the feature's directory stands
    for d in crate::spec_dir::matching(root, feature) {
        let mut files = vec![d.join("tasks-done.md")];
        files.extend(
            std::fs::read_dir(d.join("archive/tasks-done"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path()),
        );
        // and its tasks' own files
        let own = karo_records::features::task_view::of_dir(&d);
        let own = [true, false].map(|open| karo_records::features::task_view::lines(&own, open));
        let list = std::fs::read_to_string(d.join("tasks.md")).unwrap_or_default();
        let list = karo_records::features::tasks::listed_in(&list);
        let lists = files.iter().filter_map(|f| std::fs::read_to_string(f).ok());
        for text in std::iter::once(list).chain(lists).chain(own) {
            for line in text.lines() {
                let Some(rest) = line.strip_prefix("- [").and_then(|r| r.get(3..)) else {
                    continue;
                };
                if let Some(id) = rest.split(' ').next().filter(|w| w.starts_with(['T', 'S'])) {
                    // a task on two lines (an archive's parts overlapping) read by the one that carries a tag
                    let kept = out.entry(id_key(id)).or_insert_with(|| line.to_owned());
                    if of(kept).is_none() {
                        line.clone_into(kept);
                    }
                }
            }
        }
    }
    out
}

// The tag the line of `feature`'s task `id` carries under `root`.
fn tag_of(root: &Path, feature: &str, id: &str) -> Option<Tag> {
    lines(root, feature)
        .get(&id_key(id))
        .and_then(|l| of(l)?.ok())
}

// What a finding's text says of its domain where no task and no file settles it: `[domain: map]` or `[domain: tooling]`, the word its
// reviewer gives.
pub const DOMAIN_OPEN: &str = "[domain: ";

// What a reviewer is told of the domain of a finding, by which the task it may become is filed ([`carried`]).
pub const DOMAIN_ASKED: &str = "A finding whose text names no file, or files of the maps and of the tooling both, ends `[domain: map]` or `[domain: tooling]`, whichever its fix is work on.\n\n";

// Where the work of each domain stands, the project's own tools beside the tooling (`tools` of its names). A path in none of these says
// nothing of its domain.
const PLACES: [(&str, &[&str]); 2] = [
    (
        "map",
        &[
            "rust/phases/",
            "rust/building_maps/",
            "rust/parked/",
            "l7r/diagram/",
            "map-data/",
            "pool/",
            "research/",
        ],
    ),
    (
        "tooling",
        &[
            "rust/gate/",
            "rust/guard/",
            "rust/browser/",
            "rust/embed/",
            "scripts/",
            "docs/",
            "specs/",
            ".claude/",
            ".tooling/",
            ".settings/",
        ],
    ),
];

// The domain of the files `text` names in the tree at `root`, None where it names none of either's, or some of both.
fn of_files(root: &Path, text: &str) -> Option<&'static str> {
    let names = karo_project::Names::at(root);
    let tools = names.list("tools");
    let paths = || {
        text.split(|c: char| !(c.is_ascii_alphanumeric() || "/._-".contains(c)))
            .map(|w| w.trim_start_matches("./"))
    };
    let mut named = PLACES.iter().filter(|(domain, places)| {
        let own: &[&str] = if *domain == "tooling" { &tools } else { &[] };
        paths().any(|w| places.iter().chain(own).any(|p| w.starts_with(p)))
    });
    match (named.next(), named.next()) {
        (Some((domain, _)), None) => Some(domain),
        _ => None,
    }
}

// The domain `text` gives in the reviewer's word for it ([`DOMAIN_OPEN`]).
fn of_word(text: &str) -> Option<&'static str> {
    let (word, _) = text.split_once(DOMAIN_OPEN)?.1.split_once(']')?;
    let word = word.trim();
    let mut own = DOMAINS.iter().map(|(d, _)| *d);
    own.find(|d| d.eq_ignore_ascii_case(word))
}

// The domain of the first task `title` names (`<feature> T<n>`, then `S<n>`) whose line under `root` carries a tag.
fn of_tasks(root: &Path, title: &str) -> Option<&'static str> {
    let words: Vec<&str> = title.split_whitespace().collect();
    let alone = words.iter().filter_map(|w| {
        let id = w.trim_matches(['(', ';', ',', ')', ':', '.']);
        karo_text::py_text::is_standalone(id)
            .then(|| tag_of(root, karo_text::names::STANDALONE, id))
    });
    words
        .windows(2)
        .filter_map(|w| {
            let feature = w[0].trim_start_matches('(');
            let id = w[1].trim_end_matches([';', ',', ')', ':', '.']);
            let named = feature.len() == 3
                && feature.chars().all(|c| c.is_ascii_digit())
                && id
                    .strip_prefix('T')
                    .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            named.then(|| tag_of(root, feature, id))
        })
        .chain(alone)
        .flatten()
        .next()
        .map(|t| t.domain)
}

// The tag a tier review's carried finding is filed with (`rust/gate/crates/lane_dispatch/src/review/carry.rs`): a local fix - a
// finding on a landed change is mended where it stands - in the domain of the first task `title` names, or of `parents`, the tasks of the
// change it is on; else of the files it names; else the word its reviewer gave. None where none of these says it: neither domain is a
// default, since each has a checklist of its own. Filed untagged, it would count as no kind once it landed.
// PROCESS: TASK_APPROACH_ANSWERED.finding_takes_domain
#[must_use]
pub fn carried(root: &Path, title: &str, parents: &[String]) -> Option<Tag> {
    let domain = std::iter::once(title)
        .chain(parents.iter().map(String::as_str))
        .find_map(|named| of_tasks(root, named))
        .or_else(|| of_files(root, title))
        .or_else(|| of_word(title))?;
    Some(Tag {
        kind: &KINDS[2],
        domain,
    })
}

#[cfg(test)]
mod tests;
