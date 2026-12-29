// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The README a call brings or takes with a whole directory of files, none of them named: a directory or a glob copied or moved into the
// tree (`cp -r /tmp/x docs/`), what `rsync` writes and deletes, and what a `find` deletes (`-delete`, `-exec rm`, `| xargs rm`).
//
// What only the tool can tell is asked of the tool, in a form that changes nothing: `rsync` by its own dry run, `find` with each of its
// actions put down to a print. The files a `cp` takes are read on the disk, which costs less than the copy. A README git ignores where it
// lands (a package's own, in a build directory) is none of the project's.

use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

use karo_hooks::guards::conflict_marker_hooks::{each_command, LEADING};
use karo_text::spelled::{command_at, name_of, names};
use karo_tree_walk::tree::{glob_is, normpath, operands};

use super::by_dir::{listed, recursive, Sought, GLOB, KEPT};

// What opens each line of the dry run that names a file, sent (`send`) or deleted (`del.`).
const SAID: &str = "karo-readme ";
// PROCESS: GUESS
// How long a dry run, a search or the reading of a copy's source may take. Past it the call is judged by what was said so far: every guard of a call runs in one process,
// under one limit of 600 s (`.claude/settings.json`), so a search that outlasted it would end them all. A GUESS, over ten times the
// slowest of a week's calls (0.8 s, 2026-12-28).
const SEARCHED: Duration = Duration::from_secs(10);
const REMOVERS: [&str; 4] = ["rm", "mv", "unlink", "shred"];

// A command's program, past the shell's keywords, assignments and wrappers, and its arguments.
fn program(words: &[String]) -> Option<(&str, &[String])> {
    let mut at = command_at(words);
    while words.get(at).is_some_and(|w| LEADING.contains(&w.as_str())) {
        at += 1 + command_at(&words[at + 1..]);
    }
    Some((name_of(words.get(at)?), &words[at + 1..]))
}

// The file held that `cmd`, run in `standing`, brings or takes with a directory, or None.
pub(super) fn hit(cmd: &str, standing: &str, sought: &Sought) -> Option<String> {
    let (mut found, mut looked) = (None, None::<(Vec<String>, String)>);
    each_command(cmd, standing, |words, here| {
        let Some((tool, args)) = program(words).filter(|_| found.is_none()) else {
            return;
        };
        // the `find` just before, whose files an `xargs` hands on
        let before = looked.take();
        let handed = REMOVERS.contains(&tool) && words.iter().any(|w| names(w, "xargs"));
        found = match tool {
            _ if handed => {
                let deep = tool == "mv" || args.iter().any(recursive);
                before.and_then(|(find, at)| swept(&find, Some(deep), &at, sought))
            }
            "cp" | "mv" => copied(tool, args, here, sought),
            "rsync" => synced(args, here, sought),
            "find" => {
                looked = Some((args.to_vec(), here.to_owned()));
                swept(args, None, here, sought)
            }
            _ => None,
        };
    });
    found
}

// The names in the directory `dir`.
fn names_in(dir: &str) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

// The places `word` names from `here`, a glob in it read on the disk as bash reads it.
fn places(word: &str, here: &str) -> Vec<String> {
    let full = Path::new(here).join(word);
    let mut at = vec![String::new()];
    for part in full.to_string_lossy().split('/').filter(|p| !p.is_empty()) {
        at = at
            .into_iter()
            .flat_map(|dir| {
                let mut names = vec![part.to_owned()];
                if part.contains(GLOB) {
                    names = names_in(&dir);
                    names.retain(|n| {
                        glob_is(part, n) && n.starts_with('.') == part.starts_with('.')
                    });
                }
                names.into_iter().map(move |n| format!("{dir}/{n}"))
            })
            .collect();
    }
    at
}

// Whether git, asked where `file` lies or is to lie, keeps it: it is in a work tree and not ignored there.
fn kept(file: &str) -> bool {
    let dir = Path::new(file).ancestors().skip(1).find(|d| d.is_dir());
    dir.is_some_and(|dir| {
        let rel = Path::new(file).strip_prefix(dir).unwrap_or(dir);
        let args = ["check-ignore", "-q", "--", &rel.to_string_lossy()];
        karo_os::tool::ask(dir, "git", &args, "").code == 1
    })
}

// Whether a README put into the directory `to`, whose place is `at`, would be the project's: asked before anything is read or searched, since
// most copies go to scratch or into a git directory. A variable the command does not set leaves the place unknown (`written` judges a
// README named there).
fn takes(to: &str, at: &str, sought: &Sought) -> bool {
    !to.contains(['$', '`']) && (sought.place)(at) && kept(&format!("{at}/README"))
}

