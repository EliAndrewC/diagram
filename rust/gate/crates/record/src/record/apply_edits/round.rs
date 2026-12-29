// The round settles. Before the blocks are applied it reads what the settling needs:
//
// - the owed fingerprints of the reply's own checks, and of the checks before them in the pop-up order;
// - for a record-format round, the words its prepass raises;
// - the quote-check notes that another check's blocks may move.
//
// After they are in, each unit that the blocks alone moved is settled or said to stay owed. A failure to read or to settle is
// reported and never stops the edits.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_text::env::Rooted;

use karo_check_rounds::checks::reply::factual;

use super::{apply, text, touched_questions, unapply_by_hand, words_of, Block};
use crate::record::delta::Delta;
use crate::record::owed::answers;
use crate::record::{modals, owed};
use crate::Reply;
use karo_maps_record::units;

// What a round read before its blocks were applied.
pub(super) struct Round {
    // The repository's reads that every listing of the round shares.
    delta: Delta,
    checks: Vec<String>,
    earlier: Vec<String>,
    before: BTreeMap<String, String>,
    words: BTreeMap<String, HashSet<String>>,
    quotes: BTreeMap<String, answers::NoteRead>,
    // The same of a quote-check round's own questions, whose links its EDITs may move with no word changed.
    own_notes: BTreeMap<String, answers::NoteRead>,
    // The quote-check units owed before the blocks, each with its fingerprint.
    quote_owed: BTreeMap<String, String>,
    // The round has a wording EDIT, so the units of every check are read. One that only its wording EDITs moved, and that was
    // answered before them, settles, so that a wording finding does not owe other checks again. Quote-check is the exception:
    // its unit is owed again where the quotation or the claim itself changed.
    wide: bool,
    // The numbers of its factual EDITs. Where a round has both kinds these are applied after the wording ones, and `mid`
    // holds every fingerprint between the two passes: a unit whose `mid` equals its last fingerprint was moved by wording
    // alone.
    factual: HashSet<usize>,
    pub(super) mid: Option<BTreeMap<String, String>>,
    // Every EDIT it applies only swaps punctuation variants, so a quotation it moved has kept its words, and a quote-check
    // unit answered before it settles too.
    variants: bool,
}

// A punctuation mark as its plain form: an ideographic or a small comma a comma, an ideographic or a halfwidth stop a stop, a
// full-width ASCII form its ASCII, the ideographic space a space.
fn plain_mark(c: char) -> char {
    match c {
        '\u{3001}' | '\u{ff64}' | '\u{fe50}' | '\u{fe51}' => ',',
        '\u{3002}' | '\u{ff61}' | '\u{fe52}' => '.',
        '\u{3000}' => ' ',
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(u32::from(c) - 0xfee0).unwrap_or(c),
        _ => c,
    }
}

// PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.variant_settles
// Whether `new` differs from `old` only in punctuation marks swapped for a variant of the same mark (、 for ，, 。 for ．). Such an
// edit moves no word a check reads, so it is no fact and owes no other check. A mark added, cut or turned into another mark (a
// comma into a stop) is no variant and stays a fact.
pub(super) fn punctuation_variant(old: &str, new: &str) -> bool {
    old != new
        && old.chars().count() == new.chars().count()
        && old.chars().zip(new.chars()).all(|(a, b)| {
            let m = plain_mark(a);
            a == b || (m == plain_mark(b) && (m.is_ascii_punctuation() || m == ' '))
        })
}

// The numbers of `found`'s EDITs, less those skipped, that fix a fact by the reply's checks. With no check named every one
// counts, as an unknown category does. A punctuation variant never counts where a check is named.
fn factual_blocks(checks: &[String], found: &[Block], skip: &HashSet<usize>) -> HashSet<usize> {
    found
        .iter()
        .filter_map(|b| {
            if let Block::Edit(e) = b {
                Some(e)
            } else {
                None
            }
        })
        .filter(|e| !skip.contains(&e.n))
        .filter(|e| checks.is_empty() || !punctuation_variant(&e.old, &e.new))
        .filter(|e| checks.is_empty() || checks.iter().any(|c| factual(c, &e.category)))
        .map(|e| e.n)
        .collect()
}

