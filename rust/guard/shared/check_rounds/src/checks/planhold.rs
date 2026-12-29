// A plan section or block is held while its review runs: a write that would change held text is refused, naming the running review, with no
// escape; a dead hold refuses nothing (`purge` drops it at a hooked call's start). A hold is the tree's it was taken in: a clone's
// worktrees share its check state (`state_path` reads the common directory), so a hold that reached them all would refuse, and write one
// tree's text over, another worktree's own plan.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use super::{map_mut, resolved, text};
use karo_os::plan_text::blocks;
use karo_records::features::lookup;

mod own;

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped
// A plan review returns in about 1 to 4 minutes; past half an hour its hold is dead.
const HOLD_MAX_S: f64 = 1800.0;
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped
const PENDING_S: f64 = 60.0;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A task's bundle is `plan-<feature>-<task>-<8 hex>`, the hex its tree's, or the bare `plan-<feature>-<task>`.
static BUNDLE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(\S*/plan-((?:\d{3}|standalone)-[a-z0-9-]+?)-(?:([ST]\d+[a-z]?)(?:-[0-9a-f]{8})?|blocks-[\w-]+))/MANIFEST\.md",
    )
});
static WRITE: LazyLock<Regex> = LazyLock::new(|| {
    // a redirect into plan.md, a rolled-over part, `plan/<n>.md`, or a task's own file
    re(
        r#"open\([^)]*['"][wa]['"]|write_text|\bsed\s+(?:-\S+\s+)*-i|>\s*['"]?\S*(?:plan(?:\.md|/\S+\.md)|[ST]\d+[a-z]?\.md)|\btee\b"#,
    )
});
// How the refusal of a write to held text ends, and how the message of a write-back does. No escape passes either, so
// `handle::blocked_text` knows them by it and offers none (385 T85).
pub(crate) const HELD_END: &str = "an edit now voids its verdict; wait for it to return";
pub(crate) const WRITTEN_BACK_END: &str = "wait for the review to return";
// A blocks bundle's key comment, `<!-- block "<the heading as plan.md holds it>" sha256 <hex> -->`. The heading is not escaped, since a
// reviewer copies it into `make plan-verdict` as it stands, so it is read to the digest's fixed tail, never to a quote.
static BLOCK_KEY: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?m)^<!-- block "(.*)" sha256 [0-9a-f]{64} -->$"#));
static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| re(r#""((?:[^"\\\n]|\\.){12,})"|'([^'\n]{12,})'"#));

// The tree a bundle's MANIFEST says it was built from (`Built from the tree`), or None where it names none.
fn built_from(bundle: &str) -> Option<PathBuf> {
    let text = std::fs::read_to_string(Path::new(bundle).join("MANIFEST.md")).ok()?;
    let rest = text.split_once("Built from the tree `")?.1;
    Some(PathBuf::from(rest.split_once('`')?.0))
}

// The tree that the bundle named in a plan review's dispatch `prompt` was built from ([`built_from`]), or None where the prompt names no
// bundle or the bundle no tree: the tree whose plan and rounds that review is of, whatever tree the dispatch runs in.
#[must_use]
pub fn dispatched_tree(prompt: &str) -> Option<PathBuf> {
    let m = BUNDLE.captures(prompt).ok()??;
    built_from(&m[1])
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.plan_text_held
// Records the hold a plan review's dispatch takes, at its `PreToolUse`. Its tree is the one its bundle was built from - the plan the review
// reads, and the one tree its write-back runs in - else `root`, the tree its call ran in. The bundle's comes first because a builder's
// dispatch runs with the session's clone as its cwd: held there, a call that changed the clone's own plan would be blamed for changing the
// worktree's reviewed section, and its change undone.
pub fn hold(state: &mut Value, tid: &str, prompt: &str, now: f64, root: Option<&Path>) {
    let Ok(Some(m)) = BUNDLE.captures(prompt) else {
        return;
    };
    let bundle = m.get(1).map_or("", |g| g.as_str()).to_owned();
    let feature = m.get(2).map_or("", |g| g.as_str()).to_owned();
    let task = m.get(3).map_or("", |g| g.as_str());
    let keys: Vec<String> = if !task.is_empty() {
        Vec::new()
    } else {
        let text =
            std::fs::read_to_string(Path::new(&bundle).join("blocks.md")).unwrap_or_default();
        BLOCK_KEY
            .captures_iter(&text)
            .map_while(Result::ok)
            .map(|c| c[1].to_owned())
            .collect()
    };
    let mut h =
        json!({"feature": feature, "task": task, "blocks": keys, "t": now, "state": "pending"});
    if let Some(r) = built_from(&bundle).or_else(|| root.map(Path::to_path_buf)) {
        h["root"] = json!(r.to_string_lossy());
        let own = own::found(&r, &feature, task, &keys);
        if !own.is_empty() {
            h["own"] = json!(own);
        }
    }
    map_mut(state, "plan_holds").insert(tid.to_owned(), h);
}

// The tree hold `h` was taken in, or None for a hold that recorded none.
fn taken_in(h: &Value) -> Option<PathBuf> {
    let r = text(h, "root");
    (!r.is_empty()).then(|| resolved(Path::new(r)))
}

// Whether a call in `root` is written back for hold `h`: a call in the tree the hold was taken in, or in any tree for a hold that recorded
// none. A call in another worktree of the clone changes another plan than the one reviewed, and a write-back there would put one tree's
// text into the other.
fn reaches(h: &Value, root: &Path) -> bool {
    taken_in(h).is_none_or(|t| t == resolved(root))
}

// A hold's launch: its agent id, where its agent runs in the `background`. A foreground call's end is its review's return, and the hold
// goes: its `SubagentStop` fires first, about 0.1 s before the call's `PostToolUse`, so the stop finds a pending hold naming no agent. Set
// running after that, the hold would have no return to come, and for up to `HOLD_MAX_S` each call's end would write the reviewed section
// back, even over the hand-in's archive of it in a released tree. A background agent's hold keeps the path of its own record beside its
// `transcript` (`agent-<id>.meta.json`), which [`finished`] reads; "" where the call named no session.
pub fn launched(state: &mut Value, tid: &str, agent_id: &str, background: bool, transcript: &str) {
    if !background {
        if let Some(holds) = state.get_mut("plan_holds").and_then(Value::as_object_mut) {
            holds.shift_remove(tid);
        }
        return;
    }
    if let Some(h) = state
        .get_mut("plan_holds")
        .and_then(Value::as_object_mut)
        .and_then(|holds| holds.get_mut(tid))
    {
        h["state"] = json!("running");
        h["aid"] = json!(agent_id);
        if let Some(own) = transcript.strip_suffix(".jsonl") {
            h["meta"] = json!(format!("{own}.meta.json"));
        }
    }
}

// A review's return: its holds go, and the text kept for them.
pub fn returned(state: &mut Value, agent_id: &str) {
    if let Some(holds) = state.get_mut("plan_holds").and_then(Value::as_object_mut) {
        holds.retain(|_, h| h.get("aid").and_then(Value::as_str) != Some(agent_id));
    }
    prune_snaps(state);
}

// The key a tree's held text is kept under in `plan_snaps`: `tree:` and the tree's path, which no `tool_use_id` begins with, so it never
// meets a snapshot kept under a call's id.
fn tree_key(root: &Path) -> String {
    format!("tree:{}", resolved(root).display())
}

// Each kept snapshot of a hold no longer open goes, and `plan_snaps` with the last of them: a stale entry would have `checks-hooks` load
// the holds at every call's end.
fn prune_snaps(state: &mut Value) {
    let open: BTreeSet<String> = state.get("plan_holds").map_or_else(BTreeSet::new, set_of);
    if let Some(all) = state.get_mut("plan_snaps").and_then(Value::as_object_mut) {
        for s in all.values_mut().filter_map(Value::as_object_mut) {
            s.retain(|hid, _| open.contains(hid));
        }
        all.retain(|_, s| !set_of(s).is_empty());
        if all.is_empty() {
            state
                .as_object_mut()
                .and_then(|m| m.shift_remove("plan_snaps"));
        }
    }
}

fn t_of(h: &Value) -> f64 {
    h.get("t").and_then(Value::as_f64).unwrap_or(0.0)
}

fn dead(h: &Value, now: f64) -> bool {
    (text(h, "state") == "pending" && now - t_of(h) > PENDING_S)
        || now - t_of(h) > HOLD_MAX_S
        || finished(h)
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped
// Whether the hold's agent has ended by the harness's own record of it, `"finished": true` in its meta file, written about a second after
// its stop. The stop may never reach this state: a hook that crashed or ran past its limit books nothing, and another build of the guard
// may keep the holds elsewhere. Unread, such a hold would write the reviewed text back over the next round's for up to `HOLD_MAX_S`. A
// record that is missing or cannot be read says nothing.
fn finished(h: &Value) -> bool {
    let at = text(h, "meta");
    !at.is_empty() && super::load(Path::new(at)).get("finished") == Some(&Value::Bool(true))
}

// One file a hold's text stands in: its text, and each place the held text has there (each held block, or each place a held task's section
// stands). Each place by itself, because a task's own headings may stand apart in the plan, and then the section joined as
// `task_sections` reads it stands nowhere in it: a Write of the plan unchanged would be refused, and an Edit running into a place past the
// first would go unseen.
struct Stand {
    path: PathBuf,
    body: String,
    spans: Vec<(usize, usize)>,
    // a task's own file, not the plan's
    own: bool,
}

impl Stand {
    fn texts(&self) -> Vec<&str> {
        let spans = self.spans.iter();
        spans.map(|&(a, b)| &self.body[a..b]).collect()
    }

    // The file as a message names it, from `root`.
    fn named(&self, root: &Path) -> String {
        let rel = self.path.strip_prefix(root).unwrap_or(&self.path);
        rel.display().to_string()
    }
}

// What a write is judged against, and written back to: the files of `root` that hold `h`'s text stands in, the plan's first where any of
// it stands there. A task's own file that is gone holds no place.
fn stands(root: &Path, h: &Value) -> Vec<Stand> {
    let files = own::files(h);
    let in_plan = files.is_empty() || held_keys(h).any(|k| !own::has(h, k));
    let plan = in_plan.then(|| plan_of(root, h)).and_then(|path| {
        let body = std::fs::read_to_string(&path).ok()?;
        let spans = places(&body, h);
        Some(Stand {
            path,
            body,
            spans,
            own: false,
        })
    });
    let own = files.into_iter().map(|rel| {
        let path = root.join(rel);
        let body = std::fs::read_to_string(&path).unwrap_or_default();
        let spans = own::places(rel, &body, h);
        Stand {
            path,
            body,
            spans,
            own: true,
        }
    });
    plan.into_iter().chain(own).collect()
}

// The keys of the blocks a hold holds; none for a task's.
fn held_keys(h: &Value) -> impl Iterator<Item = &str> {
    let keys = h.get("blocks").and_then(Value::as_array);
    keys.into_iter().flatten().filter_map(Value::as_str)
}

// The file of `root`'s plan a hold's text stands in: plan.md, or the rolled-over part holding a place of it (a section moved to `plan/` is
// edited there, so its hold is judged and written back there); plan.md where none does.
fn plan_of(root: &Path, h: &Value) -> PathBuf {
    let name = text(h, "feature");
    let dir = lookup::dir_named(root, name).unwrap_or_else(|| root.join("specs").join(name));
    let files = karo_records::features::archive::plan_parts::files(&dir);
    files
        .iter()
        .skip(1)
        .find(|f| !places(&std::fs::read_to_string(f).unwrap_or_default(), h).is_empty())
        .cloned()
        .unwrap_or_else(|| dir.join("plan.md"))
}

// A hold whose review was launched and has not died.
#[must_use]
pub fn live(h: &Value, now: f64) -> bool {
    text(h, "state") == "running" && !dead(h, now)
}

// The id of the agent whose running review of `feature`, dispatched for the tree at `root`, reads one of the plan blocks `keys`: who is
// recording a verdict on them. None where no such review runs, or more than one does, since the shell that records names no agent.
#[must_use]
pub fn reviewer(
    state: &Value,
    root: &Path,
    feature: &str,
    keys: &[&str],
    now: f64,
) -> Option<String> {
    let reads = |h: &Value| {
        let task = text(h, "task");
        let held = h.get("blocks").and_then(Value::as_array);
        keys.iter().any(|k| {
            let title = k.trim_start_matches('#').trim();
            karo_os::plan_text::leading_tasks(title).contains(&task)
                || held.is_some_and(|b| b.iter().any(|b| b == k))
        })
    };
    let mut found = state
        .get("plan_holds")
        .and_then(Value::as_object)?
        .values()
        .filter(|h| live(h, now) && text(h, "feature") == feature && reaches(h, root) && reads(h));
    let aid = text(found.next()?, "aid").to_owned();
    (found.next().is_none() && !aid.is_empty()).then_some(aid)
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.dead_hold_dropped
// A dead hold goes, and the text kept for a hold gone, so that an empty state costs a call nothing: a pending one past `PENDING_S` never
// launched and never will, a running one past `HOLD_MAX_S` lost its return (a session killed), and one whose agent has [`finished`] had a
// return that no hook booked. Purged, a hold puts
// nothing back: `prune_snaps` drops its kept text, so a call begun under it writes nothing back at its end, and its review's late return
// names no hold or dispatch and is booked by nothing.
pub fn purge(state: &mut Value, now: f64) {
    if let Some(holds) = state.get_mut("plan_holds").and_then(Value::as_object_mut) {
        holds.retain(|_, h| !dead(h, now));
    }
    prune_snaps(state);
}

// Before a write: the texts each live hold holds, kept once a hold and tree, at the first call there - never retaken at a later call's
// start. A call begun while another's change stands would take the changed text as the held one, and its end would write that change back
// over the first call's restore; and a snapshot under each call's id would save the holds twice at every Bash call. A change no hooked call
// made (an editor, a command past its one `PostToolUse`) is written back at the next call's end.
pub fn snapshot(state: &mut Value, root: Option<&Path>, now: f64) {
    purge(state, now);
    let Some(root) = root else {
        return;
    };
    let key = tree_key(root);
    let kept = state.get("plan_snaps").and_then(|m| m.get(&key));
    let fresh: Map<String, Value> = state
        .get("plan_holds")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(id, h)| {
            live(h, now) && reaches(h, root) && kept.and_then(|k| k.get(*id)).is_none()
        })
        .map(|(id, h)| (id.clone(), json!(held_places(root, h))))
        .collect();
    if !fresh.is_empty() {
        let entry = map_mut(state, "plan_snaps")
            .entry(key)
            .or_insert_with(|| json!({}));
        if let Some(m) = entry.as_object_mut() {
            m.extend(fresh);
        }
    }
}

// The places a hold's text stands in the plan's `body`, as byte spans in document order: each place a held task's section stands
// (`plan_text::section_places`, its own headings' spans with adjacent ones joined), or each held block.
fn places(body: &str, h: &Value) -> Vec<(usize, usize)> {
    let task = text(h, "task");
    if !task.is_empty() {
        return karo_os::plan_text::section_places(body, task);
    }
    let want: Vec<&str> = held_keys(h).filter(|k| !own::has(h, k)).collect();
    blocks(body)
        .into_iter()
        .filter(|(k, ..)| want.contains(&k.as_str()))
        .map(|(_, b, at)| (at, at + b.len()))
        .collect()
}

// What the write-back keeps of a hold: one text for each place it stands, the places a write is judged against ([`stands`]).
fn held_places(root: &Path, h: &Value) -> Vec<String> {
    let all = stands(root, h);
    let texts = all.iter().flat_map(Stand::texts);
    texts.map(str::to_owned).collect()
}

fn set_of(snaps: &Value) -> BTreeSet<String> {
    snaps
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k.clone())
        .collect()
}

fn describe(h: &Value) -> String {
    if text(h, "task").is_empty() {
        format!(
            "{} block(s)",
            h.get("blocks")
                .and_then(Value::as_array)
                .map_or(0, Vec::len)
        )
    } else {
        format!("{}'s section", text(h, "task"))
    }
}

// A place's heading line, shown at most 60 characters.
fn head_of(place: &str) -> String {
    place
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .chars()
        .take(60)
        .collect()
}

// Where each place held when the call began stands among the places `now`: the same place by order where the plan holds as many, else the place its heading
// heads - never one whose old text holds a place's heading past its own first line, since writing it back would stand that text twice. That
// happens where a held heading is gone, which leaves the text under it in another place or outside the section, and where a snapshot holds
// a split section joined.
fn paired(now: &[&str], before: &[String]) -> Vec<Option<usize>> {
    let heads: Vec<&str> = now.iter().map(|t| t.lines().next().unwrap_or("")).collect();
    let twice = |old: &str, at: usize| {
        let first = old.lines().next().unwrap_or("");
        (0..now.len()).any(|i| {
            !heads[i].is_empty()
                && (i != at || heads[i] != first)
                && old.contains(&format!("\n{}", heads[i]))
        })
    };
    if now.len() == before.len() {
        return before
            .iter()
            .enumerate()
            .map(|(i, old)| (!twice(old, i)).then_some(i))
            .collect();
    }
    let mut taken = vec![false; now.len()];
    let mut out = Vec::with_capacity(before.len());
    for old in before {
        let first = old.lines().next().unwrap_or("");
        let at = (0..now.len()).find(|i| !taken[*i] && heads[*i] == first);
        let at = at.filter(|at| !twice(old, *at));
        if let Some(i) = at {
            taken[i] = true;
        }
        out.push(at);
    }
    out
}

// Writes each of the files `all` whose places are to read otherwise, `fixed` the text of every place in order; whether each was written.
// None where one could not be.
fn put_back(all: &[Stand], fixed: &[&str]) -> Option<Vec<bool>> {
    let mut rest = fixed;
    let mut written = Vec::with_capacity(all.len());
    for s in all {
        let (mine, after) = rest.split_at(s.spans.len());
        rest = after;
        let changed = s.texts() != mine;
        if changed {
            let mut body = s.body.clone();
            for (&(a, b), new) in s.spans.iter().zip(mine).rev() {
                body.replace_range(a..b, new);
            }
            std::fs::write(&s.path, body).ok()?;
        }
        written.push(changed);
    }
    Some(written)
}

// Writes back each held place a call changed, and says which it wrote back. One it could not find, or a place new since the call began, it
// names, and a call that restored nothing says so, so that the answer never claims a restore that was not made.
fn write_back(root: &Path, h: &Value, before: &[String]) -> Option<String> {
    let all = stands(root, h);
    if all.is_empty() {
        return None;
    }
    let now: Vec<&str> = all.iter().flat_map(Stand::texts).collect();
    let pairs = paired(&now, before);
    // each place now, its text put back where the call changed it
    let mut fixed = now.clone();
    let mut restored = Vec::new();
    let mut missed = Vec::new();
    let whole = if text(h, "task").is_empty() {
        "the plan"
    } else {
        "the section"
    };
    for (old, at) in before.iter().zip(&pairs) {
        match at {
            Some(i) if now[*i] != old => {
                fixed[*i] = old;
                restored.push(format!("`{}`", head_of(old)));
            }
            Some(_) => {}
            None => missed.push(format!("`{}` (gone from {whole})", head_of(old))),
        }
    }
    for (i, place) in now.iter().enumerate() {
        if !pairs.contains(&Some(i)) {
            missed.push(format!(
                "`{}` (new to {whole} since the call began)",
                head_of(place)
            ));
        }
    }
    let written = put_back(&all, &fixed)?;
    // each file, named as it is: those written, or all where a place is missed, since it may be any one's
    let named = all.iter().zip(written);
    let names: Vec<String> = named
        .filter(|(_, wrote)| *wrote || !missed.is_empty())
        .map(|(s, _)| s.named(root))
        .collect();
    let file = names.join(", ");
    let by_hand = format!(
        "put it back by hand (`git -C {} diff -- {}` shows the change) or `make plan-verdict` refuses the review's verdict as changed (451 T80)",
        root.display(),
        names.join(" ")
    );
    let what = if !missed.is_empty() && restored.is_empty() {
        format!(
            "NOTHING of it is written back: {}; {by_hand}",
            missed.join(", ")
        )
    } else if !missed.is_empty() {
        format!(
            "written back: {}; NOT written back: {}; {by_hand}",
            restored.join(", "),
            missed.join(", ")
        )
    } else if text(h, "task").is_empty() || now.len() < 2 {
        "the held text is written back".to_owned()
    } else {
        format!(
            "the held text is written back in {} ({} of its {} places changed)",
            restored.join(", "),
            restored.len(),
            now.len()
        )
    };
    Some(format!(
        "that call changed {} of {file} while its plan review runs (agent {}) - {what}; {WRITTEN_BACK_END}",
        describe(h),
        text(h, "aid")
    ))
}

// Whether the end of call `tid` in `root` has anything to put right, asked of a state read with no lock: a snapshot under the call's own
// id, or a text kept for its tree that is not what stands there now.
pub(crate) fn owes_restore(state: &Value, root: Option<&Path>, tid: &str) -> bool {
    let snaps = state.get("plan_snaps");
    if snaps.and_then(|m| m.get(tid)).is_some() {
        return true;
    }
    let Some(root) = root else {
        return false;
    };
    let kept = snaps
        .and_then(|m| m.get(tree_key(root)))
        .and_then(Value::as_object);
    kept.into_iter().flatten().any(|(hid, before)| {
        let h = state.get("plan_holds").and_then(|m| m.get(hid));
        h.is_some_and(|h| {
            reaches(h, root) && moved(&held_places(root, h), &texts(before)) && !finished(h)
        })
    })
}

// The texts a snapshot kept.
fn texts(kept: &Value) -> Vec<String> {
    let all = kept.as_array().into_iter().flatten();
    all.filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

// Whether the held places read `now` are another text than `before`. A snapshot may hold a split section joined, so the same text in
// another number of places is no change.
fn moved(now: &[String], before: &[String]) -> bool {
    now != before && (now.len() == before.len() || now.concat() != before.concat())
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.held_text_restored
// After the write: every held text it changed is written back and the change refused, naming each review, one a line; or "". A snapshot
// under the call's own id is read first ([`snapshot`] writes none, but a state kept by an earlier build may hold one), then its tree's
// kept text, a hold both name answered once. After the last write-back the tree's kept text is retaken, so a place no write-back could
// find is named once, not at every later call.
pub fn restore(state: &mut Value, root: Option<&Path>, tid: &str) -> String {
    let own = state
        .get_mut("plan_snaps")
        .and_then(Value::as_object_mut)
        .and_then(|m| m.shift_remove(tid));
    prune_snaps(state);
    let Some(root) = root else {
        return String::new();
    };
    let key = tree_key(root);
    let kept = state.get("plan_snaps").and_then(|m| m.get(&key)).cloned();
    let holds = state.get("plan_holds").cloned().unwrap_or(Value::Null);
    let mut answered: BTreeSet<&String> = BTreeSet::new();
    let mut said = Vec::new();
    for (hid, before) in own
        .iter()
        .chain(&kept)
        .filter_map(Value::as_object)
        .flatten()
    {
        // a snapshot under a call's id is its own tree's; one under no id (a test's call) is any tree's, so the tree is asked here too
        let Some(h) = holds
            .get(hid)
            .filter(|h| !h.is_null() && reaches(h, root) && !finished(h))
        else {
            continue;
        };
        let before = texts(before);
        if answered.contains(hid) || !moved(&held_places(root, h), &before) {
            continue;
        }
        if let Some(msg) = write_back(root, h, &before) {
            answered.insert(hid);
            said.push(msg);
        }
    }
    retake(state, root, &key, &answered);
    said.join("\n")
}

// The tree's kept text of each hold `answered`, taken again as it stands once every write-back is done: one review's write-back may move
// text another holds.
fn retake(state: &mut Value, root: &Path, key: &str, answered: &BTreeSet<&String>) {
    let holds = state.get("plan_holds").cloned().unwrap_or(Value::Null);
    let kept = state
        .get_mut("plan_snaps")
        .and_then(|m| m.get_mut(key))
        .and_then(Value::as_object_mut);
    for (hid, before) in kept.into_iter().flatten() {
        if answered.contains(hid) {
            *before = json!(held_places(root, &holds[hid.as_str()]));
        }
    }
}

// Whether the held places `spans` of `body` would change under an Edit of the plan with `old`: the edit's text overlaps a place, both ends
// exclusive, or `old` stands in a held place (a `replace_all`). So an edit of the next section's heading passes, and one that starts before
// the section and ends inside it does not.
fn edit_hits(body: &str, spans: &[(usize, usize)], old: &str) -> bool {
    if old.is_empty() {
        return false;
    }
    let at = body.find(old);
    spans.iter().any(|&(start, end)| {
        at.is_some_and(|a| a < end && start < a + old.len()) || body[start..end].contains(old)
    })
}

// The plan with each held place cut out, a NUL in its place so the text on either side never joins into a match.
fn outside(body: &str, spans: &[(usize, usize)]) -> String {
    let mut rest = body.to_owned();
    for &(a, b) in spans.iter().rev() {
        rest.replace_range(a..b, "\0");
    }
    rest
}

// Whether a shell command writes the plan through held text: a held heading, a held line of 16 or more bytes, or a quoted string of 12 or
// more characters that held text contains; with `rest` (the file outside the held text), only one that `rest` does not hold too.
fn bash_hits(cmd: &str, feature: &str, s: &Stand, rest: Option<&str>) -> bool {
    let texts = s.texts();
    // a task's own file by its name, which no other file has; else plan.md, or a rolled-over part under `plan/`
    let named = if s.own {
        let name = s.path.file_name().unwrap_or_default();
        cmd.contains(&*name.to_string_lossy())
    } else {
        (cmd.contains("plan.md") || cmd.contains("/plan/")) && cmd.contains(feature)
    };
    if !(named && WRITE.is_match(cmd).unwrap_or(false)) {
        return false;
    }
    let held_only = |s: &str| rest.is_none_or(|r| !r.contains(s));
    let lines: BTreeSet<&str> = texts
        .iter()
        .flat_map(|t| t.lines())
        .map(str::trim)
        .filter(|l| l.len() >= 16 && held_only(l))
        .collect();
    let heads: BTreeSet<&str> = texts
        .iter()
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.lines().next().unwrap_or("").trim())
        .filter(|h| held_only(h))
        .collect();
    let quoted: Vec<String> = QUOTED
        .captures_iter(cmd)
        .map_while(Result::ok)
        .flat_map(|c| [c.get(1), c.get(2)])
        .flatten()
        .map(|g| g.as_str().to_owned())
        .collect();
    heads.iter().any(|h| cmd.contains(h))
        || lines.iter().any(|l| cmd.contains(l))
        || quoted
            .iter()
            .any(|q| held_only(q) && texts.iter().any(|t| t.contains(q)))
}

// Whether the write `ti` by `tool`, called in `root`, would change what hold `h` holds in the file `s`.
fn hits(h: &Value, s: &Stand, root: &Path, tool: &str, ti: &Value, now: f64) -> bool {
    if s.spans.is_empty() {
        return false;
    }
    if matches!(tool, "Edit" | "Write" | "MultiEdit")
        && resolved(Path::new(text(ti, "file_path"))) == resolved(&s.path)
    {
        if tool == "Write" {
            let content = text(ti, "content");
            s.texts().iter().any(|t| !content.contains(t))
        } else {
            edit_hits(&s.body, &s.spans, text(ti, "old_string"))
        }
    } else if tool == "Bash" && reaches(h, root) {
        // A shell write from another tree the hold does not judge, as no write-back runs there either: by a relative path it writes
        // that tree's own plan. One that names the held plan by its absolute path passes, and is written back only at the end of a
        // later call in the held tree, if one ends while the hold lives. That is accepted because it is rare, and its cost at worst is
        // a verdict `make plan-verdict` refuses.
        //
        // A live hold's foreground call is written back when it ends (`snapshot` keeps live holds alone; `restore` runs on its
        // PostToolUse or PostToolUseFailure), so for it only text standing in the held section alone names a write there: by text every
        // section shares, a write to another section would be refused. A pending hold has no write-back behind it, and a background
        // call's own end comes before its writes, so shared text still refuses both.
        //
        // A foreground call moved to the background at its timeout gets its one PostToolUse at the move, so what it writes after that,
        // or what a writer it detaches writes after the shell returns, is written back only at a later call's end, if one comes while
        // the hold lives. That too is accepted: the cost at worst is a verdict `make plan-verdict` refuses as changed while reviewed,
        // and the review run again.
        let rest =
            (live(h, now) && !karo_base::wait::background(ti)).then(|| outside(&s.body, &s.spans));
        bash_hits(text(ti, "command"), text(h, "feature"), s, rest.as_deref())
    } else {
        false
    }
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.plan_text_held
// Why this write is refused while a plan review holds what it would change, or "". A dead hold is skipped, as `purge` would have dropped
// it.
pub fn refusal(state: &Value, root: Option<&Path>, tool: &str, ti: &Value, now: f64) -> String {
    let Some(root) = root else {
        return String::new();
    };
    let holds = state.get("plan_holds").and_then(Value::as_object);
    for h in holds.into_iter().flat_map(Map::values) {
        if dead(h, now) {
            continue;
        }
        // an Edit or Write is judged against the plan of the tree the hold was taken in, wherever the call runs: an edit of another tree's
        // plan voids no verdict, and one of the held plan by its absolute path does
        let tree = taken_in(h).unwrap_or_else(|| root.to_path_buf());
        let all = stands(&tree, h);
        if let Some(s) = all.iter().find(|s| hits(h, s, root, tool, ti, now)) {
            let who = if text(h, "aid").is_empty() {
                "a dispatch not yet launched".to_owned()
            } else {
                format!("agent {}", text(h, "aid"))
            };
            let place = if s.own {
                s.named(&tree)
            } else {
                format!("feature {}'s plan.md", text(h, "feature"))
            };
            return format!(
                "the plan review of {} in {place} is running ({who}) - {HELD_END}",
                describe(h)
            );
        }
    }
    String::new()
}

#[cfg(test)]
mod tests;
