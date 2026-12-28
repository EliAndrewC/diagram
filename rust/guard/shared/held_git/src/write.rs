// What a fixture does to its repository in memory: `add`, `commit`, `update-ref`, `rm --cached`, `checkout`, `reset`, `clean`,
// `restore --staged`, `symbolic-ref`, `commit-tree`, `write-tree`.

use std::borrow::Cow;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::read::{blob_id, id_of};
use super::state::{changes, indexed, limited, under, Commit, Repo, Tree, Words, LEFT_OUT};
use super::{dates, fails, refused, said};
use crate::Said;

// The value after each `flag` of `args`, and the words left.
pub(super) fn valued<'a>(args: &[&'a str], flag: &str) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut values, mut rest) = (Vec::new(), Vec::new());
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if *word == flag {
            values.push(*words.next().unwrap());
        } else {
            rest.push(*word);
        }
    }
    (values, rest)
}

// The messages of a `commit`, each the word after a flag that ends in `m` (`-m`, `-qm`), and the other words, those flags among them.
fn messages<'a>(args: &[&'a str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut said, mut rest) = (Vec::new(), Vec::new());
    let mut words = args.iter();
    while let Some(word) = words.next() {
        rest.push(*word);
        if word.starts_with('-') && !word.starts_with("--") && word.ends_with('m') {
            said.extend(words.next());
        }
    }
    (said, rest)
}

// What git says of a commit whose signing program fails.
pub(super) const UNSIGNED: &str =
    "error: gpg failed to sign the data:\nfatal: failed to write commit object";

// The message in the file `at`, as git tidies one: no space at a line's end, no empty line at either end.
fn words_in(at: &Path) -> String {
    let text = std::fs::read_to_string(at).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim_matches('\n').to_owned()
}

// How many commits the tests of this program have made.
// PROCESS: NONE.
static MADE: AtomicUsize = AtomicUsize::new(0);

impl Repo {
    // The repositories with no commit below the top that no rule leaves out.
    pub(super) fn bare_below(&self) -> Vec<String> {
        let empty = self.empty.iter();
        let mut empty: Tree = empty.map(|p| (p.clone(), String::new())).collect();
        self.unignored(&mut empty);
        empty.into_keys().collect()
    }

    // `add`, and its `--dry-run`, which names what it would stage and stages nothing.
    pub fn add(&mut self, from: &str, w: &Words) -> Said {
        let set = |short: char, long: &str| {
            w.has(long)
                || w.flags
                    .iter()
                    .any(|f| !f.starts_with("--") && f.contains(short))
        };
        let (all, update) = (set('A', "--all"), set('u', "--update"));
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let Some(mut specs) = self.specs(from, &words) else {
            return fails(128);
        };
        if specs.is_empty() && (all || update) {
            specs.push(String::new());
        }
        let work = match (update, set('f', "--force")) {
            (true, _) => self.tracked(),
            (_, true) => self.on_disk_with(&|p| under(&specs, p)),
            _ => self.work_with(&|p| under(&specs, p)),
        };
        if let Some(p) = self
            .bare_below()
            .iter()
            .find(|p| !update && under(&specs, p))
        {
            let why = format!(
                "error: '{p}/' does not have a commit checked out\nfatal: adding files failed"
            );
            return refused(128, why);
        }
        let known = |s: &String| {
            let one = std::slice::from_ref(s);
            let staged = self.index.keys().chain(self.stages.keys());
            let any = s.is_empty() || s.starts_with(LEFT_OUT);
            any || work.keys().chain(staged).any(|p| under(one, p))
        };
        let unknown = specs.iter().find(|s| !known(s));
        if let Some(spec) = unknown.filter(|_| !w.has("--ignore-missing")) {
            let why = format!("fatal: pathspec '{spec}' did not match any files");
            return refused(128, why);
        }
        let mut next = self.index.clone();
        next.retain(|p, _| !under(&specs, p));
        next.extend(work.into_iter().filter(|(p, _)| under(&specs, p)));
        if !set('n', "--dry-run") {
            self.index = next;
            self.stages.retain(|p, _| !under(&specs, p));
            return fails(0);
        }
        let gone = self.index.keys().filter(|p| !next.contains_key(*p));
        let mut out: Vec<String> = gone.map(|p| format!("remove '{p}'")).collect();
        let came = next.iter().filter(|(p, t)| self.index.get(*p) != Some(t));
        out.extend(came.map(|(p, _)| format!("add '{p}'")));
        said(out.join("\n"))
    }

