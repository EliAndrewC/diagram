// A git write in the GM's repository, found by the repository each git command lands in (`tree::GitRun`), not by the command's words.
// The forms that only read are listed and every other subcommand is a write, since the decision covers every git write there: a verb
// nobody listed is refused, with `HOST_GIT_OK` its way out. A place the walk cannot know passes.

use std::path::Path;

use karo_os::tool;
use karo_text::layout;
use karo_tree_walk::tree::{classify, normpath, walk, written::git_operands, GitRun};

// The GM's repository, mounted from their laptop, and gm-assistant, a repository of its own under it.
pub(super) const HOST: &str = "/host-l7r-repo";
const GM_ASSISTANT: &str = "gm-assistant";

// A git command that writes in the GM's repository, and where.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Hit {
    pub sub: String,
    pub place: String,
}

// Subcommands that change nothing in the repository in any form. One that fills a file for its reader (`archive`, `format-patch`) is
// here too: the file is no git write.
const READERS: [&str; 45] = [
    "annotate",
    "archive",
    "blame",
    "cat-file",
    "check-attr",
    "check-ignore",
    "check-mailmap",
    "check-ref-format",
    "cherry",
    "column",
    "count-objects",
    "describe",
    "diff",
    "diff-files",
    "diff-index",
    "diff-tree",
    "difftool",
    "fast-export",
    "for-each-ref",
    "format-patch",
    "get-tar-commit-id",
    "grep",
    "help",
    "log",
    "ls-files",
    "ls-remote",
    "ls-tree",
    "merge-base",
    "name-rev",
    "patch-id",
    "range-diff",
    "request-pull",
    "rev-list",
    "rev-parse",
    "shortlog",
    "show",
    "show-branch",
    "show-index",
    "show-ref",
    "status",
    "stripspace",
    "var",
    "verify-commit",
    "verify-tag",
    "whatchanged",
];

// The options that take the next word as their value, where a form is told by its operands or a flag's letters.
const VALUED: [(&str, &[&str]); 7] = [
    (
        "branch",
        &[
            "--contains",
            "--no-contains",
            "--merged",
            "--no-merged",
            "--points-at",
            "--sort",
            "--format",
        ],
    ),
    (
        "tag",
        &[
            "--contains",
            "--no-contains",
            "--merged",
            "--no-merged",
            "--points-at",
            "--sort",
            "--format",
        ],
    ),
    (
        "config",
        &[
            "-f",
            "--file",
            "--blob",
            "-t",
            "--type",
            "--default",
            "--url",
            "--value",
            "--comment",
        ],
    ),
    (
        "commit",
        &[
            "-m",
            "--message",
            "-F",
            "--file",
            "-C",
            "-c",
            "-t",
            "--author",
            "--date",
        ],
    ),
    (
        "push",
        &["-o", "--push-option", "--receive-pack", "--exec", "--repo"],
    ),
    ("clean", &["-e", "--exclude"]),
    ("notes", &["--ref"]),
];

fn valued(sub: &str) -> &'static [&'static str] {
    VALUED
        .iter()
        .find(|(s, _)| *s == sub)
        .map_or(&[], |(_, v)| *v)
}

const LISTING: [&str; 6] = [
    "--list",
    "--contains",
    "--no-contains",
    "--merged",
    "--no-merged",
    "--points-at",
];

