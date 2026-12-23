// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL
//
// `feature-approval-hooks` (feature 377; ported from the shell of the same name and the staging half of `lib/hm_approval.py`, feature 449
// T025): A NEW FEATURE IS FILED ONLY WITH THE GM'S APPROVAL (the GM, 2026-10-10: "spec kit features should not be filed without my
// explicit approval"). The `spec.md` of a new feature numbered 377 or above carries `**Approved**: the GM, YYYY-MM-DD, "<his words>"`, the
// quote three words or more and found in a message he wrote in this session. A push may not land a closed feature open, nor hide a task
// under a closed status line, without the same. There is no escape: the GM's approval is the way through. An overflow feature, a
// successor claimed from one at its task cap, carries the overflow line in its place ([`overflow`], 489 T53).
//
// Plan T025's decisions: (a) the staging check in-process; (b) the push's check in-process too, a past revision read through git; (c) the library stays for its
// other importers until T051.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use fancy_regex::Regex;

use crate::guards::conflict_marker_hooks::staged_by;
use crate::protocol::{Answer, Event, Guard};
use l7r_base::log;
use l7r_base::session::Session;
use l7r_tree_walk::tree::realpath;
// the status line, the closing words and the task box are `make open-features`'s, one copy (feature 449 T118)
use l7r_base::state::field;
use l7r_base::tool::{ask, ask_gate_within, Said};
use l7r_base::transcript::norm;
use l7r_records::features::{gm_box_open, BOX, CLOSING, STATUS};

pub mod overflow;

// The guard.
pub const GUARD: Guard = Guard {
    name: "feature-approval-hooks",
    events: &["PreToolUse"],
    matcher: "Bash",
    decide,
};

// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.new_features_only
pub const FIRST: u32 = 377;
// The approval line's form, for a refusal to print.
pub const FORM: &str = "**Approved**: the GM, YYYY-MM-DD, \"<the GM's words, verbatim>\"";
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted
const MIN_WORDS: usize = 3;
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.asked_is_approved
const STANDING: &str =
    "you should treat features that I have asked to be filed as automatic approval";

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?m)^\*\*Approved\*\*: the GM, (\d{4}-\d{2}-\d{2}), "(.+)"[ \t]*$"#));
static SPEC: LazyLock<Regex> = LazyLock::new(|| {
    let name = r"(\d{3,})-([a-z0-9][a-z0-9-]*)/spec\.md$";
    re(&[r"(?:^|/)", l7r_records::features::spec_dir::PATTERN, name].concat())
});
static FILED_FOR_GM: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^# Request: EliAndrewC/diagram#\d+"));
static GIT_ADD: LazyLock<Regex> = LazyLock::new(|| re(r"\bgit(?:\s+-[Cc]\s+\S+)*\s+add\b"));
static GIT_COMMIT_ALL: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\bgit(?:\s+-[Cc]\s+\S+)*\s+commit\b[^;&|]*\s(?:-[a-zA-Z]*a[a-zA-Z]*|--all)(?=\s|$)")
});
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open
static PUSH: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?m)(?:^|[;&|(]\s*)(?:[A-Za-z_]\w*=\S*\s+)*(?:bash\s+)?[\w./$-]*sync-with-main\.sh\s+(?:done|push)\b",
    )
});
static OPEN_BOX: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*- \[ \] (.*)$"));
static TASK_ID: LazyLock<Regex> = LazyLock::new(|| re(r"^(T\d+[a-z]?)\b"));
static CD: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:^|[;&|]\s*|\s)cd\s+(['"]?)([^\s;&|'"]+)\1"#));

fn git(repo: &str, args: &[&str]) -> Said {
    let all: Vec<&str> = ["-C", repo]
        .into_iter()
        .chain(args.iter().copied())
        .collect();
    ask(Path::new("."), "git", &all, "")
}

// The quotes of every approval line in a spec's text.
fn quotes(text: &str) -> Vec<String> {
    LINE.captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c[2].to_owned())
        .collect()
}

fn long_enough(q: &str) -> bool {
    norm(q).split(' ').count() >= MIN_WORDS
}

// spec-lint's check 6, the push's backstop (feature 377): nothing when the text holds a well-formed approval line, the GM's words or
// an overflow's (489 T53), else `no-line` or `short`. The transcript the commit guard also reads is not there at the push.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.form_at_push
#[must_use]
pub fn form_problem(text: &str) -> &'static str {
    let found = quotes(text);
    if overflow::predecessor(text).is_some() {
        ""
    } else if found.is_empty() {
        "no-line"
    } else if found.iter().any(|q| long_enough(q)) {
        ""
    } else {
        "short"
    }
}