    // `commit`: the index, with `-a` the tracked files as they stand, or the paths named alone.
    pub fn commit(&mut self, from: &str, args: &[&str]) -> Said {
        // `-C <commit>`: its message and its author's time, kept; `--amend`: HEAD's, and HEAD's parents in place of HEAD
        let (words, args) = messages(args);
        let (dated, args) = valued(&args, "--date");
        let joined = args.iter().find_map(|a| a.strip_prefix("--date="));
        let dated = dated.first().copied().or(joined).map(dates::seconds);
        let (file, args) = valued(&args, "-F");
        let file = file.first().map(|f| self.top.join(from).join(f));
        let (kept, args) = valued(&args, "-C");
        let amended = args
            .contains(&"--amend")
            .then(|| self.commit_of("HEAD").unwrap().clone());
        let kept = kept.first().map(|rev| self.commit_of(rev).unwrap());
        let kept = kept
            .or(amended.as_ref())
            .map(|c| (c.message.clone(), c.authored));
        let w = Words::of(&args);
        let all = |f: &&str| !f.starts_with("--") && f.contains('a');
        if w.flags.iter().any(all) {
            self.index = self.tracked();
            self.stages.clear();
        }
        if !self.stages.is_empty() {
            return fails(128);
        }
        // another git's lock on HEAD, which a commit is to move
        let lock = self.own.join("HEAD.lock");
        if lock.exists() {
            let why = format!("'{}': File exists.", lock.display());
            let why = format!("fatal: cannot lock ref 'HEAD': Unable to create {why}");
            return refused(128, why);
        }
        let (merging, words_of) = (self.own.join("MERGE_HEAD"), self.own.join("MERGE_MSG"));
        let given = (!words.is_empty()).then(|| words.join("\n\n"));
        let given = given.or_else(|| file.map(|f| words_in(&f)));
        let given = given.or_else(|| kept.as_ref().map(|(words, _)| words.clone()));
        let said = given.or_else(|| std::fs::read_to_string(&words_of).ok());
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let specs = self.specs(from, &words).unwrap();
        let mut tree = self.index.clone();
        if !specs.is_empty() {
            let named = |t: Tree| t.into_iter().filter(|(p, _)| under(&specs, p));
            tree = self.head_tree();
            tree.retain(|p, _| !under(&specs, p));
            tree.extend(named(self.tracked()));
            self.index.retain(|p, _| !under(&specs, p));
            self.index.extend(named(tree.clone()));
        }
        let sides = ["HEAD", "MERGE_HEAD"]
            .iter()
            .filter_map(|r| self.commit_of(r));
        let amends = amended.is_some();
        let parents: Vec<String> = match amended {
            Some(c) => c.parents,
            None => sides.map(|c| c.id.clone()).collect(),
        };
        // what the commit is made on: one that changes nothing of it is refused, a merge's aside
        let onto = parents.first().and_then(|p| self.commit_of(p));
        let onto = onto.map_or_else(Tree::new, |c| c.tree.clone());
        let joins = merging.exists() || parents.len() > 1;
        if self.unsigned() {
            return refused(128, UNSIGNED);
        }
        if !w.has("--allow-empty") && !joins && changes(&onto, &tree, false).is_empty() {
            return fails(1);
        }
        self.quit();
        let words = said.unwrap_or_default();
        let how = match parents.len() {
            _ if amends => "commit (amend)",
            0 => "commit (initial)",
            1 => "commit",
            _ => "commit (merge)",
        };
        self.log_move(how, &words);
        self.committed(parents, tree, words);
        if let Some(authored) = dated.or(kept.map(|(_, authored)| authored)) {
            let made = self.commits.last_mut().unwrap();
            Arc::make_mut(made).authored = authored;
        }
        fails(0)
    }

    // Each branch and remote branch set elsewhere than `was` has it moved now, as git's reflog keeps it, and one deleted since kept no
    // longer. A bare repository keeps no reflog.
    pub fn moves(&mut self, was: &std::collections::BTreeMap<String, String>) {
        if self.own == self.top || *was == self.refs {
            return;
        }
        self.moved.retain(|name, _| self.refs.contains_key(name));
        let logged = ["refs/heads/", "refs/remotes/"];
        for (name, id) in &self.refs {
            if was.get(name) != Some(id) && logged.iter().any(|p| name.starts_with(p)) {
                let moves = self.moved.entry(name.clone()).or_default();
                moves.push((super::now(), id.clone()));
            }
        }
    }

    // HEAD stands on a commit now, where `was` is what it named before and the commit that was: kept where either is another.
    pub fn stands(&mut self, was: &(String, Option<String>)) {
        let now = self.standing();
        if let (true, Some(id)) = (now != *was, now.1) {
            self.stood.push((super::now(), id));
        }
    }

