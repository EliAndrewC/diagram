// What a filing commits: the paths it was given, those the tick staged, and a split request's parts.

use super::*;

// What step 2 came to: whether a commit was made; the uncommitted paths it left, neither the coordinator's nor named; the paths
// `FILES=` named that were already committed, where nothing was committed now; and a line for each file split or rolled over on its way
// ([`requests_split`], [`rolled`]).
type Committed = (bool, Vec<String>, Vec<String>, Vec<String>);

// Of the paths `files` names, those committed already: tracked with nothing to add, or, where the deletion was committed by hand, in
// neither the index nor the tree but named by HEAD's history. A path untracked, ignored or never committed is not one, and its
// `git add` says why.
pub(super) fn already(tree: &Path, files: &[String]) -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    for f in files {
        let tracked = !git(tree, &["ls-files", "--", f])?.1.trim().is_empty();
        let changed = !git(tree, &["status", "--porcelain", "--", f])?
            .1
            .trim()
            .is_empty();
        let deleted = !tracked
            && std::fs::symlink_metadata(tree.join(f)).is_err()
            && !git(tree, &["log", "-1", "--format=%H", "--", f])?
                .1
                .trim()
                .is_empty();
        if (tracked && !changed) || deleted {
            done.push(f.clone());
        }
    }
    Ok(done)
}

// Step 2: the clone's own changes (the file's opening comment lists them) committed on HEAD as `msg`, any other changed path left as it
// stands and named. A `git add -u` in its place would sweep another agent's half-written draft into the session's commit.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.filings_own_files`
pub(super) fn committed(
    tree: &Path,
    msg: &str,
    files: &[String],
) -> Result<Result<Committed, String>, String> {
    let changed = git(tree, &["diff", "--no-renames", "--name-only", "-z"])?.1;
    let mut split = requests_split(tree, &changed)?;
    let (mut mine, mut left) = (Vec::new(), Vec::new());
    for p in changed.split('\0').map(str::trim).filter(|p| !p.is_empty()) {
        // a feature's report.md and its report/ parts, which make feature-report WRITE=1 writes, are the coordinator's; a plan.md is not,
        // since an open task's section stands in its own file
        if coordinator::kept_path(p)
            || super::super::carry::tasks_md(p)
            || report_path(p)
            || named(p, files)
            // a file of rulings whose only change is done rows appended
            || done_rows::settled_s(tree, p)?
        {
            mine.push(p.to_owned());
        } else {
            left.push(p.to_owned());
        }
    }
    // a report's new files - report.md the first time, its report/ parts - are untracked, so the list above never names them
    let new = karo_base::untracked::files(tree).ok_or("git could not list the untracked files")?;
    // and so are a review ledger month file a write started and a kept file opened under docs/ (`new_kept`)
    // and a file of rulings that a fix's done row opened (`done_rows`)
    for p in new {
        let kept = report_path(&p) || karo_records::ledger::folder::is_ledger(&p) || new_kept(&p);
        if kept || done_rows::settled_s(tree, &p)? {
            mine.push(p);
        }
    }
    mine.sort();
    // a rolling file of the project's or a crate's row index past the md-size bar is rolled over into its parts, which go into the commit; plan.md
    // is rolled over later, on the commit `staging` takes ([`settled`])
    split.extend(rolled::rolled(tree, &mine)?);
    let staged = git(tree, &["diff", "--cached", "--quiet"])?.0 != 0;
    // a named path committed already has nothing to add, and `git commit` would refuse with a message that does not say so
    let done = already(tree, files)?;
    let files: Vec<String> = files
        .iter()
        .filter(|f| !done.contains(f))
        .cloned()
        .collect();
    if mine.is_empty() && files.is_empty() && !staged {
        return Ok(Ok((false, left, done, split)));
    }
    if msg.trim().is_empty() {
        return Ok(Err("the clone holds changes to file and no MSG= names the commit: make file-staged MSG=\"<subject>\"".to_owned()));
    }
    // one `git add` for both lists: a deleted path is out of the index after the first, and a second that names it fails, that deletion
    // left staged
    let paths: Vec<&str> = mine.iter().chain(&files).map(String::as_str).collect();
    if !paths.is_empty() {
        must(tree, &[&["add", "--"], paths.as_slice()].concat())?;
    }
    must(tree, &["commit", "-q", "-m", msg])?;
    Ok(Ok((true, left, Vec::new(), split)))
}

// Each feature's request.md among the clone's changed paths `changed` (NUL-separated) that is past the md-size bar
// ([`archive::MD_BOUND`]), cut into its `request/` parts by `make request-split`'s own step ([`archive::request::write`]). That step
// stages the index and the parts, so step 2's commit takes them. A line is returned for each. The session appends to request.md often,
// and every request reaches `staging` through this filing: without the split here, one past the bar would turn the lane's next gate red
// on md-size.
fn requests_split(tree: &Path, changed: &str) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for p in changed.split('\0').map(str::trim) {
        // a feature's own request, in either layout of `specs/`
        let Some(feature) = spec_dir::feature_of(p)
            .filter(|(_, file)| *file == archive::request::REQUEST)
            .map(|(f, _)| f)
        else {
            continue;
        };
        let parts = archive::request::write(&spec_dir::dir(tree, feature))?;
        let at = spec_dir::rel(tree, feature);
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it was split (make request-split, 477 T294) and filed with its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("{at}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    Ok(said)
}

// Steps 3 and 4, run in a standing scratch tree ([`super::super::scratch_tree::standing`]) at `head`, so that a replay's checkout and a stopped replay's `reset --hard`
// ([`replay`]) never reach `tree`. A checkout made in the coordinator's tree while an agent commits there can leave that agent's commit
// on no branch, so at the clone's door the tree is never merged or reset; only [`filing`]'s one plain checkout onto the tip moves it
// afterward. It takes `develop`'s tip by its own sync (`scripts/sync-with-main.sh`'s `take_develop`).
//
// At the door of a tree the project files by its own command no session runs, so step 5 is done here: the tree is moved to the tip by a plain checkout, which carries its
// uncommitted work. Where that checkout would overwrite an edit, the edits are laid onto the tip's text ([`carried`]); where they do
// not lay, the tree is left at `head` and the second value says so.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout
pub(super) fn filed_aside(
    tree: &Path,
    head: &str,
    between: Option<&dyn Fn()>,
    door: Door,
) -> Result<(Filed, Option<String>), String> {
    let aside = super::super::scratch_tree::standing(tree, head)?;
    let done = match md_size::md_sized(aside.at(), head) {
        Ok(None) => filed(aside.at(), head, between),
        Ok(Some(why)) | Err(why) => Err(why),
    };
    drop(aside);
    let done = done?;
    if door == Door::Clone {
        return Ok((done, None));
    }
    // where staging moved, such a tree goes to its tip - or, where something was held, to its own commit merged with it
    let note = match done
        .as_ref()
        .ok()
        .and_then(|d| d.clone_at.as_ref().map(|at| (at, !d.held.is_empty())))
    {
        Some((to, kept_back)) => moved(tree, head, to, kept_back)?,
        None => None,
    };
    Ok((done, note))
}
