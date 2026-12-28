// The questions a repository in memory answers: `rev-parse`, `diff`, `status`, `show`, `cat-file`, `ls-tree`, `merge-base`,
// `ls-files`, `hash-object`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher as _};
use std::path::Path;

use super::list::formatted;
use super::names::{in_status, printed, quoted};
use super::runs::{runs, Run};
use super::state::{changes, limited, under, Change, Commit, Repo, Tree, Words};
use super::{fails, refused, said};
use crate::Said;

// A text's id as git's object store names it.
pub(super) fn blob_id(text: &str) -> String {
    crate::ids::of(text, || bytes_id(text.as_bytes()))
}

// [`blob_id`] of a file that need not be text.
fn bytes_id(bytes: &[u8]) -> String {
    let head = format!("blob {}\0", bytes.len());
    crate::sha1::hex(&[head.as_bytes(), bytes].concat())
}

// An id for what git would name by a hash not worked out here, a commit or a directory: alike for two alike, in the shape of git's. By the
// standard library's hash, which is built optimized, where the SHA-1 is built for debugging and takes much of a test's time.
pub(super) fn id_of(what: &impl Hash) -> String {
    let part = |n: u8| {
        let mut h = DefaultHasher::new();
        (n, what).hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let mut id = part(0) + &part(1) + &part(2);
    id.truncate(40);
    id
}

// An id for a directory's files: alike for two that hold the same, though not the one git gives it.
pub(super) fn tree_id(files: &Tree) -> String {
    let each: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&p[..], &t[..])).collect();
    id_of(&each)
}

// The id `ls-tree` and `rev-parse` give the directory `dir` of `files`; none where there is no such directory.
pub(super) fn dir_id(files: &Tree, dir: &str) -> Option<String> {
    let below = below(files, dir);
    (!below.is_empty()).then(|| id_of(&below))
}

// The files of `files` under `dir`, each by the rest of its path, from its `/` on.
pub(super) fn below<'a>(files: &'a Tree, dir: &str) -> Vec<(&'a str, &'a str)> {
    let rest = files.iter();
    let rest = rest.filter_map(|(p, text)| Some((p.strip_prefix(dir)?, &text[..])));
    rest.filter(|(p, _)| p.starts_with('/')).collect()
}

// One side of a hunk's place: the line it starts at and its count, the count left out where it is one.
fn side(at: usize, count: usize) -> String {
    match count {
        0 => format!("{at},0"),
        1 => format!("{}", at + 1),
        _ => format!("{},{count}", at + 1),
    }
}

// What `ls-files --debug` says of a file the index holds no time of.
const UNSEEN: &str =
    "  ctime: 0:0\n  mtime: 0:0\n  dev: 0\tino: 0\n  uid: 0\tgid: 0\n  size: 0\tflags: 0\n";

// Names as a command prints them: a line each, or with `-z` each ended by a NUL.
pub(super) fn listed(w: &Words, each: &[String]) -> Said {
    if w.has("-z") || w.has("-coz") {
        return said(each.iter().map(|e| format!("{e}\0")).collect::<String>());
    }
    said(each.join("\n"))
}

// The hunks of a diff of two texts, with `around` lines that stand on each side of a change; changes whose lines meet are one hunk.
fn hunks(a: &str, b: &str, around: usize) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let mut near: Vec<Vec<Run>> = Vec::new();
    for run in runs(&a, &b) {
        match near.last_mut() {
            Some(hunk) if run.0.start - hunk.last().unwrap().0.end <= 2 * around => hunk.push(run),
            _ => near.push(vec![run]),
        }
    }
    let mut out = String::new();
    for hunk in near {
        let (first, last) = (&hunk[0], hunk.last().unwrap());
        let above = around.min(first.0.start);
        let below = around.min(a.len() - last.0.end);
        let (from, to) = (first.0.start - above, last.0.end + below);
        let (start, end) = (first.1.start - above, last.1.end + below);
        let (was, now) = (side(from, to - from), side(start, end - start));
        // the last line above that begins as a function's does, which git names after the place
        let opens =
            |l: &&&str| l.starts_with(|c: char| c.is_ascii_alphabetic() || "_$".contains(c));
        let named = a[..from].iter().rev().find(opens);
        let named = named.map(|l| format!(" {}", l.trim_end()));
        let _ = writeln!(out, "@@ -{was} +{now} @@{}", named.unwrap_or_default());
        let mut at = from;
        for (left, came) in hunk {
            let stands = a[at..left.start].iter().map(|l| (' ', l));
            let gone = a[left.clone()].iter().map(|l| ('-', l));
            let new = b[came].iter().map(|l| ('+', l));
            for (mark, line) in stands.chain(gone).chain(new) {
                let _ = writeln!(out, "{mark}{line}");
            }
            at = left.end;
        }
        for line in &a[at..to] {
            let _ = writeln!(out, " {line}");
        }
    }
    out
}

