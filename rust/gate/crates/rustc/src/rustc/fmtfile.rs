// `make format FILE=<path>`: rustfmt over the files named and nothing else. `make format` formats every crate, so a builder beside
// another's half-done files would otherwise have to run rustfmt by hand, outside make.
//
// The file goes to rustfmt on its standard input: given a path, rustfmt also formats every file that the named one declares as a `mod`.
// It runs from the file's directory, where it finds a `rustfmt.toml` as `cargo fmt` would, with the edition of the crate that owns the
// file, which `cargo fmt` passes too. The file is written only where rustfmt passed and changed it, so a formatted file keeps its time
// and no kept result moves. Formatting writes no build, so it takes no run lock (`locked_dispatch`), and a one-file format never waits
// for another run's tests.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex, PoisonError};

use fancy_regex::Regex;
use karo_gate_core::record::repo::cat_blobs;

pub(super) mod known;
use known::Known;

use super::assertline::{self, mend};
use super::{cover, own_writes, phase, re, World};
use crate::Reply;

static EDITION: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^\s*edition\s*=\s*"([0-9]+)""#));

const FORM: &str = "make format FILE=<path> (one file, or several: FILE=\"a.rs b.rs\") | make format CRATE=<dir> (one crate)";

fn usage(why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("karo-gate rust format --file: {why}\nusage: {FORM}\n"),
        code: 2,
    }
}

// The words of a run naming `--file`: the files and `--check`, or the usage where they are not a format's alone.
fn parse(args: &[String]) -> Result<(Vec<String>, bool), Reply> {
    if args.first().map(String::as_str) != Some("format") {
        return Err(usage(
            "--file names a file to format; no other check takes it",
        ));
    }
    let (mut files, mut check, mut rest) = (Vec::new(), false, args[1..].iter());
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--check" => check = true,
            "--file" => files.push(
                rest.next()
                    .ok_or_else(|| usage("--file wants a path"))?
                    .clone(),
            ),
            "--crate" => return Err(usage("FILE= and CRATE= together - name one")),
            other => return Err(usage(&format!("{other} is not a word of it"))),
        }
    }
    Ok((files, check))
}

// The toolchain's rustfmt, as `cargo_exe` finds cargo: the installed one, else the one on the path.
pub(super) fn rustfmt_exe(toolchain: &Path) -> String {
    let installed = toolchain.join("rustfmt");
    if installed.is_file() {
        installed.display().to_string()
    } else {
        "rustfmt".to_owned()
    }
}

// The crate that owns `file` under the tree's root: the nearest `Cargo.toml` above it that holds a package, and that package's edition
// (2015, rustfmt's and cargo's default, where it names none).
fn owner(root: &Path, file: &Path) -> Result<(PathBuf, String), String> {
    let manifest = file
        .ancestors()
        .skip(1)
        .take_while(|d| d.starts_with(root))
        .map(|d| d.join("Cargo.toml"))
        .find(|m| std::fs::read_to_string(m).is_ok_and(|t| t.contains("[package]")))
        .ok_or("no crate under the tree owns it")?;
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    match EDITION
        .captures(&text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
    {
        Some(e) => Ok((manifest, e.as_str().to_owned())),
        None if !text.contains("edition") => Ok((manifest, "2015".to_owned())),
        None => Err(format!(
            "its edition is not a literal in {} - name it there as edition = \"2021\"",
            manifest.display()
        )),
    }
}

// rustfmt with `words`, `text` on its standard input, from `dir`: its output, or its words where it failed.
fn rustfmt(world: &World, dir: &Path, words: &[&str], text: &str) -> Result<String, String> {
    let exe = rustfmt_exe(&world.path_dir);
    // a test's fake rustfmt answers here, nothing started; no other build asks
    #[cfg(test)]
    if let Some(ran) = super::tests::fakes::answer(
        Some(dir),
        &exe,
        &words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>(),
        &std::collections::BTreeMap::new(),
        text,
    ) {
        return if ran.code == 0 {
            Ok(ran.stdout)
        } else {
            Err(ran.stderr)
        };
    }
    let spawned = Command::new(exe)
        .args(words)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => return Err(format!("cannot start rustfmt: {e}\n")),
    };
    // rustfmt reads the whole input before it writes, so the input is written whole before the output is read
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(text.as_bytes());
    }
    // a wait that fails is a failed run with no words of its own
    let out = child.wait_with_output().ok();
    let passed = out.as_ref().is_some_and(|o| o.status.success());
    let (stdout, stderr) = out.map(|o| (o.stdout, o.stderr)).unwrap_or_default();
    if passed {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&stderr).into_owned())
    }
}

