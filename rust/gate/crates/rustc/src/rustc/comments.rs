// A change of comments alone compiles nothing in a builder's tree. `l7r-gate rust comments --base <rev>` reads the tree's delta against
// `rev` (`changed::delta`: the diff, the work tree and the untracked files) and prints one line, which `make builder-checks` reads before
// its build steps. For a held pool tree the delta is read from the tree's own start in place of `rev` ([`own_start`]).
//
// - `comments`: every change is a comment or a document. For each kind of file (`comment_form::only`, in the gate's core):
//   - a `.rs` file is the same once its comments are taken out, `//`, `/* */` and the doc forms alike, the white space between two tokens
//     read as one space;
//   - in a shell, Makefile, Python, TOML or YAML file, each changed line is blank or a `#` comment (core's `comment_form::opener`);
//   - a `.md` file, any line;
//   - a data file (.json, .jsonl, .txt, .tsv, .csv, .log), a page (.html), a saved output (.out, .err) or a patch (.patch, .diff) under
//     `docs/` or `specs/`, any line: a record, a generated page or a saved measurement that no
//     crate compiles in. Told by its place and never by its name, or a tree of documents would read as code for each record its own
//     checks write that no list yet names. A setting under `docs/settings/` is code, since the tools are configured by it;
//   - a script a saved measurement ran, wherever that measurement stands (`l7r_text::measurements`), any line;
//   - the citation baseline, where the change only takes rows out, as `check process-idents --prune` does.
//
//   No build, test or lint runs here. The develop-to-main promotion runs them all, so a comment that clippy refuses is red
//   there; the correctness tier tests no crate for its own comments (`changed::pick`).
// - `comments` too, in a light tree alone, where every other change only deletes (`comment_form::deletes`), writes the
//   research record or moves its data with the bytes unchanged: nothing compiles there, its hand-in asks why a deletion is safe, and promotion tests it.
// - `code`: anything else, so every check runs. A file that cannot be read, or a base that cannot be found, is `code` too: the answer
//   that skips the checks is given only where it is sure.
//
// The `.rs` reading compares the file's two sides with the comments taken out, and never judges by how a line looks: a line that opens
// with `//` inside a string literal is the string's, so a lexer (core's `comment_form::strip`) tells strings and char literals from
// comments and lifetimes. A file whose comments open with `#` is the same where its other lines are, in order; a `#` line after a line
// that ends in `\` continues a command, so it is code. What this cannot tell: a `#` line inside a shell heredoc, or in a string of
// several lines in TOML, YAML or Python, is data and is read as a comment. The promotion's checks run over it all the same.

use std::path::Path;

use l7r_gate_comments::comment_form::deletes;
use l7r_gate_comments::comment_form::only::{more_than, work_base};

// PROCESS: CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing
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
        return ("comments".to_owned(), format!("rust-checks: comments: the {n} changed file(s) change only comments, .md lines, data files and pages under docs/ (not docs/settings/) or specs/, a saved measurement's scripts or the citation baseline's pruned rows - no build, test or lint runs here; the develop-to-main promotion runs them (485 T58)"));
    }
    if let Some(why) = deleted(root, &from, &code) {
        return ("comments".to_owned(), why);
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

// Why no crate's tests are asked of the `code` changed in the light tree at `root`: it only deletes, writes the research record or
// moves its data with the bytes unchanged. None in a Rust builder's tree, or where its hand-in would be turned back.
fn deleted(root: &Path, from: &str, code: &[String]) -> Option<String> {
    if !l7r_text::builder_pool::is_light(root) {
        return None;
    }
    let read = deletes::read(root, from, code).ok()?;
    if !read.stops().is_empty() {
        return None;
    }
    if !read.lost {
        return Some(format!("rust-checks: comments: {} file(s) of the research record are written and {} moved, their bytes unchanged, and no crate compiles one in - no build, test or lint runs in a light tree; promotion tests them", read.record.len(), read.moved.len()));
    }
    Some(format!("rust-checks: comments: {} file(s) are gone or only lose code, and no build, test or lint runs in a light tree; the hand-in asks for a line of MSG's body, `{} <what goes> - <why it is safe>`, and promotion tests it", code.len() - read.record.len() - 2 * read.moved.len(), deletes::SAFE))
}

// The commit a held pool tree's work is read from, none for a tree the pool's registry records no start for (the coordinator's, or one
// outside the pool), which is read from `--base`. A tree is often taken on `staging`'s tip, ahead of `develop`; read against develop's
// merge base, it would count the staged work of other tasks as its own. While a hand-in of the tree stands stopped, the commit is its
// HEAD, where that hand-in put it (`only::work_base`, shared with the hand-in).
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
