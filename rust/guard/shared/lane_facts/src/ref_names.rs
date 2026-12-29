// The names a hand-in ref stands for: a done ref's one, a task branch's each ([`names`]). The refs themselves are read by
// `karo_lane::task_refs`, whose header states the branch's form.

use karo_text::names::DONE_REFS;

// Where a handout's task branch is kept: `refs/heads/task/<feature>-<T1>[+<T2>...]`.
pub const TASK_BRANCHES: &str = "refs/heads/task/";

// The done-ref names `<feature>-<task>` the ref `refname` (its full name) stands for: a done ref's one, a task branch's each, in
// its order; a ref under neither prefix, or a branch whose first segment names no feature and task, none. An empty segment is
// skipped.
#[must_use]
pub fn names(refname: &str) -> Vec<String> {
    if let Some(name) = refname.strip_prefix(DONE_REFS) {
        return vec![name.to_owned()];
    }
    let Some(branch) = refname.strip_prefix(TASK_BRANCHES) else {
        return Vec::new();
    };
    let mut segments = branch.split('+').filter(|s| !s.is_empty());
    let Some((lead, first)) = segments
        .next()
        .and_then(|s| s.rsplit_once('-'))
        .filter(|(f, t)| !f.is_empty() && !t.is_empty())
    else {
        return Vec::new();
    };
    std::iter::once(format!("{lead}-{first}"))
        .chain(segments.map(|s| {
            if s.contains('-') {
                s.to_owned()
            } else {
                format!("{lead}-{s}")
            }
        }))
        .collect()
}

#[cfg(test)]
mod tests;
