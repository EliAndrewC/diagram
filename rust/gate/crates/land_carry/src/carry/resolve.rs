// The carry's conflict rules over a stopped pick's paths: [`resolve_all`] (all of them resolved, or none), [`resolve_parts`] (which also
// says what the archive rule resolved before a stop, for the next pass of `apply::resolve_kept`) and [`clean_boxes`] (a cleanly merged
// tasks.md's bare boxes).

use std::collections::HashMap;
use std::path::Path;

use l7r_records::features::archive::plan_parts;
use l7r_records::features::lookup;

use super::super::unfinished::{git, git_dir, lines};
use super::{
    boxes, claims_rows, decided, ident_json, merged_plan, record_file, refs_ident, resolved, Form,
    Rules, PAGE, RECORD,
};

// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// The stopped pick's conflicts resolved by every rule the carry has, where each has a rule that resolves it, all of them or none (but the archive's rule, which runs
// first and may have staged what it resolved before another path stops, [`resolve_parts`]): each path resolved with its rule's name, or
// each path that stops with why. `sha` is the commit picked, the side a cleanly merged tasks.md's boxes are restored from; it is named by
// its sha because a no-commit pick writes no `CHERRY_PICK_HEAD`.
pub fn resolve_all(
    root: &Path,
    unmerged: &[String],
    sha: &str,
    form: Form,
) -> Result<Result<Vec<String>, Vec<String>>, String> {
    resolve_among(root, unmerged, unmerged, sha, form)
}

// [`resolve_all`] over `these` of the pick's unmerged paths. `every` is all of them: a tasks.md among them is never taken as cleanly
// merged.
fn resolve_among(
    root: &Path,
    these: &[String],
    every: &[String],
    sha: &str,
    form: Form,
) -> Result<Result<Vec<String>, Vec<String>>, String> {
    Ok(resolve_parts(root, these, every, sha, (form, Rules::Every))?.1)
}

// Each path resolved with its rule, or each path that stops with why ([`resolve_among`]'s answer).
type Resolution = Result<Vec<String>, Vec<String>>;