// Every change of one tree to another as git knows it when it looks for the same change under another commit: each file's patch with
// three lines around, but where its hunks stand.
pub(super) fn changes_id(a: &Tree, b: &Tree) -> String {
    let each = changes(a, b, false).into_iter();
    let patches: String = each.map(|c| patch(&c, a, b, 3)).collect();
    let kept = patches.lines().filter(|l| !l.starts_with("@@"));
    kept.flat_map(|l| [l, "\n"]).collect()
}

// `patch-id --stable` of the patches in `text`, each after its `commit <id>` line: a row a patch, its id and its commit. A patch's id is
// made of its lines without their spaces, and not of where its hunks stand or its files' own ids, so two commits share one where git's would; it is not the id
// git prints. A commit with no patch has no row.
pub fn patch_ids(text: &str) -> String {
    let mut out = String::new();
    let mut each: Vec<(&str, Vec<String>)> = Vec::new();
    for line in text.lines() {
        if let Some(id) = line.strip_prefix("commit ") {
            each.push((id, Vec::new()));
        } else {
            let (_, lines) = each.last_mut().expect("a patch below its commit's line");
            let placed = line.starts_with("@@ ") || line.starts_with("index ");
            if !placed && (!lines.is_empty() || line.starts_with("diff ")) {
                lines.push(line.split_whitespace().collect());
            }
        }
    }
    for (id, lines) in each.iter().filter(|(_, lines)| !lines.is_empty()) {
        // the blank line `log` puts between two commits is in no patch
        let lines: Vec<&String> = lines.iter().filter(|l| !l.is_empty()).collect();
        out += &format!("{} {id}\n", id_of(&lines));
    }
    out
}

// How many lines `w` asks a diff to show around a change.
pub(super) fn about(w: &Words) -> usize {
    let asked = w.flags.iter().find_map(|f| f.strip_prefix("-U"));
    asked.map_or(3, |n| n.parse().unwrap())
}

// The lines that came and the lines that left in a change, a renamed file's against the text it had under its old name.
fn turned(c: &Change, a: &Tree, b: &Tree) -> (usize, usize) {
    let text = |t: Option<&String>| t.cloned().unwrap_or_default();
    let (was, now) = (text(a.get(&c.old)), text(b.get(&c.path)));
    let (was, now): (Vec<&str>, Vec<&str>) = (was.lines().collect(), now.lines().collect());
    let runs = runs(&was, &now);
    let left: usize = runs.iter().map(|(left, _)| left.len()).sum();
    let came: usize = runs.iter().map(|(_, came)| came.len()).sum();
    (came, left)
}

// A change's row in `--numstat`.
pub(super) fn counted(c: &Change, w: &Words, a: &Tree, b: &Tree) -> String {
    let (came, left) = turned(c, a, b);
    let path = if c.how == 'R' {
        assert!(!w.has("-z"), "a renamed file's count with -z");
        renamed(&c.old, &c.path)
    } else {
        printed(w, &c.path).into_owned()
    };
    // a file that holds a NUL is no text to git, which counts no line of it
    let text = |t: Option<&String>| t.is_none_or(|t| !t.contains('\0'));
    if !text(a.get(&c.old)) || !text(b.get(&c.path)) {
        return format!("-\t-\t{path}");
    }
    format!("{came}\t{left}\t{path}")
}

// A renamed file as a count's row names it: the directories both names open with and the end both close with once, and what differs
// between braces, `specs/{open => closed}/a.md`; `old => new` where they share neither.
fn renamed(old: &str, new: &str) -> String {
    let same = |(a, b): &(u8, u8)| a == b;
    let alike = old.bytes().zip(new.bytes()).take_while(same).count();
    let head = old[..alike].rfind('/').map_or(0, |at| at + 1);
    // the slash that ends the head may open the tail too, as in `a/{ => b}/c`
    let from = head.saturating_sub(1);
    let ends = old[from..].bytes().rev().zip(new[from..].bytes().rev());
    let alike = ends.take_while(same).count();
    let tail = old[old.len() - alike..]
        .find('/')
        .map_or(0, |at| alike - at);
    if head + tail == 0 {
        return format!("{old} => {new}");
    }
    let middle = |name: &str| name[head..(name.len() - tail).max(head)].to_owned();
    let (was, now) = (middle(old), middle(new));
    let (head, tail) = (&old[..head], &old[old.len() - tail..]);
    format!("{head}{{{was} => {now}}}{tail}")
}

// `--stat` of the changes `found`: a row a file, then their sum. A change too long for git's 80 columns, which it draws to scale, is not
// known here.
fn stat(found: &[Change], a: &Tree, b: &Tree) -> String {
    let moved = found.iter().any(|c| c.how == 'R');
    assert!(!moved, "the test's git in memory draws no rename");
    let rows: Vec<_> = found
        .iter()
        .map(|c| (quoted(&c.path), turned(c, a, b)))
        .collect();
    let name = rows.iter().map(|(p, _)| p.len()).max().unwrap_or(0);
    let most = rows.iter().map(|(_, (came, left))| came + left).max();
    let most = most.unwrap_or(0);
    let digits = most.to_string().len();
    let fits = name + digits + most + 5 <= 80;
    assert!(fits, "the test's git in memory draws no such --stat");
    let mut out: Vec<String> = rows
        .iter()
        .map(|(path, (came, left))| {
            let marks = "+".repeat(*came) + &"-".repeat(*left);
            let row = format!(" {path:name$} | {:digits$} {marks}", came + left);
            row.trim_end().to_owned()
        })
        .collect();
    out.extend(Some(summed(found, a, b)).filter(|s| !s.is_empty()));
    out.join("\n")
}

