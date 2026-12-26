// A task its builder found must wait on another: `make builder-done T= F= WAITS="T<n>"`, from the builder's own tree, writes the wait in
// the task's own file and frees the tree. A builder may write only its own tree, so without this it would hold a tree it can do nothing in
// until the session wrote the wait and released it by hand.
//
// 1. Refused, nothing done: a lane repair's tree, which no task's file is for; a hand-in base off `staging`, whose task files the ranking reads; a path still unmerged or a cherry-pick or merge under way, whose work cannot be kept
//    whole; and a wait that cannot be written (`Found::waits_on`).
// 2. The wait is committed on `staging`'s tip with git's plumbing, on an index of its own, and `staging` moved to it by the swap. The tree,
//    its index and its HEAD are not touched, so every refusal and every lost swap leaves the work as it stood. A lost swap writes the
//    wait again on the tip that stands, at most [`HAND_IN_TRIES`] times. No first pass is asked: only a task's file changes.
// 3. The tree's work is kept for the task's next tree, and the tree freed (`Found::freed_to_wait`). Where the work cannot be kept the tree is still
//    held, and the command run again finds its wait written and goes on from here.

use std::path::Path;

use l7r_gate_comments::comment_form::only::work_base;
use l7r_gate_core::Reply;
use l7r_gate_task_brief::builder_done::{self, Found, Words};
use l7r_text::builder_pool::Base;

use super::super::branches::{self, Swap, STAGING};
use super::super::unfinished::{git, git_dir};
use super::staged::{self, HAND_IN_TRIES};
use super::{io, kept_work, must, said, scratch_ref, FILES};

// The variable that asks it.
pub(super) const VAR: &str = "WAITS";

// `make builder-done T= F= WAITS="<tasks>"`: `args` the hand-in's (`<tasks> <feature>`), `base` the knob's reading, `model` the session's,
// which its commits name.
pub(super) fn run(
    args: &[String],
    cwd: &Path,
    (waits, model): (&str, &str),
    base: &Result<Base, String>,
) -> Reply {
    let knob = match base {
        Ok(b) => *b,
        Err(why) => return said(format!("hand-in: refused - nothing done: {why}\n"), 2),
    };
    let word = |i: usize| args.get(i).map_or("", String::as_str);
    let subject = format!(
        "waits: {} {} on {}, its tree freed",
        word(1).split('-').next().unwrap_or_default(),
        word(0),
        waits.trim()
    );
    let words = Words {
        msg: &subject,
        guard: "",
        model,
    };
    let f = match builder_done::found(args, cwd, words) {
        Ok(f) => f,
        Err(refusal) => return refusal,
    };
    match refusal(&f, knob) {
        Ok(None) => {
            waited(&f, waits).unwrap_or_else(|why| said(format!("builder-done: {why}\n"), 1))
        }
        Ok(Some(why)) => refused(&why),
        Err(why) => said(format!("builder-done: {why}\n"), 1),
    }
}

fn refused(why: &str) -> Reply {
    said(
        format!("builder-done: refused - nothing done, the tree still held: {why}\n"),
        2,
    )
}

// Why `f`'s tree cannot end so (step 1), if it cannot.
fn refusal(f: &Found, knob: Base) -> Result<Option<String>, String> {
    if let Some(repair) = f.repair() {
        return Ok(Some(format!("this tree is lane repair {repair}'s, which no task's file is for - say in your report what it waits on")));
    }
    if knob != Base::Staged {
        return Ok(Some(format!("WAITS writes the wait onto {STAGING}, and hand-in-base is {} - say in your report what the task waits on, for the session to write in its file's waits-on", staged::word(knob))));
    }
    let tree = f.tree();
    let dir = git_dir(tree)?;
    let under_way = ["CHERRY_PICK_HEAD", "MERGE_HEAD"]
        .iter()
        .any(|h| dir.join(h).exists());
    let unmerged = !must(tree, &["ls-files", "--unmerged"])?.is_empty();
    Ok((under_way || unmerged).then(|| "a merge or cherry-pick stands unfinished in it, so its work cannot be kept whole - resolve it and `git add` each path, or drop it, then run this again".to_owned()))
}

