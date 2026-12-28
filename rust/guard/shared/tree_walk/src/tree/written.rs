// The files a command writes, one reading for the event log's `writes` and the coordinator guard's Bash rule: what the tree guards'
// walk ([`super::walk_judged`]) says the command wrote - a redirect, `sed -i` or `perl -pi`'s files, a file tool's (`cp`, `mv`, `tee`,
// `touch`, `rm` and the rest), `dd of=` - each an absolute path, once, in the walk's order, and after a Python program's target the
// files its literals name (`super::program`), each a regular file on disk. Left out: a program that only reads (`how` "read"), a
// target the walk cannot place, and a path that is a directory (a `make`, a `git` subcommand or a Python program writes where the
// shell stands).
//
// A git write is read by the files it names, or a file the coordinating session may not write (a held file) could be changed through
// git unseen: `checkout <rev> -- <paths>` (or
// `checkout <rev> <paths>`, `--ours`/`--theirs` on paths, a sole `checkout <path>` that is on disk), `restore <paths>` (not `--staged`
// alone, the index), `apply <patch>`'s `---`/`+++` files (not `--check`, `--stat`, `--numstat`, `--summary` or `--cached`), each
// resolved where git runs and kept even where it names a directory, since git writes the files under it. `stash pop|apply`, and an
// `apply` whose patch the hook cannot read or the same command writes first, are a write of where git runs, since only git could tell
// their files - but a patch the same command writes by a lone `git diff|show -- <files> > p` names those files from the repository's
// top ([`diffed`]), a word the shell would expand naming none. An applied patch's names are placed from the apply's own repository
// top, as git places them, and an `apply --directory` is a write of where git runs.
//
// A merge or cherry-pick names no file here: the coordinator guard judges it as a carry, another branch's work merged by hand
// (`COORDINATOR_ONLY_ORCHESTRATES.carries`), from [`git_args`]. Not read: `pull`, `reset`, `revert`, `clean`, a whole-tree `checkout`
// and a patch on stdin, none of which was found to write a held file in real use.

use std::path::Path;

mod acts;
mod git_writes;

pub use acts::{acts, Act};
pub use git_writes::{git_writes, GitWrite};

// A git command's subcommand and its words past it, from a walk target's `head`: its global options (`-C <dir>`, `-c <x>`, any flag)
// read past, its redirects left out; None where the head runs no git.
#[must_use]
pub fn git_args(head: &str) -> Option<(String, Vec<String>)> {
    let words = l7r_text::shape::shlex(head)
        .unwrap_or_else(|| head.split_whitespace().map(str::to_owned).collect());
    let mut it = words
        .into_iter()
        .skip_while(|w| l7r_text::spelled::name_of(w) != "git")
        .skip(1);
    let sub = loop {
        let w = it.next()?;
        if l7r_text::spelled::GIT_VALUED.contains(&w.as_str()) {
            it.next();
        } else if !w.starts_with('-') {
            break w;
        }
    };
    let args = unredirected(it);
    Some((sub, args))
}

// The words of a command with its redirects left out.
pub(super) fn unredirected<S: AsRef<str>>(words: impl Iterator<Item = S>) -> Vec<S> {
    let (mut it, mut args) = (words, Vec::new());
    while let Some(w) = it.next() {
        let op = w
            .as_ref()
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        if op.starts_with(['<', '>']) {
            // a bare operator takes the next word as its file; `2>&1` and `>f` are whole
            if op.trim_start_matches(['<', '>', '&']).is_empty() {
                it.next();
            }
        } else {
            args.push(w);
        }
    }
    args
}

// `args`' operands (all past a `--`) and its flags, `valued`'s taking the next word unless written `--name=value`.
#[must_use]
pub fn git_operands<'a>(args: &'a [String], valued: &[&str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut ops, mut flags, mut dashed, mut it) = (Vec::new(), Vec::new(), false, args.iter());
    while let Some(a) = it.next() {
        if dashed || !a.starts_with('-') {
            ops.push(a.as_str());
        } else if a == "--" {
            dashed = true;
        } else {
            if valued.contains(&a.as_str()) {
                it.next();
            }
            flags.push(a.split('=').next().unwrap_or(a));
        }
    }
    (ops, flags)
}