// The sum of the changes `found`, `--shortstat`'s whole answer; empty where there are none.
fn summed(found: &[Change], a: &Tree, b: &Tree) -> String {
    let rows: Vec<_> = found.iter().map(|c| turned(c, a, b)).collect();
    if rows.is_empty() {
        return String::new();
    }
    let came: usize = rows.iter().map(|(came, _)| came).sum();
    let left: usize = rows.iter().map(|(_, left)| left).sum();
    let many = |n: usize| if n == 1 { "" } else { "s" };
    let mut sum = format!(" {} file{} changed", rows.len(), many(rows.len()));
    if came > 0 || left == 0 {
        sum += &format!(", {came} insertion{}(+)", many(came));
    }
    if left > 0 || came == 0 {
        sum += &format!(", {left} deletion{}(-)", many(left));
    }
    sum
}

// One file's part of a patch, `around` lines shown on each side of a change.
pub(super) fn patch(c: &Change, a: &Tree, b: &Tree, around: usize) -> String {
    let named = |side: &str, path: &str, there: bool| {
        if there {
            quoted(&format!("{side}/{path}")).into_owned()
        } else {
            "/dev/null".to_owned()
        }
    };
    let head = format!(
        "diff --git {} {}\n",
        named("a", &c.old, true),
        named("b", &c.path, true)
    );
    if c.how == 'R' {
        return head;
    }
    let (was, now) = (a.get(&c.old), b.get(&c.path));
    let text = |t: Option<&String>| t.cloned().unwrap_or_default();
    let mode = match (was, now) {
        (None, _) => "new file mode 100644\n",
        (_, None) => "deleted file mode 100644\n",
        _ => "",
    };
    // git ends a name that holds a space with a tab there
    let ended = |name: String| {
        if name.contains(' ') {
            name + "\t"
        } else {
            name
        }
    };
    format!(
        "{head}{mode}--- {}\n+++ {}\n{}",
        ended(named("a", &c.old, was.is_some())),
        ended(named("b", &c.path, now.is_some())),
        hunks(&text(was), &text(now), around)
    )
}

// The entry `ls-tree <asked>` shows for the file `path` under one of them: git goes down into every directory that leads to one of them,
// or is one written with its last `/`, and names what it meets there.
fn shown<'a>(asked: &[String], path: &'a str) -> &'a str {
    let mut ends = path.match_indices('/').map(|(at, _)| at);
    let cut = ends.find(|at| !asked.iter().any(|d| d.starts_with(&path[..=*at])));
    cut.map_or(path, |at| &path[..at])
}

// `path`, from the top, as `ls-tree` names it to one who asks in the directory `from`.
pub(super) fn relative(from: &str, path: &str) -> String {
    let ups: Vec<&str> = from.split('/').filter(|p| !p.is_empty()).collect();
    let down: Vec<&str> = path.split('/').collect();
    let same = ups.iter().zip(&down).take_while(|(a, b)| a == b).count();
    match "../".repeat(ups.len() - same) + &down[same..].join("/") {
        here if here.is_empty() => "./".to_owned(),
        named => named,
    }
}

impl Repo {
    pub fn rev_parse(&self, from: &str, args: &[&str]) -> Said {
        let shown = |p: &Path| p.to_string_lossy().into_owned();
        let asked = |f: &str| args.contains(&f);
        let quiet = asked("--quiet") || asked("-q");
        let short = args.iter().find_map(|a| a.strip_prefix("--short="));
        let whole = if asked("--short") { 7 } else { 40 };
        let short = short.map_or(whole, |n| n.parse().unwrap());
        let (mut out, mut words) = (Vec::new(), args.iter());
        while let Some(a) = words.next() {
            out.push(match *a {
                "--path-format=absolute"
                | "--quiet"
                | "-q"
                | "--verify"
                | "--abbrev-ref"
                | "--short" => continue,
                "--is-inside-work-tree" => "true".to_owned(),
                "--show-toplevel" => shown(&self.top),
                "--show-prefix" if from.is_empty() => String::new(),
                "--show-prefix" => format!("{from}/"),
                // `.git` where it is asked from the top, as git says it
                "--git-dir" if from.is_empty() && self.own == self.common => ".git".to_owned(),
                "--git-dir" | "--absolute-git-dir" => shown(&self.own),
                "--git-common-dir" => shown(&self.common),
                "--git-path" => shown(&self.own.join(words.next().unwrap())),
                flag if flag.starts_with("--short=") => continue,
                "HEAD" if asked("--abbrev-ref") => {
                    let branch = self.head.strip_prefix("refs/heads/");
                    branch.unwrap_or("HEAD").to_owned()
                }
                rev => match self.object(rev) {
                    Some(mut id) => {
                        id.truncate(short);
                        id
                    }
                    None if quiet => return fails(1),
                    None if asked("--verify") || short < 40 => {
                        return refused(128, "fatal: Needed a single revision")
                    }
                    None => {
                        let why = "fatal: ambiguous argument";
                        return Said {
                            out: rev.to_owned(),
                            ..refused(128, why)
                        };
                    }
                },
            });
        }
        said(out.join("\n"))
    }