// Nothing when the spec's approval stands, else `no-line`, `short` or `not-found`.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted
#[must_use]
pub fn problem(text: &str, messages: &[String]) -> &'static str {
    let found = quotes(text);
    if found.is_empty() {
        return "no-line";
    }
    if !found.iter().any(|q| long_enough(q)) {
        return "short";
    }
    if found
        .iter()
        .filter(|q| long_enough(q))
        .any(|q| messages.iter().any(|m| m.contains(&norm(q))))
    {
        ""
    } else {
        "not-found"
    }
}

// Is this `specs/NNN-slug/spec.md` a new feature, rather than one HEAD holds, at this path or renumbered?
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.new_features_only
pub(crate) fn is_new(top: &str, rel: &str, slug: &str) -> bool {
    if git(top, &["cat-file", "-e", &format!("HEAD:{rel}")]).ok()
        || git(top, &["cat-file", "-e", &format!("MERGE_HEAD:{rel}")]).ok()
    {
        return false; // the merge's other side holds a feature filed and approved where it was written
    }
    let renames = git(top, &["diff", "--cached", "-M", "--name-status"]).out;
    if renames
        .lines()
        .any(|l| l.starts_with('R') && l.rsplit('\t').next() == Some(rel))
    {
        return false;
    }
    // a renumber not yet staged: HEAD's spec of the same slug has LEFT; one beside a spec still there is a copy, and new
    let held = l7r_records::features::spec_dir::all_at(Path::new(top), "HEAD");
    let gone = git(top, &["diff", "--cached", "--name-only", "--diff-filter=D"]).out;
    let same_slug = re(&format!(r"(?:^|/)\d{{3,}}-{}$", fancy_regex::escape(slug)));
    !held.iter().any(|d| {
        let old = format!("{d}/spec.md");
        old != rel
            && same_slug.is_match(d).unwrap_or(false)
            && (!Path::new(top).join(&old).exists() || gone.split_whitespace().any(|g| g == old))
    })
}

// The file as the command would commit it: the working tree's for `add` and `commit -a`, else the index's.
fn text_of(top: &str, rel: &str, worktree: bool) -> String {
    let on_disk = worktree
        .then(|| std::fs::read(Path::new(top).join(rel)).ok())
        .flatten();
    on_disk.map_or_else(
        || git(top, &["show", &format!(":{rel}")]).out,
        |b| String::from_utf8_lossy(&b).into_owned(),
    )
}

// Does a spec of an issue gm-assistant filed for the GM quote his standing approval (2026-10-18)?
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.asked_is_approved
pub(crate) fn standing(spec: &str, request: &str) -> bool {
    FILED_FOR_GM.is_match(request).unwrap_or(false)
        && request.contains("**[gm-assistant]**")
        && quotes(spec).iter().any(|q| norm(q).contains(STANDING))
}

// (problem, path) for every new feature's spec this command would stage without an approval. `messages` is asked only for a new
// spec found (477 T284): the GM's messages are the whole transcript read, 4.2 to 6.9 s a commit on the coordinator's 763 MB one
// (2026-12-09), and a commit staging no new feature needs none of them.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted
pub(crate) fn judge_staging<'m>(
    cmd: &str,
    base: &str,
    messages: impl Fn() -> &'m [String],
) -> Vec<(String, String)> {
    let worktree =
        GIT_ADD.is_match(cmd).unwrap_or(false) || GIT_COMMIT_ALL.is_match(cmd).unwrap_or(false);
    let mut out = Vec::new();
    for path in staged_by(cmd, base) {
        let Ok(Some(found)) = SPEC.captures(&path) else {
            continue;
        };
        if found[1].parse::<u32>().unwrap_or(0) < FIRST {
            continue;
        }
        // GUARD_EDIT_OK: fix-up r434 - the same choices without closures, so each reads on one line; no decision changed
        let dir = Path::new(&path).parent().unwrap_or(Path::new(base));
        let parent = if dir.is_dir() { dir } else { Path::new(base) };
        let top = git(&parent.to_string_lossy(), &["rev-parse", "--show-toplevel"]).out;
        let full = realpath(Path::new(&path));
        let rel = full
            .strip_prefix(&top)
            .unwrap_or(Path::new(&path))
            .to_string_lossy()
            .into_owned();
        if top.is_empty() || !is_new(&top, &rel, &found[2]) {
            continue;
        }
        let text = text_of(&top, &rel, worktree);
        // an overflow's line is asked first, so one that stands reads no transcript (489 T53)
        let over = overflow::asked(&text, &top, &found[1], worktree);
        if over == Some("") {
            continue;
        }
        let bad = problem(&text, messages());
        let request = Path::new(&rel).with_file_name("request.md");
        let waived = bad == "not-found"
            && standing(&text, &text_of(&top, &request.to_string_lossy(), worktree));
        if !bad.is_empty() && !waived {
            let kind = match over {
                Some(why) if bad == "no-line" => why,
                _ => bad,
            };
            out.push((kind.to_owned(), rel));
        }
    }
    out
}

