// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The README a call reaches without naming its place: one that lies in a directory (or under a glob) the call removes, moves or replaces
// (`rm -r docs`, `git mv docs old`), and one the call puts into a directory it names (`cp /tmp/README.md docs/`).
//
// What lies in a directory is git's to list: a file git ignores (a build's or a package's own README) and one in another checkout under it
// are none of the project's. A whole checkout removed or moved passes, since the project keeps the GM's text; the main one does not pass.

use std::path::Path;

use l7r_text::shape::shlex;
use l7r_text::spelled::name_of;
use l7r_tree_walk::tree::{glob_is, normpath, operands, GitRun, Target};

use super::named;

// The files git tracks with those it neither tracks nor ignores; and the second alone.
pub(super) const KEPT: [&str; 2] = ["-co", "--exclude-standard"];
const UNTRACKED: [&str; 2] = ["--others", "--exclude-standard"];
pub(super) const GLOB: [char; 3] = ['*', '?', '['];

// The READMEs in the tree among the files of `at` that `git ls-files <which> -- <specs>` lists: none where `at` is in no work tree.
pub(super) fn listed(
    at: &str,
    which: &[&str],
    specs: &[&str],
    tree: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let args = [&["ls-files", "-z"], which, &["--"], specs].concat();
    let said = l7r_os::tool::ask(Path::new(at), "git", &args, "");
    said.out
        .split('\0')
        .filter(|f| named(f))
        .map(|f| normpath(&format!("{at}/{f}")))
        .filter(|f| tree(f))
        .collect()
}

// Whether an option of a tool that removes or copies has it take directories (`-r`, `-Rf`, `-a`, `--recursive`).
pub(super) fn recursive(w: &String) -> bool {
    ["--recursive", "--archive"].contains(&w.as_str())
        || (w.starts_with('-') && !w.starts_with("--") && w.contains(['r', 'R', 'a']))
}

// The README of the tree that a removal or a move of `path` takes with it, or None. `deep` says whether it takes directories.
fn taken(path: &str, deep: bool, main: &str, tree: &dyn Fn(&str) -> bool) -> Option<String> {
    // git is asked only of a place in the tree
    if !tree(&format!("{path}/README")) {
        return None;
    }
    if let Some(glob) = path.find(GLOB) {
        let (at, rest) = path.split_at(path[..glob].rfind('/')?);
        let files = format!(":(glob){}", rest.trim_start_matches('/'));
        let under = format!("{files}/**");
        let specs = [files.as_str(), under.as_str()];
        let found = listed(at, &KEPT, &specs[..1 + usize::from(deep)], tree);
        return found.into_iter().next();
    }
    let dir = Path::new(path);
    // a link to a directory is removed or moved alone, and a whole checkout but the main one passes
    let whole = path != main && dir.join(".git").exists();
    let holds = deep && dir.is_dir() && !dir.is_symlink() && !whole;
    let found = holds.then(|| listed(path, &KEPT, &[], tree));
    found?.into_iter().next()
}

// The README of the tree that a copy or a move by `tool` puts into a directory, or None: `words` are its own, `to` where the walk
// has it put what it takes. `made` says whether the command itself makes a directory, not on disk yet.
fn put(tool: &str, words: &[String], to: Option<&str>, made: &dyn Fn(&str) -> bool) -> Vec<String> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (into, mut ops) = operands(tool, &words);
    // a directory by its own option, its `/`, its several sources, the disk, or the command's own `mkdir`
    let known = into.is_some() || ops.pop().is_some_and(|last| last.ends_with('/'));
    let is_dir = |to: &&str| known || ops.len() > 1 || Path::new(to).is_dir() || made(to);
    let Some(dir) = to.filter(is_dir) else {
        return Vec::new();
    };
    ops.iter()
        .filter(|o| named(o))
        .filter_map(|o| o.rsplit('/').next())
        .map(|name| format!("{dir}/{name}"))
        .collect()
}

// The README of the tree that the walk's write `t` reaches through a directory, or None (`made` as in `put`).
pub(super) fn hit(
    t: &Target,
    main: &str,
    made: &dyn Fn(&str) -> bool,
    tree: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if t.redirect || t.how == "read" || t.program.is_some() {
        return None;
    }
    let words = shlex(&t.head)?;
    let k = words
        .iter()
        .position(|w| ["rm", "mv", "cp", "install", "ln", "rsync"].contains(&name_of(w)))?;
    let (tool, words) = (name_of(&words[k]), &words[k + 1..]);
    let path = t.path.as_deref();
    let deep = tool == "mv" || words.iter().any(recursive);
    if tool == "rm" || (tool == "mv" && !t.into) {
        if let Some(found) = path.and_then(|p| taken(p, deep, main, tree)) {
            return Some(found);
        }
    }
    if tool == "rm" {
        return None;
    }
    // an `mv`'s sources are written too, and none of them is where it goes
    let to = path.filter(|_| tool != "mv" || t.into);
    let puts = put(tool, words, to, made);
    puts.into_iter().find(|f| tree(f))
}

// Whether a `git clean` of these words spares `file`: a pattern of its own (`-e p`, `-fde p`, `-ep`, `--exclude p`, `--exclude=p`) is the
// name of the file or of a directory above it, or its whole path.
fn spares(args: &[String], file: &str) -> bool {
    let mut it = args.iter().map(String::as_str).take_while(|a| *a != "--");
    while let Some(a) = it.next() {
        let short = || a.strip_prefix('-')?.split_once('e');
        let own = if a.starts_with("--") {
            a.strip_prefix("--exclude")
                .map(|p| p.trim_start_matches('='))
        } else {
            short().map(|(_, p)| p)
        };
        let pattern = own.and_then(|p| if p.is_empty() { it.next() } else { Some(p) });
        if let Some(p) = pattern.map(|p| p.trim_matches('/')) {
            if glob_is(p, file) || file.split('/').any(|part| glob_is(p, part)) {
                return true;
            }
        }
    }
    false
}

// The README in the tree under a directory or a glob that `run` names among `files`, its pathspecs as git itself reads them, or None.
pub(super) fn by_git(run: &GitRun, files: &[&str], tree: &dyn Fn(&str) -> bool) -> Option<String> {
    let at = run.at.as_deref()?;
    let (which, specs) = match run.sub.as_str() {
        // what git does not track, where it runs if nothing is named
        "clean" => (
            &UNTRACKED[..],
            if files.is_empty() { &["."] } else { files },
        ),
        // a directory moved takes its untracked files too; the last word is where it goes
        "mv" => (&KEPT[..], files.split_last()?.1),
        _ => (&["--cached"][..], files),
    };
    // a `-X` takes what git ignores alone; with nothing named, git would list every file
    let ignored =
        |a: &String| a.starts_with('-') && a.split('e').next().is_some_and(|s| s.contains('X'));
    if specs.is_empty()
        || run.sub == "merge-file"
        || (run.sub == "clean" && run.args.iter().any(ignored))
        || !tree(&format!("{at}/README"))
    {
        return None;
    }
    let spared = |f: &str| {
        let name = f.strip_prefix(at).unwrap_or(f).trim_start_matches('/');
        run.sub == "clean" && spares(&run.args, name)
    };
    let found = listed(at, which, specs, &|f| tree(f) && !spared(f));
    found.into_iter().next()
}

#[cfg(test)]
mod tests;
