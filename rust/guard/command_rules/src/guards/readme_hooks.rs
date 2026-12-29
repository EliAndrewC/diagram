// PROCESS: `README_WRITTEN_BY_GM`
// `readme-hooks`: a session does not write a README. A README is not loaded into a session's context, while a directory's `CLAUDE.md` is,
// whenever work happens in that directory, so what a README holds is invisible to the next session unless it happens to look.
// `README_OK` with a reason that quotes the GM's authorization is the escape.
//
// Judged: the file a file tool names, and a Bash command's write targets as `karo_tree_walk::tree`'s walk finds them, with the files that
// a `git rm`, `mv`, `checkout`, `restore`, `clean` or `merge-file` names (`by_git`), those either
// reaches through a directory (`by_dir`), and those a merge, a patch or a stash brings (`by_merge`). A README written in
// the tree (the mirror, a clone, or a copy of this project anywhere, `copy`) is refused wherever the call names it, in a command a
// Python, Perl, Ruby or Node program runs too (`hit`). A name the command
// merely holds (a copy's source, a sed script, a heredoc's text, a Python string's text) is not, nor is a README outside the tree (a
// scratch file, or a scratch repository of its own), by either route. A README whose name or place a script builds is told after the
// command (`after.rs`).

mod after;
mod by_dir;
mod by_git;
mod by_merge;
mod by_tree;

use std::borrow::Cow;
use std::cell::RefCell;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_text::regex::Lazy;

use crate::guards::make_only_hooks::interp;
pub(crate) use by_dir::Sought;
use karo_base::escape::{escape_or_refuse, Escape};
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::log;
use karo_os::session::Session;
use karo_text::layout;
use karo_text::shape::{shlex, triple_quoted_spans};
use karo_tree_walk::tree::{classify, git_valued, normpath, walk_judged, GitRun, Target};

