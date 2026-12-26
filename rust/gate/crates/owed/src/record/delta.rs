// What one computation of the owed units reads of the repository, read once and handed to each family: the revisions, the delta's names
// and untracked files, and a revision's listing and files. Each family asking git for itself would repeat the same slow calls, the
// read of every question page at the base above all. The reads are held by the computation and passed down. A caller that edits the
// working tree between two computations keeps the one [`Delta`] and says so ([`Delta::edited`]): what a revision holds is read once for
// both, and the working tree again. A file the working tree holds unchanged from a revision is read from the tree, so a one-page delta
// asks git for that page alone.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use l7r_text::map_data;

use super::history::{touching, Touch};
use super::modals::MODALS;
use super::repo::{cat_blobs, git, git_show, universal, Fail};
use super::units::{Index, QUESTIONS, SOURCE_DIRS};

// The revisions the families diff against, each asked once and only when needed: HEAD, and its merge base with origin/main.
#[derive(Default)]
struct Revs {
    head: Option<String>,
    merge: Option<String>,
}

// A revision's listing under [`Delta::LISTED`] and the files read of it so far, by path.
struct Tree {
    listing: String,
    blobs: HashMap<String, String>,
}

// One computation's reads of the repository at `root`.
pub struct Delta {
    root: PathBuf,
    revs: Revs,
    common: Option<String>,
    status: HashMap<(String, Option<String>), Result<String, Fail>>,
    others: Option<String>,
    trees: HashMap<String, Tree>,
    flagged: Option<Result<HashSet<String>, Fail>>,
    history: Option<Vec<Touch>>,
    index: Option<(String, Arc<Index>)>,
    asked: usize,
}

// Whether a line git printed names a path under `spec`, matched as git matches a pathspec, a directory taken whole. A path git quotes,
// for a character it escapes, is matched on what follows its opening quote: the directories asked for are plain ASCII, so the
// escapes come after them.
fn under(line: &str, spec: &str) -> bool {
    let path = line.strip_prefix('"').unwrap_or(line);
    let dir = spec.trim_end_matches('/');
    path == dir
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
}

// A file git calls unchanged, read from the working tree and decoded as [`cat_blobs`] decodes its blob. None where the blob has to be
// read instead: the path is no plain file (a link, or absent as a sparse checkout leaves it), or it holds a carriage return, since an
// end-of-line conversion could make its blob differ.
fn unchanged(path: &Path) -> Option<String> {
    let plain = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file());
    let bytes = std::fs::read(path)
        .ok()
        .filter(|b| plain && !b.contains(&b'\r'))?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

// `git -C root args...`'s output as [`git`] reads it, else a refusal that names git's error. A diff or listing that could not run also
// prints nothing, which would read as "nothing changed" and owe no check; owing everything instead would flood the checks.
fn ran(root: &Path, args: &[&str]) -> Result<String, Fail> {
    let mut ask = std::process::Command::new("git");
    let (ok, out, err) = l7r_os::spawn::output(ask.arg("-C").arg(root).args(args))
        .map_or((false, Vec::new(), b"git could not be run".to_vec()), |o| {
            (o.status.success(), o.stdout, o.stderr)
        });
    if ok {
        return Ok(universal(&String::from_utf8_lossy(&out)));
    }
    Err(format!(
        "cannot tell what changed: git {} failed: {}; repair the index, e.g. git -C {} reset -q",
        args[0],
        String::from_utf8_lossy(&err).trim(),
        root.display()
    ))
}

// The lines of `text` under any of `specs`, each ended by a newline as git ends it.
fn filtered(text: &str, specs: &[&str]) -> String {
    text.lines()
        .filter(|l| specs.iter().any(|s| under(l, s)))
        .fold(String::new(), |out, l| out + l + "\n")
}

