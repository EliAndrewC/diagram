// What the described repository answers of its commits' changes: the paths a commit or two trees differ in, the names a file went
// by, and which file holds a line. A take that files the clone's own commits onto `staging` asks these (`builder_tree/settled.rs`), and
// the lines a file gained and lost too, which `told/differ.rs` answers.

use std::process::Output;

use super::{ended, id_of, said, Repo};

impl Repo {
    // A question of what commits changed; none where it is no such question.
    pub(super) fn changes_asked(&self, i: usize, args: &[&str]) -> Option<Output> {
        let files = |rev: &str| self.commit(i, rev).map(|c| &self.commits[&c].files);
        let zeroed = |all: String, (_, p): &(char, String)| all + p + "\0";
        Some(match args {
            ["diff-tree", "--no-commit-id", "--no-renames", "--name-only", "-r", "-z", rev] => {
                let c = &self.commits[&self.commit(i, rev)?];
                let before = self.before(c);
                let paths = self.changed(&before, &c.files, &[]);
                said(paths.iter().fold(String::new(), zeroed))
            }
            ["diff", "--no-renames", "--name-only", "-z", from, to, "--", paths @ ..] => {
                let all = self.changed(files(from)?, files(to)?, paths);
                said(all.iter().fold(String::new(), zeroed))
            }
            ["log", "--raw", "--no-abbrev", "--format=", rev, "--", path] => {
                said(self.blobs_of(i, rev, path))
            }
            ["log", "-M", "--diff-filter=R", "--name-status", "--reverse", "--format=", rev] => {
                said(self.renames(i, rev))
            }
            ["grep", "-h", "-F", "-e", words, rev] => {
                let lines = files(rev)?.values().flat_map(|t| t.lines());
                let hits = lines.filter(|l| l.contains(words));
                let out = hits.fold(String::new(), |all, l| all + l + "\n");
                ended(i32::from(out.is_empty()), out, "")
            }
            _ => return None,
        })
    }

    // Each commit of `rev`'s history that changed `path`, newest first, by the blobs it had and has.
    fn blobs_of(&self, i: usize, rev: &str, path: &str) -> String {
        let blob = |text: Option<&String>| {
            text.map_or(("000000", "0".repeat(40)), |t| ("100644", id_of(t)))
        };
        let mut out = String::new();
        for c in self.history(self.commit(i, rev)) {
            let c = &self.commits[&c];
            let before = self.before(c);
            let (old, new) = (before.get(path), c.files.get(path));
            if old != new {
                let how = match (old, new) {
                    (None, _) => 'A',
                    (_, None) => 'D',
                    _ => 'M',
                };
                let ((was, from), (is, to)) = (blob(old), blob(new));
                out += &format!(":{was} {is} {from} {to} {how}\t{path}\n");
            }
        }
        out
    }

    // Each file moved whole in `rev`'s history, oldest first: a path dropped by the commit that adds its very text under another. Git
    // also reads a file moved and edited at once as renamed, which no test describes.
    fn renames(&self, i: usize, rev: &str) -> String {
        let mut out = String::new();
        for c in self.history(self.commit(i, rev)).iter().rev() {
            let c = &self.commits[c];
            let before = self.before(c);
            let paths = self.changed(&before, &c.files, &[]);
            let of = |letter: char| paths.iter().filter(move |(l, _)| *l == letter);
            for (_, from) in of('D') {
                if let Some((_, to)) = of('A').find(|(_, p)| c.files[p] == before[from]) {
                    out += &format!("R100\t{from}\t{to}\n");
                }
            }
        }
        out
    }
}