pub const GUARD: Guard = Guard {
    name: "readme-hooks",
    events: &["PreToolUse", "PostToolUse", "PostToolUseFailure"],
    matcher: "Bash|Edit|Write|NotebookEdit",
    decide,
};

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static FILE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(^|/)README(\.[A-Za-z0-9]+)?$"));
// A command that can take a directory's files with it, or have git bring some, naming none of them.
static TAKES: Lazy = Lazy::new(
    |t| {
        let any = |words: &[&str]| words.iter().any(|w| t.contains(w));
        let brought = [
            "merge",
            "pull",
            "cherry-pick",
            "revert",
            "apply",
            "am",
            "stash",
        ];
        any(&["rm", "mv", "clean", "checkout", "restore"]) || (t.contains("git") && any(&brought))
    },
    || re(r"\b(?:rm|mv|clean|checkout|restore|merge|pull|cherry-pick|revert|apply|am|stash)\b"),
);
// A command that can bring a directory's files with it, or delete those it finds (`by_tree`).
static BRINGS: Lazy = Lazy::new(
    |t| ["cp", "mv", "rsync", "find"].iter().any(|w| t.contains(w)),
    || re(r"\b(?:cp|mv|rsync|find)\b"),
);
// The places in a command where a README would be written (a redirect, `sed -i`, `tee`, a copy's or move's second word), a variable's
// characters allowed in the path: what judges a destination the walk cannot resolve.
static UNRESOLVED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:>>?\s*|sed\s+-i\b[^;|&]*?|tee\s+(?:-a\s+)?|cp\s+\S+\s+|mv\s+\S+\s+)[\w./${}`-]*README(?:\.[A-Za-z0-9]+)?(?=\s|$)",
    )
});
// A Python program's README literal in a write position: written in place (`Path('README.md').write_text`, `.write_bytes`), or opened in a
// write mode (`open(os.path.join(d, 'README.md'), 'w')`, `(d / 'README.md').open('w')`). Its first group is the name alone.
static PY_WRITE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r#"(?i)(?<![\w.-])(README(?:\.[A-Za-z0-9]+)?)['"][\s)]*(?:\.write_(?:text|bytes)|(?:\.open\(|,)\s*(?:mode\s*=\s*)?['"][bt+]*[wax][bt+]*['"])"#,
    )
});
// The name one README of a program is given while its place alone is asked for (`unplaced`).
const ASKED: &str = "README.karoasked";
// Where a program whose directory is unknown is taken to stand, so a path it spells in full is told from a relative one: deep enough
// that a path's `..`s stay under its first part, `LOST_ROOT`.
const LOST: &str = "/.karo-readme-lost/d/d/d/d/d/d/d/d/d/d/d/d";
const LOST_ROOT: &str = "/.karo-readme-lost";
// A Python line that writes a file: a write, an open (its read-only opens exempt by the literal reader), a move or a removal.
static PY_WRITES: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\.write(?:_text|_bytes)?\(|\bopen\(|\.(?:touch|unlink|rename)\(|\bshutil\.\w+\(|\bos\.(?:rename|replace|remove|unlink)\(",
    )
});
// A `mktemp` substitution, with the directory its `-p` names.
static MKTEMP: LazyLock<Regex> =
    LazyLock::new(|| re(r"\$\(\s*mktemp\b(?:[^()]*?\s-p\s+([^\s()]+))?[^()]*\)"));
// The shells whose `-c` program is walked as a command of its own.
const SHELLS: [&str; 4] = ["bash", "sh", "dash", "zsh"];
// A call that makes a work tree, whose new directory is not on disk when the guard reads: git's own global options (its valued
// ones with their values), then the subcommand `worktree add` or `clone`, and its arguments. Only options may stand between, so a
// word after a subcommand - a commit message's "the clone step", `git grep -n clone` - is no such call. A match inside quoted text
// writes its probe (the `touch` that `made_trees` puts in the call's place) there, where the walk finds no write. A word takes a quote
// only whole and with no space inside, so a message's closing quote is never taken for an argument: `git commit -m "git clone the
// tree"` would otherwise lose it to the probe.
static MAKES: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r#"\bgit((?:[ \t]+(?:(?:{})[ \t]+(?:'[^'\s]*'|"[^"\s]*"|[^\s;|&'"])+|-(?:'[^'\s]*'|"[^"\s]*"|[^\s;|&'"])+))*)[ \t]+(worktree[ \t]+add|clone)\b((?:[ \t]+(?:'[^'\s]*'|"[^"\s]*"|[^\s;|&'"])+)*)"#,
        karo_text::spelled::GIT_VALUED.join("|")
    ))
});
// The files a made work tree's call is written as, for the walk to resolve, each followed by the call's number (`made_trees`):
// the source's, whose place says whether it is this project's, and the new work tree's own.
const MADE: &str = ".karo-readme-made.";
const PLACE: &str = ".karo-readme-place.";
// The word a `git worktree add` is asked by, its number after it, where the command names a `GIT_DIR`: the walk's own reading of the call
// (`Walk.gits`) says which repository it lands in.
const RUN: &str = "karo-readme-run.";
static PROBE: LazyLock<Regex> = LazyLock::new(|| re(r"/\.karo-readme-(made|place)\.(\d+)$"));
// What the walk keeps of a segment (`karo_tree_walk::tree`'s `Target.segment`): a probe whose place it cannot resolve, cut there, has lost
// its number.
const SEGMENT_KEPT: usize = 120;
// A quoted string held in a string's text (`'(tmp / "README.md").write_text(1)'`): the string is a program's text, not a path.
static HELD: LazyLock<Regex> = LazyLock::new(|| re(r#"(['"])[^'"]*\1"#));

// PROCESS: README_WRITTEN_BY_GM.readme_refused
// Whether a path is a README by its name.
fn named(path: &str) -> bool {
    FILE.is_match(path.trim_matches(['\'', '"']))
        .unwrap_or(false)
}

// PROCESS: README_WRITTEN_BY_GM.tree_bounds
// Whether a path lies in the tree: the mirror, one of its clones, or a copy of this project anywhere else (`copy`).
fn in_tree(path: &str, main: &str) -> bool {
    matches!(classify(Some(path), main), "main" | "clone") || copy(path, main)
}

// PROCESS: README_WRITTEN_BY_GM.tree_bounds
// Whether a path lies in a copy of this project outside the mirror and its clones, known by what its directory is, never by its
// path: the repository nearest above it is a copy when its common git dir is the mirror's or a clone's (a `git worktree add` into
// scratch), or its origin is this repository - the mirror, a clone, the mirror's own origin by any scheme, or a local repository that is
// itself a copy, followed three hops. A scratch repository of its own, a clone of another repository and a directory in no repository
// are not. It is read from the disk, with no process started. `classify` stays a rule of paths alone, because every other guard's walk
// reads it (`main_tree_hooks` moves a write by it).
fn copy(path: &str, main: &str) -> bool {
    Path::new(path)
        .ancestors()
        .skip(1)
        .find_map(repo)
        .is_some_and(|git| ours(&git, main, 3))
}

// The common git dir of the repository whose work tree is `dir`, by the layout resolver: its `.git` directory, or the git dir a `.git`
// file names (a worktree's, as every `.worktrees/<role>` tree has, or a submodule's; relative to `dir` or absolute), through that git
// dir's `commondir` where it has one. A `dir` with no `.git` of its own is none, though the resolver would walk up from it: `copy`
// already goes through the ancestors.
fn repo(dir: &Path) -> Option<String> {
    dir.join(".git").exists().then_some(())?;
    layout::common_dir(dir).map(|git| normpath(&git.to_string_lossy()))
}

// The common git dir of the mirror `main`, else `<main>/.git` (a fixture's mirror, read for its `origin` alone).
fn mirror_git(main: &str) -> String {
    repo(Path::new(main)).unwrap_or_else(|| format!("{main}/.git"))
}

// PROCESS: README_WRITTEN_BY_GM.tree_bounds
// Whether the repository whose git dir is `git` is this project's: the mirror's or a clone's, or its origin this repository.
fn ours(git: &str, main: &str, hops: u8) -> bool {
    let tree = |p: &str| matches!(classify(Some(&normpath(p)), main), "main" | "clone");
    let Some(url) = origin(git) else {
        return tree(git);
    };
    let local = url.strip_prefix("file://").unwrap_or(&url);
    // a local origin is followed to its own git dir: a work tree's, or a bare repository's own
    let next = || {
        repo(Path::new(local)).or_else(|| {
            Path::new(local)
                .join("objects")
                .is_dir()
                .then(|| normpath(local))
        })
    };
    tree(git)
        || tree(local)
        || origin(&mirror_git(main)).is_some_and(|m| key(&m) == key(&url))
        || (hops > 0 && local.starts_with('/') && next().is_some_and(|g| ours(&g, main, hops - 1)))
}

// The URL of a repository's `origin` remote, read from its git dir's `config`.
fn origin(git: &str) -> Option<String> {
    let text = std::fs::read_to_string(format!("{git}/config")).ok()?;
    let mut inside = false;
    text.lines().map(str::trim).find_map(|line| {
        if line.starts_with('[') {
            inside = line == "[remote \"origin\"]";
            return None;
        }
        let (k, v) = line.split_once('=')?;
        (inside && k.trim() == "url").then(|| v.trim().to_owned())
    })
}

// A remote's URL as the repository it names: its scheme and user dropped, an scp-style host's `:` a `/`, a trailing `/` and
// `.git` dropped - `git@github.com:EliAndrewC/karo.git` and `https://github.com/EliAndrewC/karo` are one, compared whole,
// so `.../diagram-research` is another.
fn key(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let rest = rest
        .split_once('@')
        .map_or(rest, |(_, r)| r)
        .trim_end_matches('/');
    rest.strip_suffix(".git")
        .unwrap_or(rest)
        .replacen(':', "/", 1)
}

// PROCESS: README_WRITTEN_BY_GM.destination_judged
// A Python program with each one-line string that holds a quoted string of its own blanked to `""`, read as Python's lexer reads
// it (a `#` outside a string ends the line's code, its comment dropped; a backslash escapes the next character; a string left open at
// its line's end kept as it is). Such a string is the program's text - a test's `write_text('(tmp / "README.md").write_text(1)')` -
// never a path, which holds no quoted string. An f-string's placeholder is code, not its text: one holding a string is put down as `{}`
// first, so `f"{cfg['dir']}/README.md"` is still read as a path, on a base the program computes.
fn without_held(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    for line in body.split_inclusive('\n') {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while let Some(&ch) = chars.get(i) {
            if ch == '#' {
                out.push('\n');
                break;
            }
            if ch != '\'' && ch != '"' {
                out.push(ch);
                i += 1;
                continue;
            }
            let Some((end, kept)) = string_at(&chars, i, f_prefixed(&out)) else {
                out.extend(&chars[i..]);
                break;
            };
            if HELD.is_match(&kept.replace('\\', "")).unwrap_or(false) {
                out.push_str("\"\"");
            } else {
                out.push(ch);
                out.push_str(&kept);
                out.push(ch);
            }
            i = end + 1;
        }
    }
    out
}

// Whether the string that opens after `before` is an f-string: `f`, `F`, or either beside an `r`, as a word of its own.
fn f_prefixed(before: &str) -> bool {
    let word = before
        .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or("");
    word.len() <= 2 && word.contains(['f', 'F']) && word.chars().all(|c| "rRfF".contains(c))
}

// The one-line string that opens at `open`: where its closing quote stands, and its content, each placeholder of an f-string (`f`) that
// holds a quote put down as `{}`. None where nothing closes it, or a placeholder of it, on the line.
fn string_at(chars: &[char], open: usize, f: bool) -> Option<(usize, String)> {
    let (mut kept, mut j) = (String::new(), open + 1);
    loop {
        let c = *chars.get(j).filter(|&&c| c != '\n')?;
        if c == chars[open] {
            return Some((j, kept));
        }
        // the characters read as one: an escape, a `{{`, or a placeholder whole
        let last = match c {
            '\\' => j + 1,
            '{' if f && chars.get(j + 1) == Some(&'{') => j + 1,
            '{' if f => placeholder_end(chars, j)?,
            _ => j,
        };
        let read = chars.get(j..=last)?;
        if last > j + 1 && read.iter().any(|c| matches!(c, '\'' | '"')) {
            kept.push_str("{}");
        } else {
            kept.extend(read);
        }
        j = last + 1;
    }
}

// Where the placeholder that opens at `open` closes, past the brackets and strings inside it.
fn placeholder_end(chars: &[char], open: usize) -> Option<usize> {
    let (mut depth, mut j) = (0_usize, open);
    loop {
        match *chars.get(j)? {
            '{' => depth += 1,
            '}' if depth == 1 => return Some(j),
            '}' => depth -= 1,
            '\'' | '"' => j = string_at(chars, j, false)?.0,
            _ => {}
        }
        j += 1;
    }
}

// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The file a file tool writes: `file_path`, or a NotebookEdit's `notebook_path`.
fn tool_file(input: &serde_json::Value) -> &str {
    Some(field(input, "file_path"))
        .filter(|p| !p.is_empty())
        .unwrap_or(field(input, "notebook_path"))
}

// The command with each directory that `mktemp` makes named, which the walk cannot run (`cd $(mktemp -d)`): it is scratch, outside the tree.
fn mktemp_named(cmd: &str) -> Cow<'_, str> {
    MKTEMP.replace_all(cmd, |c: &fancy_regex::Captures| {
        let dir = c.get(1).map_or("/tmp", |m| m.as_str());
        format!("{dir}/mktemp.scratch")
    })
}

// The file `sought` holds that `cmd`, run in `standing`, takes or puts in place through a directory it names, or None. `targets` are its
// walk's writes; a git command of its own is `through_git`'s.
pub(crate) fn through_dir(
    cmd: &str,
    standing: &str,
    targets: &[Target],
    sought: &Sought,
) -> Option<String> {
    by_dir::reached(targets, sought).or_else(|| by_tree::hit(&mktemp_named(cmd), standing, sought))
}

// The file `sought` holds that a git command among `gits` removes, renames or puts in place, by its name or through a directory, or None.
pub(crate) fn through_git(gits: &[GitRun], sought: &Sought) -> Option<String> {
    gits.iter().find_map(|run| by_git::hit(run, sought))
}

// What would write a README in the tree `main`, or None.
pub(crate) fn hit(event: &Event, main: &str, home: &str) -> Option<String> {
    let input = event.input.get("tool_input")?;
    // a README is named in the input, or lies in a directory that a command takes; with neither there the walk is spared
    let walked = input.to_string().to_ascii_lowercase().contains("readme")
        || TAKES.is_match(field(input, "command"));
    let brings = BRINGS.is_match(field(input, "command"));
    if !walked && !brings {
        return None;
    }
    if ["Write", "Edit", "NotebookEdit"].contains(&event.tool()) {
        // the same tree as a command's: a relative path, which no file tool sends, is judged one of its own
        let path = tool_file(input);
        let here = || !path.starts_with('/') || in_tree(&normpath(path), main);
        return (named(path) && here()).then(|| path.to_owned());
    }
    let cmd = field(input, "command");
    // an event with no `cwd` stands in the tree, so a relative README is still judged one of its own
    let standing = Some(field(&event.input, "cwd"))
        .filter(|c| !c.is_empty())
        .unwrap_or(main);
    let cmd = mktemp_named(cmd);
    // A work tree of this project the command makes is not on disk for `copy` to read: a README under its place counts as the tree's.
    // Where a place cannot be resolved, every README the command writes counts. The work trees made by a shell's `-c` program are among
    // these, whether the README is written inside that program or outside it.
    let made = made_all(&cmd, standing, main, home);
    let tree =
        |p: &str| in_tree(p, main) || made.as_ref().is_none_or(|m| m.iter().any(|d| under(p, d)));
    // PROCESS: README_WRITTEN_BY_GM.destination_judged
    // Each command a Python, Perl, Ruby or Node program runs, and each write of the last three, is judged as the shell's own, where the program stands (S2807, S2812). A program whose directory is
    // unknown stands at `LOST`, so a README it spells by a relative path counts, as one it opens does.
    let found = RefCell::new(None);
    let judge = |line: &str, at: &str| {
        let here = |p: &str| (at == LOST && under(p, LOST_ROOT)) || tree(p);
        let hit = line_hit(line, at, walked, &here, main, home);
        let is = hit.is_some();
        found.replace(hit);
        is
    };
    // a shell's `-c` program is asked too: its quotes, escaped, hide a Python program of its own from the command's reading
    std::iter::once(cmd.to_string())
        .chain(programs(&cmd))
        .any(|c| interp::any_run(&c, standing, LOST, 0, &judge));
    found.into_inner()
}

// The README one command line writes in the tree (`tree` says where it lies), standing in `standing`, or None: by the files it names
// where `walked`, and by a directory whose files it brings or deletes.
fn line_hit(
    cmd: &str,
    standing: &str,
    walked: bool,
    tree: &dyn Fn(&str) -> bool,
    main: &str,
    home: &str,
) -> Option<String> {
    let named = walked.then(|| command_hit(cmd, standing, tree, main, home));
    let sought = Sought {
        place: &|dir| tree(&format!("{dir}/README")),
        file: &|f| self::named(f) && tree(f),
        name: &self::named,
        main,
    };
    let brought = || by_tree::hit(cmd, standing, &sought);
    let brings = BRINGS.is_match(cmd);
    named.flatten().or_else(|| brings.then(brought).flatten())
}

// Whether a path is a directory or lies under it, component by component (`/scratch/wt-notes` is not under `/scratch/wt`).
fn under(path: &str, dir: &str) -> bool {
    path == dir
        || path
            .strip_prefix(dir.trim_end_matches('/'))
            .is_some_and(|r| r.starts_with('/'))
}

// A call's word as git reads it, for the walk to resolve where the command stands: under the call's `-C` (`at`) when relative
// there; a variable's or home's word (`$d/wt`, `~/wt`), and any word of a call with no `-C`, as it stands. It is never put under `.`:
// the walk takes `./$d/wt` for a directory under the command's own, and a README in `$d/wt` would pass.
fn at_git(at: Option<&str>, word: &str) -> String {
    match at {
        Some(c) if !word.starts_with(['/', '$', '~']) => format!("{c}/{word}"),
        _ => word.to_owned(),
    }
}

// Where a call's own options have git run (`-C`, each taken from the one before it) and the git directory they name (`--git-dir`), as
// written, each None where the call gives none.
fn git_place(opts: &[&str]) -> (Option<String>, Option<String>) {
    let bare = |w: &str| w.trim_matches(['\'', '"']).to_owned();
    let (mut at, mut dir, mut it) = (None::<String>, None, opts.iter());
    while let Some(opt) = it.next() {
        if *opt == "-C" {
            at = it.next().map(|w| at_git(at.as_deref(), &bare(w)));
        } else if *opt == "--git-dir" {
            dir = it.next().map(|w| bare(w));
        } else if let Some(d) = opt.strip_prefix("--git-dir=") {
            dir = Some(bare(d));
        }
    }
    (at, dir)
}

// The places of the work trees of this project a command makes (`made_trees`), and those its shells' `-c` programs make, whose
// calls are quoted text to the command's own walk; None where one cannot be resolved.
fn made_all(cmd: &str, standing: &str, main: &str, home: &str) -> Option<Vec<String>> {
    let mut places = made_trees(cmd, standing, main, home)?;
    for program in programs(cmd) {
        places.extend(made_all(&program, standing, main, home)?);
    }
    Some(places)
}

// The `-c` programs a command's shells run (`SHELLS`), each one word to the walk.
fn programs(cmd: &str) -> Vec<String> {
    shlex(cmd)
        .unwrap_or_default()
        .windows(3)
        .filter(|w| SHELLS.contains(&w[0].rsplit('/').next().unwrap_or("")) && w[1] == "-c")
        .map(|w| w[2].clone())
        .collect()
}

// A call's words that are neither an option nor an option's value (`valued`, the options whose value is the next word), unquoted.
fn positional<'a>(args: &[&'a str], valued: &[&str]) -> Vec<&'a str> {
    let (mut i, mut out) = (0, Vec::new());
    while let Some(a) = args.get(i) {
        if a.starts_with('-') {
            i += if valued.contains(a) { 2 } else { 1 };
            continue;
        }
        out.push(a.trim_matches(['\'', '"']));
        i += 1;
    }
    out
}