    // The id of what `rev` names: a commit, a commit's tree (`^{tree}`), or a file or a directory (`<rev>:<path>`).
    fn object(&self, rev: &str) -> Option<String> {
        if let Some((of, path)) = rev.split_once(':') {
            let file = self.blob(rev).map(|text| blob_id(&text));
            let dir = || match path {
                "" => self.files_of(of).map(|tree| tree_id(&tree)),
                _ => self.files_of(of).and_then(|tree| dir_id(&tree, path)),
            };
            return file.or_else(dir);
        }
        if rev.ends_with("^{tree}") {
            return self.files_of(rev).map(|t| tree_id(&t));
        }
        // a ref on a tag of its own, or on a file, names that and not a commit
        let other = |id: &&String| self.tagged.contains_key(*id) || self.files.contains_key(*id);
        let other = self.ref_of(rev).filter(other).cloned();
        other.or_else(|| self.commit_of(rev).map(|c| c.id.clone()))
    }

    // The two trees a `diff` compares: HEAD and the index, the index and the disk, a revision and the disk, or two revisions.
    fn sides(&self, from: &str, w: &Words) -> Option<(Cow<'_, Tree>, Cow<'_, Tree>)> {
        let tree = |rev: &str| self.files_at(from, rev);
        let index = Cow::Borrowed(&self.index);
        Some(match w.free[..] {
            [] if w.has("--cached") => (Cow::Owned(self.head_tree()), index),
            [rev] if w.has("--cached") => (tree(rev)?, index),
            [] => (index, Cow::Owned(self.tracked())),
            [range] if range.contains("...") => {
                let (a, b) = range.split_once("...")?;
                let (a, b) = (self.commit_of(a)?, self.commit_of(b)?);
                let base = &self.shared(a, b)?.tree;
                (Cow::Borrowed(base), Cow::Borrowed(&b.tree))
            }
            [range] if range.contains("..") => {
                let (a, b) = range.split_once("..")?;
                (tree(a)?, tree(b)?)
            }
            [rev] => (tree(rev)?, Cow::Owned(self.tracked())),
            [a, b, ..] => (tree(a)?, tree(b)?),
        })
    }

    // `diff <blob> <blob>`: the patch from one text to the other, each named by its id; none where the two are not blobs' ids.
    fn blobs(&self, w: &Words) -> Option<String> {
        let [old, path] = w.free[..] else {
            return None;
        };
        // two commits, which most askers name: neither is looked for among the texts, whose every id that costs
        if self.commits.iter().any(|c| c.id == old) {
            return None;
        }
        let text = |id: &str| self.text_of(id).filter(|_| !id.contains(':'));
        let (was, now) = (text(old)?, text(path)?);
        let plain = |f: &&str| f.starts_with("-U") || f.starts_with("--no-");
        assert!(w.flags.iter().all(plain), "two blobs compared so");
        if was == now {
            return Some(String::new());
        }
        let c = Change {
            how: 'M',
            old: old.to_owned(),
            path: path.to_owned(),
        };
        let one = |id: &str, text| Tree::from([(id.to_owned(), text)]);
        let (a, b) = (one(old, was), one(path, now));
        let patch = patch(&c, &a, &b, about(w));
        Some(patch.trim_end_matches('\n').to_owned())
    }

