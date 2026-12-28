// THE OLD VALUE, LOOKED FOR BEFORE A LATER ROUND: the gate's `record stale-dirs` compares the feature directory with the snapshot of
// the last dispatch, and this file reads its answer. A criterion left behind refuses the dispatch; lines with a dropped word alone let it go and
// are told, as is a search that did not run.

use std::path::Path;

use l7r_base::escape::{enough, reason};
use l7r_hooks::protocol::Answer;
use l7r_os::tool::{ask_gate, Said};

use super::{first_chars, no_reason, refused, stale_refusal, Ctx, Outcome, STALE_TOKEN};

// How much of the gate's own words on a failure the notice shows, in characters.
// PROCESS: NONE (a display width, no rule's setting)
const SAID_MAX: usize = 200;

// What the search left of a round that goes out.
pub(super) enum Search {
    // It ran, and found no candidate.
    Clean,
    // A `STALE_TOKEN` with its reason stood in its place: the note for the log.
    Escaped(String),
    // It named this many lines that hold a dropped word beside its subject, and no criterion left behind.
    Told(usize),
    // It did not run, and why.
    Unsearched(String),
}

impl Search {
    // What the log's detail says of it.
    pub(super) fn note(&self) -> String {
        match self {
            Search::Clean => String::new(),
            Search::Escaped(note) => note.clone(),
            Search::Told(count) => format!(" told: {count} candidate(s)"),
            Search::Unsearched(why) => format!(" unsearched: {why}"),
        }
    }

    // The log's word for the rewritten round, `note` being all that its detail says. An unsearched round and a told one have
    // a word each, so that they are counted neither as a clean search nor as an escape.
    pub(super) fn rule(&self, note: &str) -> &'static str {
        match self {
            Search::Unsearched(_) => "mode-3-preamble-unsearched",
            Search::Told(_) => "mode-3-preamble-stale-told",
            _ if note.is_empty() => "mode-3-preamble",
            _ => "mode-3-preamble-stale-ok",
        }
    }

    // What the dispatch is told where the search did not run, or named lines that do not hold it. The command names a commit, because
    // the dispatch that goes out replaces the snapshot that the plain command compares with.
    // PROCESS: STALE_TERMS_SEARCHED.searched_before_sent
    pub(super) fn notice(&self, feature: &str) -> Option<Answer> {
        let (said, act) = match self {
            Search::Unsearched(why) => (
                format!("was NOT searched for old values before this round ({why})"),
                "Search by hand",
            ),
            Search::Told(count) => (
                format!("has {count} line(s) that may still carry an old value"),
                "List them",
            ),
            Search::Clean | Search::Escaped(_) => return None,
        };
        Some(Answer::Notice(format!("review-round: feature {feature} {said}. The round goes out. {act}: {} AGAINST=<the commit the last round read>", by_hand(feature))))
    }
}

// The command that lists every candidate.
fn by_hand(feature: &str) -> String {
    format!(
        "make stale-terms F={}",
        feature.split('-').next().unwrap_or(feature)
    )
}

// Why the gate's answer is no search's.
fn failure(said: &Said) -> String {
    if said.unbuilt() {
        return "the gate is not built".to_owned();
    }
    match said.code {
        0 => "its answer could not be read".to_owned(),
        code if code < 0 => "the gate did not start or was killed".to_owned(),
        code => {
            let last = said.err.lines().map(str::trim).rfind(|l| !l.is_empty());
            let words =
                last.map_or_else(String::new, |l| format!(": {}", first_chars(l, SAID_MAX)));
            format!("it ended with exit {code}{words}")
        }
    }
}

// The search's answer where it found something: the candidates' number and the criteria's on a line of their own, then the candidates.
fn found(said: &Said) -> Option<(usize, usize, &str)> {
    let (counts, rendered) = said.out.split_once('\n').filter(|_| said.ok())?;
    let (all, criteria) = counts.split_once(' ')?;
    Some((all.parse().ok()?, criteria.parse().ok()?, rendered))
}

// A later round's check for stale terms: what the search left, or the refusal - a token with no reason, or a criterion that the gate
// names as left behind in the feature directory since the snapshot, with the other candidates beside it.
//
// Lines with a dropped word alone refuse nothing: of 66 refusals from 2026-11-28 to 12-28, the four after which a line was mended all
// named a criterion.
// PROCESS: STALE_TERMS_SEARCHED.searched_before_sent
// PROCESS: STALE_TERMS_SEARCHED.reason_passes
pub(super) fn stale_check(
    prompt: &str,
    feature: &str,
    root: &Path,
    dirs: (&Path, &Path),
    ctx: &Ctx,
) -> Result<Search, Box<Outcome>> {
    let (feature_dir, snap) = dirs;
    if prompt.contains(STALE_TOKEN) {
        let why = reason(prompt, STALE_TOKEN);
        if !enough(&why) {
            return Err(Box::new(refused(
                &format!("{STALE_TOKEN}-no-reason"),
                first_chars(prompt, 200),
                no_reason(STALE_TOKEN),
            )));
        }
        return Ok(Search::Escaped(format!(" {STALE_TOKEN}: {why}")));
    }
    let gate = ctx.tree.join("scripts/gates/l7r-gate.sh");
    // PROCESS: GUARD_MESSAGE_TERSE.list_capped
    // The gate shows the first few candidates and this command for the rest; the whole list can run to thousands of characters.
    let said = ask_gate(
        root,
        &gate,
        &[
            "record",
            "stale-dirs",
            &snap.to_string_lossy(),
            &feature_dir.to_string_lossy(),
            &by_hand(feature),
        ],
        "",
    );
    if said.ok() && said.out.trim().is_empty() {
        return Ok(Search::Clean);
    }
    let Some((count, criteria, rendered)) = found(&said) else {
        return Ok(Search::Unsearched(failure(&said)));
    };
    if criteria == 0 {
        return Ok(Search::Told(count));
    }
    Err(Box::new(refused(
        "stale-terms",
        format!("{feature}: {count} candidate(s)"),
        stale_refusal(feature, rendered),
    )))
}