// The directory `git clone` makes from its source when given none: the source's last component, a trailing `/`, `/.git` and
// `.git` dropped (`/repo/.clones/c/` is `c`, `git@host:o/project.git` is `project`); None for a source that names none, or whose
// name is a variable's or a substitution's (`git clone $S`), known only once the shell expands it - a place failing closed.
fn humanish(src: &str) -> Option<String> {
    let s = src.trim_end_matches('/');
    let s = s.strip_suffix("/.git").unwrap_or(s).trim_end_matches('/');
    let name = s.rsplit(['/', ':']).next().unwrap_or(s);
    let name = name.strip_suffix(".git").unwrap_or(name);
    (!name.is_empty() && !name.contains(['$', '`'])).then(|| name.to_owned())
}

// PROCESS: README_WRITTEN_BY_GM.unresolved_refused
// The places of the work trees of this project a command makes, or None where one cannot be resolved: every README the command writes
// then counts, failing closed. Such a tree is made by a `git worktree add` whose repository (the git directory it names by `--git-dir` or
// `GIT_DIR`, else its `-C`, else where the command stands) is the tree, or by a `git clone` of this repository: a URL by the mirror's
// origin, a path in the tree, a copy, or a work tree an earlier call of the command makes. Its place is `worktree add`'s path or the
// clone's directory (else the one git names from the source), relative to the `-C` (a variable's or home's word as the walk expands it,
// `at_git`).
//
// Each source and place is resolved by the walk itself where the command stands when it runs, the call written as two numbered
// `touch`es there (`probed`); a source the walk cannot resolve (`read S; git clone $S y`) counts as this project's. A scratch clone of a
// repository of its own is no copy, and a README outside every place passes.
fn made_trees(cmd: &str, standing: &str, main: &str, home: &str) -> Option<Vec<String>> {
    if !MAKES.is_match(cmd).unwrap_or(false) {
        return Some(Vec::new());
    }
    let (probe, urls) = probed(cmd, origin(&mirror_git(main)).as_deref());
    // by the call's number, each directory its source and its place resolve to, None where the walk cannot tell
    let mut sources: Vec<Vec<Option<String>>> = vec![Vec::new(); urls.len()];
    let mut places = sources.clone();
    let walk = walk_judged(&probe, Some(standing), main, home);
    for t in walk.targets {
        let text = t.path.as_deref().unwrap_or(&t.segment).trim_end();
        let Some(c) = PROBE.captures(text).ok().flatten() else {
            // a probe the walk cut short, its place unresolved and its number lost: failing closed
            if t.path.is_none()
                && t.segment.starts_with("touch ")
                && t.segment.chars().count() >= SEGMENT_KEPT
            {
                return None;
            }
            continue;
        };
        let k: usize = c[2].parse().unwrap_or(usize::MAX);
        let found = if &c[1] == "made" {
            &mut sources
        } else {
            &mut places
        };
        if let Some(call) = found.get_mut(k) {
            call.push(t.path.as_deref().map(|p| {
                let d = p.rsplit_once('/').map_or("", |(d, _)| d);
                if d.is_empty() { "/" } else { d }.to_owned()
            }));
        }
    }
    for run in walk.gits {
        let k = run
            .args
            .first()
            .and_then(|a| a.strip_prefix(RUN)?.parse().ok());
        if let Some(call) = k.and_then(|k: usize| sources.get_mut(k)) {
            call.push(run.at);
        }
    }
    let mut made: Vec<Option<String>> = Vec::new();
    for ((url, source), place) in urls.into_iter().zip(sources).zip(places) {
        // this project's: a URL of the mirror's origin, a source in the tree or a git directory of it, under a place made before it, or
        // unresolved
        let project = |d: &str| {
            in_tree(&normpath(&format!("{d}/x")), main)
                || ours(d, main, 3)
                || made.iter().flatten().any(|m| under(d, m))
        };
        if url || source.iter().any(|d| d.as_deref().is_none_or(project)) {
            made.extend(place);
        }
    }
    made.into_iter().collect()
}