// Every owed unit's fingerprint, whatever its check. The working tree is read again each time, since blocks may have gone in since the
// last reading; what the round's `delta` read of the base and of the notes' history stands, as no block moves it.
fn every_fingerprint(delta: &mut Delta) -> Result<BTreeMap<String, String>, String> {
    delta.edited();
    Ok(owed::units_in(delta, None, None, &owed::FAMILIES, "")?
        .into_iter()
        .map(|u| (u.slug, u.fingerprint))
        .collect())
}

// The fingerprints of the units of `checks` alone, read as [`every_fingerprint`] reads them.
fn fingerprints(delta: &mut Delta, checks: &[String]) -> Result<BTreeMap<String, String>, String> {
    delta.edited();
    Ok(owed::fingerprints_in(delta, checks)?.into_iter().collect())
}

// Every note of `questions` as its quote-check slug, with what stands of it in the tree now.
fn quote_notes(
    root: &Path,
    questions: &HashSet<String>,
) -> Result<BTreeMap<String, answers::NoteRead>, String> {
    let rec = owed::read_questions(root, None, questions)?;
    let mut out = BTreeMap::new();
    for (stem, notes) in rec.notes.iter() {
        if !questions.contains(&units::question(stem)) {
            continue;
        }
        for (k, _) in notes.iter() {
            let slug = format!("quote-check:{stem}#{k}");
            let read = answers::note_read(&rec, &slug);
            out.insert(slug, read);
        }
    }
    Ok(out)
}

impl Round {
    pub(super) fn read(
        root: &Path,
        report: &str,
        found: &[Block],
        skip: &HashSet<usize>,
    ) -> Result<Self, String> {
        let checks = owed::reply_checks(report);
        let factual = factual_blocks(&checks, found, skip);
        let variants = found.iter().any(|b| matches!(b, Block::Edit(e) if !skip.contains(&e.n)))
            && found.iter().all(|b| matches!(b, Block::Edit(e) if skip.contains(&e.n) || punctuation_variant(&e.old, &e.new)));
        let wide = !checks.is_empty()
            && found.iter().any(
                |b| matches!(b, Block::Edit(e) if !skip.contains(&e.n) && !factual.contains(&e.n)),
            );
        let earlier = if checks.is_empty() {
            Vec::new()
        } else {
            modals::earlier_units(&checks)
        };
        let all: Vec<String> = checks.iter().chain(&earlier).cloned().collect();
        let reads_quotes = !checks.is_empty() && !checks.iter().any(|c| c == "quote-check");
        // The round's checks and quote-check, where its notes are read below, are asked in one reading of what is owed,
        // because each reading runs nine git processes.
        let mut asked = all.clone();
        if reads_quotes {
            asked.push("quote-check".to_owned());
        }
        let mut delta = Delta::new(root);
        let mut owed_now = if checks.is_empty() {
            BTreeMap::new()
        } else if wide {
            every_fingerprint(&mut delta)?
        } else {
            fingerprints(&mut delta, &asked)?
        };
        // a unit's check as `Unit::check` reads its slug
        let check_of = |slug: &str| slug.split_once(':').map_or(slug, |p| p.0).to_owned();
        let before: BTreeMap<String, String> = owed_now
            .iter()
            .filter(|(slug, _)| wide || all.contains(&check_of(slug)))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        owed_now.retain(|slug, _| check_of(slug) == "quote-check");
        let touched: HashSet<String> = touched_questions(found).into_iter().collect();
        let mut sorted_touched: Vec<String> = touched.iter().cloned().collect();
        sorted_touched.sort();
        let words = if checks.iter().any(|c| c == "record-format") {
            words_of(root, &sorted_touched)?
        } else {
            BTreeMap::new()
        };
        let quotes = if reads_quotes {
            quote_notes(root, &touched)?
        } else {
            BTreeMap::new()
        };
        let own_notes = if checks.iter().any(|c| c == "quote-check") {
            quote_notes(root, &touched)?
        } else {
            BTreeMap::new()
        };
        let quote_owed = if quotes.is_empty() {
            BTreeMap::new()
        } else {
            owed_now
        };
        Ok(Self {
            delta,
            checks,
            earlier,
            before,
            words,
            quotes,
            quote_owed,
            own_notes,
            wide,
            factual,
            mid: None,
            variants,
        })
    }

