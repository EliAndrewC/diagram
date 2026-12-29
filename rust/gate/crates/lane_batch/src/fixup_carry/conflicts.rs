// A carry's conflicts resolved. The decisions stand apart from git, so that they can be tested on outcomes given as values:
// [`resolve`] runs the decider [`next`], which says what to do with each conflicted path on the outcomes so far, and the actor
// [`act`], which makes one edit of a scratch index or calls another module's tasks.md union or hunk take, until an [`Step::End`].
//
// What is resolved is merge-tree's `tree`, its conflicted paths written with markers, path by path from its stops (mode, blob,
// stage, path):
//
// - A feature's tasks.md is taken as the union of its sides by the carry's own rules (`karo_gate_land_carry::tasks_union`), whatever
//   `hunks` says.
// - With `hunks`, any other path, and a tasks.md that the union cannot settle or that lacks a side, is taken hunk by hunk:
//   `staging`'s side where the two conflict, the fix-up's where only it changed, and a path that `staging` lacks left absent.
// - Without `hunks`, each of those paths is left to a hand, a tasks.md with the union's why.
//
// The end is the tree and whether a path was taken hunk by hunk, which owes the compile check [`super::scratch::builds`], or else
// the paths left to a hand. Where one cannot be taken hunk by hunk, or git fails, every conflicted path is left.

use std::path::Path;
use std::slice::Iter;

use crate::run::snapshot_base::hunks::{self, Taken};

use super::git;
use super::onto::Stop;
use super::scratch::indexed;

// One edit the actor makes.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Edit {
    // the merge's tree read into the scratch index
    ReadTree,
    // a tasks.md's three sides' union (base, `staging`'s, the fix-up's blobs)
    Union {
        blobs: [String; 3],
    },
    // a path's three sides taken hunk by hunk (any side absent)
    Take {
        blobs: [Option<String>; 3],
    },
    // a path's text written in the index with `mode`
    Stage {
        path: String,
        mode: String,
        text: Vec<u8>,
    },
    // a path taken out of the index
    Remove {
        path: String,
    },
    // the index written as a tree
    Write,
}

// What the decider asks next: an edit, or the end - the tree and whether a path was taken hunk by hunk, or the paths left.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    Do(Edit),
    End(Result<(String, bool), String>),
}

// What an edit came to.
pub(super) enum Outcome {
    // a read, stage or removal: whether git did it
    Done(bool),
    Union(Result<String, String>),
    Taken(Option<Taken>),
    // write-tree's exit code and stdout
    Written(Option<i32>, String),
}

// The conflicts known before the first edit: merge-tree's `stops`, their paths in its order, and whether `hunks` are taken.
pub(super) struct Conflicts<'a> {
    pub stops: &'a [Stop],
    pub paths: Vec<&'a str>,
    pub hunks: bool,
}

impl<'a> Conflicts<'a> {
    pub(super) fn new(stops: &'a [Stop], hunks: bool) -> Self {
        let mut paths: Vec<&str> = stops.iter().map(|s| s.3.as_str()).collect();
        paths.dedup();
        Self {
            stops,
            paths,
            hunks,
        }
    }

    // Every path left to a hand: git failed.
    fn all(&self) -> Step {
        Step::End(Err(self.paths.join(", ")))
    }

    // Path `p`'s stop at stage `n`.
    fn side(&self, p: &str, n: &str) -> Option<&'a Stop> {
        self.stops.iter().find(|s| s.3 == p && s.2 == n)
    }

    // Path `p`'s blob at stage `n`.
    fn blob(&self, p: &str, n: &str) -> Option<String> {
        self.side(p, n).map(|s| s.1.clone())
    }

    // Path `p`'s next step where its outcomes `o` end before it is settled, else None. Where a hand is owed its why is pushed on
    // `left`, and `took` is set where it is taken hunk by hunk.
    fn path(
        &self,
        p: &str,
        o: &mut Iter<Outcome>,
        left: &mut Vec<String>,
        took: &mut bool,
    ) -> Option<Step> {
        if karo_gate_land_carry::tasks_md(p) {
            let sides = (
                self.blob(p, "1"),
                self.blob(p, "2"),
                self.blob(p, "3"),
                self.side(p, "2"),
            );
            let union = match sides {
                (Some(base), Some(ours), Some(theirs), Some(mine)) => match o.next() {
                    None => {
                        return Some(Step::Do(Edit::Union {
                            blobs: [base, ours, theirs],
                        }))
                    }
                    Some(Outcome::Union(u)) => u
                        .clone()
                        .map(|text| (text, mine))
                        .map_err(|why| format!("{p} ({why})")),
                    Some(_) => return Some(self.all()),
                },
                _ => Err(p.to_owned()),
            };
            match union {
                Ok((text, mine)) => {
                    let (path, mode, text) = (p.to_owned(), mine.0.clone(), text.into_bytes());
                    return self.staged(o, Edit::Stage { path, mode, text });
                }
                // with `hunks`, a tasks.md that the union cannot settle, or that lacks a side, does not stop the carry: it is taken
                // hunk by hunk below, as any other path is
                Err(why) if !self.hunks => {
                    left.push(why);
                    return None;
                }
                Err(_) => {}
            }
        }
        if !self.hunks {
            left.push(p.to_owned());
            return None;
        }
        *took = true;
        let edit = match (o.next(), self.side(p, "2")) {
            (None, _) => {
                let blobs = [self.blob(p, "1"), self.blob(p, "2"), self.blob(p, "3")];
                return Some(Step::Do(Edit::Take { blobs }));
            }
            (Some(Outcome::Taken(Some(Taken::Text(text)))), Some(mine)) => {
                let (path, mode, text) = (p.to_owned(), mine.0.clone(), text.clone());
                Edit::Stage { path, mode, text }
            }
            (Some(Outcome::Taken(Some(_))), _) => Edit::Remove { path: p.to_owned() },
            _ => return Some(self.all()),
        };
        self.staged(o, edit)
    }

    // `edit` asked where `o` holds no outcome for it; settled where git did it; every path left where it did not.
    fn staged(&self, o: &mut Iter<Outcome>, edit: Edit) -> Option<Step> {
        match o.next() {
            None => Some(Step::Do(edit)),
            Some(Outcome::Done(true)) => None,
            Some(_) => Some(self.all()),
        }
    }
}

