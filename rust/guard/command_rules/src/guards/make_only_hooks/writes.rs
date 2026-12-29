// Whether a command writes a guard file: by its own words, through a name bound to one, or in a scratch place that is no guard's.

use super::*;
use crate::guards::guard_file_hooks::{main_checkout, permitted, scratch};
use crate::guards::readme_hooks::{through_dir, through_git, Sought};
use karo_project::Kept;
use karo_tree_walk::tree::written::conflict_side;

// The patterns over the text, for what the shell walk cannot see (a write inside `find -exec`) or cannot place. A name ends at a space,
// the end or a separator, so `do sed -i s/a/b/ Makefile; done` is caught too. Each is searched only in a text holding the word every
// match of it holds (`Lazy`), since a guard file's name can start anywhere: on a long text a search costs milliseconds. `Kept`: they are made
// of the folders the project names.
static SHELL_WRITES: Kept<[Lazy; 3]> = Kept::new(|| {
    [
        Lazy::new(
            |t| t.contains('>'),
            || {
                re(&format!(
                    r"(?<![-\w])>>?\s*[\w./-]*{g}(?:[\s;&|)]|$)",
                    g = *GUARD_FILE
                ))
            },
        ),
        Lazy::new(
            |t| t.contains("sed"),
            // to the end of its own line, or of the lines a `\` joins to it: the next line is another command's, which may only read the file
            || {
                re(&format!(
                    r"sed\s+-i\b(?:\\\n|[^;|&\n])*?{g}(?:[\s;&|)]|$)",
                    g = *GUARD_FILE
                ))
            },
        ),
        Lazy::new(
            |t| t.contains("tee"),
            || {
                re(&format!(
                    r"tee\s+(?:-a\s+)?[\w./-]*{g}(?:[\s;&|)]|$)",
                    g = *GUARD_FILE
                ))
            },
        ),
    ]
});
pub(super) static PY_WRITES: Kept<[Lazy; 2]> = Kept::new(|| {
    [
        Lazy::new(
            |t| t.contains(".write_text"),
            || {
                re(&format!(
                    r#"{g}["']\s*\)?\s*\)?\s*\.write_text"#,
                    g = *GUARD_FILE
                ))
            },
        ),
        Lazy::new(
            |t| t.contains("open("),
            || {
                re(&format!(
                    r#"open\(\s*["'][^"']*{g}["']\s*,\s*(?:mode\s*=\s*)?["'][wax]"#,
                    g = *GUARD_FILE
                ))
            },
        ),
    ]
});
// Whether a text holds one of the two writes `write_via_name` ties a bound name to; without one no binding matters.
fn writes_a_name(text: &str) -> bool {
    text.contains(".write_text") || text.contains("open(")
}
static BINDS: Kept<[Lazy; 2]> = Kept::new(|| {
    [
        Lazy::new(writes_a_name, || {
            re(&format!(
                r#"(\w+)\s*=\s*(?:pathlib\.)?Path\(\s*["'][^"']*{g}["']\s*\)"#,
                g = *GUARD_FILE
            ))
        }),
        Lazy::new(writes_a_name, || {
            re(&format!(
                r#"(\w+)\s*=\s*["'][^"']*{g}["']"#,
                g = *GUARD_FILE
            ))
        }),
    ]
});