// What `git diff --name-status --no-renames base [head] -- specs` prints, each file by the name the code uses. Between a side with the
// map data's folder at one path and a side with it at the other, git tells each of its files twice, deleted at the one and added at the
// other. Only then is it asked for the blobs too, which say what changed ([`by_name`]).
fn status_by_name(
    root: &Path,
    base: &str,
    head: Option<&str>,
    specs: &[String],
) -> Result<String, Fail> {
    let ask = |form: &[&str]| {
        let mut args = vec!["diff", "--no-renames"];
        args.extend(form);
        args.push(base);
        args.extend(head);
        args.push("--");
        args.extend(specs.iter().map(String::as_str));
        ran(root, &args)
    };
    let told = ask(&["--name-status"])?;
    let rows: Vec<(&str, &str)> = told.lines().filter_map(|l| l.split_once('\t')).collect();
    let paths: HashSet<&str> = rows.iter().map(|(_, path)| *path).collect();
    let twice = |path: &str| {
        let name = map_data::named(path);
        name != path && paths.contains(&*name)
    };
    if rows.iter().any(|(_, path)| twice(path)) {
        return Ok(by_name(&ask(&["--raw", "--no-abbrev"])?));
    }
    Ok(rows.iter().fold(String::new(), |text, (code, path)| {
        text + code + "\t" + &map_data::named(path) + "\n"
    }))
}

// The `<code>\t<path>` lines of a raw diff, a file told at both paths of the map data's folder once: left out where both sides hold the
// same blob, and `M` where they do not, or where git gives no blob for an edited working copy.
fn by_name(raw: &str) -> String {
    let mut out: Vec<Option<(&str, String, [&str; 2])>> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for line in raw.lines() {
        let Some((head, path)) = line.split_once('\t') else {
            continue;
        };
        let told: Vec<&str> = head.split(' ').collect();
        let [_, _, was, now, code] = told[..] else {
            continue;
        };
        let path = map_data::named(path).into_owned();
        let pair = seen.get(&path).copied().and_then(|at| {
            let (first, _, blobs) = out[at].as_ref()?;
            let same = match (*first, code) {
                ("A", "D") => blobs[1] == was,
                ("D", "A") => blobs[0] == now,
                _ => return None,
            };
            Some((at, same))
        });
        if let Some((at, same)) = pair {
            out[at] = (!same).then(|| ("M", path, [was, now]));
        } else {
            seen.insert(path.clone(), out.len());
            out.push(Some((code, path, [was, now])));
        }
    }
    out.into_iter()
        .flatten()
        .fold(String::new(), |text, (code, path, _)| {
            text + code + "\t" + &path + "\n"
        })
}

impl Delta {
    // Every path a diff or untracked listing is asked about. They hold the record's directories and the pop-ups', so one
    // listing over them answers every family.
    pub const WATCHED: [&str; 2] = [l7r_text::map_data_path!("interactive/"), "research/"];

