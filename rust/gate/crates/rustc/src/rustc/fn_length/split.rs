// A FUNCTION REFUSED AS TOO LONG IS SPLIT BY ITS STEPS, NOT TRIMMED TO JUST UNDER THE BAR. Moving a few lines out would satisfy the
// bar and leave the function as hard to read as it was, so a function refused once passes again only at [`LOWER`] lines or fewer, or
// with a reason stated above it ([`ONE_STEP`]), as does each function split from it.
//
// WHERE THE REFUSAL IS REMEMBERED, two places read as one:
// - the tree's own file ([`FILE`], under its git directory's `rust-checks/`), where each refusal of `rust fn-length` writes the
//   function's file, name and body. It is the hold's: a pool tree goes from task to task, so the file names the task and the time of
//   its handout ([`hold_of`]) and one written under another hold is read as empty.
// - the text the tree started from: a function past clippy's bar there, under no allowance, is one the lane's lint refuses. This is how
//   a fix-up builder's tree, handed out at the red batch, knows what the lane refused in a tree of its own, with nothing carried over.
//
// WHICH FUNCTION IS SPLIT FROM A REFUSED ONE: one that did not stand under its name in its file where the tree started, and more than
// half of whose lines (those holding a letter or a digit) are lines of the refused body. Label: the algorithmically easier route, a
// comparison of lines: a piece rewritten as it moved is missed, and a new function copied from a refused one is taken for its piece.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_gate_core::record::repo::cat_blobs;
use serde_json::{json, Value};

use super::{functions, Fun, BAR};

// The lines a function refused once, and each one split from it, may hold. A GUESS knob: function lengths do not bunch just under
// clippy's bar, so the lengths in the tree suggest no value of their own.
// PROCESS: FUNCTION_SPLIT_BY_STEPS.lower_bar_once_refused
pub(in crate::rustc) const LOWER: usize = 70;

// What states, directly above a function, why it is truly one step.
// PROCESS: FUNCTION_SPLIT_BY_STEPS.one_step_reason
pub(super) const ONE_STEP: &str = "// ONE STEP:";

// What a refusal tells its reader to do, the lint's and this check's.
// PROCESS: FUNCTION_SPLIT_BY_STEPS.split_by_steps
pub(in crate::rustc) const HOW: &str =
    "name its steps and give each its own function; do not trim it to just under the bar";

// The file of the refusals, under the tree's git directory.
// PROCESS: FUNCTION_SPLIT_BY_STEPS.refusal_remembered
const FILE: &str = "rust-checks/fn-refused.json";

// A function refused as too long: its file, its name, and its body's lines as they stood at each refusal.
#[derive(Debug, Clone)]
pub(super) struct Refused {
    path: String,
    name: String,
    body: BTreeSet<String>,
}

// The lines of a body that say something, their indent off: those holding a letter or a digit.
fn telling(body: &str) -> Vec<&str> {
    body.lines()
        .map(str::trim)
        .filter(|l| l.contains(char::is_alphanumeric))
        .collect()
}

impl Refused {
    fn of(path: &str, f: &Fun) -> Self {
        Self {
            path: path.to_owned(),
            name: f.name.clone(),
            body: telling(&f.body).into_iter().map(str::to_owned).collect(),
        }
    }

    fn is(&self, path: &str, f: &Fun) -> bool {
        self.path == path && self.name == f.name
    }

    fn gave(&self, f: &Fun) -> bool {
        let lines = telling(&f.body);
        let theirs = lines.iter().filter(|l| self.body.contains(**l)).count();
        theirs * 2 > lines.len()
    }
}

// What the tree remembers, and where it writes it.
pub(in crate::rustc) struct Memory {
    at: PathBuf,
    hold: String,
    refused: Vec<Refused>,
    // each function of the changed files where the tree started, by its file and its name
    stood: BTreeSet<(String, String)>,
}

// Whose the tree is now: its task and the time of its handout, none for a tree no builder holds.
pub(super) fn hold_of(root: &Path) -> Option<String> {
    let common = karo_gate_core::codeid::common_git_dir(root)?;
    karo_text::builder_pool::read(&common)
        .into_iter()
        .find(|t| t.tree == root && !t.tasks.is_empty())
        .map(|t| format!("{} {} {}", t.feature, t.tasks.join(","), t.since))
}

// The refusals the file `at` holds for `hold`.
fn kept(at: &Path, hold: &str) -> Vec<Refused> {
    let text = std::fs::read_to_string(at).unwrap_or_default();
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let word = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let of_hold = value["hold"] == hold;
    let rows = value["refused"].as_array().filter(|_| of_hold);
    rows.into_iter()
        .flatten()
        .map(|r| Refused {
            path: word(&r["path"]),
            name: word(&r["name"]),
            body: r["body"]
                .as_array()
                .into_iter()
                .flatten()
                .map(word)
                .collect(),
        })
        .collect()
}

impl Memory {
    // What the tree `root`, started at `base`, remembers: its own file's refusals, and the functions past clippy's bar in the files
    // its change touches as they stood at `base`. A tree no builder holds keeps its file by `base`.
    pub(super) fn read(root: &Path, base: &str) -> Self {
        let git_dir = karo_gate_core::plan::git_line(root, &["rev-parse", "--absolute-git-dir"]);
        let at = Path::new(&git_dir).join(FILE);
        let hold = hold_of(root).unwrap_or_else(|| base.to_owned());
        let mut refused = kept(&at, &hold);
        let mut stood = BTreeSet::new();
        let moved = [
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            base,
            "--",
            "*.rs",
        ];
        let paths = crate::rustc::kept::git_z(root, &moved);
        // read by one git: a tree that merged can have moved thousands of files
        let then: Vec<String> = paths.iter().map(|path| format!("{base}:{path}")).collect();
        for (path, text) in paths.into_iter().zip(cat_blobs(root, &then)) {
            for f in functions(&text) {
                if f.lines > BAR && !refused.iter().any(|r| r.is(&path, &f)) {
                    refused.push(Refused::of(&path, &f));
                }
                stood.insert((path.clone(), f.name));
            }
        }
        Self {
            at,
            hold,
            refused,
            stood,
        }
    }

    // The name of the refused function `f` of `path` is, or was split from; none where it is neither.
    // PROCESS: FUNCTION_SPLIT_BY_STEPS.pieces_held_too
    pub(super) fn origin(&self, path: &str, f: &Fun) -> Option<&str> {
        let itself = self.refused.iter().find(|r| r.is(path, f));
        let stood = self.stood.contains(&(path.to_owned(), f.name.clone()));
        itself
            .or_else(|| self.refused.iter().find(|r| !stood && r.gave(f)))
            .map(|r| r.name.as_str())
    }

    // `f` of `path` refused now: its body joined to what is remembered of it.
    pub(super) fn add(&mut self, path: &str, f: &Fun) {
        let now = Refused::of(path, f);
        match self.refused.iter_mut().find(|r| r.is(path, f)) {
            Some(r) => r.body.extend(now.body),
            None => self.refused.push(now),
        }
    }

    // The refusals written to the tree's file.
    //
    // # Errors
    // The file cannot be written.
    pub(super) fn keep(&self) -> std::io::Result<()> {
        let rows: Vec<Value> = self
            .refused
            .iter()
            .map(|r| json!({"path": r.path, "name": r.name, "body": r.body}))
            .collect();
        std::fs::create_dir_all(self.at.parent().unwrap_or(Path::new("")))?;
        std::fs::write(
            &self.at,
            json!({"hold": self.hold, "refused": rows}).to_string(),
        )
    }
}