// The files a copy of `src` takes that `ours` picks, each by its path below it (empty for `src` itself): `deep` where it takes directories. A link is
// copied alone, and another checkout stays one. What is not read by `end` is let be.
fn held(src: &str, deep: bool, end: Instant, ours: &dyn Fn(&str) -> bool) -> Vec<String> {
    let top = Path::new(src);
    if top.is_file() {
        return ours("").then(String::new).into_iter().collect();
    }
    // `<dir>/.` puts the files of a checkout among others, and any other form keeps it one
    let own = top.is_symlink() || (top.join(".git").exists() && !src.ends_with("/."));
    let (mut out, mut todo) = (Vec::new(), vec![String::new()]);
    todo.retain(|_| deep && !own);
    while let Some(dir) = todo.pop().filter(|_| Instant::now() < end) {
        for name in names_in(&format!("{src}/{dir}")) {
            let rel = format!("{dir}/{name}");
            let at = format!("{src}{rel}");
            let at = Path::new(&at);
            if at.is_symlink() || !at.is_dir() {
                out.extend(ours(&rel).then_some(rel));
            } else if name != ".git" && !at.join(".git").exists() {
                todo.push(rel);
            }
        }
    }
    out
}

// The file held that a `cp` or a `mv` of `args` puts in the tree with a directory or a glob, or None. One that stands there already with the
// same text is not changed.
fn copied(tool: &str, args: &[String], here: &str, sought: &Sought) -> Option<String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (into, mut ops) = operands(tool, &words);
    let to = into.or_else(|| ops.pop())?;
    let at = places(to, here).pop()?;
    if !takes(to, &at, sought) {
        return None;
    }
    let end = Instant::now() + SEARCHED;
    let deep = tool == "mv" || args.iter().any(recursive);
    let from: Vec<String> = ops.iter().flat_map(|o| places(o, here)).collect();
    let dir = into.is_some() || to.ends_with('/') || from.len() > 1 || Path::new(&at).is_dir();
    from.iter().find_map(|src| {
        let own = src.rsplit('/').next().filter(|_| dir).unwrap_or_default();
        let lands = |rel: &str| normpath(&format!("{at}/{own}{rel}"));
        let ours = |rel: &str| (sought.file)(&lands(rel));
        held(src, deep, end, &ours).into_iter().find_map(|rel| {
            let file = lands(&rel);
            let text = |p: &str| std::fs::read(p).ok();
            let changed = || text(&format!("{src}{rel}")) != text(&file);
            (changed() && kept(&file)).then_some(file)
        })
    })
}

// The file held that an `rsync` of `args` writes, deletes, or takes from where it was (`--remove-source-files`), as its own dry
// run names it, or None. One from or to another host
// is not asked: nothing here may wait on a network.
fn synced(args: &[String], here: &str, sought: &Sought) -> Option<String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (_, mut ops) = operands("rsync", &words);
    let mut asked: Vec<String> = Vec::new();
    for w in words {
        let short = |c: &str| !c.is_empty() && c.chars().all(|c| c.is_ascii_alphanumeric());
        let cluster = w.strip_prefix('-').filter(|c| short(c));
        if w == "--dry-run" || cluster.is_some_and(|c| c.contains('n')) {
            return None;
        }
        // a `-q` would hide the answer; an operand is one of the words themselves, never a value that reads the same
        let own = w == "--quiet" || w == "-q" || ops.iter().any(|o| std::ptr::eq(*o, w));
        let loud = cluster.map_or_else(|| w.to_owned(), |c| format!("-{}", c.replace('q', "")));
        asked.extend((!own).then_some(loud));
    }
    // last, so that they stand over the command's own
    asked.extend(["-n".to_owned(), format!("--out-format={SAID}%o\t%n\t%f")]);
    let to = ops.pop()?;
    let at = places(to, here).pop()?;
    let far = |w: &&str| w.split('/').next().is_some_and(|host| host.contains(':'));
    if ops.iter().chain([&to]).any(far) {
        return None;
    }
    let slashed = |w: &str, p: String| if w.ends_with('/') { p + "/" } else { p };
    let from: Vec<String> = ops
        .iter()
        .flat_map(|o| places(o, here).into_iter().map(|p| slashed(o, p)))
        .collect();
    // one file under a name of its own, which the walk judges
    let renamed = matches!(&from[..], [one] if Path::new(one).is_file())
        && !to.ends_with('/')
        && !Path::new(&at).is_dir();
    let puts = !renamed && takes(to, &at, sought);
    let moves =
        args.iter().any(|w| w == "--remove-source-files") && from.iter().any(|f| (sought.place)(f));
    if !puts && !moves {
        return None;
    }
    asked.extend(from);
    asked.push(slashed(to, at.clone()));
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let said = karo_os::tool::ask_within(Path::new(here), "rsync", &asked, SEARCHED);
    said.out
        .lines()
        .filter_map(|l| {
            let mut told = l.strip_prefix(SAID)?.splitn(3, '\t');
            Some((told.next()?, told.next()?, told.next()?))
        })
        .flat_map(|(does, file, source)| {
            // each source is given by its full path, which `rsync` prints without its first `/`
            let left = (moves && does == "send").then(|| format!("/{source}"));
            let put = puts.then(|| normpath(&format!("{at}/{file}")));
            put.into_iter().chain(left)
        })
        .find(|f| (sought.file)(f) && kept(f))
}