    // What HEAD names, and the commit it is on.
    pub fn standing(&self) -> (String, Option<String>) {
        let on = self.commit_of("HEAD").map(|c| c.id.clone());
        (self.head.clone(), on)
    }

    // A commit of `tree` on `parents`, made now and saying `message`, HEAD moved to it.
    pub fn committed(&mut self, parents: Vec<String>, tree: Tree, message: String) {
        let id = self.made(parents, tree, message);
        self.move_head(id);
    }

    // A commit of `tree` on `parents`, no ref moved: its id. Its time is [`crate::dated`]'s, or now.
    pub fn made(&mut self, parents: Vec<String>, tree: Tree, message: String) -> String {
        // no two are alike in any repository: a fetch tells the commits of two apart by their ids
        let id = id_of(&MADE.fetch_add(1, Ordering::Relaxed));
        let when = super::now();
        self.commits.push(Arc::new(Commit {
            id: id.clone(),
            parents,
            when,
            authored: when,
            message,
            tree,
        }));
        id
    }

    // `commit-tree <tree> -p <parent>... -m <message>`, or its message in the file `-F` names.
    pub fn commit_tree(&mut self, from: &str, args: &[&str]) -> Said {
        let (parents, rest) = valued(args, "-p");
        let (words, rest) = valued(&rest, "-m");
        let (file, rest) = valued(&rest, "-F");
        let file = file.first().map(|f| words_in(&self.top.join(f)));
        let words = file.unwrap_or_else(|| words[0].to_owned());
        let ids = parents.iter().map(|p| Some(self.commit_of(p)?.id.clone()));
        let tree = self.files_at(from, rest[0]);
        let made = tree.zip(ids.collect::<Option<Vec<_>>>());
        let Some((tree, parents)) = made else {
            return refused(128, format!("fatal: not a valid object name {}", rest[0]));
        };
        let tree = tree.into_owned();
        said(self.made(parents, tree, words))
    }

    // `write-tree`: the index kept as a tree no commit holds, its id said.
    pub fn write_tree(&mut self) -> Said {
        if !self.stages.is_empty() {
            return refused(128, "fatal: git-write-tree: error building trees");
        }
        self.kept(self.index.clone())
    }

    // A commit HEAD is to move to, in the reflog's words: `how` it is made and its subject.
    pub fn log_move(&mut self, how: &str, message: &str) {
        let subject = message.lines().next().unwrap_or_default();
        self.logged.push(format!("{how}: {subject}"));
    }

    // `update-ref HEAD <new> [<old>]`: the branch HEAD stands on, or HEAD alone with `--no-deref` or where it is on none, moved where it is at `old`.
    fn swap_head(&mut self, w: &Words) -> Said {
        let id = |rev: &str| self.commit_of(rev).map(|c| c.id.clone());
        let (now, new) = (id("HEAD"), id(w.free[1]));
        if w.free.get(2).is_some_and(|old| id(old) != now) {
            return refused(128, "fatal: update_ref failed: cannot lock ref 'HEAD'");
        }
        let Some(new) = new else {
            return refused(128, format!("fatal: {}: not a valid SHA1", w.free[1]));
        };
        if w.has("--no-deref") {
            self.head = new;
        } else {
            self.move_head(new);
        }
        fails(0)
    }

    pub fn move_head(&mut self, id: String) {
        if self.head.starts_with("refs/") {
            self.refs.insert(self.head.clone(), id);
        } else {
            self.head = id;
        }
    }

    // `symbolic-ref HEAD [<ref>]`: the branch HEAD names, or HEAD made to name one.
    pub fn symbolic_ref(&mut self, w: &Words) -> Said {
        if let Some(to) = w.free.get(1) {
            (*to).clone_into(&mut self.head);
            return fails(0);
        }
        if self.head.starts_with("refs/") {
            let short = self.head.strip_prefix("refs/heads/");
            return said(short.filter(|_| w.has("--short")).unwrap_or(&self.head));
        }
        if w.has("-q") {
            return fails(1);
        }
        refused(128, "fatal: ref HEAD is not a symbolic ref")
    }