    fn joined(&self) -> String {
        self.checks.join("/")
    }

    // PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.other_fix_settles
    // PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim
    // PROCESS: QUOTE_CHECK_SETTLED_BY_OTHER_FIX.variant_settles
    // Each quote-check note this run's blocks moved. It settles where its link, quotation and claim stand as before, or where only
    // punctuation variants were swapped and its link stands, unless it was already owed and unanswered. A link moved by hand since
    // the answer leaves it unanswered: its owed fingerprint, or the links its answer kept, say so.
    fn settle_quotes(&self, root: &Path, store: &Path) -> Result<Vec<String>, String> {
        let questions: HashSet<String> = self
            .quotes
            .keys()
            .map(|s| units::question(s.split_once(':').map_or("", |p| p.1)))
            .collect();
        let after = quote_notes(root, &questions)?;
        let why = format!(
            "{}: the {} round's EDIT blocks",
            answers::FIXED,
            self.joined()
        );
        let mut out = Vec::new();
        for (slug, was) in &self.quotes {
            let (fp, key) = (&was.fingerprint, &was.key);
            let now = after.get(slug).cloned().unwrap_or_default();
            let (fp2, key2) = (now.fingerprint, now.key);
            if fp2.is_empty() || fp2 == *fp {
                continue;
            }
            let same_link = units::links_half(&key2) == units::links_half(key);
            let unread = self.quote_owed.get(slug).is_some_and(|owed| {
                !answers::answered(store, slug, owed, "") || answers::link_unread(store, slug, key)
            });
            if key2 != *key && !(self.variants && same_link) {
                out.push(format!(
                    "  {slug}: still owed - its link, its quotation or its claim changed"
                ));
            } else if unread {
                out.push(format!(
                    "  {slug}: still owed - not answered at the words before these blocks"
                ));
            } else {
                let was = answers::read_answer(store, slug);
                let result = format!(
                    "{why}; was: {}",
                    text(was.get("result"), "unchanged since main")
                );
                answers::write_answer(store, slug, &fp2, &result, was.get("pages"))?;
                answers::keep_reading(store, slug, &key2, "qkeys")?;
                answers::keep_reading(store, slug, &now.pair, answers::LINKS)?;
                out.push(if key2 == *key {
                    format!("  {slug}: settled - another check's fix, outside its link, its quotation and its claim")
                } else {
                    format!("  {slug}: settled - only punctuation marks swapped for their variants moved it (477 T123)")
                });
            }
        }
        Ok(out)
    }

