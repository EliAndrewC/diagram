// The local branch a command makes by hand, whatever git form makes it and whatever shell runs it: the one reader behind the guard's two
// refusals, a `task/` branch's (`task`) and any other's. The command is walked by `conflict_marker_hooks::each_command`, which
// follows `cd`, the command's own variables, and every text the command holds and a shell runs (`bash -c`, `eval`, a heredoc or an `echo`
// fed to `bash`, a script file written and then run); any other quoted text or heredoc is a mention. Only a git call acting in `/host-l7r-repo` is another repository's: the path elsewhere in the command says
// nothing of where git acts.
//
// Not read, since the command does not hold it: a script file an earlier call wrote, a program's output fed to a shell, and the lines
// of an `update-ref --stdin` that come from either.

use std::path::Path;

use l7r_base::spelled::names;
use l7r_base::tool;
use l7r_hooks::guards::conflict_marker_hooks::{each_command, git_call};
use l7r_tree_walk::tree::normpath;

// The repository a session may branch in.
const OTHER: &str = "/host-l7r-repo";

// The first local branch `cmd` makes in this project, by its bare name, the shell standing in `standing`.
#[must_use]
pub fn made(cmd: &str, standing: &str) -> Option<String> {
    let mut found = None;
    each_command(cmd, standing, |words, here| {
        if found.is_none() {
            found = by_words(words, here, cmd);
        }
    });
    found
}

// The branch one simple command's words make, run in `here`; `cmd` the whole command, read for the lines of an `update-ref --stdin`.
fn by_words(words: &[String], here: &str, cmd: &str) -> Option<String> {
    let plain: Vec<&str> = words.iter().map(String::as_str).collect();
    super::tiers::git_sub(&plain)?;
    let git = plain.iter().position(|w| names(w, "git"))?;
    let call = git_call(&words[git + 1..], here)?;
    let repo = match git_dir(&plain[..git], &call.places) {
        Some(dir) => Path::new(&call.repo).join(dir).display().to_string(),
        None => call.repo,
    };
    // PROCESS: NO_LOCAL_BRANCHES.other_repository_passes
    if elsewhere(&repo) {
        return None;
    }
    let args: Vec<&str> = call.args.iter().map(String::as_str).collect();
    let new = |b: &&str| fresh(&repo, b);
    let written_new = |b: &&str| makes(&repo, b);
    let name = match call.sub {
        "checkout" => created(&args, "bB", &["--branch", "--orphan"])
            .or_else(|| tracked(&args))
            .or_else(|| guessed(&args, 0, &repo)),
        "switch" => created(&args, "cC", &["--create", "--force-create", "--orphan"])
            .or_else(|| tracked(&args))
            .or_else(|| guessed(&args, 0, &repo)),
        "worktree" if args.first() == Some(&"add") => {
            let args = &args[1..];
            created(args, "bB", &[])
                .or_else(|| named_by_path(args).filter(new))
                .or_else(|| guessed(args, 1, &repo))
        }
        "branch" => branch_new(&args),
        "stash" if args.first() == Some(&"branch") => args.get(1).copied(),
        "fetch" | "pull" => fetched(&args).into_iter().find(written_new),
        "update-ref" | "symbolic-ref" => written(&args, cmd).into_iter().find(written_new),
        "push" => pushed(&args, &repo),
        _ => None,
    }?;
    Some(bare(name).to_owned())
}

// The git directory the call names, by `--git-dir` or by a `GIT_DIR=` standing `before` it.
fn git_dir<'a>(before: &[&'a str], places: &[&'a str]) -> Option<&'a str> {
    let joined = places.iter().find_map(|p| p.strip_prefix("--git-dir="));
    let apart = places.windows(2).find(|w| w[0] == "--git-dir");
    joined
        .or_else(|| apart.map(|w| w[1]))
        .or_else(|| before.iter().find_map(|w| w.strip_prefix("GIT_DIR=")))
}

// A branch's name without the path of the refs that hold it.
fn bare(name: &str) -> &str {
    name.strip_prefix("refs/heads/")
        .or_else(|| name.strip_prefix("heads/"))
        .unwrap_or(name)
}

// The branch a creating option names: a letter of `short`, alone or in a cluster, its name the rest of the word or the next one
// (`-bx`, `-qb x`), or one of `long`, its name after `=` or in the next word. Words past `--` are paths.
fn created<'a>(args: &[&'a str], short: &str, long: &[&str]) -> Option<&'a str> {
    let end = args.iter().position(|a| *a == "--").unwrap_or(args.len());
    args[..end].iter().enumerate().find_map(|(i, a)| {
        let next = args.get(i + 1).copied();
        if a.starts_with("--") {
            let (option, value) = a.split_once('=').map_or((*a, next), |(o, v)| (o, Some(v)));
            return value.filter(|_| long.contains(&option));
        }
        let letters = a.strip_prefix('-')?;
        let rest = &letters[letters.find(|c| short.contains(c))? + 1..];
        Some(rest).filter(|r| !r.is_empty()).or(next)
    })
}