// The files a lone `git diff|show ... -- <files> > p` puts in its patch `p`, each from its repository's top as the patch's `a/` and
// `b/` names it. None where the redirect appends, the prefix or the paths' base is moved (`--relative`, `--no-prefix`, `--src-prefix`,
// `--dst-prefix`, `--output`), no `--` names the files, or a file is a directory, a glob, a pathspec magic, a variable or outside the
// repository whose top (its `.git`) the diff's place lies under.
fn diffed(t: &super::Target) -> Option<Vec<String>> {
    let (sub, args) = git_args(&t.head).filter(|_| t.redirect && !t.head.contains(">>"))?;
    let moved = [
        "--relative",
        "--no-prefix",
        "--src-prefix",
        "--dst-prefix",
        "--output",
    ];
    if !matches!(sub.as_str(), "diff" | "show")
        || args
            .iter()
            .take_while(|a| *a != "--")
            .any(|a| moved.iter().any(|m| a.starts_with(m)))
    {
        return None;
    }
    // where the diff runs: the shell's place, then each `-C` before the subcommand
    let words = l7r_text::shape::shlex(&t.head)?;
    let mut dir = t.at.clone().filter(|d| d.starts_with('/'))?;
    let mut it = words
        .iter()
        .skip_while(|w| l7r_text::spelled::name_of(w) != "git")
        .skip(1);
    while let Some(w) = it.next().filter(|w| *w != &sub) {
        if w == "-C" {
            let to = it.next()?;
            dir = super::normpath(&if to.starts_with('/') {
                to.clone()
            } else {
                format!("{dir}/{to}")
            });
        }
    }
    let top = Path::new(&dir)
        .ancestors()
        .find(|a| a.join(".git").exists())?
        .to_string_lossy()
        .into_owned();
    let files: Vec<&String> = args.iter().skip_while(|a| *a != "--").skip(1).collect();
    let mut names = Vec::new();
    for f in files {
        // a glob, a variable, a brace, a command or a home the shell expands names files the hook cannot read
        if f.contains(['$', '*', '?', '[', '{', '}', '`', '~', '!', '\\']) || f.starts_with(':') {
            return None;
        }
        let whole = super::normpath(&if f.starts_with('/') {
            f.clone()
        } else {
            format!("{dir}/{f}")
        });
        if Path::new(&whole).is_dir() {
            return None;
        }
        names.push(whole.strip_prefix(&format!("{top}/"))?.to_owned());
    }
    (!names.is_empty()).then_some(names)
}

// The files a git write names, relative to `at` where git runs (the module's head) - an applied patch's from the repository's
// top - `earlier` each file the command's earlier targets write, with the files a lone diff into it names ([`diffed`]); empty
// for every other git command.
fn git_named(
    sub: &str,
    args: &[String],
    at: &str,
    earlier: &[(String, Option<Vec<String>>)],
) -> Vec<String> {
    let place_in = |base: &str, p: &str| {
        (!p.contains('$')).then(|| {
            if p.starts_with('/') {
                super::normpath(p)
            } else {
                super::normpath(&format!("{base}/{p}"))
            }
        })
    };
    let place = |p: &str| place_in(at, p);
    let has = |flags: &[&str], names: &[&str]| flags.iter().any(|f| names.contains(f));
    match sub {
        "checkout" => {
            let (ops, flags) = git_operands(args, &["-b", "-B", "--orphan"]);
            let paths: Vec<&str> = if args.iter().any(|a| a == "--") {
                let after = args.iter().position(|a| a == "--").map_or(0, |k| k + 1);
                args[after..].iter().map(String::as_str).collect()
            } else if has(&flags, &["--ours", "--theirs"]) {
                ops
            } else if let [sole] = ops[..] {
                // a sole operand naming a file or directory on disk where git runs is a path git discards to, as
                // `checkout -- <path>` does; the hook reads the disk, not the refs, so a branch named like a file is the rare
                // over-refusal
                place(sole)
                    .filter(|p| Path::new(p).exists())
                    .map(|_| vec![sole])
                    .unwrap_or_default()
            } else {
                ops.into_iter().skip(1).collect()
            };
            paths.into_iter().filter_map(place).collect()
        }
        "restore" => {
            let (ops, flags) = git_operands(args, &["-s", "--source", "--pathspec-from-file"]);
            if has(&flags, &["--staged", "-S"]) && !has(&flags, &["--worktree", "-W"]) {
                return Vec::new();
            }
            ops.into_iter().filter_map(place).collect()
        }
        "apply" => {
            let (ops, flags) = git_operands(args, &["--directory", "--include", "--exclude"]);
            let reads = has(&flags, &["--check", "--stat", "--numstat", "--summary"])
                && !has(&flags, &["--apply"]);
            if reads || has(&flags, &["--cached"]) {
                return Vec::new();
            }
            // git applies a patch's names from the repository's top wherever in it git runs (`cd specs && git apply ../p` writes
            // `<top>/specs/x/plan.md`); outside one, where it runs, as patch does. A root moved by `--directory` is one the hook does
            // not follow: a write of where git runs
            if has(&flags, &["--directory"]) {
                return vec![at.to_owned()];
            }
            let top = Path::new(at)
                .ancestors()
                .find(|a| a.join(".git").exists())
                .map(|a| a.to_string_lossy().into_owned());
            let strip = flags
                .iter()
                .find_map(|f| f.strip_prefix("-p").and_then(|n| n.parse().ok()))
                .unwrap_or(1);
            // a patch the hook cannot read, or one an earlier target of the same command writes (`git diff > p; git apply p`, read
            // before the command and so before the redirect runs), is held as a write of where git runs, as stash pop is - unless
            // that one earlier write is a lone `git diff|show -- <files> > p`, whose patch names those files from its repository's
            // top
            let (mut texts, mut names) = (Vec::new(), Vec::new());
            for op in ops {
                let Some(p) = place(op) else {
                    return vec![at.to_owned()];
                };
                let writers: Vec<&Option<Vec<String>>> = earlier
                    .iter()
                    .filter(|(w, _)| *w == p)
                    .map(|(_, d)| d)
                    .collect();
                match (writers[..].first(), writers.len()) {
                    (Some(Some(diffed)), 1) if strip == 1 && top.is_some() => {
                        names.extend(diffed.iter().cloned());
                    }
                    (Some(_), _) => return vec![at.to_owned()],
                    (None, _) => match std::fs::read_to_string(p) {
                        Ok(text) => texts.push(text),
                        Err(_) => return vec![at.to_owned()],
                    },
                }
            }
            texts
                .iter()
                .flat_map(|text| patched(text, strip))
                .chain(names)
                .filter_map(|p| place_in(top.as_deref().unwrap_or(at), &p))
                .collect()
        }
        "stash" if matches!(args.first().map(String::as_str), Some("pop" | "apply")) => {
            vec![at.to_owned()]
        }
        _ => Vec::new(),
    }
}

