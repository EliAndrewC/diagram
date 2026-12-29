// An answer given from a check bundle: the bundle's manifest, the links it held, and the answers written for the units it names.

use super::*;

// Why a record without a bundle is refused, or "".
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read
#[must_use]
pub fn bundle_less_refusal(check: &str, notes: &str, reason: &str) -> String {
    if check == "source-reader" && !notes.is_empty() {
        return String::new();
    }
    if !reason.is_empty() && enough(reason) {
        return String::new();
    }
    if !reason.is_empty() {
        return "REASON needs two words and eight characters - it is kept in the bypass records for the audit".to_owned();
    }
    format!(
        "a {check} answer without BUNDLE= records today's content, which the check may never have read: pass the BUNDLE= it read, or REASON=\"<why>\" (written to the bypass records). A fix that applies a check's findings is owed its second round."
    )
}

// What an answer names its subject by: a question, its notes' keys, a source's key, or pop-up kinds.
pub struct Named<'a> {
    pub q: &'a str,
    pub notes: &'a str,
    pub key: &'a str,
    pub kind: &'a str,
}

// The manifest a `BUNDLE=` names: `MANIFEST.md` in the bundle's directory, or that file where it is named itself, as `make check-bundle`
// prints it.
#[must_use]
pub fn bundle_manifest(bundle: &str) -> std::path::PathBuf {
    let given = Path::new(bundle);
    if given.is_file() {
        given.to_path_buf()
    } else {
        given.join("MANIFEST.md")
    }
}

// Answers the units of `checks` that the bundle's manifest lists, each at the fingerprint it lists.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read
fn answer_from_bundle(
    s: &Path,
    checks: &[String],
    result: &str,
    bundle: &str,
) -> Result<Vec<String>, Fail> {
    let text = read_universal(&bundle_manifest(bundle))?.unwrap_or_default();
    let mut pages = Map::new();
    for c in PAGE_LINE.captures_iter(&text).map_while(Result::ok) {
        pages.insert(c[1].to_owned(), json!(c[2].to_owned()));
    }
    let pages = Value::Object(pages);
    let sum = crate::record::digest(&[&text]);
    let mut done = Vec::new();
    for c in UNIT_LINE.captures_iter(&text).map_while(Result::ok) {
        if checks.iter().any(|ch| c[1].split(':').next() == Some(ch)) {
            answer_unit(s, &c[1], &c[2], result, Some(&pages), &sum)?;
            done.push(c[1].to_owned());
        }
    }
    Ok(done)
}

// The link pair of each quote-check note a bundle's manifest names, as the bundle held it; none with no bundle.
fn links_held(bundle: &str) -> Result<std::collections::HashMap<String, String>, Fail> {
    if bundle.is_empty() {
        return Ok(std::collections::HashMap::default());
    }
    let text = read_universal(&bundle_manifest(bundle))?.unwrap_or_default();
    Ok(LINK_LINE
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect())
}

// The units answered, and the tree's owed units where they were computed to find them (None for a bundle's answer).
type Answered = (Vec<String>, Option<Vec<Unit>>);

fn answer_inner(
    delta: &mut Delta,
    check: &str,
    result: &str,
    bundle: &str,
    named: &Named,
) -> Result<Answered, Fail> {
    let s = delta.store();
    let checks = agent_checks(check);
    if !bundle.is_empty() {
        return Ok((answer_from_bundle(&s, &checks, result, bundle)?, None));
    }
    let wanted: HashSet<&str> = named.notes.split(',').filter(|k| !k.is_empty()).collect();
    let mut done = Vec::new();
    let rows = units_in(delta, None, None, &FAMILIES, "")?;
    for u in &rows {
        if !checks.iter().any(|c| c == u.check()) {
            continue;
        }
        let note = u.subject().split_once('#').map_or("", |p| p.1);
        let by_q = !named.q.is_empty()
            && question(u.subject()) == zfill4(named.q)
            && (wanted.is_empty() || wanted.contains(note));
        let by_key = !named.key.is_empty() && u.subject() == named.key;
        let by_kind = !named.kind.is_empty() && named.kind.split(',').any(|k| k == u.subject());
        if by_q || by_key || by_kind {
            answer_unit(&s, &u.slug, &u.fingerprint, result, None, "")?;
            done.push(u.slug.clone());
        }
    }
    Ok((done, Some(rows)))
}

// Records the answer for every unit of `check` that the bundle carried, or that the tree owes on the named subject, and closes that
// check's dispatches on those subjects.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn answer(
    root: &Path,
    check: &str,
    result: &str,
    bundle: &str,
    named: &Named,
    reply: &str,
) -> Result<Vec<String>, Fail> {
    // One computation's reads serve the answer and the readings it keeps. Recording an answer changes no unit, so the owed units the answer
    // was matched against give the readings too; a bundle's answer computed none, and they are computed here.
    let delta = &mut Delta::new(root);
    let (done, rows) = answer_inner(delta, check, result, bundle, named)?;
    if !done.is_empty() && (check == "source-reader" || check == "quote-check") {
        let s = delta.store();
        let now: Vec<Unit> = match rows {
            Some(rows) => rows,
            None => units_in(delta, None, None, &FAMILIES, "")?,
        };
        let readings: std::collections::HashMap<&str, &str> = now
            .iter()
            .filter(|u| u.check() == check)
            .map(|u| (u.slug.as_str(), u.reading.as_str()))
            .collect();
        let qk = if check == "quote-check" {
            notes_read_in(&mut Delta::new(root), None, &done)?
        } else {
            std::collections::HashMap::default()
        };
        let held = links_held(bundle)?;
        for slug in &done {
            keep_reading(
                &s,
                slug,
                readings.get(slug.as_str()).copied().unwrap_or(""),
                "readings",
            )?;
            if let Some(note) = qk.get(slug) {
                keep_link(&s, slug, note, held.get(slug))?;
            }
            if check == "source-reader" {
                keep_parts(&s, slug, root, reply)?;
            }
        }
    }
    if !done.is_empty() {
        checks::rounds::record_answer(root, check, &done);
    }
    Ok(done)
}