// The repository a `sync-with-main.sh done|push` runs in: the last `cd` before it, else the cwd.
fn push_repo(cmd: &str, at: usize, base: &str) -> String {
    let last = CD
        .captures_iter(&cmd[..at])
        .map_while(Result::ok)
        .last()
        .map(|c| c[2].to_owned());
    let dest = last.map_or_else(
        || base.to_owned(),
        |w| Path::new(base).join(w).to_string_lossy().into_owned(),
    );
    git(&dest, &["rev-parse", "--show-toplevel"]).out
}

// A feature's state at a revision: `make open-features`'s reading of its status line and tasks, and what the guard compares; also
// `hm_approval._state_at` for the glyph clock's reopening walk (`l7r-gate reviews`, feature 449 T89, `ask:449-T89-reviews`).
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open
pub struct AtRev {
    // `closed`, `done - GM review pending` or `open`.
    pub state: &'static str,
    // The spec's text at the revision.
    pub spec: String,
    // Its unticked tasks, by id where they have one.
    pub open: BTreeSet<String>,
    // Whether its status line closes it.
    pub status_closed: bool,
    // Whether it reads closed only because its close check could not be asked (477 T14).
    pub unasked: bool,
    // Whether it reads closed or pending only because its one open box is the GM review, which only the GM ticks (477 T15).
    pub gm_box: bool,
}

// What a feature's close check answered (477 T14): an answered empty list passes, an answered list or a raise the check itself reports
// owes, and a launcher that timed out, failed or answered no list left it unasked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Close {
    Passes,
    Owes,
    Unasked,
}

// The close checks asked in this process, by tree and feature directory: a push's base and HEAD, and the glyph clock's walk over a
// feature's revisions, ask the same one.
static CLOSE_ASKED: LazyLock<Mutex<BTreeMap<(String, String), Close>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

// What `specs/<dir>` of the tree `top` answers its close check, which the state rule asks of a feature whose only open box is the GM
// review (477 T07)? Asked of the tree as it stands, not at the revision read: the implementation check reads the working tree and
// its history, so no revision can answer it, and the guard and `make open-features` then agree on the feature's state (477 T10).
// In the gate's process the check it handed in (`features::close_check`); in the guard's, the tree's gate launcher's
// `close-check --reasons-json`.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open
fn close_owed(top: &str, dir: &str) -> Close {
    let key = (top.to_owned(), dir.to_owned());
    if let Some(owed) = CLOSE_ASKED.lock().ok().and_then(|m| m.get(&key).copied()) {
        return owed;
    }
    // the launcher waited on as long as the gate-write guard's tree check (451 T500)
    let owed = owes_close(
        top,
        dir,
        l7r_records::features::close_check(),
        Duration::from_secs(20),
    );
    if let Ok(mut m) = CLOSE_ASKED.lock() {
        m.insert(key, owed);
    }
    owed
}