    pub fn diff(&self, from: &str, w: &Words) -> Said {
        if w.has("--diff-filter=U") {
            return listed(w, &self.stages.keys().cloned().collect::<Vec<_>>());
        }
        if let Some(patch) = self.blobs(w) {
            return said(patch);
        }
        // the index against a commit names an unmerged path `U`, and no text of it is known here
        let named = ["--name-only", "--name-status", "--quiet"];
        let named = named.iter().any(|f| w.has(f));
        // against a commit alone, an unmerged path is asked of its file on disk, as any other is
        let revs = !w.free.is_empty() && !w.has("--cached");
        if !revs && !(w.has("--cached") && named) {
            self.settled("diff");
        }
        let sides = self.sides(from, w).zip(self.specs(from, &w.paths));
        let Some(((a, b), specs)) = sides else {
            return refused(128, "fatal: bad revision");
        };
        let (mut a, b) = (limited(&a, &specs), limited(&b, &specs));
        let unmerged: Vec<String> = self.stages.keys().filter(|_| !revs).cloned().collect();
        if !unmerged.is_empty() {
            a.to_mut().retain(|p, _| !unmerged.contains(p));
        }
        let mut found = changes(&a, &b, !w.has("--no-renames"));
        found.extend(
            unmerged
                .iter()
                .filter(|p| specs.is_empty() || under(&specs, p))
                .map(|p| Change {
                    how: 'U',
                    old: p.clone(),
                    path: p.clone(),
                }),
        );
        found.sort_by(|x, y| x.path.cmp(&y.path));
        let mut flags = w.flags.iter();
        if let Some(letters) = flags.find_map(|f| f.strip_prefix("--diff-filter=")) {
            found.retain(|c| letters.contains(c.how));
        }
        // the files where a line that came or went holds the text
        if let Some(asked) = w.flags.iter().find_map(|f| f.strip_prefix("-G")) {
            let turned = |l: &str| l.starts_with(['+', '-']) && l[1..].contains(asked);
            found.retain(|c| {
                let text = |t: Option<&String>| t.cloned().unwrap_or_default();
                let (was, now) = (text(a.get(&c.old)), text(b.get(&c.path)));
                hunks(&was, &now, 0).lines().any(turned)
            });
        }
        // the files that differ past their spaces and blank lines, asked with `--quiet` alone
        let blind = ["-w", "--ignore-blank-lines"].map(|f| w.has(f));
        let known = blind == [false; 2] || (blind == [true; 2] && w.has("--quiet"));
        assert!(known, "the test's git in memory passes over no such spaces");
        if blind[0] {
            let words = |t: &str| -> Vec<String> {
                let bare = t.lines().map(|l| l.split_whitespace().collect::<String>());
                bare.filter(|l| !l.is_empty()).collect()
            };
            found.retain(|c| c.how != 'M' || words(&a[&c.old]) != words(&b[&c.path]));
        }
        // a raw row of the files on disk, and a renamed file's, are not known here
        let known = !w.has("--raw") || (w.free.len() == 2 && w.has("--no-renames"));
        assert!(known, "the test's git in memory shows no such row");
        if w.has("--quiet") {
            return fails(i32::from(!found.is_empty()));
        }
        if w.has("--shortstat") {
            return said(summed(&found, &a, &b));
        }
        if w.has("--stat") {
            return said(stat(&found, &a, &b));
        }
        let each: Vec<String> = found
            .iter()
            .map(|c| {
                let listed = ["--name-only", "--numstat", "--name-status", "--raw"];
                if listed.iter().any(|l| w.has(l)) {
                    super::list::row(c, w, &a, &b)
                } else {
                    patch(c, &a, &b, about(w))
                }
            })
            .collect();
        listed(w, &each)
    }

    // `show --format=<form> <rev>..`, with `--first-parent` where a merge is named: each commit in that form, then its change of its first
    // parent, as `diff` prints it, under the paths named.
    pub fn show_change(&self, from: &str, w: &Words) -> Said {
        let mut out = String::new();
        for rev in &w.free {
            let Some(c) = self.commit_of(rev) else {
                return refused(128, format!("fatal: bad object {rev}"));
            };
            out += &self.shown_change(from, w, c);
        }
        said(out)
    }

    // One commit's part of [`Repo::show_change`].
    fn shown_change(&self, from: &str, w: &Words, c: &Commit) -> String {
        let format = w.flags.iter().find_map(|f| f.strip_prefix("--format="));
        let known = w.has("--first-parent") || c.parents.len() < 2;
        let format = format.filter(|_| known);
        let format = format.expect("the test's git in memory shows no such patch");
        let was = self.before(c);
        let specs = self.specs(from, &w.paths).unwrap();
        let mut found = changes(&was, &c.tree, !w.has("--no-renames"));
        found.retain(|f| specs.is_empty() || under(&specs, &f.path));
        let each = found.iter().map(|f| patch(f, &was, &c.tree, about(w)));
        let head = match format {
            "" => String::new(),
            f if found.is_empty() => formatted(f, c, "t") + "\n",
            f => formatted(f, c, "t") + "\n\n",
        };
        head + &each.collect::<String>()
    }

    // The files of `c`'s first parent; none where it has no parent.
    pub fn before(&self, c: &Commit) -> Tree {
        let parent = c.parents.first().and_then(|p| self.commit_of(p));
        parent.map_or_else(Tree::new, |p| p.tree.clone())
    }