// The branch a `checkout --track <remote>/<name>` or a `switch -t` of one makes: the name past the remote's.
fn tracked<'a>(args: &[&'a str]) -> Option<&'a str> {
    let tracks = |a: &&str| *a == "-t" || *a == "--track" || a.starts_with("--track=");
    if !args.iter().any(tracks) {
        return None;
    }
    let from = args.iter().find(|a| !a.starts_with('-'))?;
    let from = from.strip_prefix("refs/").unwrap_or(from);
    let from = from.strip_prefix("remotes/").unwrap_or(from);
    from.split_once('/').map(|(_, name)| name)
}

// The branch git makes from a remote's of the same name when a `checkout`, a `switch` or a `worktree add` is given a name that is no
// commit here: the word of `args` past the first `skip`, the last one. None with `--detach` or `--no-guess`, or where git knows no such
// remote branch.
fn guessed<'a>(args: &[&'a str], skip: usize, repo: &str) -> Option<&'a str> {
    let plain = ["-d", "--detach", "--no-guess", "--"];
    let detaches = |a: &&str| plain.contains(a) && !(skip == 0 && *a == "--" && ends(args));
    if args.iter().any(detaches) {
        return None;
    }
    let words = positional(args, &["--reason"]);
    let name = *words.get(skip).filter(|_| words.len() == skip + 1)?;
    let held = ask(
        repo,
        &["for-each-ref", "--format=%(refname)", "refs/remotes"],
    );
    let theirs = |r: &str| {
        let past = r
            .strip_prefix("refs/remotes/")
            .and_then(|r| r.split_once('/'));
        past.is_some_and(|(_, b)| b == name)
    };
    let known = || ask(repo, &["rev-parse", "--verify", "-q", name]).ok();
    (held.out.lines().any(theirs) && !known()).then_some(name)
}

// Whether `args` end at their `--`, naming no path after it (`git checkout x --`).
fn ends(args: &[&str]) -> bool {
    args.last() == Some(&"--")
}

// The words of `args` that are no option, nor the value of an option of `valued`.
fn positional<'a>(args: &[&'a str], valued: &[&str]) -> Vec<&'a str> {
    let (mut out, mut words) = (Vec::new(), args.iter());
    while let Some(w) = words.next() {
        if valued.contains(w) {
            words.next();
        } else if !w.starts_with('-') {
            out.push(*w);
        }
    }
    out
}

// The branch a `worktree add <path>` naming no commit makes: git names it after the path's last part. None with `--detach`, or with a
// commit or a branch named.
fn named_by_path<'a>(args: &[&'a str]) -> Option<&'a str> {
    if args.contains(&"-d") || args.contains(&"--detach") {
        return None;
    }
    match positional(args, &["--reason"])[..] {
        [path] => path.trim_end_matches('/').rsplit('/').next(),
        _ => None,
    }
}

// The branch a `git branch` makes: its first name with no option, or only ones that leave what is made unchanged (a force, a tracking
// choice, quiet, a reflog, submodules); its last with a copy, and with a rename where it is a `task/` one, since any other rename
// passes. None with any other option (a delete, a listing, an upstream).
fn branch_new<'a>(args: &[&'a str]) -> Option<&'a str> {
    const SAME: [&str; 6] = [
        "--force",
        "--track",
        "--no-track",
        "--quiet",
        "--create-reflog",
        "--recurse-submodules",
    ];
    let (options, names): (Vec<&str>, Vec<&str>) = args.iter().partition(|a| a.starts_with('-'));
    let long = |o: &str| SAME.contains(&o) || o.starts_with("--track=");
    let moves = |o: &str, word: &str, letters: [char; 2]| {
        o == word || (!o.starts_with("--") && o.contains(letters))
    };
    let known = |o: &&str| {
        let cluster = !o.starts_with("--") && o[1..].chars().all(|c| "ftqcCmM".contains(c));
        cluster || long(o) || ["--copy", "--move"].contains(o)
    };
    if !options.iter().all(known) {
        return None;
    }
    let last = names.last().copied();
    if options.iter().any(|o| moves(o, "--move", ['m', 'M'])) {
        last.filter(|n| super::task::is_task(bare(n)))
    } else if options.iter().any(|o| moves(o, "--copy", ['c', 'C'])) {
        last
    } else {
        names.first().copied()
    }
}

