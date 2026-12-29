// PROCESS: WHO_MAY_WRITE_WHERE.git_writes_placed
//
// Where the shell may stand instead of where the walk puts it: a `cd` that fails leaves the shell where it stood and skips the rest of
// its and-or list, but the next list (after `;`, a lone `&` or a line's end) runs. Without this, `cd <a missing directory> && ...`
// followed by a line `git add -A; git commit` commits in the tree the shell stood in, while the walk reads that line in the missing
// directory.
//
// The places are kept apart by how the last command ended: a command after `&&` runs where the one before it leaves the shell on
// success, one after `||` where it leaves it on failure, and one after a list's end in either place. A failure path ends at an `exit`
// or `return` (`cd X || exit 1`, `mkdir -p X && cd X || exit 1`), one inside a `{ ...; exit 1; }` group too, whose separators are the
// group's own, unless a branch or a loop in the group may skip it.
//
// A `cd` to a directory that stands cannot fail, so it leaves no doubt (S2621): it is asked of the disk, where the shell stands in one known
// place and no command before the `cd` could have taken the directory away (`KEEPS`).
//
// Two shapes are given a doubt they do not have: an `if`, loop or `case` after `cd X &&`, whose own separators are read as the list's,
// and `if ! cd X; then exit 1; fi`, whose exit is not read as a failure path's.

use std::path::Path;

use super::split::{Piece, Sep};
use super::written::unredirected;
use super::Target;

// The commands, and the words of a loop or a branch, that take no directory away: after any other, a directory that stands now may be
// gone when the `cd` runs. A `find` is one of them where it runs and deletes nothing (`keeps`).
const KEEPS: [&str; 26] = [
    "cd", "pushd", "popd", "mkdir", "export", "echo", "ls", "cat", "printf", "grep", "wc", "head",
    "tail", "sort", "uniq", "cut", "tr", "date", "test", "[", "true", "for", "done", "fi", "exit",
    "return",
];

// Whether the command of words `toks` takes no directory away; a group's own redirect (`(...) > f`) is a segment of no command.
fn keeps(toks: &[&str]) -> bool {
    let words = unredirected(toks.iter().copied());
    let mut words = words.iter().skip_while(|t| t.contains('='));
    words.next().is_none_or(|t| {
        let acts = ["-delete", "-exec", "-ok"];
        KEEPS.contains(t) || (*t == "find" && !words.any(|w| acts.iter().any(|a| w.starts_with(a))))
    })
}

// Where the shell may stand once a command ended: in success, and in failure.
#[derive(Debug, Clone, Default)]
struct Ends {
    ok: Vec<String>,
    failed: Vec<String>,
}

// A brace group still open: the doubt outside it, the separator it stands after, and whether a branch or a loop opened in it.
#[derive(Debug, Clone)]
struct Open {
    ends: Ends,
    sep: Sep,
    branches: bool,
}