// A command with each call that makes a work tree written as the probes of its source and its place, numbered in order, and by that number
// whether the call clones a URL of the mirror's origin (`mirror`).
fn probed(cmd: &str, mirror: Option<&str>) -> (String, Vec<bool>) {
    let mut urls = Vec::new();
    let probe = MAKES.replace_all(cmd, |c: &fancy_regex::Captures| {
        let group = |g: usize| c.get(g).map_or("", |m| m.as_str());
        // a redirect ends the call's own words (`git clone src >/dev/null` names no directory)
        let args: Vec<_> = group(3)
            .split_whitespace()
            .take_while(|a| !a.contains(['<', '>']))
            .collect();
        let (at, dir) = git_place(&group(1).split_whitespace().collect::<Vec<_>>());
        let at = at.as_deref();
        let k = urls.len();
        let (mut asked, mut url) = (String::new(), false);
        let (source, place) = if group(2).starts_with("worktree") {
            // the shell's own `GIT_DIR` is the walk's to read, where the call stands
            if cmd.contains("GIT_DIR") {
                asked = format!("git{} rev-parse {RUN}{k} && ", group(1));
            }
            let free = positional(&args, git_valued("worktree"));
            let source = dir.map_or_else(|| at.unwrap_or(".").to_owned(), |d| at_git(at, &d));
            (source, free.first().map(|p| (*p).to_owned()))
        } else {
            let free = positional(&args, git_valued("clone"));
            let src = free.first().copied().unwrap_or("");
            let remote = (src.contains("://") && !src.starts_with("file://"))
                || (src.contains('@') && src.contains(':'));
            url = remote && mirror.is_some_and(|m| key(m) == key(src));
            let source = if remote {
                "/".to_owned()
            } else {
                at_git(at, src.strip_prefix("file://").unwrap_or(src))
            };
            let named = free.get(1).map(|p| (*p).to_owned());
            (source, named.or_else(|| humanish(src)))
        };
        urls.push(url);
        // a place relative to where git runs; none named (`git worktree add` alone) is one the walk cannot resolve
        let place = place.map_or_else(|| "$KARO_README_NO_PLACE".to_owned(), |p| at_git(at, &p));
        format!("{asked}touch {source}/{MADE}{k} && touch {place}/{PLACE}{k}")
    });
    (probe.into_owned(), urls)
}