// PROCESS: HOST_REPO_NO_GIT_WRITES.git_read_alike
// PROCESS: HOST_REPO_NO_GIT_WRITES.read_only_passes
// Whether the subcommand, with these words, changes nothing in the repository it lands in.
fn reads(sub: &str, args: &[String]) -> bool {
    let (ops, flags) = git_operands(args, valued(sub));
    let has = |names: &[&str]| flags.iter().any(|f| names.contains(f));
    // a letter in a cluster of short options: `-avv`, `-fd`
    let short = |letters: &str| {
        flags
            .iter()
            .any(|f| !f.starts_with("--") && f.chars().skip(1).any(|c| letters.contains(c)))
    };
    let first = ops.first().copied();
    if READERS.contains(&sub) || matches!(args.first().map(String::as_str), Some("-h" | "--help")) {
        return true;
    }
    match sub {
        "add" | "clean" | "mv" | "prune" | "push" | "rm" => has(&["--dry-run"]) || short("n"),
        "apply" => has(&["--check", "--stat", "--numstat", "--summary"]) && !has(&["--apply"]),
        "bisect" => matches!(first, Some("log" | "view" | "visualize" | "terms" | "help")),
        "branch" => {
            let writes = [
                "--delete",
                "--move",
                "--copy",
                "--force",
                "--track",
                "--set-upstream-to",
                "--unset-upstream",
                "--edit-description",
            ];
            !has(&writes)
                && !short("dDmMcCfut")
                && (first.is_none() || has(&LISTING) || short("lra"))
        }
        "bundle" => matches!(first, Some("create" | "verify" | "list-heads")),
        "commit" => has(&["--dry-run"]),
        "config" => match first {
            Some("get" | "list") => true,
            Some("set" | "unset" | "rename-section" | "remove-section" | "edit") => false,
            _ => {
                let writes = [
                    "--add",
                    "--replace-all",
                    "--unset",
                    "--unset-all",
                    "--rename-section",
                    "--remove-section",
                    "--edit",
                ];
                let gets = [
                    "--get",
                    "--get-all",
                    "--get-regexp",
                    "--get-urlmatch",
                    "--get-color",
                    "--get-colorbool",
                    "--list",
                ];
                !has(&writes) && !short("e") && (ops.len() < 2 || has(&gets) || short("l"))
            }
        },
        "fsck" => !has(&["--lost-found"]),
        "hash-object" => !short("w"),
        "notes" => matches!(first, None | Some("list" | "show" | "get-ref")),
        "reflog" => !matches!(first, Some("expire" | "delete" | "drop" | "write")),
        "remote" => matches!(first, None | Some("show" | "get-url")),
        "sparse-checkout" => matches!(first, Some("list" | "check-rules")),
        "stash" => matches!(first, Some("list" | "show")),
        "submodule" => matches!(first, None | Some("status" | "summary")),
        "symbolic-ref" => ops.len() < 2 && !has(&["--delete"]) && !short("dm"),
        "tag" => {
            let writes = [
                "--delete",
                "--annotate",
                "--sign",
                "--force",
                "--local-user",
                "--message",
                "--file",
            ];
            !has(&writes)
                && !short("dasfumF")
                && (first.is_none() || has(&LISTING) || has(&["--verify"]) || short("lvn"))
        }
        "worktree" => first == Some("list"),
        _ => false,
    }
}

// Whether the subcommand, in a linked work tree, changes that tree, its index and its HEAD alone (`commit` moves the branch it is on
// too, which is the commit a session is sent to make): not the refs and config the tree shares with the repository it came from.
fn in_its_tree(sub: &str, args: &[String], at: &str) -> bool {
    let made = [
        "-b",
        "-B",
        "-c",
        "-C",
        "--create",
        "--force-create",
        "--orphan",
    ];
    match sub {
        "checkout" | "switch" => {
            !args.iter().any(|a| made.contains(&a.as_str())) && !guessed(args, at)
        }
        _ => [
            "add",
            "am",
            "apply",
            "cherry-pick",
            "clean",
            "commit",
            "merge",
            "mv",
            "reset",
            "restore",
            "revert",
            "rm",
        ]
        .contains(&sub),
    }
}

// Whether a `checkout` or `switch` of one name makes a branch without being asked: git does where no branch has the name and a remote's
// does.
fn guessed(args: &[String], at: &str) -> bool {
    let plain = !args
        .iter()
        .any(|a| matches!(a.as_str(), "--" | "--detach" | "-d" | "--no-guess"));
    let Some(name) = args.iter().find(|a| !a.starts_with('-')).filter(|_| plain) else {
        return false;
    };
    let refs = ask(at, &["for-each-ref", "--format=%(refname:lstrip=1)"]).unwrap_or_default();
    let is = |r: &str| r == format!("heads/{name}");
    let remotes = |r: &str| {
        let own = r.strip_prefix("remotes/").and_then(|r| r.split_once('/'));
        own.is_some_and(|(_, branch)| branch == name)
    };
    refs.lines().any(remotes) && !refs.lines().any(is)
}

// What git says of the repository at `at`, None where it refuses.
fn ask(at: &str, words: &[&str]) -> Option<String> {
    let said = tool::ask(Path::new("/"), "git", &[&["-C", at], words].concat(), "");
    said.ok().then_some(said.out)
}

// The mount as the guard reads it: the GM's repository at `host`, and gm-assistant under it.
struct Mount<'a> {
    host: &'a str,
    gm: String,
}