// What rustfmt makes of `text`; a `known` text is given back as it is, and no rustfmt started. One that rustfmt now leaves as it was is
// kept.
fn answer(
    world: &World,
    known: Option<&Known>,
    dir: &Path,
    edition: &str,
    text: &str,
) -> Result<String, String> {
    let line = known.and_then(|k| Some((k, k.line(world, dir, edition, text)?)));
    if line.as_ref().is_some_and(|(k, line)| k.has(line)) {
        return Ok(text.to_owned());
    }
    let got = rustfmt(world, dir, &["--edition", edition], text);
    if let (Some((k, line)), true) = (line, got.as_ref().is_ok_and(|g| g == text)) {
        k.keep(line);
    }
    got
}

// `formatted` written to `file` in place of `text`, once `first` has run. That may take part of a second, so an edit made meanwhile is
// looked for after it and kept: the file is then refused, not written over.
pub(super) fn written(
    file: &Path,
    text: &str,
    formatted: &str,
    first: &(dyn Fn() + Sync),
) -> std::io::Result<()> {
    first();
    if std::fs::read_to_string(file)? != text {
        return Err(std::io::Error::other(
            "it was edited while it was formatted, and is left as edited - run this again",
        ));
    }
    std::fs::write(file, formatted)
}

// PROCESS: COVERAGE_FLOOR_FULL.unrun_message_named
// One file formatted, or checked: its line for the reply, and whether it failed. `base` is the text against which an assert's message on
// a line of its own is judged new. With none it is the text before the format pass, so what the pass made is named; the builder's
// format gives the file at the tree's HEAD, so what the tree made is named, by the pass or by hand. `first` is called before a write.
fn one(
    world: &World,
    named: &str,
    check: bool,
    base: Option<&str>,
    known: Option<&Known>,
    first: &(dyn Fn() + Sync),
) -> Result<(String, bool), String> {
    let file = world.root.join(named);
    let shown = file
        .strip_prefix(&world.root)
        .unwrap_or(&file)
        .display()
        .to_string();
    if !file.is_file() {
        return Err(format!("{named}: no such file"));
    }
    if file.extension().and_then(|e| e.to_str()) != Some("rs") {
        return Err(format!("{named}: not a Rust file"));
    }
    let (manifest, edition) = owner(&world.root, &file).map_err(|why| format!("{named}: {why}"))?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{named}: {e}"))?;
    let began = karo_event_log::guards::event_log_hooks::began();
    let dir = file.parent().unwrap_or(&world.root);
    let counted = assertline::counted(manifest.parent().unwrap_or(&world.root), &file);
    // an assert's message on a line of its own is found here, where it is written: one the pass made, or, given a base, one the tree
    // made, even where rustfmt left the file as it was
    let unrun = |formatted: &str| {
        if counted && !check && (base.is_some() || formatted != text) {
            assertline::created(base.unwrap_or(&text), formatted)
        } else {
            Vec::new()
        }
    };
    let mut got = answer(world, known, dir, &edition, &text);
    let formatted = got.as_deref().unwrap_or_default();
    let (mut made, mut moved) = (unrun(formatted), String::new());
    if let Some((mended, count)) = mend::mended(formatted, &made) {
        // formatted again: the mends keep the pieces as they stood, and an assert may fit one line now
        if let Ok(again) = answer(world, known, dir, &edition, &mended) {
            made = unrun(&again);
            got = Ok(again);
            moved = mend::moved(&shown, count);
        }
    }
    let changes = got.as_ref().is_ok_and(|g| *g != text);
    let failed = got.is_err() || (check && changes) || !made.is_empty();
    // the builder's format has one line for its whole run (`format_changed`)
    if base.is_none() {
        phase::wrote(world, "format", &[&manifest], began, i32::from(failed));
    }
    Ok(match got {
        Err(words) => (format!("rust-checks: format FAILED on {shown}\n{words}"), true),
        Ok(_) if !changes && made.is_empty() => (format!("rust-checks: format on {shown}: already formatted\n"), false),
        Ok(_) if !changes => (assertline::listing(&[(shown, made)]), true),
        Ok(_) if check => (
            format!("rust-checks: format FAILED on {shown}: rustfmt would change it - run `make format FILE={shown}`\n"),
            true,
        ),
        Ok(formatted) => match written(&file, &text, &formatted, first) {
            Ok(()) if made.is_empty() => (format!("{moved}rust-checks: format on {shown}: formatted\n"), false),
            Ok(()) => (moved + &assertline::listing(&[(shown, made)]), true),
            Err(e) => (format!("rust-checks: format FAILED on {shown}: {e}\n"), true),
        },
    })
}