    // `ls-files`, each tracked file - with `-s`, its blob too; with `--debug -z`, the times and size the index holds of it, which here are
    // the zeros git gives a file it has not looked at, no time being kept; with `--modified`, those edited or gone from the disk - or
    // `ls-files --others`, each untracked one, but with `--exclude-standard` none git ignores, or with `-co` those and then the tracked;
    // the ones under the paths named, or the directory asked from, each as it is named there, or with
    // `--full-name` from the top.
    pub fn ls_files(&self, from: &str, w: &Words) -> Said {
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let Some(mut specs) = self.specs(from, &words) else {
            return fails(128);
        };
        if specs.is_empty() {
            specs.push(from.to_owned());
        }
        // named from the top, else from the directory asked in
        let from = if w.has("--full-name") { "" } else { from };
        if w.has("-u") || w.has("--unmerged") {
            let mut each = Vec::new();
            for (path, stages) in self.stages.iter().filter(|(p, _)| under(&specs, p)) {
                let path = relative(from, path);
                let path = printed(w, &path);
                let held = stages.iter().zip(1..);
                each.extend(held.filter_map(|(text, n)| {
                    Some(format!("100644 {} {n}\t{path}", blob_id(text.as_ref()?)))
                }));
            }
            return listed(w, &each);
        }
        for flag in ["-s", "-v"].into_iter().filter(|f| w.has(f)) {
            self.settled(flag);
        }
        let (both, others) = (
            w.has("-co") || w.has("-coz"),
            w.has("--others") || w.has("-o"),
        );
        let mut each: Vec<String> = Vec::new();
        if both || others {
            // named alone, so no text is read
            let work = if w.has("--exclude-standard") {
                self.work_with(&|_| false)
            } else {
                self.on_disk_with(&|_| false)
            };
            each.extend(self.untracked(&work, &[], true));
        }
        if !others {
            // an unmerged path is named once a side
            let sides = self.stages.iter();
            let sides = sides.flat_map(|(p, s)| s.iter().flatten().map(move |_| p));
            let mut held: Vec<&String> = self.index.keys().chain(sides).collect();
            held.sort();
            each.extend(held.into_iter().cloned());
        }
        if w.has("--modified") {
            self.settled("ls-files --modified");
            let work = self.tracked();
            each.retain(|p| work.get(p) != self.index.get(p));
        }
        each.retain(|p| under(&specs, p));
        // each path asked must name a file of the list, which is said all the same
        let unmatched = |s: &String| !each.iter().any(|p| under(std::slice::from_ref(s), p));
        let code = i32::from(w.has("--error-unmatch") && specs.iter().any(unmatched));
        let named = |p: &String| {
            let name = relative(from, p);
            let name = printed(w, &name);
            if w.has("-s") {
                format!("100644 {} 0\t{name}", blob_id(&self.index[p]))
            } else if w.has("-v") {
                format!("{} {name}", self.marked.get(p).unwrap_or(&'H'))
            } else {
                name.into_owned()
            }
        };
        let each: Vec<_> = each.iter().map(named).collect();
        if w.has("--debug") {
            assert!(w.has("-z"), "ls-files --debug is known with -z alone");
            return said(
                each.iter()
                    .map(|e| format!("{e}\0{UNSEEN}"))
                    .collect::<String>(),
            );
        }
        Said {
            code,
            ..listed(w, &each)
        }
    }

    // The untracked files, a directory that holds no tracked file named once for all of its own, unless each is asked for or the
    // paths asked lie inside it.
    fn untracked(&self, work: &Tree, specs: &[String], each: bool) -> BTreeSet<String> {
        let new = work.keys().filter(|p| !self.holds(p));
        new.map(|p| {
            let dirs = p.match_indices('/').map(|(i, _)| &p[..=i]);
            let whole = |d: &&str| specs.is_empty() || under(specs, d.trim_end_matches('/'));
            let held = |d: &&str| self.index.keys().any(|k| k.starts_with(*d));
            let mut bare = dirs.filter(|d| whole(d) && !held(d));
            bare.next().filter(|_| !each).unwrap_or(p).to_owned()
        })
        .collect()
    }

    // Stops the test where a path is unmerged, which `what` would word in a way not known here.
    fn settled(&self, what: &str) {
        let left: Vec<&String> = self.stages.keys().collect();
        assert!(left.is_empty(), "{what}: unmerged {left:?}");
    }

    pub fn status(&self, from: &str, w: &Words) -> Said {
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let Some(specs) = self.specs(from, &words) else {
            return fails(128);
        };
        let taken = |p: &str| specs.is_empty() || under(&specs, p);
        // an untracked file is named and never compared
        let mut work = self.work_with(&|p| taken(p) && self.index.contains_key(p));
        work.retain(|p, _| taken(p));
        let (mut head, mut index) = (self.head_tree(), self.index.clone());
        head.retain(|p, _| taken(p));
        index.retain(|p, _| taken(p));
        let mut rows: std::collections::BTreeMap<String, (char, char, String)> =
            changes(&head, &index, true)
                .into_iter()
                .flat_map(|c| match c.how {
                    'R' if w.has("--no-renames") => vec![
                        (c.old.clone(), ('D', ' ', c.old)),
                        (c.path.clone(), ('A', ' ', c.path)),
                    ],
                    how => vec![(c.path, (how, ' ', c.old))],
                })
                .collect();
        for (p, text) in &index {
            let disk = match work.get(p) {
                Some(now) if now == text => continue,
                Some(_) => 'M',
                None => 'D',
            };
            rows.entry(p.clone()).or_insert((' ', ' ', p.clone())).1 = disk;
        }
        for (path, stages) in self.stages.iter().filter(|(p, _)| taken(p)) {
            let (ours, theirs) = match stages.each_ref().map(Option::is_some) {
                [true, true, true] => ('U', 'U'),
                [false, true, true] => ('A', 'A'),
                [true, false, true] => ('D', 'U'),
                [true, true, false] => ('U', 'D'),
                [_, true, _] => ('A', 'U'),
                [_, _, true] => ('U', 'A'),
                _ => ('D', 'D'),
            };
            rows.insert(path.clone(), (ours, theirs, path.clone()));
        }
        let mut each = Vec::new();
        for (path, (staged, disk, old)) in rows {
            let (path, old) = (in_status(w, &path), in_status(w, &old));
            // with -z the name it had follows as a word of its own
            each.push(match staged {
                'R' if w.has("-z") => format!("R{disk} {path}\0{old}"),
                'R' => format!("R{disk} {old} -> {path}"),
                _ => format!("{staged}{disk} {path}"),
            });
        }
        if !w.has("--untracked-files=no") {
            let whole = w.has("--untracked-files=all") || w.has("-uall");
            let mut new = self.untracked(&work, &specs, whole);
            // a repository below with no commit is named as a directory, where no directory over it is
            let mut bare = self.bare_below();
            bare.retain(|p| taken(p));
            let mut bare: Vec<String> = bare.iter().map(|p| format!("{p}/")).collect();
            bare.retain(|p| !new.iter().any(|n| n.ends_with('/') && p.starts_with(n)));
            new.extend(bare);
            each.extend(new.iter().map(|path| format!("?? {}", in_status(w, path))));
        }
        listed(w, &each)
    }