// [`close_owed`]'s answer, unkept: `handed` the check the process was handed, else the tree's gate launcher, waited on `limit`.
// WHY a launcher that never answers leaves the check unasked, not owed (477 T14): read as owed, a feature whose only open box is the
// GM's read open at a push's base whenever the launcher timed out or rebuilt a stale gate, so a task added to the closed feature
// passed without the GM's approval, where `make open-features` would have read it closed.
fn owes_close(
    top: &str,
    dir: &str,
    handed: Option<l7r_records::features::CloseOwed>,
    limit: Duration,
) -> Close {
    let root = Path::new(top);
    if let Some(check) = handed {
        return match check(&l7r_records::features::spec_dir::dir(root, dir)) {
            Ok(r) if r.is_empty() => Close::Passes,
            _ => Close::Owes,
        };
    }
    let script = root.join("scripts/gates/l7r-gate.sh");
    let d = l7r_records::features::spec_dir::rel(root, dir);
    let args = ["close-check", "--reasons-json", d.as_str(), "specs"];
    let said = ask_gate_within(root, &script, &args, limit);
    if !said.ok() {
        // the check's own raise, as `close-check` reports one: exit 1 after its trace
        let raised = said.code == 1
            && said
                .err
                .contains("Traceback (most recent call last):\n  l7r-gate close-check");
        return if raised { Close::Owes } else { Close::Unasked };
    }
    match serde_json::from_str::<Vec<String>>(&said.out) {
        Ok(r) if r.is_empty() => Close::Passes,
        Ok(_) => Close::Owes,
        Err(_) => Close::Unasked,
    }
}

// The feature whose directory is named `dir` as `rev` of the repository `top` holds it, in either layout, or None where it did not.
#[must_use]
pub fn at_rev(top: &str, rev: &str, dir: &str) -> Option<AtRev> {
    let prefix = l7r_records::features::spec_dir::all_at(Path::new(top), rev)
        .into_iter()
        .find(|d| d.rsplit('/').next() == Some(dir))?;
    let show = |name: &str| git(top, &["show", &format!("{rev}:{prefix}/{name}")]).out;
    // the ticked tasks archived in tasks-done.md are the feature's as they were in tasks.md (feature 449 T142): read alone, a feature
    // whose every task moved there would read open at HEAD and be refused as reopened
    // either layout at the revision: tasks-done.md, or its parts under archive/ (451 T537)
    let at = |name: &str| Some(show(name)).filter(|t| !t.is_empty());
    let done =
        l7r_records::features::archive::text(&at, l7r_records::features::archive::TASKS_DONE);
    // GUARD_EDIT_OK: 477 T330 the open tasks at the revision read whole, a rolled-over tasks.md's parts too
    let open = l7r_records::features::archive::tasks_parts::full_with(&at);
    let tasks = l7r_records::features::tasks::joined(&open, &done);
    let (spec, rows) = (show("spec.md"), show("gm-review.jsonl"));
    let status = STATUS
        .captures(&spec)
        .ok()
        .flatten()
        .map_or(String::new(), |c| {
            c.get(1)
                .or_else(|| c.get(2))
                .map_or(String::new(), |m| m.as_str().trim().to_lowercase())
        });
    let status_closed = CLOSING.iter().any(|w| status.starts_with(w));
    let boxes: Vec<String> = BOX
        .captures_iter(&tasks)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    let (total, ticked) = (boxes.len(), boxes.iter().filter(|b| *b != " ").count());
    let open_rows = rows
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.contains("\"reviewed\""))
        .count();
    // `make open-features`'s rule: the GM's box the one open and no row of his to review closes it too (477 T04), where its close check
    // passes (477 T07, T10) or could not be asked (477 T14)
    let last = total > 0 && ticked + 1 == total;
    let done = status_closed || (total > 0 && ticked == total);
    let close =
        (!done && last && gm_box_open(&tasks) && open_rows == 0).then(|| close_owed(top, dir));
    let unasked = close == Some(Close::Unasked);
    let state = if done || close.is_some_and(|c| c != Close::Owes) {
        "closed"
    } else if last && open_rows > 0 {
        "done - GM review pending"
    } else {
        "open"
    };
    let gm_box = state != "open" && !done && last && gm_box_open(&tasks);
    let open = OPEN_BOX
        .captures_iter(&tasks)
        .map_while(Result::ok)
        .map(|c| {
            let line = norm(&c[1]);
            TASK_ID
                .captures(&line)
                .ok()
                .flatten()
                .map_or_else(|| line.clone(), |id| id[1].to_owned())
        })
        .collect();
    Some(AtRev {
        state,
        spec,
        open,
        status_closed,
        unasked,
        gm_box,
    })
}

