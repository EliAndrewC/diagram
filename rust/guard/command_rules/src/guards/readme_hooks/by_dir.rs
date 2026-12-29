// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The README a call reaches without naming its place: one that lies in a directory (or under a glob) the call removes, moves or replaces
// (`rm -r docs`, `git mv docs old`), and one the call puts into a directory it names (`cp /tmp/README.md docs/`). `make_only_hooks` asks
// the same of a guard file (`rm -r scripts/make`): which files are sought is the caller's `Sought`.
//
// What lies in a directory is git's to list: a file git ignores (a build's or a package's own README) and one in another checkout under it
// are none of the project's. A whole checkout removed or moved passes, since the project keeps the GM's text; the main one does not pass.

use std::path::Path;

use karo_tree_walk::tree::{glob_is, normpath, reach, GitRun, Target};

// The files a guard seeks behind a directory.
pub(crate) struct Sought<'a> {
    // Whether files of a directory can be the guard's to hold: nothing is read or searched where not.
    pub(crate) place: &'a dyn Fn(&str) -> bool,
    // Whether a file, by its whole path, is one the guard holds.
    pub(crate) file: &'a dyn Fn(&str) -> bool,
    // Whether a word that only the shell can resolve (`$D/README.md`) names one by its end.
    pub(crate) name: &'a dyn Fn(&str) -> bool,
    // The main checkout, whose removal does not pass as another whole checkout's does.
    pub(crate) main: &'a str,
}

// The files git tracks with those it neither tracks nor ignores; and the second alone.
pub(super) const KEPT: [&str; 2] = ["-co", "--exclude-standard"];
const UNTRACKED: [&str; 2] = ["--others", "--exclude-standard"];
pub(super) const GLOB: [char; 3] = ['*', '?', '['];

// The files held among those of `at` that `git ls-files <which> -- <specs>` lists: none where `at` is in no work tree.
pub(super) fn listed(
    at: &str,
    which: &[&str],
    specs: &[&str],
    file: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let args = [&["ls-files", "-z"], which, &["--"], specs].concat();
    let said = karo_os::tool::ask(Path::new(at), "git", &args, "");
    said.out
        .split('\0')
        .filter(|f| !f.is_empty())
        .map(|f| normpath(&format!("{at}/{f}")))
        .filter(|f| file(f))
        .collect()
}

// Whether an option of a tool that removes or copies has it take directories (`-r`, `-Rf`, `-a`, `--recursive`).
pub(super) fn recursive(w: &String) -> bool {
    ["--recursive", "--archive"].contains(&w.as_str())
        || (w.starts_with('-') && !w.starts_with("--") && w.contains(['r', 'R', 'a']))
}

// The file held that a removal or a move of `path` takes with it, or None. `deep` says whether it takes directories.
fn taken(path: &str, deep: bool, sought: &Sought) -> Option<String> {
    // git is asked only of a place in the tree
    if !(sought.place)(path) {
        return None;
    }
    if let Some(glob) = path.find(GLOB) {
        let (at, rest) = path.split_at(path[..glob].rfind('/')?);
        let files = format!(":(glob){}", rest.trim_start_matches('/'));
        let under = format!("{files}/**");
        let specs = [files.as_str(), under.as_str()];
        let found = listed(at, &KEPT, &specs[..1 + usize::from(deep)], sought.file);
        return found.into_iter().next();
    }
    let dir = Path::new(path);
    // a link to a directory is removed or moved alone, and a whole checkout but the main one passes
    let whole = path != sought.main && dir.join(".git").exists();
    let holds = deep && dir.is_dir() && !dir.is_symlink() && !whole;
    let found = holds.then(|| listed(path, &KEPT, &[], sought.file));
    found?.into_iter().next()
}

// The file held that a write of the walk reaches through a directory, or None.
pub(super) fn reached(targets: &[Target], sought: &Sought) -> Option<String> {
    // a directory the command itself makes, not on disk yet
    let made = |dir: &str| {
        let mut dirs = targets.iter().filter(|t| t.head.starts_with("mkdir"));
        dirs.any(|t| t.path.as_deref() == Some(dir))
    };
    targets.iter().find_map(|t| {
        let reached = reach(t, &made);
        let found = reached.taken.and_then(|(p, deep)| taken(&p, deep, sought));
        found.or_else(|| {
            let mut puts = reached.put.into_iter().map(|(_, to)| to);
            puts.find(|f| (sought.file)(f))
        })
    })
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

// The file held under a directory or a glob that `run` names among `files`, its pathspecs as git itself reads them, or None.
pub(super) fn by_git(run: &GitRun, files: &[&str], sought: &Sought) -> Option<String> {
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
        || !(sought.place)(at)
    {
        return None;
    }
    let spared = |f: &str| {
        let name = f.strip_prefix(at).unwrap_or(f).trim_start_matches('/');
        run.sub == "clean" && spares(&run.args, name)
    };
    let found = listed(at, which, specs, &|f| (sought.file)(f) && !spared(f));
    found.into_iter().next()
}

#[cfg(test)]
mod tests;