// The files a patch's `---` and `+++` lines name, `strip` leading components dropped (git apply's `-p`), `/dev/null` left out.
fn patched(text: &str, strip: usize) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("+++ ").or_else(|| l.strip_prefix("--- ")))
        .map(|name| name.split('\t').next().unwrap_or(name).trim())
        .filter(|name| *name != "/dev/null")
        // a name of fewer components than `-p` strips is one git refuses
        .filter_map(|name| name.splitn(strip + 1, '/').nth(strip).map(str::to_owned))
        .collect()
}

// The revision a `restore` takes its files from (`-s <rev>`, `-s<rev>`, `--source <rev>`, `--source=<rev>`), the last where it names more.
#[must_use]
pub fn source_of(args: &[String]) -> Option<&str> {
    let mut source = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "-s" || a == "--source" {
            source = it.next().map(String::as_str);
        } else if let Some(v) = a.strip_prefix("--source=").or_else(|| {
            a.strip_prefix("-s")
                .filter(|v| !v.is_empty() && !a.starts_with("--"))
        }) {
            source = Some(v);
        }
    }
    source
}

// Whether a `checkout`'s or a `restore`'s words take a side of a conflict, or write the conflict out again, for the files they name.
#[must_use]
pub fn conflict_side(args: &[String]) -> bool {
    let sides = ["--ours", "--theirs", "-m", "--merge", "--conflict"];
    args.iter()
        .take_while(|a| *a != "--")
        .any(|a| sides.contains(&a.split('=').next().unwrap_or(a)))
}

// Whether a git write puts back the committed text: `checkout [HEAD] -- <paths>`, a sole `checkout <path>`, `restore` from no source or
// HEAD - not a revision's text, a conflict's side ([`conflict_side`]) or a patch.
#[must_use]
pub fn discard(sub: &str, args: &[String]) -> bool {
    match sub {
        _ if conflict_side(args) => false,
        "checkout" => {
            let before = args
                .iter()
                .position(|a| a == "--")
                .map_or(args, |k| &args[..k]);
            let (ops, _) = git_operands(before, &["-b", "-B", "--orphan"]);
            let dashed = before.len() < args.len();
            match ops[..] {
                [] => dashed,
                ["HEAD"] => true,
                [_] => !dashed,
                _ => false,
            }
        }
        "restore" => source_of(args).is_none_or(|s| s == "HEAD"),
        _ => false,
    }
}

// How a command writes a file: every write of it a git discard ([`discard`]), every write an append ([`appends`]), or anything else,
// the two mixed among it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    PutBack,
    Append,
    Change,
}

// Whether a walk target only adds to its file's end: a `>>` redirect whose segment holds no redirect that truncates, or a `tee -a`'s own
// file. A segment holding both (`a > x >> y`) is read as no append of either.
fn appends(t: &super::Target) -> bool {
    if t.redirect {
        let rest = super::redirect::no_file_out(&t.whole).replace(">>", "");
        return t.whole.contains(">>") && !rest.contains('>');
    }
    let words: Vec<&str> = t.whole.split_whitespace().collect();
    let tee = words
        .iter()
        .position(|w| l7r_text::spelled::name_of(w) == "tee");
    tee.is_some_and(|k| super::python::tee_files(&words[k..]).1)
}

// The files `command`, run where `cwd` stands ("" for nowhere known), writes, each once with its [`Way`].
fn writes(command: &str, cwd: &str, home: &str) -> Vec<(String, Way)> {
    let mut paths: Vec<(String, Way)> = Vec::new();
    let all = in_order(command, cwd, home);
    for (path, way) in all.into_iter().flat_map(|(_, files)| files) {
        match paths.iter_mut().find(|(p, _)| *p == path) {
            Some(seen) if seen.1 != way => seen.1 = Way::Change,
            Some(_) => {}
            None => paths.push((path, way)),
        }
    }
    paths
}