    pub fn show(&self, spec: &str) -> Said {
        let none = || refused(128, format!("fatal: path '{spec}' does not exist"));
        self.blob(spec).map_or_else(none, said)
    }

    // Whether `<rev>:<path>`, the revision a commit or a tree, is a directory.
    fn is_dir(&self, spec: &str) -> bool {
        spec.contains(':') && self.files_of(spec).is_some()
    }

    // `cat-file --batch`'s answer to `asks`, a `<rev>:<path>` a line. Of a directory only that it is one is told, not its listing.
    pub fn batch(&self, from: &str, asks: &str) -> String {
        let mut out = String::new();
        for ask in asks.lines() {
            let named = &*self.here(from, ask);
            let _ = match self.text_of(named) {
                Some(text) => writeln!(out, "{} blob {}\n{text}", blob_id(&text), text.len()),
                None if self.is_dir(named) => writeln!(out, "{} tree 0\n", blob_id("")),
                None => writeln!(out, "{ask} missing"),
            };
        }
        out
    }

    // `cat-file --batch-check`'s answer to `asks`, each a file at a commit.
    pub fn batch_sizes(&self, from: &str, asks: &str) -> String {
        let told = |ask: &str| match self.blob(&self.here(from, ask)) {
            Some(text) => format!("{} blob {}\n", blob_id(&text), text.len()),
            None => format!("{ask} missing\n"),
        };
        asks.lines().map(told).collect()
    }

    // `cat-file --batch-check=%(objectname) %(objecttype)`'s answer to `asks`, each a commit or a file at one; the name alone where the
    // kind is not asked for (`kinds`).
    pub fn batch_check(&self, from: &str, asks: &str, kinds: bool) -> String {
        let kind = |k: &'static str| if kinds { k } else { "" };
        let told = |ask: &str| {
            let file = self
                .blob(&self.here(from, ask))
                .map(|t| format!("{}{}\n", blob_id(&t), kind(" blob")));
            let commit = || Some(format!("{}{}\n", self.commit_of(ask)?.id, kind(" commit")));
            let found = file.or_else(commit);
            found.unwrap_or_else(|| format!("{ask} missing\n"))
        };
        asks.lines().map(told).collect()
    }

    // `log --no-walk` in a hand-in's reader's words: each commit named, HEAD where none is, with its message; one not there passed over.
    pub fn messages(&self, w: &Words) -> Said {
        let named = if w.free.is_empty() {
            &["HEAD"][..]
        } else {
            &w.free
        };
        let held: Vec<&Commit> = named.iter().filter_map(|r| self.commit_of(r)).collect();
        if held.is_empty() && w.free.is_empty() {
            return fails(128);
        }
        let each = held
            .iter()
            .map(|c| format!("{}\0{}\n\x1e\n", c.id, c.message));
        said(each.collect::<String>())
    }

    // `log --no-walk=unsorted --ignore-missing --stdin`: each commit named, once, in the order named; one not there passed over.
    pub fn each_named(&self, w: &Words) -> Said {
        let format = w.flags.iter().find_map(|f| f.strip_prefix("--format="));
        let mut each: Vec<&Commit> = Vec::new();
        for c in w.free.iter().filter_map(|r| self.commit_of(r)) {
            if !each.iter().any(|e| e.id == c.id) {
                each.push(c);
            }
        }
        let rows = each.iter().map(|c| formatted(format.unwrap(), c, "t"));
        said(rows.collect::<Vec<_>>().join("\n"))
    }