// What a command does to where the shell stands.
enum Step<'a> {
    // a `cd`, `pushd` or `popd` to a place, None where the walk cannot tell it
    Moves(Option<&'a str>),
    // a `cd` that cannot fail
    Stands(Option<&'a str>),
    Leaves,
    Other,
}

// The walk's doubt about where the shell stands.
#[derive(Debug, Clone)]
pub(super) struct Unsure {
    // before the command now running, and the separator it stands after
    ends: Ends,
    sep: Sep,
    // once the command now running ends, taken up at its separator: a pipe's later commands run where its first did
    next: Option<Ends>,
    groups: Vec<Open>,
    // whether a command so far may have taken a directory away
    taken: bool,
    // where the last `cd` left from, `cd -`'s place, where it ran in one known place alone
    back: Option<String>,
}

// `places` with each of `more` it lacks.
fn with(mut places: Vec<String>, more: &[String]) -> Vec<String> {
    for p in more {
        if !places.contains(p) {
            places.push(p.clone());
        }
    }
    places
}

impl Unsure {
    // The shell standing in one of `places`, no command run yet.
    fn standing(places: Vec<String>) -> Self {
        let ends = Ends {
            ok: places,
            failed: Vec::new(),
        };
        Self {
            ends,
            sep: Sep::List,
            next: None,
            groups: Vec::new(),
            taken: false,
            back: None,
        }
    }

    pub(super) fn at(start: Option<&str>) -> Self {
        Self::standing(start.map(str::to_owned).into_iter().collect())
    }

    // Every place the command now running may run in.
    fn here(&self) -> Vec<String> {
        match self.sep {
            Sep::And => self.ends.ok.clone(),
            Sep::Or => self.ends.failed.clone(),
            Sep::List => with(self.ends.failed.clone(), &self.ends.ok),
        }
    }

    // The places other than `eff` the command now running may run in, each once.
    pub(super) fn places(&self, eff: Option<&str>) -> Vec<String> {
        let mut here = self.here();
        here.retain(|p| Some(p.as_str()) != eff);
        here
    }

    // A subshell opens: the doubt inside it from here on, the doubt outside given back for its end.
    pub(super) fn enter(&mut self) -> Self {
        let inside = Self {
            taken: self.taken,
            back: self.back.clone(),
            ..Self::standing(self.here())
        };
        std::mem::replace(self, inside)
    }

    // The subshell ended: the doubt `outside` it again, a directory taken away in it gone out there too.
    pub(super) fn leave(&mut self, outside: Self) {
        let taken = self.taken;
        *self = outside;
        self.taken |= taken;
    }

    // The separator the command now running stands after.
    pub(super) fn sep_before(&self) -> Sep {
        self.sep
    }

    // Where a `cd -` run now goes, the shell standing in `eff`: None where a `cd` before it may have failed.
    pub(super) fn back(&self, eff: Option<&str>) -> Option<String> {
        self.back.clone().filter(|_| self.places(eff).is_empty())
    }

    // The command of words `toks` is about to run, the shell standing in `eff`: a `cd` makes that the place a `cd -` goes back to, and a
    // `pushd` or `popd`, which may move the shell nowhere, leaves it unknown.
    pub(super) fn leaving(&mut self, toks: &[&str], eff: Option<&str>) {
        match toks.first() {
            Some(&"cd") => {
                let sure = self.places(eff).is_empty();
                self.back = eff.filter(|_| sure).map(str::to_owned);
            }
            Some(&("pushd" | "popd")) => self.back = None,
            _ => {}
        }
    }

    // The command now running ended, or was skipped by the `&&` or `||` it stands after.
    fn ended(&mut self, with_ends: &Ends) {
        let skipped = match self.sep {
            Sep::And => (&[][..], &self.ends.failed[..]),
            Sep::Or => (&self.ends.ok[..], &[][..]),
            Sep::List => (&[][..], &[][..]),
        };
        self.next = Some(Ends {
            ok: with(skipped.0.to_vec(), &with_ends.ok),
            failed: with(skipped.1.to_vec(), &with_ends.failed),
        });
    }

    fn step(&mut self, step: &Step) {
        let here = self.here();
        let ends = match step {
            Step::Moves(to) => Ends {
                ok: to.map(str::to_owned).into_iter().collect(),
                failed: here,
            },
            Step::Stands(to) => Ends {
                ok: to.map(str::to_owned).into_iter().collect(),
                failed: Vec::new(),
            },
            Step::Leaves => Ends::default(),
            Step::Other => Ends {
                ok: here.clone(),
                failed: here,
            },
        };
        self.ended(&ends);
    }

    // Whether the `cd` of words `toks` to `eff` cannot fail: `eff` stands, whatever place the shell is in, and nothing before took it away.
    fn sure(&self, toks: &[&str], eff: Option<&str>) -> bool {
        !self.taken
            && toks.len() == 2
            && self.here().len() <= 1
            && eff.is_some_and(|p| Path::new(p).is_dir())
    }

    // A subshell ended: it moved the shell nowhere, and an `exit` in it left the subshell alone.
    pub(super) fn subshell(&mut self) {
        self.step(&Step::Other);
    }

    // The segment `seg` of words `toks` ran, the shell standing in `eff` after it, `piped` whether a pipe feeds it.
    pub(super) fn ran(&mut self, (seg, toks): (&str, &[&str]), eff: Option<&str>, piped: bool) {
        // `if x`, `then exit 1`, `for f in a`: what follows in the group may not run
        let opens = seg.split_whitespace().next().unwrap_or_default();
        let branch = (super::bind::KEYWORDS.contains(&opens) && opens != "!")
            || matches!(opens, "for" | "case" | "select");
        if let Some(g) = self.groups.last_mut() {
            g.branches |= branch;
        }
        let on_path = self.sep != Sep::List
            || self
                .groups
                .last()
                .is_some_and(|g| g.sep != Sep::List && !g.branches);
        let sure = self.sure(toks, eff);
        self.taken |= !keeps(toks);
        let step = match toks.first() {
            // a pipe runs each of its commands in a subshell
            _ if piped => Step::Other,
            // a group's own redirects, after its close
            _ if self.next.is_some() => return,
            Some(&"cd") if sure => Step::Stands(eff),
            Some(&("cd" | "pushd" | "popd")) => Step::Moves(eff),
            Some(&("exit" | "return")) if on_path => Step::Leaves,
            _ => Step::Other,
        };
        self.step(&step);
    }

    // A separator, or a brace group's opening or close.
    pub(super) fn parted(&mut self, piece: &Piece) {
        if let Piece::Sep(sep) = piece {
            self.sep(*sep);
        } else {
            self.group(matches!(piece, Piece::Group(true)));
        }
    }

    // A separator: the command before it has ended.
    fn sep(&mut self, sep: Sep) {
        if let Some(ends) = self.next.take() {
            self.ends = ends;
        }
        self.sep = sep;
    }

    // A brace group's `{` (`opens`) or `}`: it runs in the shell itself, its separators its own.
    fn group(&mut self, opens: bool) {
        if opens {
            let inner = Self::standing(self.here());
            self.groups.push(Open {
                ends: std::mem::replace(&mut self.ends, inner.ends),
                sep: std::mem::replace(&mut self.sep, inner.sep),
                branches: false,
            });
            self.next = None;
        } else if let Some(open) = self.groups.pop() {
            let last = self.next.take();
            let inner = std::mem::replace(&mut self.ends, open.ends);
            self.sep = open.sep;
            self.ended(&last.unwrap_or(inner));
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
            if let Some(path) = path.filter(|p| t.path.as_ref().or(t.begun.as_ref()) != Some(p)) {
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

    // Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
    #[test]
    fn a_line_after_a_cd_that_may_fail_lands_where_the_shell_stood_too() {
        // the line after the list runs in /s had the cd failed; the same list's write does not
        assert_eq!(
            lands("cd /a && touch f\ntouch g"),
            [at("/a/f", &[]), at("/a/g", &["/s/g"])]
        );
        // a word read only in part, by its start in each place; an absolute one has the one place
        assert_eq!(
            lands("cd /a\ntouch g-$1 /b/h-$1"),
            [at("", &["/s/g-..."]), at("", &[])]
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

    // Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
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

    // Catches a builder's `cd <its tree>/src; sed -i .. ../plan.rs` refused as a write beside its tree, and a doubt dropped where the
    // directory may be gone or missing when the `cd` runs.
    // Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
    #[test]
    fn a_cd_to_a_directory_that_stands_is_sure_until_a_command_may_have_taken_it() {
        let dir = karo_os::tempdir::TempDir::new("guard-cd-stands");
        let d = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(d.join("a/b")).unwrap();
        let d = d.display();
        let last = |cmd: &str| lands(cmd).pop().unwrap();
        for sure in [
            format!("cd {d}/a; touch g"),
            format!("cd {d}; cd a; touch g"),
            format!("X=1; mkdir -p {d}/a/c; cd {d}/a\ntouch g"),
            format!("(cd {d}/a; touch g)"),
            format!("(cat {d}/x) > /l/log; F=$(find {d} -name x | wc -l); for i in a; do echo $i; done; cd {d}/a; touch g"),
        ] {
            assert_eq!(last(&sure), at(&format!("{d}/a/g"), &[]), "{sure}");
        }
        for unsure in [
            format!("rm -r {d}/a; cd {d}/a; touch g"),
            format!("X=$(rm -r {d}/a); cd {d}/a; touch g"),
            format!("(rm -r {d}/a); cd {d}/a; touch g"),
            format!("X=1 mv {d}/a {d}/z; cd {d}/a; touch g"),
            format!("cd {d}/a x; touch g"),
            format!("find {d}/a -delete; cd {d}/a; touch g"),
            format!("find {d} -name a -exec rm -r {{}} +; cd {d}/a; touch g"),
        ] {
            assert!(last(&unsure).1.contains(&"/s/g".to_owned()), "{unsure}");
        }
        // from one of two places, a relative `cd` may find no directory
        assert!(!last(&format!("cd /none; cd {d}/a/b; cd ..; touch g"))
            .1
            .is_empty());
    }

    // Catches a `cd -` whose next write was placed where the shell had just left, and one followed to a place a failed `cd` makes wrong.
    // Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
    #[test]
    fn a_cd_back_goes_where_the_last_cd_left_from() {
        let dir = karo_os::tempdir::TempDir::new("guard-cd-back");
        let d = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(d.join("a")).unwrap();
        std::fs::create_dir_all(d.join("b")).unwrap();
        let d = d.display();
        let last = |cmd: &str| lands(cmd).pop().unwrap();
        let back = at(&format!("{d}/a/g"), &[]);
        for cmd in [
            format!("cd {d}/a; cd {d}/b; x=$(grep -l y z | wc -l); cd - >/dev/null; touch g"),
            format!("cd {d}/a; cd {d}/b; cd -; cd -; cd -; touch g"),
            format!("cd {d}/a; cd {d}/b; (cd -; touch g)"),
            format!("cd {d}/a && (cd {d}/b); cd {d}/b || exit 1; cd -; touch g"),
        ] {
            assert_eq!(last(&cmd), back, "{cmd}");
        }
        // the place it goes back to may be gone
        let gone = last(&format!("cd {d}/a; cd {d}/b; rm -r {d}/a; cd -; touch g"));
        assert_eq!(gone, at(&back.0, &[&format!("{d}/b/g")]));
        for cmd in [
            "cd -; touch g".to_owned(),
            // the `cd` before it may have failed, now or before a sure one
            format!("cd {d}/none; cd -; touch g"),
            format!("cd {d}/none; cd {d}/b || exit 1; cd -; touch g"),
            format!("cd {d}/a; pushd -n {d}/b; cd -; touch g"),
        ] {
            assert_eq!(last(&cmd).0, "", "{cmd}");
        }
    }

    // Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
    #[test]
    fn a_group_s_separators_are_its_own_and_its_exit_ends_the_failure_path() {
        for after in ["; touch g", "\ntouch g", " > /l/log\ntouch g"] {
            let cmd = format!("cd /a || {{ echo m; exit 1; }}{after}");
            assert_eq!(lands(&cmd).pop(), Some(at("/a/g", &[])), "{cmd}");
        }
        // inside a group after `&&` the shell is where the `cd` went, inside one after `||` where it stood
        assert_eq!(lands("cd /a && { echo m; touch f; }"), [at("/a/f", &[])]);
        assert_eq!(
            lands("cd /a || { echo m; touch e; exit 1; }"),
            [at("/a/e", &["/s/e"])]
        );
        // a pipe's later commands run where its first does
        assert_eq!(
            lands("cd /a && make x | tee log").pop(),
            Some(at("/a/log", &[]))
        );
    }

    // Asserts WHO_MAY_WRITE_WHERE.git_writes_placed.
    #[test]
    fn a_failure_path_that_goes_on_or_may_not_exit_keeps_the_doubt() {
        for cmd in [
            // a group with no exit, one whose exit a branch holds, one whose exit an `&&` may skip, a subshell's own exit
            "cd /a || { echo m; }; touch g",
            "cd /a || {\nif x; then\nexit 1\nfi\n}\ntouch g",
            "cd /a || { echo m && exit 1; }; touch g",
            "cd /a || (echo m; exit 1)\ntouch g",
            // an exit on no failure path: in a branch, in a function's body
            "cd /a; if x; then\nexit 1\nfi\ntouch g",
            "f() { exit 1; }; cd /a; touch g",
            // a command after the failure path's own success, a `cd` inside a group
            "cd /a || echo m && touch g",
            "{ cd /a; }; touch g",
            // a `}` that closes nothing
            "cd /a; }; touch g",
        ] {
            assert_eq!(lands(cmd).pop(), Some(at("/a/g", &["/s/g"])), "{cmd}");
        }
    }
}