    // Every directory a revision's files are read from: the questions', the write-ups' and the pop-ups'.
    pub const LISTED: [&str; 4] = [QUESTIONS, SOURCE_DIRS[0], SOURCE_DIRS[1], MODALS];

    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            revs: Revs::default(),
            common: None,
            status: HashMap::new(),
            others: None,
            trees: HashMap::new(),
            flagged: None,
            history: None,
            index: None,
            asked: 0,
        }
    }

    // Lets go of what was read of the working tree, the diffs and the untracked files, for a caller that has edited files since. What
    // an edit cannot move is kept: the revisions, their listings, texts and words ([`Delta::index_at`]), git's flags on its files and the
    // notes' history. A caller that commits or moves HEAD takes a new [`Delta`] instead.
    pub fn edited(&mut self) {
        self.status.clear();
        self.others = None;
    }

    // Each commit of HEAD's history touching a question's file, newest first, with the files it touched. The whole directory is asked
    // for, never the files wanted: git holds every path of every commit against each name, so 200 names had not ended in 30 s where the
    // directory took 4 s (S146, 2026-12-25), and one walk then answers every later question, whichever notes an edit has made stale by then.
    pub fn history(&mut self) -> &[Touch] {
        let root = &self.root;
        self.history
            .get_or_insert_with(|| touching(root, &[QUESTIONS.to_owned()]))
    }

    // The words of the whole record at `rev`, as marks, `read` once and kept: a revision's words never change.
    pub fn index_at(&mut self, rev: &str, read: impl FnOnce(&mut Self) -> Index) -> Arc<Index> {
        if let Some((_, kept)) = self.index.as_ref().filter(|(at, _)| at == rev) {
            return Arc::clone(kept);
        }
        let ix = Arc::new(read(self));
        self.index = Some((rev.to_owned(), Arc::clone(&ix)));
        ix
    }

    // How many objects this computation has asked `git cat-file` for, which is what reading the base costs.
    #[must_use]
    pub fn blobs_asked(&self) -> usize {
        self.asked
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn verify(&self, rev: &str) -> String {
        git(&self.root, &["rev-parse", "--verify", "-q", rev])
            .trim()
            .to_owned()
    }

    // The merge base of HEAD with the branch work is compared with, "" where either is missing; at a hand-in, the base it names (`l7r_gate_core::delta_base`).
    fn merge(&mut self) -> String {
        let root = &self.root;
        self.revs
            .merge
            .get_or_insert_with(|| l7r_gate_core::delta_base::of(root))
            .clone()
    }

    fn head(&mut self) -> String {
        if self.revs.head.is_none() {
            self.revs.head = Some(self.verify("HEAD"));
        }
        self.revs.head.clone().unwrap_or_default()
    }

    // The merge base of HEAD with the branch work is compared with, else HEAD where that is missing, as `owed::merge_base` gives it. A merge base found
    // says that both exist, so the branch is asked for only where there is none.
    pub fn merge_base(&mut self) -> String {
        let merge = self.merge();
        if merge.is_empty()
            && self
                .verify(l7r_gate_core::delta_base::against(&self.root))
                .is_empty()
        {
            return self.head();
        }
        merge
    }

    // The base translation reads its pairs at: the merge base alone, "" where there is none, with no fall back on HEAD.
    pub fn translation_base(&mut self) -> String {
        self.merge()
    }

    // The repository's common git directory, which every worktree shares; `.git` under the root where git names none.
    pub fn git_dir(&mut self) -> PathBuf {
        let root = &self.root;
        let common = self.common.get_or_insert_with(|| {
            git(root, &["rev-parse", "--git-common-dir"])
                .trim()
                .to_owned()
        });
        root.join(if common.is_empty() { ".git" } else { common })
    }

    // The clone's answer records (`owed::store`): the directory `RECORD_CHECKS_DIR` names, else one under [`Self::git_dir`].
    pub fn store(&mut self) -> PathBuf {
        super::owed::answers::store_named(super::owed::answers::record_checks_dir(), &mut || {
            self.git_dir()
        })
    }

    // The names `git diff --name-only base [head] -- specs` prints (`specs` under [`Self::WATCHED`]), taken from the one shared
    // `--name-status --no-renames` listing ([`Self::status`]). The two differ only where git could pair a rename, a deleted path with an
    // added one under the same pathspec. So where `specs` hold both, or a status other than A, D, M or T, the narrow diff runs itself.
    //
    // # Errors
    //
    // Where git cannot run the diff (a corrupt index): the refusal names git's error and the repair.
    pub fn changed(
        &mut self,
        base: &str,
        head: Option<&str>,
        specs: &[&str],
    ) -> Result<String, Fail> {
        let status = self.status(base, head)?;
        let (mut names, mut codes) = (String::new(), HashSet::new());
        for line in status.lines() {
            let (code, path) = line.split_once('\t').unwrap_or(("", line));
            if specs.iter().any(|s| under(path, s)) {
                codes.insert(code);
                names = names + path + "\n";
            }
        }
        let plain = codes.iter().all(|c| matches!(*c, "A" | "D" | "M" | "T"));
        if plain && !(codes.contains("A") && codes.contains("D")) {
            return Ok(names);
        }
        let mut args = vec!["diff", "--name-only", base];
        args.extend(head);
        args.push("--");
        let asked = map_data::both(specs);
        args.extend(asked.iter().map(String::as_str));
        // over the map data's move git may tell a file at both its paths, or as a rename where nothing in it changed: each is told
        // once, and only one that differs
        let told = map_data::named_lines(&ran(&self.root, &args)?);
        let told: HashSet<&str> = told.lines().collect();
        Ok(names
            .lines()
            .filter(|l| told.contains(l))
            .fold(String::new(), |out, l| out + l + "\n"))
    }

    // Every path that differs between `base` and the working tree under `specs` ([`Self::WATCHED`]), a renamed file's old path among them.
    // It is for a reader whom an extra old path does not mislead, and spares it [`Self::changed`]'s second diff.
    //
    // # Errors
    //
    // As [`Self::changed`].
    pub fn touched(&mut self, base: &str, specs: &[&str]) -> Result<Vec<String>, Fail> {
        Ok(self
            .status(base, None)?
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(_, path)| specs.iter().any(|s| under(path, s)))
            .map(|(_, path)| path.to_owned())
            .collect())
    }

    // What `git diff --name-status --no-renames base [head] -- WATCHED` prints, asked once for each pair, a file of the map data's folder
    // by the name the code uses ([`by_name`]). Where git fails inside a repository (a corrupt
    // index) it is a refusal; where there is no repository at all there is nothing to judge, so it is empty. Which of the two it is,
    // `rev-parse --git-dir` says, asked only after a failed diff.
    fn status(&mut self, base: &str, head: Option<&str>) -> Result<&str, Fail> {
        let root = &self.root;
        self.status
            .entry((base.to_owned(), head.map(str::to_owned)))
            .or_insert_with(|| {
                status_by_name(root, base, head, &map_data::both(&Self::WATCHED)).or_else(
                    |refused| {
                        if ran(root, &["rev-parse", "--git-dir"]).is_ok() {
                            Err(refused)
                        } else {
                            Ok(String::new())
                        }
                    },
                )
            })
            .as_deref()
            .map_err(Clone::clone)
    }

    // What `git ls-files --others --exclude-standard -- specs` prints (`specs` under [`Self::WATCHED`]), filtered from one listing: untracked
    // files pair into no rename, so the filtered listing is exact, where a diff's may not be ([`Self::changed`]). A tree git cannot list has
    // no untracked file here; a corrupt index is refused by [`Self::changed`] or [`Self::touched`], which each family asks first wherever
    // there is a base.
    pub fn others(&mut self, specs: &[&str]) -> String {
        let root = &self.root;
        let all = self
            .others
            .get_or_insert_with(|| map_data::named_lines(&l7r_base::untracked::lines(root)));
        filtered(all, specs)
    }

    // The tracked files under [`Self::LISTED`] whose working copy git was told not to compare, so that a diff's silence says nothing of
    // them: `ls-files -v` tags such a file other than `H` (assume-unchanged in lower case, skip-worktree `S`). None where git failed.
    fn flagged(&mut self) -> Option<&HashSet<String>> {
        let root = &self.root;
        self.flagged
            .get_or_insert_with(|| {
                let mut args = vec!["ls-files", "-v", "--"];
                let asked = map_data::both(&Self::LISTED);
                args.extend(asked.iter().map(String::as_str));
                ran(root, &args).map(|out| {
                    out.lines()
                        .filter_map(|l| l.split_once(' '))
                        .filter(|(tag, _)| *tag != "H")
                        .map(|(_, path)| map_data::named(path).into_owned())
                        .collect()
                })
            })
            .as_ref()
            .ok()
    }

    fn tree(&mut self, rev: &str) -> &mut Tree {
        let root = &self.root;
        self.trees.entry(rev.to_owned()).or_insert_with(|| {
            let mut args = vec!["ls-tree", "-r", "--name-only", rev, "--"];
            let asked = map_data::both(&Self::LISTED);
            args.extend(asked.iter().map(String::as_str));
            Tree {
                listing: map_data::named_lines(&git(root, &args)),
                blobs: HashMap::new(),
            }
        })
    }

    // Lets go of every text read at `rev`, for a caller done with that revision: asked for again, they are read again.
    pub fn forget(&mut self, rev: &str) {
        self.trees.remove(rev);
    }

    // What `git ls-tree -r --name-only rev -- specs` prints (`specs` under [`Self::LISTED`]), filtered from one listing of them all.
    pub fn listing(&mut self, rev: &str, specs: &[&str]) -> String {
        filtered(&self.tree(rev).listing, specs)
    }

    // Every path under [`Self::WATCHED`] that `head` (None: the working tree) may hold otherwise than `rev`: the diff's, a rename by both
    // its names, and for the working tree also those git does not compare. None where git could not say, so that no file is then taken for
    // unchanged.
    pub fn moved(&mut self, rev: &str, head: Option<&str>) -> Option<HashSet<String>> {
        let mut moved: HashSet<String> = self
            .status(rev, head)
            .ok()?
            .lines()
            .map(|l| l.split_once('\t').map_or(l, |p| p.1).to_owned())
            .collect();
        if head.is_none() {
            moved.extend(self.flagged()?.iter().cloned());
        }
        Some(moved)
    }

    // What reads a file `rev` and the working tree hold alike, for a caller that keeps none of the texts: the tree's copy, or the blob
    // where the copy cannot stand for it ([`unchanged`]).
    pub fn alike(&self, rev: &str) -> impl Fn(&str) -> String + Sync {
        let (root, rev) = (self.root.clone(), rev.to_owned());
        move |name| {
            unchanged(&root.join(name))
                .unwrap_or_else(|| git_show(&root, &rev, name).unwrap_or_default())
        }
    }

    // Reads the files `names` at `rev` that are not read yet, by one `git cat-file --batch`; a caller about to ask for several families'
    // files names them all here first. A file `rev` lists that the working tree holds unchanged is read from the tree instead: the bytes
    // are the same, and asking git for every page of the record took much of a computation's time. Where git could not say what moved
    // ([`Self::moved`]), nothing is called unchanged and every name goes to `cat-file`: read from the tree, an edited page would look the
    // same as at the base, and its edits would owe nothing.
    pub fn fetch(&mut self, rev: &str, names: &[String]) {
        // Where all were read before, neither the listing's set nor what moved is worked out.
        let read = &self.tree(rev).blobs;
        if names.iter().all(|n| read.contains_key(n)) {
            return;
        }
        let root = self.root.clone();
        let moved = self.moved(rev, None);
        let tree = self.tree(rev);
        let listed: HashSet<&str> = tree.listing.lines().collect();
        let mut seen = HashSet::new();
        let mut missing = Vec::new();
        for name in names {
            if tree.blobs.contains_key(name) || !seen.insert(name) {
                continue;
            }
            let same = listed.contains(name.as_str())
                && moved.as_ref().is_some_and(|moved| !moved.contains(name));
            match same.then(|| unchanged(&root.join(name))).flatten() {
                Some(text) => drop(tree.blobs.insert(name.clone(), text)),
                None => missing.push(name.clone()),
            }
        }
        let objects: Vec<String> = missing.iter().map(|n| format!("{rev}:{n}")).collect();
        self.asked += objects.len();
        let read = cat_blobs(&root, &objects);
        let tree = self.tree(rev);
        for (name, text) in missing.into_iter().zip(read) {
            tree.blobs.insert(name, text);
        }
    }

    // Each file's text at `rev`, as [`cat_blobs`] reads `rev:name`; empty where `rev` holds no such file.
    pub fn texts(&mut self, rev: &str, names: &[String]) -> Vec<String> {
        self.fetch(rev, names);
        let tree = self.tree(rev);
        names
            .iter()
            .map(|n| tree.blobs.get(n).cloned().unwrap_or_default())
            .collect()
    }
}

#[cfg(test)]
mod tests;