    pub fn update_ref(&mut self, w: &Words) -> Said {
        if w.has("-d") {
            // the second word is what the ref must hold now
            let old = w.free.get(1);
            if old.is_some_and(|old| self.refs.get(w.free[0]).is_none_or(|now| now != old)) {
                return fails(1);
            }
            self.refs.remove(w.free[0]);
            return fails(0);
        }
        // the lock another writer of the ref holds
        let (name, lock) = (w.free[0], self.common.join(format!("{}.lock", w.free[0])));
        if lock.exists() {
            let held = format!("Unable to create '{}': File exists.", lock.display());
            let why = format!("cannot lock ref '{name}': {held}");
            return refused(
                128,
                format!("fatal: update_ref failed for ref '{name}': {why}"),
            );
        }
        if name == "HEAD" {
            return self.swap_head(w);
        }
        if self.barred(name).is_some() {
            return fails(128);
        }
        let file = self.files.get_key_value(w.free[1]).map(|(id, _)| id);
        let id = file.or_else(|| self.commit_of(w.free[1]).map(|c| &c.id));
        let Some(id) = id.cloned() else {
            return refused(128, format!("fatal: {}: not a valid SHA1", w.free[1]));
        };
        // a third word is what the ref must hold now, all zeros where it must not stand
        let holds = self.refs.get(w.free[0]);
        let swap = w.free.get(2).is_none_or(|old| match holds {
            Some(now) => self.commit_of(old).is_some_and(|c| c.id == *now),
            None => old.bytes().all(|b| b == b'0'),
        });
        if !swap {
            let is = holds.map_or_else(
                || format!("unable to resolve reference '{name}'"),
                |at| format!("is at {at} but expected {}", w.free[2]),
            );
            let why = format!("fatal: update_ref failed: cannot lock ref '{name}': {is}");
            return refused(128, why);
        }
        self.refs.insert(w.free[0].to_owned(), id);
        fails(0)
    }

    // Whether a commit is to be signed by a program that fails.
    pub fn unsigned(&self) -> bool {
        self.config.get("gpg.program").is_some_and(|p| p == "false")
    }

    // `gc --prune=now`: a commit no ref and no tree's HEAD reaches is gone.
    pub fn pruned(&mut self) -> Said {
        let heads = self.trees.iter().map(|(_, head)| head);
        let tips = self.refs.values().chain(heads);
        let tips = tips.filter_map(|tip| self.commit_of(tip));
        let kept: Vec<String> = tips
            .flat_map(|tip| self.history(tip))
            .map(|c| c.id.clone())
            .collect();
        self.commits.retain(|c| kept.contains(&c.id));
        fails(0)
    }

    // `update-index --index-info`, fed `<mode> <id>[ <stage>]\t<path>` a line, or `ls-tree`'s `<mode> blob <id>\t<path>`: each path in the
    // index or at its stage, or of mode 0 out of both.
    pub fn index_info(&mut self, rows: &str) -> Said {
        for row in rows.lines() {
            let (what, path) = row.split_once('\t').unwrap();
            if !indexed(path) {
                continue;
            }
            let what: Vec<&str> = what.split(' ').filter(|w| *w != "blob").collect();
            if what[0] == "0" {
                self.index.remove(path);
                self.stages.remove(path);
                continue;
            }
            // an empty file's id is known, though no commit here holds one
            let empty = (what[1] == blob_id("")).then(String::new);
            let text = Some(
                empty
                    .or_else(|| self.text_of(what[1]))
                    .expect("a file held in memory"),
            );
            match what
                .get(2)
                .and_then(|n| n.parse::<usize>().ok())
                .unwrap_or(0)
            {
                0 => drop(self.index.insert(path.to_owned(), text.unwrap())),
                n => self.stages.entry(path.to_owned()).or_default()[n - 1] = text,
            }
        }
        fails(0)
    }

    // `rm --cached`: the paths leave the index, their files left.
    pub fn unstage(&mut self, from: &str, words: &[&str]) -> Said {
        let specs = self.specs(from, words).unwrap();
        self.index.retain(|p, _| !under(&specs, p));
        fails(0)
    }

    pub fn restore_staged(&mut self, from: &str, words: &[&str]) -> Said {
        let specs = self.specs(from, words).unwrap();
        self.index.retain(|p, _| !under(&specs, p));
        let held = self.head_tree().into_iter();
        self.index.extend(held.filter(|(p, _)| under(&specs, p)));
        fails(0)
    }

    // The files of `tree` written to disk. A link to a directory is left as it stands: its text is where it leads, no file's.
    pub fn write(&self, tree: &Tree) {
        for (path, text) in tree {
            self.write_one(path, text);
        }
    }

    fn write_one(&self, path: &str, text: &str) {
        match super::put(&self.top.join(path), text) {
            Err(e) if e.kind() == ErrorKind::IsADirectory => {}
            wrote => wrote.unwrap(),
        }
    }

