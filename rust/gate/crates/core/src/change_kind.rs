// THE KIND OF CHANGE A TASK MAKES (477 T343; the GM 2026-12-10, `specs/477-lane-builder-followups/request.md`: "we should judge the
// ratio of tasks closed to tasks opened not as a single number only, though the overall number does matter, but by category"):
// `make task-add KIND=<kind>/<domain>` writes `[kind: <kind>/<domain>]` on the filed line, after its leading tags, and `make
// pre-review-figures` counts the follow-ups each landed change shook out under the kind of its own tasks, beside the overall figure.
//
// THE KINDS are few on purpose, each with the follow-ups a landed change of it is expected to shake out ([`KINDS`]): a change to a
// rule many parts rely on is expected to leave work behind, a local fix next to none. THE DOMAINS split the tooling (the lane,
// builders, guards, reviews) from the map engine (the settlements, buildings, research and their pages), whose rates are read apart.
//
// A FOLLOW-UP ROLLS UP TO ITS PARENT: a box a change's own diff adds (filed by its builder) and a tier-review finding on it carried as
// a task are counted under the kind of the change that shook them out, never their own; the follow-up's own tag counts its own
// follow-ups when it lands in turn. A CARRIED finding is filed tagged ([`carried`]), so it counts under its own kind once it lands.
//
// ONE READER (477 T344's run list reads it too): [`of`], a task line's tag, with the kinds, their follow limits (477 T348) and the
// tag's writing, lives in the shared crate ([`l7r_base::change_kind`]) so the pool's policy reads it - the shared crate cannot
// build on this one - and is re-exported here beside the readers of the tasks files ([`lines`], [`carried`]).

use std::collections::BTreeMap;
use std::path::Path;

pub use l7r_base::change_kind::{follow, of, parse, tagged, Kind, Tag, DOMAINS, FORM, KINDS, OPEN};
use l7r_records::features::tasks::id_key;

// Every column-0 task line of feature `feature`'s tasks files under `root` - `specs/<feature>-*/tasks.md`, its rolled-over `tasks/`
// parts, `tasks-done.md` and the archive's `tasks-done/` parts - by its id's key (`T07` read as `T7`), a task on two lines read by
// the one carrying a tag; read by `make pre-review-figures` and by [`carried`].
// PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
#[must_use]
pub fn lines(root: &Path, feature: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    // in either layout (498 T03)
    let dirs = crate::spec_dir::all(root)
        .into_iter()
        .filter(|p| crate::spec_dir::name(p).starts_with(&format!("{feature}-")));
    for d in dirs {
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
        // and its tasks that are files of their own (498 T07)
        let own = l7r_records::features::task_view::of_dir(&d);
        let own = [true, false].map(|open| l7r_records::features::task_view::lines(&own, open));
        let lists = files.iter().filter_map(|f| std::fs::read_to_string(f).ok());
        for text in lists.chain(own) {
            for line in text.lines() {
                let Some(rest) = line.strip_prefix("- [").and_then(|r| r.get(3..)) else {
                    continue;
                };
                if let Some(id) = rest.split(' ').next().filter(|w| w.starts_with('T')) {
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

// The tag a tier review's CARRIED finding is filed with (the lane's carry, `lane`'s `review/carry.rs`): a local fix - a finding on
// a landed change is mended where it stands - in the domain of the first task `title` names (`<feature> T<n>`) whose line under
// `root` carries a tag, else the tooling's (the lane's batches are the tooling's work in the main). Its plan review (477 T343) ruled
// a carried finding filed untagged out: once landed it would count as no kind.
#[must_use]
pub fn carried(root: &Path, title: &str) -> Tag {
    let words: Vec<&str> = title.split_whitespace().collect();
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
            named.then(|| {
                lines(root, feature)
                    .get(&id_key(id))
                    .and_then(|l| of(l)?.ok())
            })
        })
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