// The README a command writes in the tree (`tree` says where it lies), standing in `standing`, or None.
fn command_hit(
    cmd: &str,
    standing: &str,
    tree: &dyn Fn(&str) -> bool,
    main: &str,
    home: &str,
) -> Option<String> {
    let walk = walk_judged(cmd, Some(standing), main, home);
    let sought = Sought {
        place: &|dir| tree(&format!("{dir}/README")),
        file: &|f| named(f) && tree(f),
        name: &named,
        main,
    };
    let found = walk
        .targets
        .iter()
        .find_map(|t| written(t, tree))
        .or_else(|| by_dir::reached(&walk.targets, &sought))
        .or_else(|| walk.gits.iter().find_map(|run| by_git::hit(run, &sought)))
        .or_else(|| by_merge::hit(cmd, (standing, home), &walk.gits, tree));
    // a shell's `-c` program is one word to the walk, which blanks it: its own writes are walked where the shell stands
    found.or_else(|| {
        programs(cmd)
            .iter()
            .find_map(|p| command_hit(p, standing, tree, main, home))
    })
}

// PROCESS: README_WRITTEN_BY_GM.destination_judged
// The README a write target puts in the tree, or None.
fn written(t: &Target, tree: &dyn Fn(&str) -> bool) -> Option<String> {
    if t.how == "read" {
        return None;
    }
    if let Some(body) = &t.program {
        return program_writes(body, t.path.as_deref(), tree);
    }
    match &t.path {
        Some(p) => (named(p) && tree(p)).then(|| p.clone()),
        // PROCESS: README_WRITTEN_BY_GM.unresolved_refused
        // a destination the walk cannot resolve (a variable read from input) is judged by where it stands in the segment, whose quoted text
        // and heredoc bodies the walk has already blanked: a README there counts, failing closed
        None => UNRESOLVED
            .find(&t.segment)
            .ok()
            .flatten()
            .map(|m| m.as_str().to_owned()),
    }
}

