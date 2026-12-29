// The carry's conflict rules over a stopped pick's paths: [`resolve_all`] (all of them resolved, or none), [`resolve_parts`] (which also
// says what the archive rule resolved before a stop, for the next pass of `apply::resolve_kept`) and [`clean_boxes`] (a cleanly merged
// tasks.md's bare boxes).

use std::collections::HashMap;
use std::path::Path;

use super::super::unfinished::{git, git_dir, lines};
use super::{boxes, claims_rows, decided, ident_json, refs_ident, Form, Rules, PAGE};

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
    let ruled = match ruled(root, these, sha, rules)? {
        Ok(ruled) => ruled,
        Err(why) => return Ok((Vec::new(), Err(vec![why]))),
    };
    let archived: Vec<String> = ruled
        .archived
        .iter()
        .map(|(p, rule)| format!("{p} ({rule})"))
        .collect();
    if !ruled.stops.is_empty() {
        return Ok((archived, Err(ruled.stops)));
    }
    Ok((
        Vec::new(),
        Ok(written(root, (these, every, sha, form), archived, ruled)?),
    ))
}

// Each of `unmerged` that no rule resolves, with why, and nothing written of what a rule does resolve but the archive's: for one who asks
// what would stop ([`super::foresee`]). There a list regenerated and a file staged are read by no one, and they were most of its time.
pub(super) fn stopped(root: &Path, unmerged: &[String], sha: &str) -> Result<Vec<String>, String> {
    Ok(ruled(root, unmerged, sha, Rules::Every)?.map_or_else(|why| vec![why], |r| r.stops))
}

// What the rules say of a pick's unmerged paths, before any of it is written but the archive's.
struct Ruled<'a> {
    // resolved and staged already
    archived: Vec<(String, String)>,
    // the paths merged as text, and each one's text with its rule
    merged: Vec<&'a String>,
    texts: Vec<Result<(String, &'static str), String>>,
    // each `refs.json` with its ident
    refs: Vec<(&'a String, &'a str)>,
    // each path that stops with why
    stops: Vec<String>,
}

// `unmerged` asked of the rules; the archive's own stop where it has one.
fn ruled<'a>(
    root: &Path,
    unmerged: &'a [String],
    sha: &str,
    rules: Rules,
) -> Result<Result<Ruled<'a>, String>, String> {
    let scratch = git_dir(root)?.join("karo-carry");
    std::fs::create_dir_all(&scratch).map_err(super::super::io)?;
    let left = match rules {
        Rules::Every => HashMap::new(),
        Rules::Decided => decided::left(root, &scratch, unmerged, sha)?,
    };
    // a feature's archive index and note first, by the archive's own merge rule: two ticks can number their parts alike
    let ruled: &[String] = if left.is_empty() { unmerged } else { &[] };
    let archived = match karo_records::features::archive::merge::resolve(root, ruled, sha) {
        // ...and the ledger's month files a tree wrote at the path they left
        Ok(archived) => [archived, super::ledger::followed(root, ruled)?].concat(),
        Err(why) => return Ok(Err(why)),
    };
    let merged: Vec<&String> = unmerged
        .iter()
        .filter(|p| *p != PAGE && *p != claims_rows::BLOCKS && refs_ident(p).is_none())
        .filter(|p| !archived.iter().any(|(a, _)| a == *p))
        .collect();
    let read = super::Unmerged::read(root, &merged)?;
    let texts: Vec<Result<(String, &'static str), String>> = merged
        .iter()
        .map(|p| decided::text(root, &scratch, (p, &read), &left, sha))
        .collect();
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
    Ok(Ok(Ruled {
        archived,
        merged,
        texts,
        refs,
        stops,
    }))
}

// What the rules resolved, none of it stopping, written and staged, and what is made from it after; `done` and each path with its rule.
fn written(
    root: &Path,
    (unmerged, every, sha, form): (&[String], &[String], &str, Form),
    mut done: Vec<String>,
    ruled: Ruled,
) -> Result<Vec<String>, String> {
    let (merged, refs) = (ruled.merged, ruled.refs);
    for (path, text) in merged.iter().zip(ruled.texts) {
        let (text, rule) = text.unwrap_or_default();
        std::fs::write(root.join(path), text).map_err(super::super::io)?;
        git(root, &["add", "--", path])?;
        done.push(format!("{path} ({rule})"));
    }
    done.extend(kept_once(root, &merged)?);
    // the process claims' blocks from the index as the rules above left it
    done.extend(claims_rows::written(root, sha, unmerged)?);
    let paths: Vec<&str> = merged.iter().map(|p| p.as_str()).collect();
    done.extend(super::ledger::rolled(root, &paths, None)?);
    // the generated page last, from the Makefile as the pick and the rules above left it
    if unmerged.iter().any(|p| p == PAGE) {
        let said = karo_gate_cohort::make_docs::write(root);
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
            karo_gate_process_checks::checks::process_idents::regenerate_refs(root, &names)?;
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
    Ok(done)
}

// Each feature whose plan.md or plan part a rule resolved, its plan read once: where both sides rolled the same sections over from one
// base into parts of different names, both parts are listed once the opening is merged as sets, and each section would be read twice. One
// copy of each is kept (`archive::plan_parts::once` of `karo_records`) and the files staged; returns each file so changed.
fn kept_once(root: &Path, merged: &[&String]) -> Result<Vec<String>, String> {
    let mut dirs: Vec<String> = merged
        .iter()
        .filter(|p| super::plan_file(p))
        .map(|p| super::feature_dir(p))
        .collect();
    dirs.dedup();
    let mut done = Vec::new();
    for dir in dirs {
        let changed = karo_records::features::archive::plan_parts::once(&root.join(&dir))?;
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
pub fn new_layout(root: &Path, name: &str) -> bool {
    use karo_gate_process_claims::process::{NEW_LAYOUT, OLD_LAYOUT};
    let dir = root
        .join(karo_gate_process_checks::checks::process_idents::DIR)
        .join(name);
    NEW_LAYOUT.iter().all(|f| dir.join(f).exists())
        && !OLD_LAYOUT.iter().any(|f| dir.join(f).exists())
}
