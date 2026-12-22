// A COMMENT-ONLY CHANGE COMPILES NOTHING IN A BUILDER'S TREE (485 T58; the GM 2026-12-15: "if we're only updating comments then we
// should probably not even have the builders recompile, since that can happen at the promotion phase"). `l7r-gate rust comments
// --base <rev>` reads the tree's delta against `rev` (`changed::delta`: the diff, the work tree and the untracked files) and prints
// one line, which `make builder-checks` reads before its build steps. A held pool tree's delta is read from its own start, the
// commit the pool's registry records it taken at, in `rev`'s place (485 T69: a tree on `staging`'s tip read against develop's merge
// base took other tasks' staged work as its own):
//
// - `comments`: every change is a comment - a `.rs` file the same once its comments are taken out, doc comments (`///`, `//!`,
//   `/** */`, `/*! */`) as well as plain ones (and the whitespace between tokens read as one space), a shell, Makefile,
//   Python, TOML or YAML file's changed lines each a `#` comment (core's `comment_form::opener`, the close-out's table too, 495 T92), a `.md` file's any line, a process decision's own `docs/process/<IDENT>/ident.json` or
//   `refs.json` any line as its `.md` is (490 T67: check process-idents, which runs whatever this says, reads them; 490 T02's
//   conversion of comment lines, .md and those two ran every test of two crates), its `measurements.jsonl` too, which the same check
//   reads (495 T71: 495 T68's conversion in a light tree had to leave its line out), a saved measurement's data (`.txt`, `.tsv`, `.csv`,
//   `.json`, `.log` under `docs/process/<IDENT>/measurements/` or `docs/records/measurements/`) any line too (490 T90: 490 T81's
//   conversion saved its run's two such files and compiled and tested, 21.1 of its 31.2 minutes), its scripts (`.py`, `.sh`) there
//   too, and a change of the citation baseline that only takes rows out, `check process-idents --prune`'s (490 T95: 490 T92's
//   conversion saved two scripts and pruned one row, and 5 crates' checks ran past 10 minutes), and the records the stop point's own steps write - the claims
//   triage's, a feature's `plan-review.json` and the like (497 T73: `make claims-triage` made 495 T55's documents read as code). No
//   build, test or lint runs; the
//   correctness tier's promotion runs them as always, so a doc line clippy refuses (lane-486's r530, `doc_lazy_continuation` on a
//   `//!` line) is red there, not here (the plan review of 2026-12-15: the GM's words part no comment from another).
// - `code`: anything else, so every check runs as before. A file it cannot read or a base it cannot find is `code` too: the answer
//   that skips is given only where it is sure.
//
// The `.rs` reading is a comparison of the file's two sides with the comments taken out, never a line's look: a line opening `//`
// inside a string literal is the string's, so a lexer (core's `comment_form::strip`) tells strings, raw strings, byte strings and char literals from
// comments and lifetimes. A file whose comments open `#` is the same where its lines but its `#` comments are, in order; a `#` line after
// a line ending `\` continues a command, so it is code. What it cannot tell: a `#` line inside a shell heredoc or a
// TOML, YAML or Python string of several lines is data, read as a comment - the promotion's checks run over it all the same.

use std::path::Path;

use l7r_gate_core::comment_form::only::{more_than, work_base};

// The verb.
pub(super) const STEP: &str = "comments";

// The line the verb prints for the tree at `root` against `base`, and why on a second line.
pub(super) fn verdict(root: &Path, base: &str) -> (String, String) {
    let files = match super::changed::delta(root, "test", base).map(|d| d.0) {
        Ok(files) => files,
        Err(why) => return ("code".to_owned(), why.trim_end().to_owned()),
    };
    let from = l7r_gate_core::plan::git_line(root, &["merge-base", base, "HEAD"]);
    let code = more_than(root, &from, files.iter().map(String::as_str));
    let n = files.len();
    if code.is_empty() {
        return ("comments".to_owned(), format!("rust-checks: comments: the {n} changed file(s) change only comments, .md lines, a process decision's ident.json, refs.json and measurements.jsonl, a saved measurement's data or scripts, the claims triage's and the plan review's records or the citation baseline's pruned rows - no build, test or lint runs here; the correctness tier's promotion runs them (485 T58)"));
    }
    let shown: Vec<&str> = code.iter().take(3).map(String::as_str).collect();
    let more = if code.len() > 3 { " ..." } else { "" };
    (
        "code".to_owned(),
        format!(
            "rust-checks: comments: {} of {n} changed file(s) change more than comments ({}{more}) - every check runs",
            code.len(),
            shown.join(", ")
        ),
    )
}

// The commit a held pool tree was taken at, as the pool's registry records it (`builder_pool::started`), none for a tree it
// records no start for (the coordinator's, a tree outside the pool). 485 T69: a tree started on `staging`'s tip ahead of `develop`
// read against develop's merge base counted the staged work of other tasks as its own (b1 on 2026-12-15, 15 commits past develop:
// a one-line comment edit read `code`, 22 of 56 files), so its own start is read first and `--base` stands only where none is.
// While a hand-in of it stands stopped, its HEAD, the base that hand-in put it on (`only::work_base`, shared with the hand-in; 497 T85).
pub(super) fn own_start(root: &Path) -> Option<String> {
    let common = l7r_gate_core::codeid::common_git_dir(root)?;
    work_base(&common, root)
}

// `rust comments --base <rev>`: the verdict on stdout, why on stderr; a usage error exits 2.
pub(super) fn run(root: &Path, args: &[String]) -> crate::Reply {
    let base = match args {
        [flag, rev] if flag == "--base" && !rev.trim().is_empty() => rev,
        _ => {
            return crate::Reply {
                stdout: String::new(),
                stderr: "usage: l7r-gate rust comments --base REV - prints comments or code for the tree's delta against REV's merge base (485 T58)\n".to_owned(),
                code: 2,
            }
        }
    };
    let (line, why) = verdict(root, &own_start(root).unwrap_or_else(|| base.clone()));
    crate::Reply {
        stdout: format!("{line}\n"),
        stderr: format!("{why}\n"),
        code: 0,
    }
}
