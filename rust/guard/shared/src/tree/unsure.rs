// PROCESS: WHO_MAY_WRITE_WHERE.git_writes_placed
//
// Where the shell MAY stand instead of where the walk puts it (477 T232): a `cd` that fails leaves the shell where it stood and
// skips the rest of its and-or list, but the next list (after `;`, a lone `&` or a line's end) runs. WHY: on 2026-12-08 at
// 20:58:52Z 477 T226's builder ran `cd <scratch>/477-t226-exp && ... git init r && cd r` with no such directory, and its next lines'
// `git add -A; git commit` ran in its reset shell, the session's clone, committing there: the walk had read every line in `r`.
// A failure path ends at an `exit` or `return` after `||` (`cd X || exit 1`, `mkdir -p X && cd X || exit 1`); one through a
// `{ ...; exit 1; }` group is still read as going on (its separators are the group's own), the rare over-reading.
// GUARD_EDIT_OK: feature 477 T232 - a builder's git write after a cd that may fail is judged where the shell stood before it

use super::split::Sep;
use super::Target;

// The walk's doubt about where the shell stands.
#[derive(Debug, Clone, Default)]
pub(super) struct Unsure {
    // where the shell may stand had a `cd` of an earlier list failed
    others: Vec<Option<String>>,
    // where it stays if a `cd` of the list now running fails
    failed: Vec<Option<String>>,
    // whether the segment now runs after a `||`: on the failure path
    after_or: bool,
}

impl Unsure {
    // The places other than `eff` a segment may now run in, each once.
    pub(super) fn places(&self, eff: Option<&str>) -> Vec<String> {
        let on_failure = self.failed.iter().filter(|_| self.after_or);
        let mut out: Vec<String> = Vec::new();
        for p in self.others.iter().chain(on_failure).flatten() {
            if Some(p.as_str()) != eff && !out.contains(p) {
                out.push(p.clone());
            }
        }
        out
    }

    // A `cd` (or `pushd`, `popd`) from `before`: had it failed, the shell stays there, or wherever else it may stand.
    pub(super) fn cd(&mut self, before: Option<String>) {
        self.failed.push(before);
        self.failed.append(&mut self.others);
    }

    // A segment whose first word is `head`: an `exit` or `return` on the failure path ends it.
    pub(super) fn ran(&mut self, head: Option<&str>) {
        if self.after_or && matches!(head, Some("exit" | "return")) {
            self.failed.clear();
        }
    }

    // A separator: the list ends at `;` or a line's end, and a `cd` of it that may have failed leaves its place standing.
    pub(super) fn sep(&mut self, sep: Sep) {
        self.after_or = sep == Sep::Or;
        if sep == Sep::List {
            self.others.append(&mut self.failed);
        }
    }
}

// Marks the last `own` of `targets` - a segment's writes as `writes_in` found them - with where each lands had the shell stood
// in each of `places` (`at` the same writes found from a place), where that differs.
pub(super) fn mark(
    targets: &mut [Target],
    own: usize,
    places: &[String],
    at: impl Fn(&str) -> Vec<Option<String>>,
) {
    let first = targets.len().saturating_sub(own);
    for place in places {
        for (t, path) in targets[first..].iter_mut().zip(at(place)) {
            if let Some(path) = path.filter(|p| t.path.as_ref() != Some(p)) {
                if !t.elsewhere.contains(&path) {
                    t.elsewhere.push(path);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::walk;

    // Each write's path and where else it lands, as the walk reads `cmd` standing in `/s`.
    fn lands(cmd: &str) -> Vec<(String, Vec<String>)> {
        walk(cmd, Some("/s"), "", "/h")
            .targets
            .into_iter()
            .map(|t| (t.path.unwrap_or_default(), t.elsewhere))
            .collect()
    }

    fn at(path: &str, elsewhere: &[&str]) -> (String, Vec<String>) {
        let others = elsewhere.iter().map(|p| (*p).to_owned()).collect();
        (path.to_owned(), others)
    }

    // States `WHO_MAY_WRITE_WHERE.git_writes_placed`.
    #[test]
    fn a_line_after_a_cd_that_may_fail_lands_where_the_shell_stood_too() {
        // 477 T226's builder's shape: the next line runs in /s had the cd failed; the same list's write does not
        assert_eq!(
            lands("cd /a && touch f\ntouch g"),
            [at("/a/f", &[]), at("/a/g", &["/s/g"])]
        );
        // two cds: either may fail; a write after `||` runs where the failed cd left the shell
        let two = lands("cd /a && cd /b; touch g");
        assert_eq!(two, [at("/b/g", &["/s/g", "/a/g"])]);
        assert_eq!(
            lands("cd /a || touch e; touch g"),
            [at("/a/e", &["/s/e"]), at("/a/g", &["/s/g"])]
        );
        // a later cd that may fail keeps the doubt, each place once
        assert_eq!(lands("cd /a; cd /a; touch g"), [at("/a/g", &["/s/g"])]);
    }

    // States `WHO_MAY_WRITE_WHERE.git_writes_placed`.
    #[test]
    fn an_exit_on_the_failure_path_or_a_subshell_s_end_settles_the_place() {
        assert_eq!(lands("cd /a || exit 1\ntouch g"), [at("/a/g", &[])]);
        assert_eq!(
            lands("mkdir -p /a && cd /a || return\ntouch g")[1],
            at("/a/g", &[])
        );
        assert_eq!(
            lands("(cd /a; touch f)\ntouch g"),
            [at("/a/f", &["/s/f"]), at("/s/g", &[])]
        );
        // an `exit` that is no failure path's settles nothing
        assert_eq!(lands("cd /a && exit 1; touch g"), [at("/a/g", &["/s/g"])]);
    }
}