// PROCESS: README_WRITTEN_BY_GM.destination_judged
// The README a Python program writes in the tree, standing in `here` (None where unknown), or None.
fn program_writes(body: &str, here: Option<&str>, tree: &dyn Fn(&str) -> bool) -> Option<String> {
    // Only the lines that write are read: a literal that a line compares, passes on or reads is no destination, nor is a string's
    // text, triple-quoted or holding a quoted string of its own. A literal that is a path is resolved where the program stands, and a
    // README in the tree counts; where that directory is unknown, so does one at a relative path, and one spelled in full is judged by it.
    let text = without_held(&without_triples(body));
    let writing: String = text
        .lines()
        .filter(|l| PY_WRITES.is_match(l).unwrap_or(false))
        .collect::<Vec<_>>()
        .join("\n");
    let base = here.unwrap_or(LOST);
    let reads = |text: &str, want: &dyn Fn(&str) -> bool| {
        interp::program_names(text, Some(base), true, true, want)
    };
    if let Some(at) = reads(&writing, &|p| named(p) && (under(p, LOST_ROOT) || tree(p))) {
        // a path under `LOST` is shown as the program spells it, or by its name where its `..`s led out
        let spelled = at.strip_prefix(LOST).map(|r| r.trim_start_matches('/'));
        let name = || at.rsplit('/').next().filter(|_| under(&at, LOST_ROOT));
        return Some(spelled.or_else(name).unwrap_or(&at).to_owned());
    }
    unplaced(&writing, &reads)
}

