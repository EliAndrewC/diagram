// A review check's dispatch (the pair-hooks guard's Agent branch): decided first, one unit an agent, a glyph unit at its hour, its
// prerequisites met, under the round cap, and a green gate for the content it reviews.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;
use std::time::SystemTime;

use fancy_regex::Regex;

use super::{gate, reviews, state, Ctx};
use l7r_base::escape::enough;
use l7r_check_rounds::checks;
use l7r_event_log::own;
use l7r_hooks::protocol::Answer;

static DECIDE_OK: LazyLock<Regex> =
    LazyLock::new(|| l7r_text::regex::build(r#"\bDECIDE_OK="([^"]*)""#).unwrap());
static PAIR_OK: LazyLock<Regex> =
    LazyLock::new(|| l7r_text::regex::build(r#"\bPAIR_OK\b(?:="([^"]*)")?"#).unwrap());
static GLYPH_DUE_OK: LazyLock<Regex> =
    LazyLock::new(|| l7r_text::regex::build(r#"GLYPH_DUE_OK="([^"]*)""#).unwrap());
static GATE_RED_OK: LazyLock<Regex> =
    LazyLock::new(|| l7r_text::regex::build(r#"GATE_RED_OK="([^"]*)""#).unwrap());
static PREREQ_REASON: LazyLock<Regex> =
    LazyLock::new(|| l7r_text::regex::build(r#"REVIEW_PREREQ_OK="([^"]*)""#).unwrap());
static BUNDLE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r#"[^ `"]*/MANIFEST\.md|/tmp/l7r-check/[^ `")]*"#).unwrap()
});

// The first capture of `re` in `text`, or "".
fn quoted(re: &Regex, text: &str) -> String {
    re.captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
        .unwrap_or_default()
}

// A prompt written to a temporary file, for the tools that read one (`--prompt-file`); removed when dropped.
struct PromptFile(std::path::PathBuf);

impl PromptFile {
    fn new(text: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "l7r-guard-prompt-{}-{:?}",
            std::process::id(),
            SystemTime::now()
        ));
        let _ = std::fs::write(&p, text);
        Self(p)
    }
}

impl Drop for PromptFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

// The words of a tool's answer: the units it named, one a line.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

// The review units owed now (`l7r-gate reviews owed`).
fn owed(cx: &Ctx) -> Vec<String> {
    words(&reviews(cx, &["owed", "--root", &cx.clone.to_string_lossy()]).out)
}

// One agent asked for several units: refused, naming each unit's own prompt file.
// PROCESS: REVIEW_ONE_UNIT_PER_DISPATCH.one_unit_each
fn multi_unit(cx: &Ctx, atype: &str, named: &[String]) -> Answer {
    let mut text = format!(
        "\nBLOCKED: this {atype} asks for {} units in ONE agent - one unit per agent, all in this same message.\n\
         The sweeps share no work across maps, so one agent serializes them (feature 247: four maps, 11 of 36 minutes).\n\
         Dispatch one agent per unit now, each with the contents of its prompt file:\n",
        named.len()
    );
    for m in named {
        let pf = l7r_text::layout::common_git_dir(&cx.clone)
            .join("review-snapshot")
            .join(m)
            .join("dispatch.md");
        let _ = if pf.is_file() {
            writeln!(text, "    {}", pf.display())
        } else {
            writeln!(text, "    {m}: no prompt file (not owed, or the snapshot was never taken - `make verify T=<task(s)>` writes it)")
        };
    }
    text += "There is no escape for this shape (feature 248 D1).\n";
    cx.log("blocked", atype, "review-multi-map");
    Answer::Refuse(text)
}

pub(super) fn dispatch(cx: &Ctx, atype: &str) -> Vec<Answer> {
    let ptext = cx.field("prompt");
    if let Some(refused) = decided(cx, atype, ptext) {
        return vec![refused];
    }
    let pf = PromptFile::new(ptext);
    let clone = cx.clone.to_string_lossy().into_owned();
    let named = words(
        &reviews(
            cx,
            &[
                "prereq",
                "named",
                "--clone",
                &clone,
                "--prompt-file",
                &pf.0.to_string_lossy(),
            ],
        )
        .out,
    );
    if named.len() > 1 {
        return vec![multi_unit(cx, atype, &named)];
    }
    let glyph_escaped = match glyph(cx, atype, ptext, &named) {
        Ok(escaped) => escaped,
        Err(refused) => return vec![refused],
    };
    // a unit the review tree snapshotted is keyed and gated by its snapshot, so another builder's edit to the clone neither blocks it
    // nor moves its key
    let unit = if named.len() == 1 {
        named[0].as_str()
    } else {
        ""
    };
    let snap = state::snapshot_key(&cx.clone, unit);
    if let Some(refused) = prerequisites(cx, atype, ptext, &named, &pf, snap.is_some()) {
        return vec![refused];
    }
    let key = snap.clone().unwrap_or_else(|| state::engine_key(&cx.clone));
    if let Some(refused) = rounds(cx, atype, &named, &key) {
        return vec![refused];
    }
    if !key.is_empty() {
        state::write_pairing(&cx.clone, "review_dispatch_key", &key);
    }
    // PROCESS: REVIEW_ON_GREEN_GATE.one_sided_escape
    let one_sided = one_sided(ptext);
    if let Some(Some(why)) = &one_sided {
        if let Some(refused) = gate_red(cx, atype, ptext, unit) {
            return vec![refused];
        }
        escape(
            cx,
            atype,
            ("PAIR_OK", "pair-ok-review"),
            "review alone",
            why,
        );
        dispatched(cx, atype, &named, &key, glyph_escaped);
        return Vec::new();
    }
    // PROCESS: REVIEW_ON_GREEN_GATE.green_first
    // PROCESS: REVIEW_ON_GREEN_GATE.snapshot_judged
    let green = if snap.is_some() {
        snap_gate(cx, unit) == "green"
    } else {
        state::gate_green(&cx.clone, &key)
    };
    if green {
        dispatched(cx, atype, &named, &key, glyph_escaped);
        return Vec::new();
    }
    // on a green gate the token had nothing to escape, so its reason is asked only here
    if one_sided.is_some() {
        return vec![no_reason(cx, atype, "PAIR_OK", "pair-ok")];
    }
    vec![no_green_gate(cx, atype)]
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.prompt_excepted
// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// Whether the prompt names `PAIR_OK`, and the first reason given with it that clears the floor: a mention before the use, such as this
// guard's own form quoted, hides no reason after it.
fn one_sided(ptext: &str) -> Option<Option<String>> {
    let mut named = PAIR_OK
        .captures_iter(ptext)
        .map_while(Result::ok)
        .peekable();
    named.peek()?;
    Some(
        named
            .filter_map(|c| c.get(1).map(|why| why.as_str().trim().to_owned()))
            .find(|why| enough(why)),
    )
}

// The refusal of a review whose content no green gate has seen.
fn no_green_gate(cx: &Ctx, atype: &str) -> Answer {
    let mut text = format!(
        "\nBLOCKED: a {atype} with no green gate for this content.\n\
         A gate going red mid-review makes the round NOT-REVIEWABLE.\n\n    \
         make verify T=<task(s)>   # gate + owed prompts, in the review tree; dispatch when green\n\n\
         Deliberately one-sided? PAIR_OK=\"<reason: 2+ words, 8+ characters>\" in the dispatch prompt.\n"
    );
    // PROCESS: REVIEW_ON_GREEN_GATE.fallback_told
    if cx.fell_back {
        text += "NOTE: this session's clone could not be resolved (unnamed session, or clone claimed but never created), so MAIN's tree was judged, not your work. Run from your clone, or ask the GM to /rename this session.\n";
    }
    cx.log("blocked", atype, "review-without-gate");
    Answer::Refuse(text)
}

// PROCESS: REVIEW_ON_GREEN_GATE.red_refused
// A review beside a RED paired gate is thrown away: `reviews prereq verdict` records any verdict NOT-REVIEWABLE while `gate-state`
// reads red. So `PAIR_OK`, which lets a review go without a green gate, lets none go on a red one unless `GATE_RED_OK="<why>"` stands
// beside it.
fn gate_red(cx: &Ctx, atype: &str, ptext: &str, unit: &str) -> Option<Answer> {
    if ptext.contains("GATE_RED_OK=") {
        let why = match reasoned(cx, atype, &GATE_RED_OK, "GATE_RED_OK", ptext, "gate-red") {
            Ok(why) => why,
            Err(refused) => return Some(refused),
        };
        escape(
            cx,
            atype,
            ("GATE_RED_OK", "gate-red-ok"),
            "review on a red paired gate",
            &why,
        );
        return None;
    }
    if snap_gate(cx, unit) != "red" {
        return None;
    }
    cx.log("blocked", atype, "review-gate-red");
    Some(Answer::Refuse(format!(
        "\nBLOCKED: this {atype}'s paired gate reads RED, so its verdict would be recorded NOT-REVIEWABLE.\n\
         `reviews prereq verdict` writes any verdict NOT-REVIEWABLE while the gate reads red, whatever PAIR_OK or REVIEW_PREREQ_OK\n\
         say - two building-reviews (687 s and 558 s) were thrown away so on 2026-11-22. Fix the gate first:\n\n    \
         make review-paired-gate UNIT={unit}   # green, running or red: this unit's own gate (451 T164)\n    \
         make verify T=<task(s)>   # the gate, in the review tree; dispatch once it is green or running\n\n\
         A read with no verdict wanted: GATE_RED_OK=\"<why: 2+ words, 8+ characters>\" in the dispatch prompt.\n"
    )))
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.decided_first
// A check's dispatch waits for ITS OWN task's decisions to be ruled on (`l7r_event_log::own`), unless `DECIDE_OK="<reason>"` says why it
// need not.
fn decided(cx: &Ctx, atype: &str, ptext: &str) -> Option<Answer> {
    let why = quoted(&DECIDE_OK, ptext);
    if enough(&why) {
        cx.log("escaped", &why, "decide-ok");
        return None;
    }
    let why = own::undecided(&cx.event.input, &cx.clone, |args| {
        own::refusal(&gate(cx, args))
    })?;
    let on = BUNDLE
        .find(ptext)
        .ok()
        .flatten()
        .map_or("its prompt", |m| m.as_str())
        .to_owned();
    cx.log("blocked", atype, "decide-first");
    Some(Answer::Refuse(format!(
        "\nBLOCKED: {atype} on {on}: {why}\n(or DECIDE_OK=\"<reason: 2+ words, 8+ characters>\" in the prompt)\n"
    )))
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.reason_floor
// The reason an `*_OK="<why>"` escape gives, refused when it is not two words and eight characters.
fn reasoned(
    cx: &Ctx,
    atype: &str,
    re: &Regex,
    token: &str,
    ptext: &str,
    rule: &str,
) -> Result<String, Answer> {
    let why = quoted(re, ptext);
    if why.is_empty() || !enough(why.trim()) {
        return Err(no_reason(cx, atype, token, rule));
    }
    Ok(why)
}

// PROCESS: GUARD_ESCAPE_STATES_REASON.escape_recorded
// An escape taken, `token` under `rule`, with its reason in the guard log and in the bypass record: the one writer of both for a review's
// dispatch, so that neither goes without the reason.
fn escape(cx: &Ctx, atype: &str, (token, rule): (&str, &str), what: &str, why: &str) {
    cx.log("escaped", &format!("{atype}: {why}"), rule);
    let said = format!("{token}: {why}");
    state::log_bypass(&cx.clone, &said, what, SystemTime::now());
}

// The refusal of `token` given with no reason, or too short a one.
fn no_reason(cx: &Ctx, atype: &str, token: &str, rule: &str) -> Answer {
    cx.log("blocked", atype, &format!("{rule}-no-reason"));
    Answer::Refuse(format!(
        "\nBLOCKED: {token} needs a REASON: {token}=\"<at least two words, eight characters>\"\n"
    ))
}

// An owed glyph unit waits for the hour and goes out with the others, unless `GLYPH_DUE_OK="<why>"`: whether it escaped, or the refusal.
// PROCESS: GLYPH_CHECK_HOURLY.early_refused
fn glyph(cx: &Ctx, atype: &str, ptext: &str, named: &[String]) -> Result<bool, Answer> {
    if atype != "glyph-check" || named.is_empty() {
        return Ok(false);
    }
    if ptext.contains("GLYPH_DUE_OK=") {
        let why = reasoned(cx, atype, &GLYPH_DUE_OK, "GLYPH_DUE_OK", ptext, "glyph-due")?;
        escape(
            cx,
            atype,
            ("GLYPH_DUE_OK", "glyph-due-ok"),
            "glyph check before its hour",
            &why,
        );
        return Ok(true);
    }
    for m in named {
        let early = reviews(
            cx,
            &[
                "owed",
                "--root",
                &cx.clone.to_string_lossy(),
                "--glyph-gate",
                m,
            ],
        );
        // a gate not built (`tool::UNBUILT`): the hour's check is skipped, as every check of this dispatch is
        if !early.ok() && !early.unbuilt() {
            cx.log("blocked", &format!("{atype}:{m}"), "glyph-not-due");
            return Err(Answer::Refuse(format!(
                "\nBLOCKED: {}\nOwed glyph units wait for the hour and go out together; `make verify` names them and when they come due.\n\
                 A check that must run now: GLYPH_DUE_OK=\"<why: 2+ words, 8+ characters>\" in the dispatch prompt.\n",
                early.out
            )));
        }
    }
    Ok(false)
}

// PROCESS: REVIEW_ON_GREEN_GATE.unbuilt_passes
// The paired gate of `unit` (`reviews prereq gate-state`): its snapshot's where the review tree took it, else the clone's; `green`
// where the gate is not built (`tool::UNBUILT`), so neither the green check nor the red one holds the dispatch.
fn snap_gate(cx: &Ctx, unit: &str) -> String {
    let clone = cx.clone.to_string_lossy();
    let mut args = vec!["prereq", "gate-state", "--clone", &clone];
    if !unit.is_empty() {
        args.extend(["--unit", unit]);
    }
    let said = reviews(cx, &args);
    if said.unbuilt() {
        return "green".to_owned();
    }
    said.out.trim().to_owned()
}

// PROCESS: REVIEW_ON_GREEN_GATE.findings_answered
// PROCESS: REVIEW_ON_GREEN_GATE.map_current
// PROCESS: REVIEW_ON_GREEN_GATE.figures_recorded
// PROCESS: REVIEW_ON_GREEN_GATE.prereq_escape
// The refusal of a round that would be spent on unverified work (`reviews prereq check`), unless `REVIEW_PREREQ_OK="<why>"`.
fn prerequisites(
    cx: &Ctx,
    atype: &str,
    ptext: &str,
    named: &[String],
    pf: &PromptFile,
    snapped: bool,
) -> Option<Answer> {
    if ptext.contains("REVIEW_PREREQ_OK=") {
        let why = match reasoned(
            cx,
            atype,
            &PREREQ_REASON,
            "REVIEW_PREREQ_OK",
            ptext,
            "review-prereq",
        ) {
            Ok(why) => why,
            Err(refused) => return Some(refused),
        };
        escape(
            cx,
            atype,
            ("REVIEW_PREREQ_OK", "review-prereq-ok"),
            "review prerequisites",
            &why,
        );
        return None;
    }
    let fresh = if snapped {
        snap_gate(cx, &named[0]) == "green"
    } else {
        state::stamp_fresh(&cx.clone)
    };
    let green = if fresh { "yes" } else { "no" };
    let maps = if named.is_empty() {
        owed(cx)
    } else {
        named.to_vec()
    }
    .join(" ");
    let clone = cx.clone.to_string_lossy();
    let said = reviews(
        cx,
        &[
            "prereq",
            "check",
            "--clone",
            &clone,
            "--maps",
            &maps,
            "--prompt-file",
            &pf.0.to_string_lossy(),
            "--gate-green",
            green,
        ],
    );
    // a gate not built (`tool::UNBUILT`) skips the check, never refusing on the launcher's own words
    if said.ok() || said.unbuilt() {
        return None;
    }
    let problems = [said.out.as_str(), said.err.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    cx.log("blocked", atype, "review-prerequisites-unmet");
    Some(Answer::Refuse(prereq_refusal(
        atype,
        &problems,
        &checks::common_dir(&cx.clone),
    )))
}

// The prerequisites' refusal: its problems, or the first few and the file that holds them all where there are more, and the escape.
// PROCESS: GUARD_MESSAGE_TERSE.list_capped
#[must_use]
pub fn prereq_refusal(atype: &str, problems: &str, git_dir: &Path) -> String {
    let items: Vec<String> = problems.lines().map(|l| format!("  - {l}")).collect();
    let listed = l7r_base::listed::capped_kept(&items, "  ", git_dir) + "\n";
    format!(
        "\nBLOCKED: this {atype} would spend its round on work that has not been verified.\n\
         A review round costs minutes; each item below costs seconds to fix (feature 240):\n\n{listed}\n\
         Deliberately reviewing a map left in this state? Put REVIEW_PREREQ_OK=\"<why: 2+ words, 8+ characters>\" in the dispatch prompt.\n"
    )
}

// The content key of a review unit's sheet as it reads now (`l7r-gate reviews prereq content-key`), or "" where it has none.
fn unit_content_key(cx: &Ctx, unit: &str) -> String {
    let bare = unit.split_once('|').map_or(unit, |(_, b)| b);
    reviews(
        cx,
        &[
            "prereq",
            "content-key",
            "--clone",
            &cx.clone.to_string_lossy(),
            "--map",
            bare,
        ],
    )
    .out
    .trim()
    .to_owned()
}

// Whether a round past the cap may go, asked of the round arbiter's record in-process: `closed\t<why>`, `owed\t<refusal>` or
// `continue\t`.
fn arbiter_verdict(cx: &Ctx, unit: &str, n: usize) -> String {
    let (root, prefix) = (&cx.clone, format!("round:{unit}@"));
    let ck = if checks::arbiter::closed(root, &prefix, None).is_empty() {
        None
    } else {
        Some(unit_content_key(cx, unit))
    };
    let shut = checks::arbiter::closed(root, &prefix, ck.as_deref());
    if !shut.is_empty() {
        return format!("closed\tthe round arbiter closed {unit} ({shut}) - what is left is filed; the session does not re-ask");
    }
    if u64::try_from(n.saturating_sub(2)).unwrap_or(u64::MAX)
        > checks::arbiter::continues(root, &prefix, 0)
            + checks::arbiter::lapsed(root, &prefix, ck.as_deref())
    {
        // PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
        let trigger = format!("round:{unit}@{n}");
        let _ = checks::arbiter::trip(
            root,
            &trigger,
            "round",
            unit,
            &format!("round {n} of a review check"),
            &serde_json::Value::Null,
            "",
        );
        return format!("owed\t{}", checks::arbiter::refusal(&[trigger], Some(root)));
    }
    "continue\t".to_owned()
}

// The round cap: two of a unit in a feature, past which the round arbiter rules.
fn rounds(cx: &Ctx, atype: &str, named: &[String], key: &str) -> Option<Answer> {
    if named.is_empty() || key.is_empty() {
        return None;
    }
    let unit = named.join(" ");
    let n = state::round_number(&cx.clone, &unit, key);
    if n <= 2 {
        return None;
    }
    let arb = arbiter_verdict(cx, &format!("{atype}|{unit}"), n);
    if arb.starts_with("continue") {
        cx.log(
            "permitted",
            &format!("{atype}:{unit}"),
            "review-round-arbiter-continue",
        );
        return None;
    }
    let said = arb.split_once('\t').map_or(arb.as_str(), |(_, r)| r);
    cx.log("blocked", &format!("{atype}:{unit}"), "review-round-cap");
    Some(Answer::Refuse(format!(
        "\nBLOCKED: round {n} of {unit} for {atype} in this feature - the cap is two.\n{said}\n"
    )))
}

// Each dispatched unit recorded: its glyph hour, its dispatch (and whether the owed units went out in parallel), its round.
// PROCESS: GLYPH_CHECK_HOURLY.batch_together
// PROCESS: REVIEW_ONE_UNIT_PER_DISPATCH.span_recorded
fn dispatched(cx: &Ctx, atype: &str, named: &[String], key: &str, glyph_escaped: bool) {
    if named.is_empty() || key.is_empty() {
        return;
    }
    let owed = owed(cx);
    for m in named {
        if atype == "glyph-check" {
            let clone = cx.clone.to_string_lossy();
            let mut args = vec![
                "owed",
                "--root",
                clone.as_ref(),
                "--glyph-dispatched",
                m.as_str(),
            ];
            if glyph_escaped {
                args.push("--escaped");
            }
            let _ = reviews(cx, &args);
        }
        let span = state::record_dispatch(&cx.clone, m, key, state::now(&cx.clone), &owed);
        state::record_round(&cx.clone, m, key, state::wall()); // the true clock: a fixture sets the dispatch record's alone
        cx.log("permitted", &format!("{atype}:{m}"), "review-dispatched");
        if let Some(s) = span.strip_prefix("parallel ") {
            cx.log("permitted", &format!("{atype}:{s}s"), "reviews-parallel");
        } else if let Some(s) = span.strip_prefix("serialized ") {
            cx.log("permitted", &format!("{atype}:{s}s"), "reviews-serialized");
        }
    }
}