// The decider: the step after the outcomes `done`, one for each edit asked, in order.
pub(super) fn next(c: &Conflicts, done: &[Outcome]) -> Step {
    let mut o = done.iter();
    match o.next() {
        None => return Step::Do(Edit::ReadTree),
        Some(Outcome::Done(true)) => {}
        Some(_) => return c.all(),
    }
    let mut left: Vec<String> = Vec::new();
    let mut took = false;
    for &p in &c.paths {
        if let Some(step) = c.path(p, &mut o, &mut left, &mut took) {
            return step;
        }
    }
    if !left.is_empty() {
        return Step::End(Err(left.join(", ")));
    }
    match o.next() {
        None => Step::Do(Edit::Write),
        Some(Outcome::Written(Some(0), out)) => Step::End(Ok((out.trim().to_owned(), took))),
        Some(_) => c.all(),
    }
}

// Merge-tree's `tree` with its `stops` resolved, `hunks` taken or not: the tree and whether a path was taken hunk by hunk, or the
// paths left (the opening comment).
pub(super) fn resolve(
    clone: &Path,
    tree: &str,
    stops: &[Stop],
    hunks: bool,
) -> Result<(String, bool), String> {
    let conflicts = Conflicts::new(stops, hunks);
    let dir = karo_os::tempdir::TempDir::new("karo-lane-carry-hunks");
    let mut done = Vec::new();
    loop {
        match next(&conflicts, &done) {
            Step::End(end) => return end,
            Step::Do(edit) => done.push(act(clone, dir.path(), tree, edit)),
        }
    }
}

// The actor: makes `edit` in `clone` against the scratch index in `dir` and returns its outcome. It decides nothing.
fn act(clone: &Path, dir: &Path, tree: &str, edit: Edit) -> Outcome {
    let index = dir.join("index");
    match edit {
        Edit::ReadTree => Outcome::Done(indexed(clone, &index, &["read-tree", tree]).0 == Some(0)),
        Edit::Union {
            blobs: [base, ours, theirs],
        } => {
            let text = |b: &str| git(clone, &["cat-file", "blob", b]).1;
            Outcome::Union(karo_gate_land_carry::tasks_union(
                clone,
                &text(&base),
                &text(&ours),
                &text(&theirs),
            ))
        }
        Edit::Take {
            blobs: [base, mine, theirs],
        } => Outcome::Taken(hunks::take(
            clone,
            base.as_deref(),
            mine.as_deref(),
            theirs.as_deref(),
        )),
        Edit::Stage { path, mode, text } => {
            let at = dir.join("blob");
            Outcome::Done(
                std::fs::write(&at, text).is_ok() && {
                    let sha = git(clone, &["hash-object", "-w", &at.to_string_lossy()]).1;
                    let info = format!("{mode},{},{path}", sha.trim());
                    indexed(
                        clone,
                        &index,
                        &["update-index", "--add", "--cacheinfo", &info],
                    )
                    .0 == Some(0)
                },
            )
        }
        Edit::Remove { path } => Outcome::Done(
            indexed(
                clone,
                &index,
                &["update-index", "--force-remove", "--", &path],
            )
            .0 == Some(0),
        ),
        Edit::Write => {
            let (rc, out) = indexed(clone, &index, &["write-tree"]);
            Outcome::Written(rc, out)
        }
    }
}
