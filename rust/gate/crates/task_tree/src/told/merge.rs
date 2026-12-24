// The described repository's merges, by whole files: a path one side left as the base has it takes the other's, and one both changed
// is left unmerged. A clean merge moves the tree to a commit with two parents; one that stops in a tree is not described.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Output;

use super::{ended, id_of, said, Clash, Files, Repo};

type Clashes = BTreeMap<String, Clash>;

// `ours` with what `theirs` changed since `base`, and the paths both changed.
fn three_way(base: &Files, ours: &Files, theirs: &Files) -> (Files, Clashes) {
    let (mut out, mut clashes) = (ours.clone(), Clashes::new());
    let names: BTreeSet<&String> = base.keys().chain(theirs.keys()).collect();
    for n in names {
        let (b, o, t) = (base.get(n), ours.get(n), theirs.get(n));
        if t == b || t == o {
            continue;
        }
        if o != b {
            out.remove(n);
            let clash = Clash {
                base: b.cloned(),
                ours: o.cloned(),
                theirs: t.cloned(),
            };
            clashes.insert(n.clone(), clash);
        } else if let Some(text) = t {
            out.insert(n.clone(), text.clone());
        } else {
            out.remove(n);
        }
    }
    (out, clashes)
}

impl Repo {
    // What the commits `a` and `b` are merged over: their merge base's files, or where they have two, as git does, those two merged.
    fn base_files(&self, a: &str, b: &str) -> Files {
        match &self.bases(a, b)[..] {
            [] => Files::new(),
            [one] => self.commits[one].files.clone(),
            [one, two] => {
                let (files, clashes) = self.merged(one, two);
                assert!(clashes.is_empty(), "merge bases in conflict");
                files
            }
            more => panic!("{} merge bases are not described", more.len()),
        }
    }

    // The commits `a` and `b` merged.
    fn merged(&self, a: &str, b: &str) -> (Files, Clashes) {
        let files = |c: &str| self.commits[c].files.clone();
        let base = self.base_files(a, b);
        let (ours, theirs) = (files(a), files(b));
        let (files, clashes) = three_way(&base, &ours, &theirs);
        for (path, clash) in &clashes {
            if let (Some(o), Some(t)) = (&clash.ours, &clash.theirs) {
                let sides = [&*super::parted(o), &*super::parted(t)];
                super::unlike(path, clash.base.as_ref(), sides);
            }
        }
        (files, clashes)
    }

    // A merge in the tree `i`, or of two commits alone; none where the command is another.
    pub(super) fn joined(&mut self, i: usize, args: &[&str]) -> Option<Output> {
        match args {
            ["merge-tree", "--write-tree", a, b] => {
                let (a, b) = (self.commit(i, a)?, self.commit(i, b)?);
                let (files, clashes) = self.merged(&a, &b);
                let id = id_of(&format!("{files:?}"));
                self.written.insert(id.clone(), files);
                let mut out = format!("{id}\n");
                for (path, clash) in &clashes {
                    for (stage, text) in clash.stages() {
                        out += &format!("100644 {} {stage}\t{path}\n", id_of(text));
                    }
                }
                if !clashes.is_empty() {
                    out += "\n";
                }
                Some(ended(i32::from(!clashes.is_empty()), out, ""))
            }
            // from a commit it holds none of; a merge from a named one it holds is not described
            ["merge-tree", "--write-tree", base, a, b] => {
                let base = base.strip_prefix("--merge-base=")?;
                let none = [base, a, b]
                    .into_iter()
                    .find(|r| self.commit(i, r).is_none())?;
                let why = format!("fatal: could not parse as tree '{none}'");
                Some(ended(128, "", &why))
            }
            ["merge", how @ .., rev] => {
                let known = ["-q", "--no-edit", "--no-ff", "--ff-only", "-m"];
                let named = how.iter().position(|h| *h == "-m").map(|at| how[at + 1]);
                let mut plain = how.iter().filter(|h| Some(**h) != named);
                if !plain.all(|h| known.contains(h)) {
                    return None;
                }
                let (ours, theirs) = (self.head(i)?, self.commit(i, rev)?);
                if self.history(Some(ours.clone())).contains(&theirs) {
                    return Some(said(""));
                }
                let ahead = self.history(Some(theirs.clone())).contains(&ours);
                if ahead && !how.contains(&"--no-ff") {
                    self.fill(i, Some(&theirs));
                    self.moved_to(i, theirs);
                    return Some(said(""));
                }
                if how.contains(&"--ff-only") {
                    return Some(ended(
                        128,
                        "",
                        "fatal: Not possible to fast-forward, aborting.",
                    ));
                }
                let (files, clashes) = self.merged(&ours, &theirs);
                let left: Vec<&String> = clashes.keys().collect();
                assert!(left.is_empty(), "a merge stopped: {left:?}");
                let onto = if self.trees[i].branch.is_some() {
                    ""
                } else {
                    " into HEAD"
                };
                let message =
                    named.map_or_else(|| format!("Merge commit '{rev}'{onto}"), str::to_owned);
                let id = self.kept(vec![ours, theirs], &message, files);
                self.fill(i, Some(&id));
                self.moved_to(i, id);
                Some(said(""))
            }
            _ => None,
        }
    }
}