impl Mount<'_> {
    fn copy(&self, place: &str) -> bool {
        classify(Some(place), &self.gm) == "clone"
    }

    // PROCESS: HOST_REPO_NO_GIT_WRITES.gm_assistant_copy_passes
    // Whether a place is the GM's: under the mount, a separate copy of gm-assistant apart.
    fn theirs(&self, place: &str) -> bool {
        let under = place == self.host || place.starts_with(&format!("{}/", self.host));
        under && !self.copy(place)
    }

    // Whether the copy at `place` is a linked work tree, its refs and config those of the repository it came from. One not there yet
    // is told by the directory it will stand in: `.worktrees/` holds linked trees, `.clones/` clones.
    fn linked(&self, place: &str) -> bool {
        let at = Path::new(place);
        let common = at.is_dir().then(|| layout::common_dir(at)).flatten();
        common.map_or_else(
            || place.starts_with(&format!("{}/{}/", self.gm, layout::WORKTREES)),
            |c| !self.copy(&c.to_string_lossy()),
        )
    }

    // The places a writing git command changes a repository in.
    fn places(&self, g: &GitRun) -> Vec<String> {
        let at = g.at.clone();
        match g.sub.as_str() {
            "clone" | "config" | "init" if !g.named.is_empty() => return g.named.clone(),
            // `-B` resets a branch the main tree has
            "worktree"
                if !g.named.is_empty()
                    && g.named.iter().all(|n| self.copy(n))
                    && !g.args.iter().any(|a| a == "-B") =>
            {
                // the copy the gm-assistant route is made in, or put away
                return at
                    .filter(|a| !a.starts_with(&self.gm))
                    .into_iter()
                    .collect();
            }
            _ => {}
        }
        let mut out = match at {
            Some(a) if self.copy(&a) && !in_its_tree(&g.sub, &g.args, &a) && self.linked(&a) => {
                vec![self.gm.clone()]
            }
            at => at.into_iter().collect(),
        };
        if g.sub == "push" {
            out.extend(targets(g));
        }
        out
    }
}

// The paths on this machine a push writes to: a path or a `file://` address it names, a remote's as the repository gives it, and with
// no target named each remote's, since which is the default is the repository's to say.
fn targets(g: &GitRun) -> Vec<String> {
    let at = g.at.as_deref().unwrap_or("/");
    let urls = |remote: &str| ask(at, &["remote", "get-url", "--push", "--all", remote]);
    let found = match target(g) {
        Some(name) => urls(name).unwrap_or_else(|| name.to_owned()),
        None => {
            let remotes = ask(at, &["remote"]).unwrap_or_default();
            remotes
                .lines()
                .filter_map(urls)
                .collect::<Vec<_>>()
                .join("\n")
        }
    };
    found
        .lines()
        .map(|u| u.strip_prefix("file://").unwrap_or(u))
        .filter(|u| !u.contains(':'))
        .map(|u| normpath(&Path::new(at).join(u).to_string_lossy()))
        .collect()
}

// The target a push names: `--repo`'s value or its first operand.
fn target(g: &GitRun) -> Option<&str> {
    let repo = g.args.iter().enumerate().find_map(|(k, a)| {
        a.strip_prefix("--repo=").or_else(|| {
            (a == "--repo")
                .then(|| g.args.get(k + 1).map(String::as_str))
                .flatten()
        })
    });
    repo.or_else(|| git_operands(&g.args, valued(&g.sub)).0.first().copied())
}

// PROCESS: HOST_REPO_NO_GIT_WRITES.git_write_refused
// The first git command of `cmd` that writes in the GM's repository at `host`, the shell standing in `cwd`. The walk is asked only
// where the command or the shell's place names the mount, or the command pushes, whose remote may be there.
pub(crate) fn write(cmd: &str, cwd: Option<&str>, home: &str, host: &str) -> Option<Hit> {
    let name = host.trim_start_matches('/');
    if !(cmd.contains(name) || cwd.is_some_and(|c| c.contains(name)) || cmd.contains("push")) {
        return None;
    }
    let mount = Mount {
        host,
        gm: format!("{host}/{GM_ASSISTANT}"),
    };
    walk(cmd, cwd, &mount.gm, home)
        .gits
        .into_iter()
        .filter(|g| !reads(&g.sub, &g.args))
        .find_map(|g| {
            let place = mount.places(&g).into_iter().find(|p| mount.theirs(p))?;
            Some(Hit { sub: g.sub, place })
        })
}

#[cfg(test)]
mod tests;