// Whether a name is bound to a guard file's path and that same name is then written through: the two stand apart in the text, and only
// the name ties them.
pub(super) fn write_via_name(raw: &str) -> bool {
    BINDS
        .iter()
        .flat_map(|b| {
            b.captures_iter(raw)
                .map_while(Result::ok)
                .collect::<Vec<_>>()
        })
        .any(|m| {
            let name = fancy_regex::escape(m.get(1).map_or("", |g| g.as_str())).into_owned();
            hit(&re(&format!(r"\b{name}\.write_text\s*\(")), raw)
                || hit(
                    &re(&format!(
                        r#"\bopen\(\s*{name}\s*,\s*(?:mode\s*=\s*)?["'][wax]"#
                    )),
                    raw,
                )
        })
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.variable_once
// The variable one make invocation assigns twice, else "".
pub(super) fn doubled_var(clean: &str) -> String {
    for m in MAKE_ARGS.captures_iter(clean).map_while(Result::ok) {
        let mut seen = Vec::new();
        for assign in ASSIGN
            .captures_iter(m.get(1).or_else(|| m.get(2)).map_or("", |g| g.as_str()))
            .map_while(Result::ok)
        {
            let name = assign.get(1).map_or("", |g| g.as_str());
            if seen.contains(&name) {
                return name.to_owned();
            }
            seen.push(name);
        }
    }
    String::new()
}

pub(super) fn replace_suites(text: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for m in SUITE.find_iter(text).map_while(Result::ok) {
        out.push_str(&text[from..m.start()]);
        out.push_str(SUITE_NAME);
        from = m.end();
    }
    out + &text[from..]
}

// `cmd` with its body gone when the whole call is one `cat` or `tee` storing a heredoc (the shape of `STORED_HEREDOC`, its end read as
// bash reads it): text being stored names a guard file without writing one, and no other command in the call can run it.
pub(super) fn without_stored_text(cmd: &str) -> String {
    let Some(m) = STORED_HEREDOC.captures(cmd) else {
        return cmd.to_owned();
    };
    let text = |n: usize| m.get(n).map_or("", |g| g.as_str());
    let (dashed, delimiter, tabs) = (
        !text(1).is_empty(),
        [text(2), text(3), text(4)].concat(),
        text(6),
    );
    let ends_early = text(5).split('\n').any(|l| {
        (if dashed {
            l.trim_start_matches('\t')
        } else {
            l
        }) == delimiter
    });
    if ends_early || (!dashed && !tabs.is_empty()) {
        return cmd.to_owned();
    }
    let (start, end) = m.get(5).map_or((0, 0), |b| (b.start(), b.end()));
    format!("{}{}", &cmd[..start], &cmd[end..])
}

// The verdict of a command whose working directory is not known: its relative paths are read from `/`, so a path's own parts
// (`.settings/switches.toml`, `cd .settings && ... switches.toml`) still name the file. Only the tests and the refusal corpus
// enter here; a live call knows its directory and goes through `classify_at`.
#[cfg(test)]
pub(crate) fn classify(cmd: &str) -> String {
    classify_at(cmd, "/")
}

// A command that can take or replace a directory's files, naming none of them.
static TAKES: Lazy = Lazy::new(
    |t| {
        let words = [
            "rm",
            "mv",
            "cp",
            "install",
            "ln",
            "rsync",
            "find",
            "checkout",
            "restore",
            "clean",
            "merge-file",
        ];
        words.iter().any(|w| t.contains(w))
    },
    || re(r"\b(?:rm|mv|cp|install|ln|rsync|find|checkout|restore|clean|merge-file)\b"),
);

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// Whether a write of the walk reaches, through a directory or a glob, a file that `file` holds: `rm -r scripts/make` takes the files there,
// and `cp /tmp/rust.mk scripts/make/` puts one there, neither by its path.
// A git command that takes one or puts it in place counts too, by its name as well, but not where a permit (`make guard-edit`) stands for
// the file: the Edit tool, which a permit opens elsewhere, can neither remove nor rename one. A side of a conflict taken passes: git gives
// these options no commit's text, only the text of a branch being merged, or, with no conflict, the index's (14 of a week's commands).
//
// A shell's body is read as a command of its own (`depth` counts them). A `for` loop is not: the walk reads its variable at each of its
// words, and one reading for each word of each loop took over a minute on two loops of six and twelve words (2026-12-28).
pub(super) fn reaches(cmd: &str, here: &str, file: &dyn Fn(&str) -> bool, depth: usize) -> bool {
    if !TAKES.is_match(cmd) {
        return false;
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let Walk {
        targets, mut gits, ..
    } = walk_scripts(cmd, Some(here), "", &home);
    gits.retain(|g| !(["checkout", "restore"].contains(&g.sub.as_str()) && conflict_side(&g.args)));
    let sought = Sought {
        place: &|dir| kept(cmd) || !scratch(dir),
        file,
        name: &|_| false,
        main: &main_checkout(),
    };
    let unpermitted = |f: &str| file(f) && !permitted(f);
    let by_git = Sought {
        file: &unpermitted,
        ..sought
    };
    through_dir(cmd, here, &targets, &sought).is_some()
        || through_git(&gits, &by_git).is_some()
        || (depth < interp::DEPTH
            && interp::bodies(cmd).iter().any(|body| match body {
                Body::Shell(text) => reaches(text, here, file, depth + 1),
                Body::Program { .. } => false,
            }))
}

// Whether a command can make a path that looks like scratch a tree's (`walked_write`).
pub(super) fn kept(cmd: &str) -> bool {
    let words: Vec<&str> = cmd.split_whitespace().collect();
    cmd.contains("CDPATH") || words.windows(2).any(|w| w == ["worktree", "add"])
}

// Whether a segment writes text, or changes a file's mode, owner, time or directory alone (`NOT_TEXT`).
pub(super) fn text_tool(seg: &str) -> bool {
    let head = seg.split_whitespace().next().unwrap_or_default();
    seg.contains('>') || !NOT_TEXT.contains(&head.rsplit('/').next().unwrap_or(head))
}

// PROCESS: GUARD_EDIT_STATES_REASON.shell_route
// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.shell_guard_write
// What the shell walk makes of a command's writes - a redirect, `sed -i`, `perl -i`, `tee`, `cp`, `mv`, `install`, through the command's
// own `cd`s - judged by the one guard file list (`guard_file_hooks::held`): None where the shell writes a guard file, else the Python
// programs the walk (`targets`) read, each marked where the guard files it names all land in scratch. The Python patterns skip a marked
// one and read the rest as code alone.
//
// The shell writes one where a write of the walk lands on it, or where a pattern over `clean` (the command, its quotes and heredoc
// bodies blanked) hits a write the walk did not place in scratch. The walk reads a command at its head, so those patterns still judge
// what it cannot see (`find -exec sed -i`), and they hit too much: a `settings.json` in a scratch directory, a suite written after a
// `cd` into `tests/hooks`, a guard file's name written in scratch.
pub(super) fn walked_write(
    cmd: &str,
    clean: &str,
    targets: &[Target],
) -> Option<Vec<(String, bool)>> {
    // A program that the walk judged a read writes nothing, whatever directory it stands in; a writer is judged by where it stands and by
    // the files its body names. Two things can make a path that looks like scratch a tree's: a `CDPATH`, which can carry a `cd` out of
    // scratch and which the walk resolves only where the disk shows it, and a `worktree add`, which makes a project's worktree in scratch
    // before any pointer on disk shows it. A command naming either (`kept`) is judged by the guard files' names alone, wherever they land.
    let kept = kept(cmd);
    // in a `kept` command, a write the walk leaves unplaced, as after a `cd` under a `CDPATH` it cannot resolve, is judged by the names
    // its segment holds, read from `/` as `classify` reads a command whose directory is unknown
    let unplaced = |t: &Target| {
        t.path.is_none()
            && t.whole
                .split_whitespace()
                .any(|w| named(&format!("/{}", w.trim_matches(['"', '\'']))))
    };
    let on_guard = targets.iter().filter(|t| t.how != "read").any(|t| {
        (kept && unplaced(t) && text_tool(&t.whole))
            // a program's path is the directory it stands in, which below a guard crate's `src/` reads as a guard file: it is judged by the
            // files it names
            || t.path
                .as_deref()
                .filter(|_| t.program.is_none())
                .is_some_and(|p| (held(p) || (kept && scratch(p) && named(p))) && text_tool(&t.whole))
            || t.program.as_deref().is_some_and(|b| {
                // a program that changes no file writes none it names, though the walk may count it a writer where it stands
                if !interp::changes_files(b, t.path.as_deref()) {
                    return false;
                }
                // its literals are read where the program itself spells them, not inside another string
                let b = &interp::code(b);
                interp::program_names_guard(b, t.path.as_deref(), true)
                    || (kept && interp::program_names_named(b, t.path.as_deref()))
            })
    });
    // A guard file's name in scratch, or a name like one on a file that is none (`web/settings.json`), overrules the patterns hit by hit,
    // never for the whole command: a write beside it that the walk cannot place or see is still caught, as in
    // `cp Makefile /tmp/q/Makefile; find . -name x -exec sed -i s/a/b/ Makefile \;` or
    // `printf x > web/settings.json; F=$(ls); sed -i s/a/b/ $F/.claude/settings.json`.
    if on_guard || !scratch_hits_placed(&replace_suites(clean), targets, kept) {
        return None;
    }
    let programs = targets
        .iter()
        .filter_map(|t| {
            t.program.as_deref().map(|b| {
                let scratch =
                    !kept && interp::program_names_scratch(&interp::code(b), t.path.as_deref());
                (b.to_owned(), scratch)
            })
        })
        .collect();
    Some(programs)
}

// Whether each hit of the text patterns in `c` (the command, its quotes and heredoc bodies blanked) is a write the walk placed in
// scratch. The hit's statement is the stretch of `c` around it between two separators. It must pair with a segment of the walk whose
// writes all landed on no guard file, one of them carrying a guard file's name, and with no segment that is not so. A segment pairs with
// a statement whose words, quotes dropped, it holds in order under the same head, so the two pair however the walk renders a quoted
// word (kept, or `''`). A hit the walk did not see (in a `find -exec`) or could not place (`$F/Makefile`) pairs with no
// freed segment. A name like a guard file's on a file that is none (a `GUARD_NAMES` suffix, not `named`: `web/settings.json`) frees its
// segment too, even where `kept` leaves a guard file's own name in scratch to be judged by its name.
fn scratch_hits_placed(c: &str, targets: &[Target], kept: bool) -> bool {
    let hits: Vec<(usize, usize)> = SHELL_WRITES
        .iter()
        .flat_map(|p| p.find_iter(c).map_while(Result::ok))
        .map(|m| (m.start(), m.end()))
        .collect();
    if hits.is_empty() {
        return true;
    }
    let like = |p: &str| !named(p) && GUARD_NAMES.iter().any(|n| p.ends_with(n));
    let mut segments: Vec<(&str, bool, bool)> = Vec::new();
    for t in targets.iter().filter(|t| t.how != "read") {
        let p = t.path.as_deref();
        let (free, name) = (
            p.is_some_and(|p| !held(p)),
            p.is_some_and(|p| like(p) || (named(p) && !(kept && scratch(p)))),
        );
        // the segment whole: were it cut short, a long statement would lose its last word, which is its path
        match segments.iter_mut().find(|s| s.0 == t.whole) {
            Some(s) => (s.1, s.2) = (s.1 && free, s.2 || name),
            None => segments.push((&t.whole, free, name)),
        }
    }
    let segments: Vec<(Vec<String>, bool)> = segments
        .into_iter()
        .map(|(s, free, name)| (pair_words(&replace_suites(s)), free && name))
        .collect();
    hits.into_iter().all(|(at, end)| {
        let (from, to) = statement(c, at);
        let said = pair_words(&c[from..to]);
        let pairs = |freed: bool| segments.iter().any(|(w, f)| *f == freed && holds(w, &said));
        end <= to + 1 && pairs(true) && !pairs(false)
    })
}

// The stretch of `c` holding byte `at`, between two separators, as byte offsets. A separator is `;`, a newline, `|`, `(`, `)`, a
// backquote, or an `&` that is no redirect's: the `&` of `2>&1` and of `&>` belongs to its command, as the walk reads it.
fn statement(c: &str, at: usize) -> (usize, usize) {
    let b = c.as_bytes();
    let sep = |i: usize| match b[i] {
        b';' | b'\n' | b'|' | b'(' | b')' | b'`' => true,
        b'&' => !(i > 0 && matches!(b[i - 1], b'>' | b'<')) && b.get(i + 1) != Some(&b'>'),
        _ => false,
    };
    let from = (0..at).rev().find(|&i| sep(i)).map_or(0, |i| i + 1);
    let to = (at..b.len()).find(|&i| sep(i)).unwrap_or(b.len());
    (from, to)
}

// The shell's reserved words a statement may open with, which the walk's segment, starting at its command, does not hold.
const RESERVED: [&str; 10] = [
    "then", "do", "else", "elif", "if", "while", "until", "!", "{", "}",
];

// A statement's or a segment's words for pairing the two: each `<` and `>` a word of its own, quotes dropped, a word that was only
// quotes gone, a leading reserved word skipped, and a redirect to `/dev/null` or onto a descriptor (`2>&1`, `>&2`) gone with its
// descriptor, as the walk's segment drops them.
fn pair_words(text: &str) -> Vec<String> {
    let spaced = text.replace('>', " > ").replace('<', " < ");
    let out: Vec<String> = spaced
        .split_whitespace()
        .map(|w| w.replace(['\'', '"'], ""))
        .filter(|w| !w.is_empty())
        .collect();
    let lead = out
        .iter()
        .take_while(|w| RESERVED.contains(&w.as_str()))
        .count();
    let mut kept: Vec<String> = Vec::new();
    let mut i = lead;
    while i < out.len() {
        let ops = out[i..]
            .iter()
            .take_while(|w| *w == ">" || *w == "<")
            .count();
        let dropped = out
            .get(i + ops)
            .is_some_and(|t| t == "/dev/null" || t.starts_with('&'));
        if ops > 0 && dropped {
            if kept
                .last()
                .is_some_and(|w| w.chars().all(|c| c.is_ascii_digit()))
            {
                kept.pop();
            }
            i += ops + 1;
        } else {
            kept.push(out[i].clone());
            i += 1;
        }
    }
    kept
}

// Whether a segment's words hold a statement's, in order, under the same head.
pub(super) fn holds(segment: &[String], said: &[String]) -> bool {
    let mut rest = segment.iter();
    segment.first() == said.first() && said.iter().all(|w| rest.any(|s| s == w))
}

// Whether a name `clean` binds to a binary's path is run at a command position of `text` (its quotes kept, so `"$b"` is read):
// `b=~/x/karo-guard; $b --version` runs a binary whose path stands only in the binding.
pub(super) fn bound_run(clean: &str, text: &str) -> bool {
    BOUND
        .captures_iter(clean)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|n| n.as_str().to_owned()))
        .any(|name| {
            hit(
                &re(&format!(r#"{POS}"?\$(?:{name}|\{{{name}\}})(?:\W|$)"#)),
                text,
            )
        })
}