    pub fn cat_file(&self, w: &Words) -> Said {
        if let ["blob", id] = w.free[..] {
            let text = self.text_of(id);
            return text.map_or_else(|| refused(128, format!("fatal: bad file {id}")), said);
        }
        let named = w.free[0];
        let text = self.blob(named);
        if w.has("-p") {
            // a file's text, by where it stands or by its id
            return text.map_or_else(|| self.cat_file(&Words::of(&["blob", named])), said);
        }
        let tree = self.is_dir(named) || self.written.contains_key(named);
        let dir = || tree.then_some("tree");
        let commit = || self.commit_of(named).map(|_| "commit");
        let text = text.or_else(|| self.files.get(named).cloned());
        let kind = text.as_ref().map(|_| "blob").or_else(dir);
        let Some(kind) = kind.or_else(commit) else {
            return refused(128, format!("fatal: Not a valid object name {named}"));
        };
        if w.has("-t") {
            return said(kind);
        }
        if w.has("-s") {
            assert!(text.is_some(), "the test's git in memory sizes no {kind}");
            return said(text.unwrap().len().to_string());
        }
        fails(0)
    }

    // `ls-tree` of a revision, or of a directory at one (`<rev>:<dir>`), whose files are named from there. Its paths are read, and what
    // it lists named, from the directory `from`, which alone is listed where none is named; with `--full-tree` from the top.
    pub fn ls_tree(&self, from: &str, w: &Words) -> Said {
        let from = if w.has("--full-tree") { "" } else { from };
        let (rev, dir) = w.free[0].split_once(':').unwrap_or((w.free[0], ""));
        let from_dir = |tree: Cow<'_, Tree>| -> Tree {
            let held = tree.iter();
            let held = held.filter_map(|(p, text)| {
                let name = p.strip_prefix(dir)?.strip_prefix('/')?;
                Some((name.to_owned(), text.clone()))
            });
            held.collect()
        };
        let tree = match self.files_of(rev) {
            Some(tree) if !dir.is_empty() => Some(Cow::Owned(from_dir(tree))),
            tree => tree,
        };
        let Some(tree) = tree.filter(|t| dir.is_empty() || !t.is_empty()) else {
            let why = format!("fatal: Not a valid object name {}", w.free[0]);
            return refused(128, why);
        };
        let mut words: Vec<&str> = w.free[1..].iter().chain(&w.paths).copied().collect();
        if words.is_empty() {
            words.push(".");
        }
        let Some(specs) = self.specs(from, &words) else {
            return refused(128, "fatal: a path is outside repository");
        };
        // a directory written with a last `/`, or as `.` or `..`, is one whose files are asked for
        let inside = |d: &str| matches!(d.rsplit('/').next(), Some("" | "." | ".."));
        let asked = words.iter().zip(&specs);
        let asked = asked.map(|(d, s)| format!("{s}{}", if inside(d) { "/" } else { "" }));
        let asked: Vec<String> = asked.collect();
        // each entry by its name, with a file's text and none for a directory
        let mut found: BTreeMap<&str, Option<&String>> = BTreeMap::new();
        // each directory gone down into is an entry too with -t, and with -d -r
        assert!(!w.has("-t") || (w.has("-r") && w.has("--name-only")));
        let every = w.has("-t") || (w.has("-d") && w.has("-r"));
        for (path, text) in tree.iter().filter(|(p, _)| under(&specs, p)) {
            let through = path.match_indices('/').filter(|_| every);
            found.extend(through.map(|(at, _)| (&path[..at], None)));
            // without -r, `specs/` lists what stands in the directory, not what stands below it
            let cut = Some(shown(&asked, path)).filter(|_| !w.has("-r"));
            let name = cut.unwrap_or(path);
            found.insert(name, (name == path).then_some(text));
        }
        // the directories alone
        found.retain(|_, text| text.is_none() || !w.has("-d"));
        let end = if w.has("-z") { '\0' } else { '\n' };
        let mut all = String::new();
        // git sorts a directory as if its name ended in a slash
        let mut found: Vec<_> = found.into_iter().collect();
        found.sort_by_key(|(name, text)| format!("{name}{}", text.map_or("/", |_| "")));
        for (name, text) in found {
            all += &match text {
                _ if w.has("--name-only") => String::new(),
                None => format!("040000 tree {}\t", dir_id(&tree, name).unwrap()),
                Some(text) => format!("100644 blob {}\t", blob_id(text)),
            };
            all += &printed(w, &relative(from, name));
            all.push(end);
        }
        said(all)
    }

    // `hash-object --stdin-paths`: each path's id, a line; none where one of them is not there.
    pub fn hash_each(&self, from: &str, paths: &str) -> Said {
        let ids: Vec<Said> = paths.lines().map(|p| self.hash_object(from, p)).collect();
        if ids.iter().any(|s| !s.ok()) {
            return fails(128);
        }
        said(
            ids.iter()
                .map(|s| format!("{}\n", s.out))
                .collect::<String>(),
        )
    }

    pub fn hash_object(&self, from: &str, path: &str) -> Said {
        let held = self
            .spec(from, path)
            .and_then(|p| std::fs::read(self.top.join(p)).ok());
        held.map_or_else(|| fails(128), |b| said(bytes_id(&b)))
    }
}
