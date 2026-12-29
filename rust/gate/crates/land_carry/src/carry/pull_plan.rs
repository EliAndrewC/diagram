// A feature's plan.md, or a rolled-over part of it, merged by section in a `git merge`: `karo-gate land --merge-plan %O %A %B %P`, the
// merge driver `.gitattributes` names `plan`. `make git-settings` sets it in the git config every tree shares, so a merge a person runs
// has it as well as the pulls. The rule is the carry's own ([`super::sections`]).
//
// Two unfilled stubs added at one end of a plan are alike but for their ids. Git's text merge takes the lines they share once and marks a
// conflict around the heading lines alone, and whoever keeps both sides of each conflict writes two headings over one body.
//
// It exits 1 with nothing written, so that the driver's fallback (`git merge-file`) leaves git's ordinary conflict, where:
//
// - the section rule stops;
// - a section one side archived was changed on the other: its words belong in an archive part, a second file no driver may write;
// - the base holds a conflict's own lines, or the merge has several merge bases, whose virtual base may be no text either side had;
// - git does not name the one commit merged in. It does so only in `git merge`, by a `GITHEAD_<sha>` in the environment, so a pick, a
//   hand-in and a merge-tree, which settle a plan by their own rule once git stops, still stop.

use std::path::Path;

use karo_gate_core::Reply;

use super::super::unfinished::lines;
use super::{crossed, git, sections};

// The driver's usage, as `scripts/container/setup-dev-env.sh` sets it.
pub const USAGE: &str = "usage: karo-gate land --merge-plan <base> <ours> <theirs> <path>   (git's plan driver: merge.plan.driver, set by make git-settings)";

// How git names a commit it merges, in the environment of its drivers.
const HEAD: &str = "GITHEAD_";

// `karo-gate land --merge-plan %O %A %B %P` run in the work tree `root`, `env` the names in its environment: the merge written to `%A`,
// exit 0; exit 1, `%A` untouched, where the file is left to git's merge; exit 2 for a wrong call.
// PROCESS: PLAN_MERGED_BY_SECTION.sections_kept_whole
pub fn driver(args: &[String], root: &Path, env: &mut dyn Iterator<Item = String>) -> Reply {
    let reply = |stderr: String, code| Reply {
        stdout: String::new(),
        stderr,
        code,
    };
    let [base, ours, theirs, path] = args else {
        return reply(format!("{USAGE}\n"), 2);
    };
    let heads: Vec<String> = env
        .filter_map(|name| name.strip_prefix(HEAD).map(str::to_owned))
        .collect();
    let done = merged(root, [base, ours, theirs], path, &heads)
        .and_then(|text| std::fs::write(root.join(ours), text).map_err(|e| format!("{ours}: {e}")));
    match done {
        Ok(()) => reply(String::new(), 0),
        Err(why) => reply(
            format!("land --merge-plan: {path} left to git's merge - {why}\n"),
            1,
        ),
    }
}

// The plan file `path` merged from its three sides' files, `heads` the commits git names as merged in, or why it is left to git.
// PROCESS: PLAN_MERGED_BY_SECTION.rest_left_to_git
fn merged(
    root: &Path,
    files: [&String; 3],
    path: &str,
    heads: &[String],
) -> Result<String, String> {
    // PROCESS: PLAN_MERGED_BY_SECTION.git_merge_alone
    let [theirs] = heads else {
        return Err(format!("git names {} commits merged in", heads.len()));
    };
    let mut sides = Vec::new();
    for file in files {
        sides.push(std::fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?);
    }
    let bases = lines(&git(root, &["merge-base", "--all", "HEAD", theirs])?.1).len();
    if bases != 1 || crossed::conflicted(&sides[0]) {
        return Err(format!(
            "the merge has {bases} merge bases, or its base a conflict"
        ));
    }
    let texts = [&*sides[0], &*sides[1], &*sides[2]];
    let (text, carried) = sections::archived::of_commits(root, path, "HEAD", theirs, texts)?;
    match carried.first() {
        None => Ok(text),
        Some(one) => Err(format!(
            "one side archived `{}`, which the other changed",
            one.head
        )),
    }
}

#[cfg(test)]
mod tests;