    // Each owed unit the blocks alone moved, settled with its answer or left for `make record-checked` to record. A
    // record-format unit whose prepass raises a new word stays owed.
    // PROCESS: RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle
    pub(super) fn settle(&mut self, root: &Rooted) -> Result<Vec<String>, String> {
        let all: Vec<String> = self.checks.iter().chain(&self.earlier).cloned().collect();
        let after = if self.wide {
            every_fingerprint(&mut self.delta)?
        } else {
            fingerprints(&mut self.delta, &all)?
        };
        let own_after = if self.own_notes.is_empty() {
            BTreeMap::new()
        } else {
            let questions = self.own_notes.keys();
            quote_notes(
                root,
                &questions
                    .map(|s| units::question(s.split_once(':').map_or("", |p| p.1)))
                    .collect(),
            )?
        };
        let store = answers::store_in(root);
        let mut out = Vec::new();
        for (slug, fp) in &after {
            let before = self.before.get(slug).cloned().unwrap_or_default();
            // a quote-check round's own note, before its blocks and after them
            let note = self.own_notes.get(slug).zip(own_after.get(slug));
            let relinked = note.is_some_and(|(was, now)| was.pair != now.pair);
            if before.is_empty() || (before == *fp && !relinked) {
                continue;
            }
            let (check, q) = slug.split_once(':').unwrap_or((slug, ""));
            if !all.iter().any(|c| c == check) {
                // Another check's unit, read only by a round with a wording EDIT, settles where it was answered
                // before. Quote-check's units go by their quotation, in `settle_quotes`.
                let only_wording = self.mid.as_ref().is_none_or(|m| m.get(slug) == Some(fp));
                if check != "quote-check"
                    && only_wording
                    && answers::answered(&store, slug, &before, "")
                {
                    answers::settle(&store, slug, &before, fp)?;
                    out.push(format!("  {slug}: settled with its answer - a wording round's EDITs alone moved it, no fact changed (451 T188)"));
                }
                continue;
            }
            if self.earlier.iter().any(|e| e == check) {
                if answers::answered(&store, slug, &before, "") {
                    answers::settle(&store, slug, &before, fp)?;
                    out.push(format!("  {slug}: settled with its answer - the {} round's blocks alone moved it (it runs before them)", self.joined()));
                } else {
                    out.push(format!(
                        "  {slug}: still owed - not answered at the words before these blocks"
                    ));
                }
                continue;
            }
            if let (true, Some(was)) = (slug.starts_with("record-format:"), self.words.get(q)) {
                let now = words_of(root, &[q.to_owned()])?
                    .remove(q)
                    .unwrap_or_default();
                let mut unruled: Vec<&String> = now.difference(was).collect();
                unruled.sort();
                if !unruled.is_empty() {
                    let shown: Vec<&str> = unruled.iter().take(8).map(|s| s.as_str()).collect();
                    out.push(format!("  {slug}: still owed - its prepass now raises {}, which the round never ruled on", shown.join(", ")));
                    continue;
                }
            }
            let said = match note {
                Some((was, now)) => {
                    let at = |n: &answers::NoteRead, fp: &str| answers::NoteRead {
                        fingerprint: fp.to_owned(),
                        ..n.clone()
                    };
                    answers::settle_note(&store, slug, &at(was, &before), &at(now, fp))?
                }
                None => answers::settle(&store, slug, &before, fp)?,
            };
            let how = if said == "answered" {
                "settled with its answered round"
            } else {
                "settles when `make record-checked` records this round"
            };
            out.push(format!("  {slug}: {how}"));
        }
        if !self.quotes.is_empty() {
            out.extend(self.settle_quotes(root, &store)?);
        }
        Ok(out)
    }
}

// A failure's words with a kind before them (`<kind>: <words>`), `ValueError` where they name none.
pub(super) fn named(e: &str) -> String {
    if e.split_once(": ")
        .is_some_and(|(k, _)| !k.is_empty() && k.chars().all(char::is_alphanumeric))
    {
        e.to_owned()
    } else {
        format!("ValueError: {e}")
    }
}

// The reading between a mixed round's two passes, as `mid` holds it. One that failed is said and holds no unit, so none counts as
// moved by wording alone: `None` is a round of one pass, where every unit does.
pub(super) fn between(
    read: Result<BTreeMap<String, String>, String>,
    said: &mut String,
) -> Option<BTreeMap<String, String>> {
    Some(read.unwrap_or_else(|e| {
        let _ = writeln!(
            said,
            "apply-edits: could not read the units between the round's wording and factual EDITs ({}) - other checks' units they moved stay owed",
            named(&e)
        );
        BTreeMap::new()
    }))
}

