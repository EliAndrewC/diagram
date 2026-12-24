// The git objects a rewritten commit is made of, read and written in the object store alone, by an index of its own: no work tree, no
// index of the repository's and no ref moves.

use std::path::Path;
use std::process::{Command, Stdio};

use l7r_base::tempdir::TempDir;

use super::Sides;

// A file of a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Entry {
    pub mode: String,
    pub blob: String,
}

pub(super) struct Store<'a> {
    root: &'a Path,
    // where the index stands, and what a git command reads on its stdin
    dir: TempDir,
}

const NO_BLOB: &str = "0000000000000000000000000000000000000000";

impl<'a> Store<'a> {
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            dir: TempDir::new("l7r-relaid"),
        }
    }

    // `git <args>` on the store's own index, `input` on its stdin: its stdout.
    fn git(&self, args: &[&str], input: &[u8]) -> Result<Vec<u8>, String> {
        let said = |e: std::io::Error| format!("git {}: {e}", args[0]);
        let at = self.dir.path().join("stdin");
        std::fs::write(&at, input).map_err(said)?;
        let stdin = std::fs::File::open(&at).map_err(said)?;
        // not `spawn::output`, which gives its command no stdin; the input is a file, so a long one blocks nothing
        let child = l7r_gate_core::spawn::spawn(
            Command::new("git")
                .arg("-C")
                .arg(self.root)
                .env("GIT_INDEX_FILE", self.dir.path().join("index"))
                .args(args)
                .stdin(Stdio::from(stdin))
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()),
        );
        let out = child
            .and_then(std::process::Child::wait_with_output)
            .map_err(said)?;
        if out.status.success() {
            return Ok(out.stdout);
        }
        let why = String::from_utf8_lossy(&out.stderr);
        Err(format!("git {} failed: {}", args.join(" "), why.trim()))
    }

    // [`Self::git`]'s one line.
    pub fn line(&self, args: &[&str]) -> Result<String, String> {
        self.made(args, b"")
    }

    fn made(&self, args: &[&str], input: &[u8]) -> Result<String, String> {
        let out = self.git(args, input)?;
        Ok(String::from_utf8_lossy(&out).trim().to_owned())
    }

    // The text of `blob`; none where it is no text.
    pub fn blob(&self, blob: &str) -> Option<String> {
        String::from_utf8(self.git(&["cat-file", "blob", blob], b"").ok()?).ok()
    }

    // The text of `path` as `rev` holds it; none where it holds none.
    pub fn text(&self, rev: &str, path: &str) -> Option<String> {
        self.blob(&format!("{rev}:{path}"))
    }

    // A file of `text`.
    pub fn entry(&self, mode: &str, text: &str) -> Result<Entry, String> {
        Ok(Entry {
            mode: mode.to_owned(),
            blob: self.made(&["hash-object", "-w", "--stdin"], text.as_bytes())?,
        })
    }

    // Each path that differs between `before` and `after`, as each has it.
    pub fn changes(&self, before: &str, after: &str) -> Result<Vec<(String, Sides)>, String> {
        let ask = [
            "diff-tree",
            "-r",
            "-z",
            "--no-renames",
            "--no-abbrev",
            before,
            after,
        ];
        let out = self.git(&ask, b"")?;
        let out = String::from_utf8_lossy(&out).into_owned();
        let words: Vec<&str> = out.split('\0').collect();
        // `:<mode> <mode> <blob> <blob> <status>`, then the path
        let sides = words.chunks_exact(2).map(|pair| {
            let said: Vec<&str> = pair[0].trim_start_matches(':').split(' ').collect();
            let side = |n: usize| {
                (said[n + 2] != NO_BLOB).then(|| Entry {
                    mode: said[n].to_owned(),
                    blob: said[n + 2].to_owned(),
                })
            };
            (pair[1].to_owned(), [side(0), side(1)])
        });
        Ok(sides.collect())
    }

    // The tree of `before` with the `specs/` of `tip` in place of its own.
    pub fn base(&self, before: &str, tip: &str) -> Result<String, String> {
        let specs = self.line(&["rev-parse", &format!("{tip}:specs")])?;
        let mut all = self.git(&["ls-tree", "-z", before], b"")?;
        let own = b"\tspecs";
        let mut kept: Vec<&[u8]> = all.split(|b| *b == 0).collect();
        kept.retain(|line| !line.is_empty() && !line.ends_with(own));
        let specs = format!("040000 tree {specs}\tspecs");
        kept.push(specs.as_bytes());
        let mut lines = kept.join(&0);
        lines.push(0);
        all = lines;
        self.made(&["mktree", "-z"], &all)
    }

    // The tree `base` with `puts` written in it, a path of no entry taken out.
    pub fn tree(&self, base: &str, puts: &[(String, Option<Entry>)]) -> Result<String, String> {
        self.git(&["read-tree", base], b"")?;
        let lines: String = puts
            .iter()
            .map(|(path, entry)| match entry {
                Some(e) => format!("{} {}\t{path}\0", e.mode, e.blob),
                None => format!("0 {NO_BLOB}\t{path}\0"),
            })
            .collect();
        self.git(&["update-index", "-z", "--index-info"], lines.as_bytes())?;
        self.line(&["write-tree"])
    }

    // The commit `sha` again with the tree `tree` and the one parent `parent`: its author, its times and its message its own, or
    // `message`. A signature is left out, since it signs the commit as it was.
    pub fn commit(
        &self,
        sha: &str,
        tree: &str,
        parent: &str,
        message: Option<&str>,
    ) -> Result<String, String> {
        let raw = self.git(&["cat-file", "commit", sha], b"")?;
        let end = raw.windows(2).position(|w| w == b"\n\n");
        let (head, said) = raw.split_at(end.map_or(raw.len(), |at| at + 1));
        let mut out = format!("tree {tree}\nparent {parent}\n").into_bytes();
        for line in head.split_inclusive(|b| *b == b'\n') {
            let kept: [&[u8]; 3] = [b"author ", b"committer ", b"encoding "];
            if kept.iter().any(|k| line.starts_with(k)) {
                out.extend(line);
            }
        }
        match message {
            Some(message) => {
                out.push(b'\n');
                out.extend(message.as_bytes());
            }
            None => out.extend(said),
        }
        self.made(&["hash-object", "-t", "commit", "-w", "--stdin"], &out)
    }
}