// PROCESS: README_WRITTEN_BY_GM.unresolved_refused
// The first README in a write position of a program's writing lines whose place its literals do not tell (`Path(d) / 'README.md'`), or None:
// it counts, failing closed. Each is asked for itself, under a name of its own (`ASKED`), so one whose place is known says nothing of
// another. `reads` is the literal reader, handed the lines and what to look for.
fn unplaced(
    writing: &str,
    reads: &dyn Fn(&str, &dyn Fn(&str) -> bool) -> Option<String>,
) -> Option<String> {
    PY_WRITE
        .captures_iter(writing)
        .map_while(Result::ok)
        .find_map(|c| {
            let (write, name) = (c.get(0)?, c.get(1)?);
            let (before, after) = (&writing[..name.start()], &writing[name.end()..]);
            let asked = format!("{before}{ASKED}{after}");
            let placed = reads(&asked, &|p| p.ends_with(ASKED)).is_some();
            (!placed).then(|| write.as_str().to_owned())
        })
}

// `body` with each of its triple-quoted strings, a Python program's own words rather than its code, put down as `""`. The strings are
// shape's `triple_quoted_spans`, a scan rather than the pattern `(?s)"""(?:\\.|(?!""").)*"""|'''(?:\\.|(?!''').)*'''` that it equals:
// the pattern's backtracking held the guard past 10 s on an opening that nothing closes, with forty escapes after it. A test in `tests.rs`
// holds the two equal on every text of up to 5 pieces.
fn without_triples(body: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for (at, end) in triple_quoted_spans(body) {
        out.push_str(&body[from..at]);
        out.push_str("\"\"");
        from = end + 1;
    }
    out + &body[from..]
}