// Every feature CLOSED at the push's base and OPEN at HEAD, or with a task hidden under a status that still says closed, unless HEAD's
// spec adds an approval the GM wrote in this session (the GM, 2026-10-10). Reopened, worked and closed again within the delta passes.
// `messages` is asked only for a reopened feature that adds a quote (477 T284, as [`judge_staging`]).
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.hidden_task
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open
fn reopened<'m>(top: &str, messages: impl Fn() -> &'m [String]) -> Vec<(String, String)> {
    let base = git(top, &["merge-base", "HEAD", "origin/main"]).out;
    if base.is_empty() {
        return Vec::new();
    }
    let changed = git(top, &["diff", "--name-only", &base, "HEAD", "--", "specs/"]).out;
    let dirs: BTreeSet<&str> = changed
        .lines()
        .filter_map(l7r_records::features::spec_dir::feature_of)
        .filter(|(_, file)| !file.is_empty())
        .map(|(name, _)| name)
        .collect();
    let mut out = Vec::new();
    for dir in dirs {
        let was = at_rev(top, &base, dir);
        let Some(now) = at_rev(top, "HEAD", dir) else {
            continue;
        };
        let reopen = was.as_ref().is_some_and(|w| w.state != "open") && now.state == "open";
        let before = was.as_ref().map_or(BTreeSet::new(), |w| w.open.clone());
        let hidden = now.status_closed
            && now
                .open
                .difference(&before)
                .any(|t| !t.starts_with("GM review (make gm-reviewed F="));
        if !(reopen || hidden) {
            continue;
        }
        let earlier = quotes(was.as_ref().map_or("", |w| w.spec.as_str()));
        let added: Vec<String> = quotes(&now.spec)
            .into_iter()
            .filter(|q| !earlier.contains(q) && long_enough(q))
            .collect();
        if added.is_empty()
            || !added
                .iter()
                .any(|q| messages().iter().any(|m| m.contains(&norm(q))))
        {
            let kind = if reopen { "reopened" } else { "hidden-open" };
            let found = if added.is_empty() { "" } else { "-not-found" };
            // the base read closed or pending only by the GM's one open box (477 T15), its close check perhaps unasked (477 T14): the
            // refusal says so
            let by = |f: fn(&AtRev) -> bool, tag| {
                if reopen && was.as_ref().is_some_and(f) {
                    tag
                } else {
                    ""
                }
            };
            let (gm, unasked) = (by(|w| w.gm_box, GM_BOX), by(|w| w.unasked, UNASKED));
            out.push((
                format!("{kind}{found}{gm}{unasked}"),
                l7r_records::features::spec_dir::file_rel(Path::new(top), dir, "spec.md"),
            ));
        }
    }
    out
}

// A reopened kind's suffix where the base read closed only because its close check could not be asked (477 T14).
const UNASKED: &str = "-unasked";

// A reopened kind's suffix where the base read closed or pending only because its one open box was the GM review (477 T15): that box
// is the GM's to tick, so the pusher cannot close the feature again; its tasks added can be ticked or removed.
// PROCESS: FEATURE_FILED_WITH_GM_APPROVAL.landed_open
const GM_BOX: &str = "-gm-box";

// WHY an unasked close check is kept in the kind, which the guard log records, but no longer said (477 T15): the GM-box reason says
// all the reader acts on, and message-check cut the line twice as mechanics.
fn why(kind: &str, path: &str) -> String {
    let kind = kind.strip_suffix(UNASKED).unwrap_or(kind);
    let (kind, gm) = kind
        .strip_suffix(GM_BOX)
        .map_or((kind, false), |k| (k, true));
    let reason = if gm && kind == "reopened" {
        "closed before only because its one open box is the GM review, the GM's to tick; this push lands it OPEN - tick or remove the task it adds (no approval needed), or add the GM's approval".to_owned()
    } else {
        why_kind(kind)
    };
    format!("  {path}: {reason}")
}

fn why_kind(kind: &str) -> String {
    match kind {
        "no-line" => "no approval line".to_owned(),
        "short" => "the approval quote is under three words - a bare \"yes\" approves nothing".to_owned(),
        "not-found" => "the quoted words are in no message the GM wrote in this session".to_owned(),
        "overflow-unnamed" => "is no successor of the feature its overflow line names - no specs/task-map.tsv line moves a task from there to here, nor does that spec's **Successors**: line name it".to_owned(),
        "overflow-under-cap" => format!("the feature its overflow line names holds fewer than {} tasks, so it is not full", l7r_records::features::TASK_CAP - 1),
        "reopened" => "closed before, and this push lands it OPEN".to_owned(),
        "reopened-not-found" => "reopened and left open; the approval line it adds quotes words the GM did not write in this session".to_owned(),
        "hidden-open" => "an unticked task added under a status line that still says closed".to_owned(),
        "hidden-open-not-found" => "a task added under a closed status; the approval line it adds quotes words the GM did not write in this session".to_owned(),
        other => other.to_owned(),
    }
}