// How many files are formatted at once. A file waits almost wholly on its own rustfmt, half of whose time is its start, so one after
// another they took 26 s for 500. A knob, the commit hook's own number (`scripts/git-hooks/pre-commit`).
// PROCESS: GUESS
const AT_ONCE: usize = 8;

// `format` of each of `jobs`, [`AT_ONCE`] side by side, their answers in the jobs' order. A job reads, formats and writes its file
// itself: were the writes kept to the end, an edit made meanwhile would be lost. So no two jobs may name one file.
fn at_once<T: Send, R: Send>(jobs: Vec<T>, format: impl Fn(T) -> R + Sync) -> Vec<R> {
    let width = jobs.len().min(AT_ONCE);
    let queue = Mutex::new(jobs.into_iter().enumerate());
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..width {
            s.spawn(|| {
                while let Some((at, job)) = cover::next(&queue) {
                    let ran = format(job);
                    done.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((at, ran));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, ran)| ran).collect()
}

// `karo-gate rust format --file PATH... [--check]`: each file named, alone, and once however often it is named.
pub(super) fn format_files(world: &World, args: &[String]) -> Reply {
    let (files, check) = match parse(args) {
        Ok(parsed) => parsed,
        Err(reply) => return reply,
    };
    let (mut stdout, mut stderr, mut bad) = (String::new(), String::new(), 0);
    let mut met = BTreeSet::new();
    let files: Vec<&String> = files
        .iter()
        .filter(|named| {
            let at = world.root.join(named);
            met.insert(std::fs::canonicalize(&at).unwrap_or(at))
        })
        .collect();
    for ran in at_once(files, |named| one(world, named, check, None, None, &|| ())) {
        match ran {
            Err(why) => return usage(&why),
            Ok((line, false)) => stdout.push_str(&line),
            Ok((line, true)) => {
                bad += 1;
                stderr.push_str(&line);
            }
        }
    }
    Reply {
        stdout,
        stderr,
        code: i32::from(bad > 0),
    }
}

// The flag of the format that a builder's checks begin with.
pub(super) const CHANGED: &str = "--changed";

// The Rust files of `crates` the tree changed against its HEAD - edited, added or not yet tracked - that still stand.
fn changed_files(root: &Path, crates: &[String]) -> Vec<String> {
    let crates: Vec<&str> = crates.iter().map(String::as_str).collect();
    let since = karo_base::untracked::since(root, "HEAD");
    let mut args = vec!["diff", "-z", "--name-only"];
    args.extend(since.iter().map(String::as_str));
    args.push("--");
    args.extend(&crates);
    let mut files = super::kept::git_z(root, &args);
    files.extend(karo_base::untracked::under(root, &crates));
    files.retain(|f| crate::checks::has_ext(f, "rs") && root.join(f).is_file());
    files.sort();
    files.dedup();
    files
}

// Each of `files` as the tree's HEAD holds it, or empty where HEAD has no such file (or git cannot say), all from one git: a tree
// that merged can hold thousands of changed files, and a git each would cost seconds.
fn head_texts(root: &Path, files: &[String]) -> Vec<String> {
    let objects: Vec<String> = files.iter().map(|named| format!("HEAD:{named}")).collect();
    cat_blobs(root, &objects)
}

// `karo-gate rust format --changed --crate DIR...`: a builder's checks format before they check, so that no builder pays a red and a
// second run for a file only out of format. Each Rust file the tree changed under the crates named (against HEAD, the untracked ones
// too) goes through the one-file format above, and one line names what was rewritten. It is never the crate whole: another's file
// keeps its bytes, and the kept results of an unchanged file stand.
//
// What stays red is what a format cannot mend: a file rustfmt cannot read, and an assert's message that formats a value on a line of
// its own that HEAD did not have, whether the pass put it there or the builder wrote it so, since the landing's coverage run would refuse it
// (`assertline.rs`). `format --check` is the landing tier's.
//
// A text rustfmt has left as it was is not given to it again (`fmtfile/known.rs`), and the line says how many were known.
//
// THE CODE IS READ FOR THE KEPT OUTPUT ONLY WHERE A FILE IS WRITTEN (`own_writes::Rewrite`): most runs write none, and the two reads were
// most of what this took. ONE PHASE LINE A RUN, from the program's start to its answer, known texts or not: a line a file left out
// all that is done before the first rustfmt, and what follows the last.
pub(super) fn format_changed(world: &World, args: &[String]) -> Reply {
    let mut crates: Vec<String> = Vec::new();
    let mut rest = args.iter().skip(1).filter(|a| *a != CHANGED);
    while let Some(word) = rest.next() {
        match (word.as_str(), rest.next()) {
            ("--crate", Some(dirs)) => crates.extend(dirs.split_whitespace().map(str::to_owned)),
            _ => return usage("--changed takes --crate <dir> and nothing else"),
        }
    }
    if args.first().map(String::as_str) != Some("format") || crates.is_empty() {
        return usage("--changed is a format's, of the crates --crate names");
    }
    let files = changed_files(&world.root, &crates);
    let (mut rewrote, mut moved, mut stderr) = (Vec::new(), String::new(), String::new());
    let known = (!files.is_empty()).then(|| Known::of(world)).flatten();
    let rewrite = own_writes::Rewrite::of(world);
    // against the file as HEAD holds it: a message HEAD already had is no message this tree wrote
    let heads = head_texts(&world.root, &files);
    let jobs = files.iter().zip(heads).collect();
    let ran = at_once(jobs, |(named, head): (&String, String)| {
        one(world, named, false, Some(&head), known.as_ref(), &|| {
            rewrite.first()
        })
    });
    for (named, ran) in files.iter().zip(ran) {
        match ran {
            Err(why) => {
                stderr.push_str(&["rust-checks: format FAILED on ", &why, "\n"].concat());
            }
            Ok((line, true)) => stderr.push_str(&line),
            Ok((line, false)) if line.ends_with(": formatted\n") => {
                // what it moved stands before its own line
                moved.push_str(line.split("rust-checks: format on ").next().unwrap_or(""));
                rewrote.push(named.as_str());
            }
            Ok(_) => {}
        }
    }
    rewrite.end();
    let stood = known.map_or(0, Known::close);
    let stood = if stood > 0 {
        format!("{stood} known as formatted, ")
    } else {
        String::new()
    };
    let said = if rewrote.is_empty() {
        "nothing to rewrite".to_owned()
    } else {
        format!("rewrote {}", rewrote.join(", "))
    };
    let code = i32::from(!stderr.is_empty());
    let named = serde_json::Map::from_iter([("crates".to_owned(), serde_json::json!(crates))]);
    phase::wrote_with(world, "format", (world.began, code), named);
    Reply {
        stdout: format!(
            "{moved}rust-checks: format --changed over {}: {} changed Rust file(s), {stood}{said}\n",
            crates.join(" "),
            files.len()
        ),
        code,
        stderr,
    }
}