// [`resolve_among`], and beside its answer, on a stop, what the archive rule had already resolved, written and staged. A pass that stops
// on another path has still resolved those, so the next pass of `apply::resolve_kept` reports them and never asks them again. Where
// nothing stops, the first list is empty and the resolved list holds them.
pub(super) fn resolve_parts(
    root: &Path,
    these: &[String],
    every: &[String],
    sha: &str,
    (form, rules): (Form, Rules),
) -> Result<(Vec<String>, Resolution), String> {
    let unmerged = these;
    let scratch = git_dir(root)?.join("l7r-carry");
    std::fs::create_dir_all(&scratch).map_err(super::super::io)?;
    let left = match rules {
        Rules::Every => HashMap::new(),
        Rules::Decided => decided::left(root, &scratch, unmerged, sha)?,
    };
    // a feature's archive index and note first, by the archive's own merge rule: two ticks can number their parts alike
    let ruled: &[String] = if left.is_empty() { unmerged } else { &[] };
    let archived = match l7r_records::features::archive::merge::resolve(root, ruled) {
        Ok(archived) => archived,
        Err(why) => return Ok((Vec::new(), Err(vec![why]))),
    };
    let merged: Vec<&String> = unmerged
        .iter()
        .filter(|p| *p != PAGE && *p != claims_rows::BLOCKS && refs_ident(p).is_none())
        .filter(|p| !archived.iter().any(|(a, _)| a == *p))
        .collect();
    // each review record after the rest, beside its feature's merged plan.md: the one resolved here, else the one the pick wrote
    let read = super::Unmerged::read(root, &merged)?;
    let mut texts: Vec<Option<Result<(String, &'static str), String>>> = merged
        .iter()
        .map(|p| (!record_file(p)).then(|| decided::text(root, &scratch, (p, &read), &left, sha)))
        .collect();
    for i in 0..merged.len() {
        if texts[i].is_none() {
            let plan = merged_plan(root, merged[i], &merged, &texts);
            texts[i] = Some(resolved(
                root,
                &scratch,
                (merged[i], &read),
                plan.as_deref(),
                sha,
            ));
        }
    }
    let texts: Vec<Result<(String, &'static str), String>> = texts.into_iter().flatten().collect();
    let _ = std::fs::remove_dir_all(&scratch);
    // an ident's refs.json is regenerated after the rest (below), so one whose directory holds no new-layout ident stops here
    let refs: Vec<(&String, &str)> = unmerged
        .iter()
        .filter_map(|p| refs_ident(p).map(|name| (p, name)))
        .collect();
    let stops: Vec<String> = merged
        .iter()
        .zip(&texts)
        .filter_map(|(p, t)| t.as_ref().err().map(|why| format!("{p} ({why})")))
        .chain(
            refs.iter()
                .filter(|(p, name)| !left.contains_key(*p) && !new_layout(root, name))
                .map(|(p, _)| format!("{p} (no new-layout ident stands to regenerate it from)")),
        )
        .chain(
            unmerged
                .iter()
                .filter(|p| !merged.contains(p))
                .filter_map(|p| left.get(p).map(|why| format!("{p} ({why})"))),
        )
        .chain(claims_rows::stop(root, sha, unmerged)?)
        .collect();
    let archived: Vec<String> = archived
        .iter()
        .map(|(p, rule)| format!("{p} ({rule})"))
        .collect();
    if !stops.is_empty() {
        shown(root, &merged, &texts, &stops)?;
        return Ok((archived, Err(stops)));
    }
    let mut done = archived;
    for (path, text) in merged.iter().zip(texts) {
        let (text, rule) = text.unwrap_or_default();
        std::fs::write(root.join(path), text).map_err(super::super::io)?;
        git(root, &["add", "--", path])?;
        done.push(format!("{path} ({rule})"));
    }
    done.extend(kept_once(root, &merged)?);
    // the process claims' blocks from the index as the rules above left it
    done.extend(claims_rows::written(root, sha, unmerged)?);
    let paths: Vec<&str> = merged.iter().map(|p| p.as_str()).collect();
    done.extend(super::ledger::rolled(root, &paths)?);
    // the generated page last, from the Makefile as the pick and the rules above left it
    if unmerged.iter().any(|p| p == PAGE) {
        let said = l7r_gate_cohort::make_docs::write(root);
        if said.code != 0 {
            return Err(format!("{PAGE} was not regenerated, the pick's other conflicts resolved and staged - {} - regenerate it (`make docs`), `git add` it and {}", said.stderr.trim(), form.then()));
        }
        git(root, &["add", "--", PAGE])?;
        done.push(format!("{PAGE} (regenerated)"));
    }
    // ...and each ident's refs.json from the tree as the rules above left it, whatever both sides held. That includes one git merged with
    // no conflict beside an `ident.json` merged here, since it lists the paths that file names
    let mut names: Vec<&str> = refs.iter().map(|(_, name)| *name).collect();
    names.extend(merged.iter().filter_map(|p| ident_json(p)));
    names.sort_unstable();
    names.dedup();
    if !names.is_empty() {
        let mut written =
            l7r_gate_process_checks::checks::process_idents::regenerate_refs(root, &names)?;
        written.extend(refs.iter().map(|(path, _)| (*path).clone()));
        written.sort();
        written.dedup();
        for path in &written {
            git(root, &["add", "--", path])?;
            done.push(format!("{path} (regenerated)"));
        }
    }
    // a tasks.md git merged cleanly keeps its boxes' lines too
    done.extend(clean_boxes(root, sha, every)?);
    Ok((Vec::new(), Ok(done)))
}

// Each feature whose plan.md or plan part a rule resolved, its plan read once: where both sides rolled the same sections over from one
// base into parts of different names, both parts are listed once the opening is merged as sets, and each section would be read twice. One
// copy of each is kept (`archive::plan_parts::once` of `l7r_records`) and the files staged; returns each file so changed.
fn kept_once(root: &Path, merged: &[&String]) -> Result<Vec<String>, String> {
    let mut dirs: Vec<String> = merged
        .iter()
        .filter(|p| super::plan_file(p))
        .map(|p| super::feature_dir(p))
        .collect();
    dirs.dedup();
    let mut done = Vec::new();
    for dir in dirs {
        let changed = l7r_records::features::archive::plan_parts::once(&root.join(&dir))?;
        done.extend(
            changed.iter().map(|f| {
                format!("{dir}{f} (a section both sides rolled over kept once, 477 T465)")
            }),
        );
    }
    Ok(done)
}

// Each `specs/open/features/*/tasks.md` the picked commit `sha` changes that git merged cleanly (not one of `unmerged`), its bare open boxes given the
// lines HEAD or `sha` holds under them ([`super::boxes`]) and staged; each file so changed. It is asked beside a conflict
// ([`resolve_all`]) and after a pick with none ([`super::taken::picked`] and the no-commit form's clean apply), where no conflict rule runs
// and a box whose lines the clone had lost would stay bare though the builder's tree holds them. The commit's own paths are read
// (`diff-tree`), and not the index's, which would be one more question of the whole tree at each apply.
pub fn clean_boxes(root: &Path, sha: &str, unmerged: &[String]) -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    let named = git(
        root,
        &["diff-tree", "--no-commit-id", "--name-only", "-r", sha],
    )?
    .1;
    for path in lines(&named) {
        let side = |rev: &str| git(root, &["show", &format!("{rev}:{path}")]).map(|said| said.1);
        // a part the commit removes has no boxes to restore, and no file to read
        if !super::tasks_md(&path) || unmerged.contains(&path) || !root.join(&path).exists() {
            continue;
        }
        let text = std::fs::read_to_string(root.join(&path)).map_err(super::super::io)?;
        let whole = boxes::restored(&text, [&side("HEAD")?, &side(sha)?]);
        if whole != text {
            std::fs::write(root.join(&path), whole).map_err(super::super::io)?;
            git(root, &["add", "--", &path])?;
            done.push(format!("{path} (a bare box's lines restored)"));
        }
    }
    Ok(done)
}

// Whether `docs/process/<name>/` holds a new-layout ident's decision files, which a `refs.json` is regenerated from.
fn new_layout(root: &Path, name: &str) -> bool {
    use l7r_gate_claims::claims::process::{NEW_LAYOUT, OLD_LAYOUT};
    let dir = root
        .join(l7r_gate_process_checks::checks::process_idents::DIR)
        .join(name);
    NEW_LAYOUT.iter().all(|f| dir.join(f).exists())
        && !OLD_LAYOUT.iter().any(|f| dir.join(f).exists())
}

// A stop's review records, written in the working tree as their rule merges them and each left unmerged. The pick fails the record's
// driver, and git then keeps ours' text with no conflict markers: a person who `git add`ed the file would drop the commit's own verdicts
// without a sign. Since the record is still unmerged, a hand-in's resume merges it again from its stages, beside the plan as then resolved;
// after a stopped `make carry`, the text written here is what a person adds. A record whose plan.md is itself a stop, or a task's file
// beside it, is left as git left it, since its merge reads the merged plan and there is none yet.
fn shown(
    root: &Path,
    merged: &[&String],
    texts: &[Result<(String, &'static str), String>],
    stops: &[String],
) -> Result<(), String> {
    for (path, text) in merged.iter().zip(texts) {
        let Ok((text, _)) = text else { continue };
        // a stop is its path and why
        let of_plan = |stop: &String, dir: &str| {
            let file = stop.split(" (").next().unwrap_or_default();
            let name = file.rsplit('/').next().unwrap_or_default();
            let task = name.strip_suffix(".md").is_some_and(lookup::is_task_id);
            file.strip_prefix(dir)
                .is_some_and(|rel| rel == plan_parts::PLAN || task)
        };
        let dir = path.strip_suffix(RECORD).unwrap_or_default();
        if record_file(path) && !stops.iter().any(|s| of_plan(s, dir)) {
            std::fs::write(root.join(path), text).map_err(super::super::io)?;
        }
    }
    Ok(())
}