// The blocks applied for a round, in one pass. A round with both wording and factual EDITs takes two: the wording ones and the
// GLOSSARY blocks, then every fingerprint read into `mid`, then the factual ones.
fn apply_round(
    root: &Rooted,
    found: &[Block],
    (skip, asked, refused): (&HashSet<usize>, &HashSet<usize>, &BTreeMap<usize, String>),
    rnd: Option<&mut Round>,
    (dry, form): (bool, bool),
    said: &mut String,
) -> Result<super::Tally, String> {
    let Some(r) = rnd.filter(|r| r.wide && !r.factual.is_empty()) else {
        return apply(
            root,
            found,
            (skip, asked, refused, &HashSet::new()),
            dry,
            form,
            said,
        );
    };
    let wording: HashSet<usize> = found
        .iter()
        .map(super::Block::n)
        .filter(|n| !r.factual.contains(n))
        .collect();
    let a = apply(
        root,
        found,
        (skip, asked, refused, &r.factual),
        dry,
        form,
        said,
    )?;
    let read = every_fingerprint(&mut r.delta);
    r.mid = between(read, said);
    let b = apply(
        root,
        found,
        (skip, asked, refused, &wording),
        dry,
        form,
        said,
    )?;
    Ok(a.plus(&b))
}

// Everything after the report is parsed: the edits already applied by hand put back, the blocks applied, the round settled, the
// tally.
pub(super) fn run(
    root: &Rooted,
    report: &str,
    found: &[Block],
    (skip, asked): (&HashSet<usize>, &HashSet<usize>),
    dry: bool,
    form: bool,
) -> Reply {
    let mut said = String::new();
    let fail = |said: String, e: String| Reply {
        stdout: said,
        stderr: e + "\n",
        code: 1,
    };
    // an EDIT that puts back what an earlier round replaced is refused before anything is applied, and counts as no block of
    // the round
    let refused = super::settled::refusals(root, report, found, skip);
    let held: HashSet<usize> = skip.iter().chain(refused.keys()).copied().collect();
    let skip = &held;
    if !dry {
        if let Err(e) = unapply_by_hand(root, found, skip, &mut said) {
            return fail(said, e);
        }
    }
    let edits = found.iter().any(|b| matches!(b, Block::Edit(_)));
    let tally = if dry || !edits {
        apply(
            root,
            found,
            (skip, asked, &refused, &HashSet::new()),
            dry,
            form,
            &mut said,
        )
    } else {
        let mut rnd = if super::is_repo(root) {
            match Round::read(root, report, found, skip) {
                Ok(r) => Some(r),
                Err(e) => {
                    let _ = writeln!(
                        said,
                        "apply-edits: could not read the round's units ({}) - its units stay owed",
                        named(&e)
                    );
                    None
                }
            }
        } else {
            None
        };
        let tally = apply_round(
            root,
            found,
            (skip, asked, &refused),
            rnd.as_mut(),
            (dry, form),
            &mut said,
        );
        if let (Ok(t), Some(rnd)) = (&tally, &mut rnd) {
            if !rnd.checks.is_empty() && t.edited > 0 {
                let lines = rnd.settle(root).unwrap_or_else(|e| {
                    vec![format!(
                        "  could not settle ({}) - its units stay owed",
                        named(&e)
                    )]
                });
                if !lines.is_empty() {
                    let _ = writeln!(
                        said,
                        "apply-edits: the {} round's own EDITs, applied verbatim:\n{}",
                        rnd.joined(),
                        lines.join("\n")
                    );
                }
            } else if t.edited > 0 {
                said.push_str("apply-edits: the reply names no check, so the units it answered stay owed - put the agent's counts line (`modal-form: <name> - 2 findings`, `quote-check: ...`) at the top of the reply file and run this again; the blocks already in are settled, not applied twice\n");
            }
        }
        tally
    };
    let t = match tally {
        Ok(t) => t,
        Err(e) => return fail(said, e),
    };
    let tail = if t.terms > 0 {
        " - then `make glossary`"
    } else {
        ""
    };
    let dry_note = if dry {
        " (dry run, nothing written)"
    } else {
        ""
    };
    let _ = writeln!(
        said,
        "apply-edits: {} block(s), {} refused{dry_note}{tail}",
        found.len(),
        t.refused
    );
    Reply {
        stdout: said,
        stderr: String::new(),
        code: i32::from(t.refused > 0),
    }
}