// The file held that a `find` of `args` deletes, or None. `handed` is for one whose files an `xargs` hands to a program that
// removes them, and says whether that one takes directories.
//
// git is asked first which of them lie where it looks, so that nothing is searched where there is none.
fn swept(args: &[String], handed: Option<bool>, here: &str, sought: &Sought) -> Option<String> {
    let follows = |w: &&String| ["-H", "-L", "-P"].contains(&w.as_str());
    let (lead, rest) = args.split_at(args.iter().take_while(follows).count());
    let test = |w: &String| w.starts_with(['-', '(', '!']);
    let (starts, tests) = rest.split_at(rest.iter().position(test).unwrap_or(rest.len()));
    let (tests, deep) = shown(tests, handed)?;
    let mut from: Vec<String> = Vec::new();
    for start in starts {
        // as the command spells it, since a `-path` is matched against that
        if start.contains(GLOB) {
            from.extend(places(start, here));
        } else {
            from.push(start.clone());
        }
    }
    if starts.is_empty() {
        from.push(".".to_owned());
    }
    let full = |p: &str| normpath(&Path::new(here).join(p).to_string_lossy());
    let ours: Vec<String> = from
        .iter()
        .map(|p| full(p))
        .filter(|p| (sought.place)(p))
        .flat_map(|p| match p.rsplit_once('/') {
            Some((dir, file)) if Path::new(&p).is_file() => {
                listed(dir, &KEPT, &[file], sought.file)
            }
            _ => listed(&p, &KEPT, &[], sought.file),
        })
        .collect();
    if ours.is_empty() {
        return None;
    }
    let asked: Vec<&str> = lead
        .iter()
        .chain(&from)
        .chain(&tests)
        .map(String::as_str)
        .collect();
    let said = karo_os::tool::ask_within(Path::new(here), "find", &asked, SEARCHED);
    let gone: HashSet<String> = said
        .out
        .split('\0')
        .filter(|f| !f.is_empty())
        .map(full)
        .collect();
    ours.into_iter().find(|file| {
        let above = || {
            Path::new(file)
                .ancestors()
                .skip(1)
                .map(Path::to_string_lossy)
        };
        // a whole checkout but the main one may go: the project keeps the text
        let whole = above().any(|d| d != sought.main && gone.contains(&format!("{d}/.git")));
        !whole && (gone.contains(file) || (deep && above().any(|d| gone.contains(&*d))))
    })
}

// The tests and actions of a `find` with what removes a file put down to `-print0`, and whether that takes directories; None where it
// removes nothing. Every other action is put down to `-true`, so that the search runs nothing and writes nothing.
fn shown(tests: &[String], handed: Option<bool>) -> Option<(Vec<String>, bool)> {
    let (mut out, mut it) = (Vec::new(), tests.iter());
    let (mut removes, mut deep) = (false, handed.unwrap_or(false));
    while let Some(w) = it.next() {
        let print = match w.as_str() {
            "-delete" => {
                // which it brings with it
                out.push("-depth");
                true
            }
            "-exec" | "-execdir" | "-ok" | "-okdir" => {
                let own: Vec<String> = it
                    .by_ref()
                    .take_while(|w| *w != ";" && *w != "+")
                    .cloned()
                    .collect();
                let run = program(&own).filter(|(tool, _)| REMOVERS.contains(tool));
                deep |= run.is_some_and(|(tool, args)| tool == "mv" || args.iter().any(recursive));
                run.is_some()
            }
            "-print" | "-print0" | "-ls" => handed.is_some(),
            "-printf" | "-fprint" | "-fprint0" | "-fls" => {
                it.next();
                handed.is_some() && w == "-printf"
            }
            "-fprintf" => {
                it.nth(1);
                false
            }
            _ => {
                out.push(w);
                continue;
            }
        };
        removes |= print;
        out.push(if print { "-print0" } else { "-true" });
    }
    if handed.is_some() && !removes {
        // with no action of its own a `find` prints what its tests, taken together, let through
        out.insert(0, "(");
        out.extend(["-true", ")", "-print0"]);
        removes = true;
    }
    let out = out.into_iter().map(str::to_owned).collect();
    removes.then_some((out, deep))
}

#[cfg(test)]
mod tests;