// The local branches a `fetch` or a `pull` writes: each refspec's destination that is no other kind of ref, the refspecs being the
// words past the remote.
fn fetched<'a>(args: &[&'a str]) -> Vec<&'a str> {
    const VALUED: [&str; 13] = [
        "--depth",
        "--deepen",
        "--shallow-since",
        "--shallow-exclude",
        "-j",
        "--jobs",
        "--upload-pack",
        "-o",
        "--server-option",
        "--refmap",
        "--negotiation-tip",
        "-s",
        "-X",
    ];
    positional(args, &VALUED)
        .into_iter()
        .skip(1)
        .filter_map(|spec| spec.split_once(':'))
        .map(|(_, to)| to)
        .filter(|to| of_branches(to))
        .collect()
}

// Whether `to`, where a refspec writes, is a branch's ref and no other kind.
fn of_branches(to: &str) -> bool {
    let other = ["refs/", "tags/", "remotes/"];
    !to.is_empty() && (to.starts_with("refs/heads/") || !other.iter().any(|k| to.starts_with(k)))
}

// The local branch a `push <path> <src>:<dst>` makes in a repository named by its place on this disk (`.`, `../b2`, `/diagram`,
// `file://`), git run in `repo`; none for a named remote or a URL (GitHub), for a delete (`:<dst>`, `--delete`), or for a place under
// `/host-l7r-repo`.
fn pushed<'a>(args: &[&'a str], repo: &str) -> Option<&'a str> {
    const VALUED: [&str; 4] = ["-o", "--push-option", "--receive-pack", "--exec"];
    if args.contains(&"--delete") || args.contains(&"-d") {
        return None;
    }
    let words = positional(args, &VALUED);
    let (place, specs) = words.split_first()?;
    let path = place.strip_prefix("file://").unwrap_or(place);
    if !path.starts_with(['/', '.', '~']) || elsewhere(path) {
        return None;
    }
    let place = Path::new(repo).join(path).display().to_string();
    specs
        .iter()
        .filter_map(|spec| spec.split_once(':'))
        .filter(|(from, to)| !from.trim_start_matches('+').is_empty() && of_branches(to))
        .map(|(_, to)| to)
        .find(|to| makes(&place, to))
}

// Whether `path` is the other repository or stands in it.
fn elsewhere(path: &str) -> bool {
    let place = normpath(path);
    place == OTHER || place.starts_with(&format!("{OTHER}/"))
}

// The branches an `update-ref` or a `symbolic-ref` writes: the ref it names with a value after it, or with `--stdin` each that a
// `create` or `update` line of `cmd` names. None for a read or a delete, an all-zero value one too.
fn written<'a>(args: &[&'a str], cmd: &'a str) -> Vec<&'a str> {
    let mut refs = if args.contains(&"--stdin") {
        let words: Vec<&str> = cmd
            .split(|c: char| c.is_whitespace() || "'\"\\".contains(c))
            .collect();
        // a `printf`'s `\n` leaves its `n` on the word after it
        let writes = |w: &str| w.ends_with("create") || w.ends_with("update");
        let pairs = words.windows(2).filter(|w| writes(w[0]));
        pairs.map(|w| w[1]).collect()
    } else if args.contains(&"-d") {
        Vec::new()
    } else {
        let named = positional(args, &["-m"]);
        let value = named.get(1).filter(|v| v.chars().any(|c| c != '0'));
        value.map(|_| named[0]).into_iter().collect()
    };
    refs.retain(|r| r.starts_with("refs/heads/"));
    refs
}

// Whether writing the ref of branch `name` in `repo` makes it by hand: a new one does, and a handout's is the handout's alone to write,
// so moving one counts.
fn makes(repo: &str, name: &str) -> bool {
    super::task::is_task(bare(name)) || fresh(repo, name)
}

// Whether `repo` holds no branch `name` yet, so that writing it makes one; true where the repository cannot be read.
fn fresh(repo: &str, name: &str) -> bool {
    let whole = format!("refs/heads/{}", bare(name));
    !ask(repo, &["rev-parse", "--verify", "-q", &whole]).ok()
}

fn ask(repo: &str, args: &[&str]) -> tool::Said {
    tool::ask(Path::new("/"), "git", &[&["-C", repo], args].concat(), "")
}

#[cfg(test)]
mod tests;