// Each write the walk finds, in the command's order, with the files it writes, each with its [`Way`].
fn in_order(command: &str, cwd: &str, home: &str) -> Vec<(super::Target, Vec<(String, Way)>)> {
    let walk = super::walk_judged(command, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let mut out = Vec::new();
    // each write so far with the files a lone diff into it names
    let mut writers: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for t in walk.targets.into_iter().filter(|t| t.how != "read") {
        let mut files: Vec<(String, Way)> = Vec::new();
        // a git write's own files where it runs, a directory it names kept
        let at = t
            .path
            .as_deref()
            .filter(|d| !t.redirect && d.starts_with('/'));
        let own = at
            .zip(git_args(&t.head))
            .map(|(dir, (sub, args))| (git_named(&sub, &args, dir, &writers), discard(&sub, &args)))
            .unwrap_or_default();
        if let Some(p) = t.path.as_deref().filter(|p| p.starts_with('/')) {
            writers.push((p.to_owned(), diffed(&t)));
        }
        for path in own.0 {
            files.push((path, if own.1 { Way::PutBack } else { Way::Change }));
        }
        let way = if appends(&t) {
            Way::Append
        } else {
            Way::Change
        };
        // a Python program's own files after where it stands: its literals, resolved where it runs, each a file on disk
        let named = t
            .program
            .as_deref()
            .zip(t.path.as_deref().filter(|d| d.starts_with('/')))
            .map(|(body, dir)| {
                super::program::all_program_names(body, Some(dir), true, true, &|p| {
                    Path::new(p).is_file()
                })
            })
            .unwrap_or_default();
        let own = t.path.clone().into_iter().map(|p| (p, way));
        for (path, way) in own.chain(named.into_iter().map(|p| (p, Way::Change))) {
            if path.starts_with('/') && !Path::new(&path).is_dir() {
                files.push((path, way));
            }
        }
        out.push((t, files));
    }
    out
}

// The files `command`, run where `cwd` stands ("" for nowhere known), writes.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_writes`
#[must_use]
pub fn written(command: &str, cwd: &str, home: &str) -> Vec<String> {
    writes(command, cwd, home)
        .into_iter()
        .map(|(p, _)| p)
        .collect()
}

// The files `command` only discards: every write of each a git discard, the committed text put back. The coordinator's allow-list leaves
// them free (`COORDINATOR_ONLY_ORCHESTRATES.git_discards`), since they bring no text the session wrote.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.git_discards`
#[must_use]
pub fn discards(command: &str, cwd: &str, home: &str) -> Vec<String> {
    writes(command, cwd, home)
        .into_iter()
        .filter_map(|(p, way)| (way == Way::PutBack).then_some(p))
        .collect()
}

// The files `command` may change the standing text of: each it writes but by an append alone or a git discard alone.
// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
#[must_use]
pub fn changes(command: &str, cwd: &str, home: &str) -> Vec<String> {
    writes(command, cwd, home)
        .into_iter()
        .filter_map(|(p, way)| (way == Way::Change).then_some(p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{changes, discards, written};
    use l7r_os::tempdir::TempDir;

    // An append and a git discard change no standing text; a truncation beside an append does.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.git_discards: the committed text put back is a discard, an older commit's is not.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn an_append_or_a_discard_alone_changes_no_standing_text() {
        // a real directory: where git runs is itself named as a file where it is none on disk
        let dir = TempDir::new("written-changes");
        let d = dir.path().to_string_lossy().into_owned();
        let f = format!("{d}/a.md");
        for free in [
            "echo x >> a.md",
            "echo x >> a.md 2>/dev/null",
            "echo x >> a.md 2>&1",
            "echo x | tee -a a.md",
            "git checkout -- a.md",
            "cat a.md",
        ] {
            assert!(changes(free, &d, "").is_empty(), "{free}");
        }
        for held in [
            "echo x > a.md",
            "echo x | tee a.md",
            "sed -i s/x/y/ a.md",
            "echo x >> a.md; sed -i s/x/y/ a.md",
            "echo x >> a.md; git checkout -- a.md",
            "git checkout main -- a.md",
            "git checkout HEAD~2 -- a.md",
            "git restore --source=HEAD~2 a.md",
            "rm a.md",
        ] {
            assert_eq!(changes(held, &d, ""), [f.clone()], "{held}");
            assert!(discards(held, &d, "").is_empty(), "{held}");
        }
        assert_eq!(discards("git checkout -- a.md", &d, ""), [f]);
        assert_eq!(changes("ls > b.md 2>> a.md", &d, "").len(), 2);
    }

    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_commands_files_are_named_once_and_a_read_a_directory_and_an_unplaced_write_are_not() {
        let dir = TempDir::new("written");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("p.md"), "x").unwrap();
        let got = written("echo a >> f.md; echo b >> f.md; cat g.md; make x", &d, "");
        assert_eq!(got, [format!("{d}/f.md")]);
        // a Python program's literal, a file on disk, after where it stands (a directory, left out)
        let program = "python3 - <<'PY'\nopen('p.md','w').write('y')\nPY";
        assert_eq!(written(program, &d, ""), [format!("{d}/p.md")]);
        // nowhere known: a relative write is placed nowhere
        assert!(written("echo a > f.md", "", "").is_empty());
    }

    // A path a program only quotes - a single-quoted path inside another string, a comment's - is no file it writes; the path it writes,
    // and a plain literal beside such a string, still are.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_path_quoted_inside_a_programs_string_or_comment_is_not_written() {
        let dir = TempDir::new("written-quoted");
        let d = dir.path().to_string_lossy().into_owned();
        for f in ["a.md", "Makefile", "out.md"] {
            std::fs::write(dir.path().join(f), "x").unwrap();
        }
        let py = |body: &str| written(&format!("python3 - <<'PY'\n{body}\nPY"), &d, "");
        let out = vec![format!("{d}/out.md")];
        // each body and what it was read to write, kept where that is not `out`, so that no line runs only on a failure
        let wrong: Vec<(&str, Vec<String>)> = [
            "open('out.md','w').write(\"see open('a.md','w') and open('Makefile','w')\")",
            "msg = \"x='Makefile'\"\nopen('out.md','w').write(msg)",
            "open('out.md','w').write('x')  # not open('Makefile','w')",
            "# open('a.md','w')\nopen('out.md','w').write('it\\'s \"Makefile\"')",
        ]
        .into_iter()
        .map(|body| (body, py(body)))
        .filter(|(_, got)| *got != out)
        .collect();
        assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
        // the path written stays named, whatever the strings beside it hold
        let body = "open('a.md','w').write(\"see 'Makefile'\")";
        assert_eq!(py(body), [format!("{d}/a.md")], "{body}");
    }

    // A program's root bound once at its top from its shell argument, `r = pathlib.Path(sys.argv[1])`, is a root as a literal is: the
    // files its own function writes onto it are named.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_root_the_program_takes_from_its_argument_places_the_files_written_onto_it() {
        let dir = TempDir::new("written-argv-root");
        let d = dir.path().to_string_lossy().into_owned();
        let crates = dir.path().join("c/rust/gate/crates");
        std::fs::create_dir_all(crates.join("plan/src/plan")).unwrap();
        std::fs::create_dir_all(dir.path().join("elsewhere")).unwrap();
        for f in ["plan/src/plan/lint.rs", "plan/src/plan.rs"] {
            std::fs::write(crates.join(f), "x").unwrap();
        }
        let body = "import sys, pathlib\nr = pathlib.Path(sys.argv[1])\ndef sub(rel, a, b):\n    p = r / rel\n    s = p.read_text()\n    p.write_text(s.replace(a, b))\nsub('plan/src/plan/lint.rs', 'x', 'y')\nsub('plan/src/plan.rs', 'x', 'y')\n";
        let want = [
            format!("{d}/c/rust/gate/crates/plan/src/plan/lint.rs"),
            format!("{d}/c/rust/gate/crates/plan/src/plan.rs"),
        ];
        let named = |cmd: &str| -> Vec<String> {
            written(cmd, &format!("{d}/elsewhere"), "")
                .into_iter()
                .filter(|p| p.contains("/crates/"))
                .collect()
        };
        let finding = format!("C={d}/c/rust/gate/crates; python3 -I - $C <<'EOF'\n{body}EOF");
        assert_eq!(named(&finding), want);
        // the word as written, a relative one where the shell stands, and `-c`'s program the same
        assert_eq!(
            named(&format!(
                "python3 - {d}/c/rust/gate/crates <<'EOF'\n{body}EOF"
            )),
            want
        );
        assert_eq!(
            named(&format!(
                "cd {d}/c && python3 - rust/gate/crates <<'EOF'\n{body}EOF"
            )),
            want
        );
        let bare = body
            .replace("pathlib.Path(sys.argv[1])", "sys.argv[1]")
            .replace("r / rel", "r + '/' + rel");
        assert_eq!(
            named(&format!(
                "python3 - {d}/c/rust/gate/crates <<'EOF'\n{bare}EOF"
            )),
            want
        );
        assert_eq!(
            named(&format!("python3 -c \"{body}\" {d}/c/rust/gate/crates")),
            want
        );
        // an argument the walk cannot bind, or one past the words, places nothing
        assert!(named(&format!("python3 - $UNSET_X <<'EOF'\n{body}EOF")).is_empty());
        assert!(named(&format!("python3 - <<'EOF'\n{body}EOF")).is_empty());
        // the reader's own forms: only a root's binding, a whole statement, its word a literal's text
        let arg = |n: usize| (n == 1).then(|| "/r".to_owned());
        let rooted = |b: &str| crate::tree::program::argv_rooted(b, &arg).into_owned();
        assert_eq!(
            rooted("import sys\nR = Path(sys.argv[1])\n"),
            "import sys\nR = Path('/r')\n"
        );
        for kept in [
            "R == sys.argv[1]\n",
            "R = sys.argv[a]\n",
            "R = sys.argv[2]\n",
            "R = sys.argv[1] + 'x'\n",
            "  R = sys.argv[1]\n",
            "R = len(sys.argv)\n",
        ] {
            assert_eq!(rooted(kept), kept);
        }
        let blank = |_: usize| Some("/a b".to_owned());
        assert_eq!(
            crate::tree::program::argv_rooted("R = sys.argv[1]", &blank),
            "R = sys.argv[1]"
        );
    }

    // A log a writing program only opens to read is no file it writes. Catches an `open` with `errors=` read as a write, a name's use taken from
    // an f-string's prefix (S2621), and a mode after such an argument unread.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_log_opened_with_its_errors_replaced_is_read() {
        let dir = TempDir::new("written-errors-replaced");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("a.log"), "x").unwrap();
        let named = |body: &str| written(&format!("python3 - <<'EOF'\n{body}\nEOF"), &d, "");
        let end = "open(q, 'w').write('x')";
        let log = format!("{d}/a.log");
        for read in [
            format!("for l in open('{log}',errors='replace'): pass\n{end}"),
            format!("f='{log}'\nfor l in open(f, encoding='utf8', errors='replace'): pass\np=f'b/{{q}}'\n{end}"),
        ] {
            assert!(named(&read).is_empty(), "{read}");
        }
        let write = format!("open('{log}',errors='replace',mode='w')\n{end}");
        assert_eq!(named(&write), [log]);
    }

    // A stdin `-` behind a flag taking its own word (`-W x -`), and a one-line `-c` program binding its root after `;`, read the root from
    // the program's argument as the plain forms do.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_root_from_the_argument_is_read_past_a_flag_word_and_after_a_semicolon() {
        let dir = TempDir::new("written-argv-root-t34");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::create_dir_all(dir.path().join("c")).unwrap();
        std::fs::write(dir.path().join("c/a.rs"), "x").unwrap();
        let named = |cmd: &str| -> Vec<String> {
            written(cmd, &d, "")
                .into_iter()
                .filter(|p| p.contains("/c/"))
                .collect()
        };
        let want = vec![format!("{d}/c/a.rs")];
        let body = "import sys\nr = sys.argv[1]\nopen(r + '/a.rs', 'w').write('x')\n";
        // a literal root after `;` is a root too, not only one at a line's start
        let lit =
            format!("import pathlib; r = pathlib.Path('{d}/c'); (r / 'a.rs').write_text('x')");
        assert_eq!(named(&format!("python3 - <<'EOF'\n{lit}\nEOF")), want);
        let block = format!("import pathlib\nif 1:\n    a = 1; r = pathlib.Path('{d}/c')\n(r / 'a.rs').write_text('x')\n");
        assert!(named(&format!("python3 - <<'EOF'\n{block}EOF")).is_empty());
        assert_eq!(
            named(&format!("python3 -W x - {d}/c <<'EOF'\n{body}EOF")),
            want
        );
        assert_eq!(
            named(&format!("python3 -X dev -I - c <<'EOF'\n{body}EOF")),
            want
        );
        let one =
            "import sys, pathlib; r = pathlib.Path(sys.argv[1]); (r / 'a.rs').write_text('x')";
        assert_eq!(named(&format!("python3 -c \"{one}\" {d}/c")), want);
        // the reader's own forms: a statement after `;` on a top-level line, never one inside a block or a string
        let arg = |n: usize| (n == 1).then(|| "/r".to_owned());
        let rooted = |b: &str| crate::tree::program::argv_rooted(b, &arg).into_owned();
        assert_eq!(
            rooted("R = sys.argv[1]; open(R, 'w')\n"),
            "R = '/r'; open(R, 'w')\n"
        );
        assert_eq!(
            rooted("import sys; R = Path(sys.argv[1])"),
            "import sys; R = Path('/r')"
        );
        for kept in [
            "if x:\n    a = 1; R = sys.argv[1]\n",
            "s = 'a; R = sys.argv[1]'\n",
            "f(a); R == sys.argv[1]\n",
        ] {
            assert_eq!(rooted(kept), kept);
        }
    }

    // A git write's files, where git runs; a directory it names kept; a merge, a switch and a read name none.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.git_writes.
    #[test]
    fn a_git_write_names_the_files_it_takes_where_git_runs() {
        let dir = TempDir::new("written-git");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::create_dir_all(dir.path().join("sub")).unwrap();
        let at = |cmd: &str| written(cmd, &d, "/home/u");
        let both = [format!("{d}/a.md"), format!("{d}/b/c.md")];
        assert_eq!(at("git checkout staging -- a.md b/c.md 2> /dev/null"), both);
        assert_eq!(at("git checkout HEAD~1 a.md b/c.md"), both);
        assert_eq!(
            at("git checkout --theirs a.md  # a comment"),
            [format!("{d}/a.md")]
        );
        assert_eq!(
            at(&format!("git -c x=y -C {d}/sub restore -s HEAD ../a.md")),
            [format!("{d}/a.md")]
        );
        assert_eq!(
            at("git restore --staged --worktree sub"),
            [format!("{d}/sub")]
        );
        assert_eq!(at("git stash apply"), [d.clone()]);
        std::fs::write(
            dir.path().join("p.patch"),
            "--- /dev/null\n+++ b/new.md\t2026\n--- a/b/c.md\n+++ b/b/c.md\n",
        )
        .unwrap();
        assert_eq!(
            at("git apply --index p.patch"),
            [format!("{d}/new.md"), format!("{d}/b/c.md")]
        );
        assert_eq!(at("git apply -p2 p.patch"), [format!("{d}/c.md")]);
        assert_eq!(at("git apply --stat --apply p.patch").len(), 2);
        // a patch the hook cannot read, or one the same command writes first, is a write of where git runs
        assert_eq!(at("git apply missing.patch"), [d.clone()]);
        assert_eq!(at("git apply $p"), [d.clone()]);
        let fresh = at("git diff -- a.md > p.patch; git apply p.patch");
        assert!(fresh.contains(&d), "{fresh:?}");
        // a sole checkout operand on disk where git runs is a path, a file's or a directory's; one not on disk a branch
        std::fs::write(dir.path().join("a.md"), "x").unwrap();
        assert_eq!(at("git checkout a.md"), [format!("{d}/a.md")]);
        assert_eq!(at("git checkout sub"), [format!("{d}/sub")]);
        // an absolute path is placed as itself; a global flag before the subcommand is read past
        assert_eq!(at("git checkout HEAD -- /x/../y.md"), ["/y.md".to_owned()]);
        assert_eq!(
            super::git_args("git --no-pager diff").map(|(s, _)| s),
            Some("diff".to_owned())
        );
        for none in [
            "git checkout main",
            "git checkout -b x",
            "git merge --no-edit staging",
            "git restore -S a.md",
            "git apply --check p.patch",
            "git apply --cached p.patch",
            "git stash",
            "git checkout -- $f",
            "git > out.txt",
        ] {
            assert!(at(none).iter().all(|p| p.ends_with("out.txt")), "{none}");
        }
        assert_eq!(
            super::git_args("git --config-env a.b=HOME diff").map(|(s, _)| s),
            Some("diff".to_owned())
        );
        assert_eq!(super::git_args("echo git"), None);
        assert_eq!(super::git_args("git -C"), None);
        let (sub, args) = super::git_args("timeout 5 git -C /x merge 'a b' < in 2>&1 >f").unwrap();
        assert_eq!((sub.as_str(), args), ("merge", vec!["a b".to_owned()]));
        assert_eq!(
            super::git_args("git log 'open").map(|(s, _)| s),
            Some("log".to_owned())
        );
    }

    // A patch the same command writes by a lone `git diff|show -- <files> > p` is read by those files, from the repository's top; any patch
    // whose files the diff cannot vouch for stays a write of where git applies it.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.git_writes.
    #[test]
    fn a_patch_a_lone_diff_writes_names_the_diffs_files() {
        let dir = TempDir::new("written-diffed");
        let base = dir.path().canonicalize().unwrap();
        let r = base.join("r");
        std::fs::create_dir_all(r.join(".git")).unwrap();
        std::fs::create_dir_all(r.join("sub")).unwrap();
        let r = r.to_string_lossy().into_owned();
        let at = |cmd: &str| written(cmd, &r, "/home/u");
        let names = |cmd: &str| at(cmd).into_iter().filter(|p| !p.ends_with("p.patch"));
        let x = format!("{r}/x.md");
        let y = format!("{r}/sub/y.md");
        assert!(names("git diff -- x.md > p.patch; git apply --3way p.patch").eq([x.clone()]));
        assert!(names("git -C sub diff -- y.md > p.patch; git apply p.patch").eq([y.clone()]));
        let show = format!("git -C / -C {r} show HEAD -- {r}/x.md > p.patch; git apply p.patch");
        assert!(names(&show).eq([x.clone()]));
        assert!(
            names("git --no-pager -C sub diff -- y.md > p.patch; git apply p.patch")
                .eq([y.clone()])
        );
        // git applies a patch's names from the repository's top wherever it runs, so an apply from a subdirectory names the same
        // files - a patch on disk's as a diff's
        let up = "git diff -- sub/y.md > p.patch; cd sub && git apply ../p.patch";
        assert!(names(up).eq([y.clone()]), "{up}");
        std::fs::write(base.join("r/d.patch"), "--- a/sub/y.md\n+++ b/sub/y.md\n").unwrap();
        assert_eq!(at("cd sub && git apply ../d.patch"), [y.clone()]);
        for whole in [
            "git diff -- x.md >> p.patch; git apply p.patch",
            "git diff --relative -- x.md > p.patch; git apply p.patch",
            "git diff -- sub > p.patch; git apply p.patch",
            "git diff -- '*.md' > p.patch; git apply p.patch",
            "git diff -- :x.md > p.patch; git apply p.patch",
            "git diff x.md > p.patch; git apply p.patch",
            "git diff -- ../out.md > p.patch; git apply p.patch",
            "git -C .. diff -- x.md > p.patch; git apply p.patch",
            "git diff -- x.md > p.patch; echo y > p.patch; git apply p.patch",
            "git diff -- x.md > p.patch; git apply -p2 p.patch",
            "git log -- x.md > p.patch; git apply p.patch",
            // a word the shell expands names files the hook cannot read
            "git diff -- sub/{y,x}.md > p.patch; git apply p.patch",
            "git diff -- `echo x.md` > p.patch; git apply p.patch",
            "git diff -- ~/x.md > p.patch; git apply p.patch",
            // a moved root (`--directory`) puts the names somewhere the hook does not follow
            "git diff -- x.md > p.patch; git apply --directory=sub p.patch",
            "git diff -- x.md > p.patch; git apply --directory sub p.patch",
        ] {
            assert!(at(whole).contains(&r), "{whole}");
        }
        let sub = format!("{r}/sub");
        assert_eq!(at("cd sub && git apply --directory=x ../d.patch"), [sub]);
        // outside any repository git applies as patch does, where it runs; a diff there vouches for nothing
        let outside = base.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("d.patch"), "+++ b/z.md\n").unwrap();
        let b = outside.to_string_lossy().into_owned();
        assert_eq!(written("git apply d.patch", &b, ""), [format!("{b}/z.md")]);
    }

    // A patch's repository top is the nearest `.git`, a directory or a worktree's file, so a tree under the checkout's `.worktrees/` is its
    // own top, never the checkout holding the common directory.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.git_writes.
    #[test]
    fn a_patchs_top_is_the_layout_tree_its_diff_runs_in() {
        let dir = TempDir::new("written-layout");
        let main = dir.path().canonicalize().unwrap().join("diagram");
        let tree = main.join(".worktrees/b1");
        std::fs::create_dir_all(main.join(".git/worktrees/b1")).unwrap();
        std::fs::create_dir_all(tree.join("sub")).unwrap();
        std::fs::write(tree.join(".git"), "gitdir: ../../.git/worktrees/b1\n").unwrap();
        let t = tree.to_string_lossy().into_owned();
        let got = written(
            "git -C sub diff -- y.md > p.patch; git apply p.patch",
            &t,
            "",
        );
        assert_eq!(got, [format!("{t}/p.patch"), format!("{t}/sub/y.md")]);
    }

    // A redirect's operator beside a file tool's operands is none of the tool's files: `tee -a a >> b` writes no file named `>>`.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
    #[test]
    fn a_redirect_beside_a_file_tools_operands_is_no_file_of_the_tool() {
        let dir = TempDir::new("written-tee");
        let d = dir.path().to_string_lossy().into_owned();
        let both = [format!("{d}/a.md"), format!("{d}/b.md")];
        assert_eq!(written("printf x | tee -a a.md >> b.md", &d, ""), both);
        assert_eq!(written("echo x | tee a.md 2>b.md", &d, ""), both);
        assert_eq!(written("cp x.md a.md > b.md", &d, ""), both);
        // an input redirect's file is read, never written
        assert_eq!(written("tee a.md < in.md > b.md", &d, ""), both);
    }

    // A git discard - the committed text put back (`checkout [HEAD] -- <paths>`, a sole path on disk, `restore` from no source or HEAD) -
    // is told from a write that brings other text (a revision, a side of a conflict, a patch); a path another write of the command also names
    // is no discard.
    // Asserts COORDINATOR_ONLY_ORCHESTRATES.git_discards.
    #[test]
    fn a_git_discard_is_told_from_a_git_write_of_other_text() {
        let dir = TempDir::new("written-discard");
        let d = dir.path().to_string_lossy().into_owned();
        std::fs::write(dir.path().join("a.md"), "x").unwrap();
        let a = [format!("{d}/a.md")];
        for put_back in [
            "git checkout -- a.md",
            "git checkout HEAD -- a.md",
            "git checkout a.md",
            "git restore a.md",
            "git restore -s HEAD a.md",
            "git restore -sHEAD a.md",
            "git restore --source=HEAD --staged --worktree a.md",
            "git checkout -- a.md 2>&1 | tail -1",
        ] {
            assert_eq!(discards(put_back, &d, ""), a, "{put_back}");
        }
        for other in [
            "git checkout staging -- a.md",
            "git checkout --theirs a.md",
            "git checkout -m -- a.md",
            "git restore --source=staging a.md",
            "git restore --theirs a.md",
            "git checkout --conflict=diff3 -- a.md",
            "git restore -s HEAD~1 a.md",
            "git restore -sstaging a.md",
            "git checkout -- a.md; echo y >> a.md",
            "echo y > a.md",
        ] {
            assert!(discards(other, &d, "").is_empty(), "{other}");
        }
    }
}