// Steps 2 and 3.
fn waited(f: &Found, waits: &str) -> Result<Reply, String> {
    let (on, at) = match written(f, waits)? {
        Ok(done) => done,
        Err(reply) => return Ok(reply),
    };
    let tree = f.tree();
    let from = work_base(f.common(), tree).unwrap_or_else(|| "HEAD".to_owned());
    let since = must(tree, &["merge-base", &from, "HEAD"])?;
    let (work, freed) = f.freed_to_wait(&since).map_err(|why| {
        format!("STOPPED - the wait on {on} stands on {STAGING}, but the work could not be kept: {why}\nthe tree is still held with its work; run this again")
    })?;
    // a stopped hand-in's scratch refs and files go with it: its work is in the kept commit
    kept_work::spent(f);
    for task in f.tasks() {
        git(tree, &["update-ref", "-d", &scratch_ref(f.feature(), task)])?;
    }
    let _ = std::fs::remove_dir_all(git_dir(tree)?.join(FILES));
    let (feature, tasks) = (f.feature(), f.tasks().join(","));
    let work = if work.is_empty() {
        "it held no work to keep".to_owned()
    } else {
        work
    };
    Ok(Reply {
        stdout: format!("builder-done: {feature} {tasks} waits on {on}, {at}; {} freed, {work} - nothing owed: write your report and end\n", tree.display()),
        stderr: freed.stderr,
        code: freed.code,
    })
}

// The wait written on `staging` (step 2): the tasks waited on and what the reply says of the write; or the reply that ends it here.
fn written(f: &Found, waits: &str) -> Result<Result<(String, String), Reply>, String> {
    let tree = f.tree();
    for _ in 0..=HAND_IN_TRIES {
        let Some(tip) = branches::tip(tree, STAGING)? else {
            return Ok(Err(refused(&format!("{STAGING} does not exist"))));
        };
        let w = match f.waits_on(waits, &tip) {
            Ok(w) => w,
            Err(why) => return Ok(Err(refused(&why))),
        };
        if w.files.is_empty() {
            let said = format!("as {} on {STAGING} already said", w.said);
            return Ok(Ok((w.on, said)));
        }
        let sha = committed(tree, &tip, &w.files, &f.message())?;
        staged::between();
        match branches::advance(tree, STAGING, &sha, &tip)? {
            Swap::Moved => {
                let short = sha.get(..10).unwrap_or(&sha);
                let said = format!("written in {} as {short}, {STAGING} moved to it", w.said);
                return Ok(Ok((w.on, said)));
            }
            Swap::Lost(_) => {}
        }
    }
    Ok(Err(said(format!("builder-done: STOPPED - nothing done: the swap of {STAGING} was lost {} times running; the tree is still held with its work - run it again\n", HAND_IN_TRIES + 1), 1)))
}

// The commit on `tip` that sets each of `files`, a path and its text, made without the tree's index, its files or its HEAD.
fn committed(
    tree: &Path,
    tip: &str,
    files: &[(String, String)],
    message: &str,
) -> Result<String, String> {
    let dir = git_dir(tree)?;
    let (file, index) = (dir.join("l7r-waits-text"), dir.join("l7r-waits-index"));
    let at = file.to_string_lossy().into_owned();
    let mut entries = Vec::new();
    for (path, text) in files {
        io(std::fs::write(&file, text))?;
        let blob = must(tree, &["hash-object", "-w", "--no-filters", &at])?;
        entries.push(format!("100644,{blob},{path}"));
    }
    let mut put = vec!["update-index", "--add"];
    for entry in &entries {
        put.extend(["--cacheinfo", entry]);
    }
    let made = kept_work::by_index(tree, &index, &["read-tree", tip])
        .and_then(|_| kept_work::by_index(tree, &index, &put))
        .and_then(|_| kept_work::by_index(tree, &index, &["write-tree"]))
        .and_then(|files| must(tree, &["commit-tree", &files, "-p", tip, "-m", message]));
    let _ = std::fs::remove_file(&index);
    let _ = std::fs::remove_file(&file);
    made
}