fn refusal(bad: &[(String, String)], input: &str, today: &str) -> String {
    let kinds = bad
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let listed = bad
        .iter()
        .map(|(k, p)| why(k, p))
        .collect::<Vec<_>>()
        .join("\n");
    let mut text = format!("\n\u{1b}[1mBLOCKED: this would add a feature with open work the GM has not approved.\u{1b}[0m\n{listed}\n");
    // a reopen over the GM's one open box has its way out on its own line (477 T15): the pusher cannot close it again
    if bad
        .iter()
        .any(|(k, _)| k.starts_with("reopened") && !k.contains(GM_BOX))
    {
        text +="\nReopening a feature to do its work yourself needs no approval: finish the work and close the feature\nagain (status Done, or every task ticked), THEN push. Only a feature you mean to land OPEN needs the GM's approval below.\n";
    }
    if kinds.contains("hidden-open") {
        text += "\nIf you will do the task now, do it, tick it, then push: no approval is needed. To land it undone, you need the\nGM's approval below, and the status line must say open.\n";
    }
    if input.contains("spec.md") {
        text += "\nThis command itself touches a spec.md, but the guard judged the file as it stands NOW, before the command\nruns: an approval line the command would write is not seen. Write and commit the approval line in its own\ncommand first, then run the git add / commit / sync-with-main.sh step on its own.\n";
    }
    if kinds.contains("not-found") {
        text += "\nAn issue gm-assistant filed for the GM (request.md opens \"# Request: EliAndrewC/diagram#N\") is approved by\nhis standing words (2026-10-18) - quote them on the line:\n  **Approved**: the GM, 2026-10-18, \"you should treat features that I have asked to be filed as automatic approval\"\n";
    }
    if bad
        .iter()
        .any(|(k, _)| !k.starts_with("reopened") && !k.starts_with("hidden-open"))
    {
        let _ = write!(text, "\nA successor of a feature at its task cap, claimed by make task-move or named on that spec's **Successors**:\nline, needs no new approval:\n  {}\n", overflow::FORM);
    }
    text + &format!(
        "\nA feature is filed only when the GM says to. Ask the GM in this session, in your\n\
final message rather than mid-stream, and prefer extending and reopening the feature the work came from.\n\
Once the GM approves, put their words on a line of its own in the spec.md, verbatim:\n  \
**Approved**: the GM, {today}, \"<the GM's words, verbatim>\"\n\
This guard reads the GM's own messages in this transcript (a picked AskUserQuestion answer is quoted\n\
with its question). There is no escape variable.\n"
    )
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    judge(event, session, &here.to_string_lossy())
}

pub(crate) fn judge(event: &Event, session: &Session, base: &str) -> Vec<Answer> {
    let input = event.input.to_string();
    let wanted = input.contains("sync-with-main.sh")
        || (input.contains("git") && (input.contains("add") || input.contains("commit")));
    let cmd = event
        .input
        .get("tool_input")
        .map_or("", |t| field(t, "command"));
    if !wanted || cmd.is_empty() {
        return Vec::new();
    }
    let mut bad = judge_staging(cmd, base, || session.gm_messages());
    if let Ok(Some(push)) = PUSH.find(cmd) {
        let top = push_repo(cmd, push.start(), base);
        if !top.is_empty() {
            bad.extend(reopened(&top, || session.gm_messages()));
        }
    }
    if bad.is_empty() {
        return Vec::new();
    }
    let mut kinds: Vec<&str> = bad.iter().map(|(k, _)| k.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    log::fire(
        "feature-approval",
        "blocked",
        &format!("{} ", kinds.join(" ")),
        "unapproved-feature",
        &event.input,
        session,
    );
    let today = ask(Path::new("/"), "date", &["+%F"], "").out;
    vec![Answer::Refuse(refusal(&bad, &input, &today))]
}

#[cfg(test)]
mod tests;
