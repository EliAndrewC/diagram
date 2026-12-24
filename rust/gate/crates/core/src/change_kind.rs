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
// The tag's reading and writing, the kinds and their follow limits live in the shared crate ([`l7r_base::change_kind`]), since
// the pool's policy reads them there and the shared crate cannot build on this one. They are re-exported here beside the
// readers of the tasks files ([`lines`], [`carried`]).

use std::collections::BTreeMap;
use std::path::Path;

pub use l7r_base::change_kind::{follow, of, parse, tagged, Kind, Tag, DOMAINS, FORM, KINDS, OPEN};
use l7r_records::features::tasks::id_key;

// Every column-0 task line of feature `feature`'s tasks files under `root` - its `tasks.md`, the rolled-over `tasks/` parts,
// `tasks-done.md`, the archive's `tasks-done/` parts and its tasks that are files of their own - by its id's key (`T07` read as
// `T7`), a task on two lines read by the one carrying a tag.
// PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
#[must_use]
pub fn lines(root: &Path, feature: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    // wherever the feature's directory stands
    for d in crate::spec_dir::matching(root, feature) {
        let mut files = vec![d.join("tasks.md"), d.join("tasks-done.md")];
        for sub in ["tasks", "archive/tasks-done"] {
            files.extend(
                std::fs::read_dir(d.join(sub))
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path()),
            );
        }
        // and its tasks that are files of their own
        let own = l7r_records::features::task_view::of_dir(&d);
        let own = [true, false].map(|open| l7r_records::features::task_view::lines(&own, open));
        let lists = files.iter().filter_map(|f| std::fs::read_to_string(f).ok());
        for text in lists.chain(own) {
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

// The tag a tier review's carried finding is filed with (`rust/gate/crates/lane_dispatch/src/review/carry.rs`): a local fix - a
// finding on a landed change is mended where it stands - in the domain of the first task `title` names (`<feature> T<n>`, then `S<n>`) whose
// line under `root` carries a tag, else the tooling's (the lane's batches are mostly tooling work). Filed untagged, it would
// count as no kind once it landed.
#[must_use]
pub fn carried(root: &Path, title: &str) -> Tag {
    let words: Vec<&str> = title.split_whitespace().collect();
    let alone = words.iter().filter_map(|w| {
        let id = w.trim_matches(['(', ';', ',', ')', ':', '.']);
        l7r_base::py_text::is_standalone(id).then(|| tag_of(root, l7r_base::names::STANDALONE, id))
    });
    let domain = words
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
        .map_or("tooling", |t| t.domain);
    Tag {
        kind: &KINDS[2],
        domain,
    }
}

#[cfg(test)]
mod tests;