    // `reset [--soft | --hard] [<rev>]`: HEAD moved, and but for `--soft` the index made that commit's; the files too with `--hard`.
    pub fn reset(&mut self, w: &Words) -> Said {
        let rev = w.free.first().unwrap_or(&"HEAD");
        if w.has("--hard") {
            return self.reset_to(rev);
        }
        let Some(id) = self.commit_of(rev).map(|c| c.id.clone()) else {
            return fails(128);
        };
        self.logged.push(format!("reset: moving to {rev}"));
        self.move_head(id);
        if !w.has("--soft") {
            self.quit();
            self.index = self.head_tree();
            self.stages.clear();
        }
        fails(0)
    }

    // `reset --hard <rev>`: whatever a merge or a revert left is gone.
    pub fn reset_to(&mut self, rev: &str) -> Said {
        let Some(id) = self.commit_of(rev).map(|c| c.id.clone()) else {
            return fails(128);
        };
        self.quit();
        self.logged.push(format!("reset: moving to {rev}"));
        self.move_head(id);
        self.fill();
        fails(0)
    }

    // The index and the files made HEAD's: what it lacks of those tracked removed, the files a stop alone put in the tree with them.
    pub fn fill(&mut self) {
        let next = self.head_tree();
        let left = self.index.keys().chain(self.stages.keys());
        for path in left.filter(|p| !next.contains_key(*p)) {
            self.take_off(path);
        }
        // a file is read for a third of what it costs to write, and most stand as HEAD has them
        let changed = |path: &String, text: &String| {
            let held = super::state::bytes(&self.top.join(path));
            held.is_none_or(|held| held != text.as_bytes())
        };
        for (path, text) in next.iter().filter(|(p, t)| changed(p, t)) {
            self.write_one(path, text);
        }
        self.index = next;
        self.stages.clear();
    }

    // `clean -fdq [<path>...]`: the untracked files removed, under the paths named or else the directory asked in, and with `-x` those git ignores too.
    pub fn clean(&self, from: &str, w: &Words) -> Said {
        let mut words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        if words.is_empty() {
            words.push(".");
        }
        let specs = self.specs(from, &words).unwrap();
        let work = if w.has("-ffdxq") {
            self.on_disk_with(&|_| false)
        } else {
            self.work_with(&|_| false)
        };
        let work = limited(&work, &specs);
        for path in work.keys().filter(|p| !self.holds(p)) {
            self.take_off(path);
        }
        fails(0)
    }

    // `checkout -- <paths>` from the index, or a side's with `--ours` or `--theirs`; `checkout --detach <rev>`; `checkout <branch>`, the
    // branch made first with `-b` or `-B`, or with `--orphan` left for its first commit to make.
    pub fn checkout(&mut self, from: &str, w: &Words) -> Said {
        if !w.free.is_empty() && !w.paths.is_empty() {
            return self.from_rev(from, w);
        }
        if w.has("--detach") {
            let to = w.free.first().unwrap_or(&"HEAD");
            let Some(c) = self.commit_of(to) else {
                return fails(128);
            };
            let (id, next) = (c.id.clone(), c.tree.clone());
            return self.moved(id, next, w.has("-f") || w.has("--force"), to);
        }
        if let Some(branch) = w.free.first() {
            if w.has("--orphan") {
                self.head = format!("refs/heads/{branch}");
                return fails(0);
            }
            if w.has("-b") && self.refs.contains_key(&format!("refs/heads/{branch}")) {
                return refused(
                    128,
                    format!("fatal: a branch named '{branch}' already exists"),
                );
            }
            if w.has("-b") || w.has("-B") {
                let new = self.branch((branch, w.has("-B")), w.free.get(1).unwrap_or(&"HEAD"));
                if !new.ok() {
                    return new;
                }
            }
            return self.switch(branch);
        }
        let specs = self.specs(from, &w.paths).unwrap();
        if w.has("--ours") || w.has("--theirs") {
            return self.take_side(&specs[0], if w.has("--ours") { 1 } else { 2 });
        }
        let mut back = self.index.clone();
        back.retain(|p, _| under(&specs, p));
        self.write(&back);
        fails(0)
    }

    // `checkout <rev> -- <paths>`: each path as `rev` has it, staged and on disk.
    fn from_rev(&mut self, from: &str, w: &Words) -> Said {
        let specs = self.specs(from, &w.paths).unwrap();
        let Some(mut back) = self.files_at(from, w.free[0]).map(Cow::into_owned) else {
            return fails(128);
        };
        back.retain(|p, _| under(&specs, p));
        if back.is_empty() {
            return fails(1);
        }
        self.write(&back);
        self.stages.retain(|p, _| !back.contains_key(p));
        self.index.extend(back);
        fails(0)
    }
}