fn shown(event: &Event) -> String {
    let input = event.input.get("tool_input");
    let text = input.map_or("", |t| {
        Some(field(t, "command"))
            .filter(|c| !c.is_empty())
            .unwrap_or(tool_file(t))
    });
    text.chars().take(200).collect()
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let main = session.main().to_string_lossy().into_owned();
    if event.name != "PreToolUse" {
        return after::told(event, session, &main);
    }
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    // PROCESS: README_WRITTEN_BY_GM.gm_delegated_escape
    match escape_or_refuse(cmd, "README_OK") {
        Escape::Escaped(why) => {
            // ESCAPE RECORDED HERE: README_OK
            log::fire(
                "readme",
                "escaped",
                &why,
                "gm-authorized",
                &event.input,
                session,
            );
            return Vec::new();
        }
        Escape::Refused(text) => {
            log::fire(
                "readme",
                "blocked",
                &shown(event),
                "README_OK-no-reason",
                &event.input,
                session,
            );
            return vec![Answer::Refuse(text)];
        }
        Escape::None => {}
    }
    let home = karo_text::env::opt("HOME").unwrap_or_default();
    let Some(found) = hit(event, &main, &home) else {
        return after::marked(event, &main);
    };
    log::fire(
        "readme",
        "blocked",
        &shown(event),
        "readme-is-the-gm-s",
        &event.input,
        session,
    );
    // PROCESS: README_WRITTEN_BY_GM.knowledge_home
    // PROCESS: README_WRITTEN_BY_GM.readme_refused
    vec![Answer::Refuse(format!(
        "BLOCKED: writing a README ({found}).\n\n\
A README is not loaded into context; a directory CLAUDE.md is, whenever work happens there. Put it in:\n  \
- a CLAUDE.md in the directory it governs (a rule needed while working there), or\n  \
- a topic doc referenced from a CLAUDE.md (long content).\n\n\
READMEs are written by the GM, not by sessions. Only escape: when the GM delegated this edit in their\n\
own words, add README_OK to the command with a reason (2+ words, 8+ characters) quoting their authorization."
    ))]
}

#[cfg(test)]
mod tests;
