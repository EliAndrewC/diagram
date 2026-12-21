// A TASK WHOSE OWN LINE NAMES ITS STANDING EVIDENCE OF BEING BUILT (477 T159). On 2026-12-08 at 00:57Z the session briefed 481 T22
// and T07a 19 s apart, and each builder withdrew its task as already built (657b3cf132, c3d7624a5d), a handout spent on each:
//
// - T22 asked a review of guard message key ff8983905809d86d, which lane-283's fix-up r342 (beed8e9b3e) had recorded PASS in
//   `docs/records/guard-messages.tsv` 25 minutes after T06's builder filed T22 onto `staging` - a filing the fix-up's tree, the batch as
//   carried, never held;
// - T07a, the late note T07's tick kept open as a box of its own (477 T37), named the repair meant to build it - "T07's rebuild
//   (repair r341)" - whose hand-in 4ef51085d7 had built it an hour before that tick made the box.
//
// So a brief (no lane repair) reads each task's line for the two forms of evidence the tools can check, and where either stands it
// is refused before a tree is taken, the withdrawal named: a `repair r<n>` some `done` line of the pool's log answers (its
// `repair_of`) with a commit `staging`, `develop` or `origin/main` holds, that line not the task's own; and a `key <16 hex>` the
// guard messages' record holds `PASS` (read where the task's line is: `staging`'s at `hand-in-base` `staged`). The evidence says the
// work may be built, not that it is - a line may name a repair to say what it broke - so `BUILT_OK="<why>"` briefs it anyway, said
// on the brief's notes. A DECISION: the check sits at the brief, not in `make builder-next`'s ranking - both cases were briefed by
// hand, and T07a's id, a letter after its digits, is no task to the queue's reader, so the ranking never saw it.
//
// 477 T600: a repair counts only where the line says it does that repair's work ([`own_repairs`]): on 2026-12-16 477 T586, T599 and
// 485 T123 were refused on every retry for repairs r554 and r560 they named only as evidence of what went wrong.
//
// 501 T22: nor does a repair count that the line's head names as the incident behind it, told two ways:
//
// - the feature's tasks text did not name it yet in its done commit's own tree ([`named_then`]): the words were written once it was
//   handed in, so they tell of it (469 T14's r130, 477 T381's r450). The words' time, not the box's: T07a's were a note under T07 at
//   19:13Z on 2026-12-07, r341 handed in at 19:24Z, its box made at 20:25Z. One read of a commit that never changes, asked last, so
//   no walk of the history and nothing to keep between the runner's polls;
// - it took main into `staging` (its done line's detail `main r<n>`), which builds no task: 495 T29, filed at 13:27Z on 2026-12-19
//   while r643 was still being mended (handed in 13:44Z), so its words' time alone would refuse it. `fix r<n>` still counts there.

use std::path::Path;

use crate::git;

// The guard messages' record, relative to the clone's top (`make guard-messages`).
const MESSAGES: &str = "docs/records/guard-messages.tsv";
// The branches a repair's done commit is looked for on, in order, as the ranking places a hand-in (`policy::on_main`).
const BRANCHES: [(&str, &str); 3] = [
    ("refs/heads/staging", "staging"),
    ("refs/heads/develop", "develop"),
    ("refs/remotes/origin/main", "origin/main"),
];

// The words of `line` with the marks around them cut: `(repair r341)` gives `repair`, `r341`.
fn words(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
        .collect()
}

// Each word of `line` that follows `lead` and `is` accepts, in order.
fn after<'a>(line: &'a str, lead: &str, is: &dyn Fn(&str) -> bool) -> Vec<&'a str> {
    let w = words(line);
    w.windows(2)
        .filter(|p| p[0].eq_ignore_ascii_case(lead) && is(p[1]))
        .map(|p| p[1])
        .collect()
}

// The ends of a task line's head ([`head`]): the first of these closes the clause that says what the task does.
// PROCESS: GUESS - the marks the four 2026-12-16 lines (477 T586, T599, T600, 485 T123) open their evidence with; a head ended
// otherwise reads longer, its repair still the task's own.
const HEAD_ENDS: [&str; 3] = [": ", " - ", "; "];

// The head of a task's `line`: its text after the box, the id and the leading `[...]` tags, to the first of [`HEAD_ENDS`].
fn head(line: &str) -> &str {
    let mut rest = line.trim_start();
    rest = rest
        .strip_prefix("- [")
        .and_then(|r| r.get(2..))
        .unwrap_or(rest)
        .trim_start();
    rest = rest.split_once(' ').map_or("", |(_, r)| r).trim_start();
    while let Some(tagged) = rest.strip_prefix('[') {
        rest = tagged.split_once(']').map_or("", |(_, r)| r).trim_start();
    }
    HEAD_ENDS
        .iter()
        .filter_map(|e| rest.find(e))
        .min()
        .map_or(rest, |at| &rest[..at])
}

// The repairs `line` says are its own work (477 T600): `repair r<n>` in its [`head`] (T07a's `T07's rebuild (repair r341)`, a plan
// heading's `T76 repair r554`), or `fix r<n>` anywhere - not a repair its evidence names (477 T586's `integrate repair r554`). Each
// with whether it is a `fix r<n>`.
fn own_repairs(line: &str) -> Vec<(&str, bool)> {
    let named = after(head(line), "repair", &repair_id);
    let fixed = after(line, "fix", &repair_id);
    let named = named.into_iter().map(|r| (r, false));
    named.chain(fixed.into_iter().map(|r| (r, true))).collect()
}

// Whether `text`, a feature's tasks as a repair's done commit holds them, names repair `r` as a line does its own (501 T22); a text
// that could not be read (empty) is taken to, the refusal standing with `BUILT_OK` its escape.
fn named_then(text: &str, r: &str) -> bool {
    text.is_empty()
        || ["repair", "fix"]
            .iter()
            .any(|lead| !after(text, lead, &|w| w == r).is_empty())
}

fn repair_id(w: &str) -> bool {
    w.strip_prefix('r')
        .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
}

fn key_id(w: &str) -> bool {
    w.len() == 16
        && w.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

// Whether the `done` line's `detail` (`481 T07`, a fix-up's `477 477:T121,481:T05`) names `task` of the feature keyed `key`.
fn names_task(detail: &str, key: &str, task: &str) -> bool {
    let Some((feature, tasks)) = detail.split_once(' ') else {
        return false;
    };
    tasks.split(',').any(|t| match t.split_once(':') {
        Some((f, t)) => f == key && t == task,
        None => feature == key && t == task,
    })
}

// The extensions by which a word of a task's line is read as a file ([`files`]).
// PROCESS: GUESS - the kinds of file this tree holds and task lines name; a line naming another kind reads as naming none.
const EXTENSIONS: [&str; 16] = [
    "rs", "md", "sh", "json", "jsonl", "tsv", "toml", "txt", "yml", "yaml", "html", "css", "js",
    "svg", "log", "lock",
];

// The words by which a task's line says the repairs it names left it open (477 T333: 477 T306's "left open by the fix-up").
// PROCESS: GUESS - the two wordings the task line 477 T333 named; a line saying it otherwise is refused, `BUILT_OK` its escape.
const LEFT_OPEN: [&str; 2] = ["left open by", "not fixed"];

// The files `line` names: each word whose last segment ends in one of [`EXTENSIONS`] (`owed.rs`, `l7r-lane/lane.jsonl`), its marks
// cut, a URL none.
fn files(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || "/._-".contains(c))))
        .filter(|w| !w.contains("://"))
        .filter(|w| {
            let last = w.rsplit('/').next().unwrap_or(w);
            last.rsplit_once('.')
                .is_some_and(|(stem, ext)| !stem.is_empty() && EXTENSIONS.contains(&ext))
        })
        .collect()
}

// Whether `path`, a file a commit touched, is `named`: the same path, or `named` its tail (`owed/tests.rs`).
fn is_named(path: &str, named: &str) -> bool {
    path == named || path.ends_with(&format!("/{named}"))
}

// What [`evidence`] reads of the clone.
struct Reads<'a> {
    // the branch a commit stands on
    on: &'a dyn Fn(&str) -> Option<&'static str>,
    // the files a commit changed
    touched: &'a dyn Fn(&str) -> Vec<String>,
    // the feature's tasks text in a commit's own tree
    tasks_at: &'a dyn Fn(&str) -> String,
    // whether a guard message key is recorded `PASS`
    reviewed: &'a dyn Fn(&str) -> bool,
}

// The evidence `line` (of `task`, the feature keyed `key`) names that stands, in one clause: a repair answered by a done commit on a
// branch (`pool` the pool's log, `at` what is read of the clone), or a key recorded `PASS`. 477 T333: no repair where the line
// says what it names left it open ([`LEFT_OPEN`]), nor one whose commit touches (`touched`, its files) none of the files the line
// names, where it names any - on 2026-12-09 477 T314 named the take-main repair r430 and T306 the fix-up that left its finding open,
// neither built by it. 501 T22: nor one the feature's tasks did not name as it was handed in ([`named_then`]), nor a taking of main
// the line does not say it will `fix`.
fn evidence(
    line: &str,
    key: &str,
    task: &str,
    pool: &[serde_json::Value],
    at: &Reads,
) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    let open = LEFT_OPEN.iter().any(|w| lower.contains(w));
    let named = files(line);
    let builds = |commit: &str| {
        named.is_empty()
            || (at.touched)(commit)
                .iter()
                .any(|p| named.iter().any(|n| is_named(p, n)))
    };
    for (r, fixes) in own_repairs(line).into_iter().filter(|_| !open) {
        let takes_main = format!("main {r}");
        let answered = pool.iter().filter(|l| {
            l["event"] == "done"
                && l["repair_of"] == r
                && (fixes || l["detail"] != takes_main.as_str())
                && !names_task(l["detail"].as_str().unwrap_or_default(), key, task)
        });
        for l in answered {
            let commit = l["commit"].as_str().unwrap_or_default();
            let told = |c: &str| builds(c) && named_then(&(at.tasks_at)(c), r);
            if let Some(branch) = (at.on)(commit).filter(|_| told(commit)) {
                let short = commit.get(..10).unwrap_or(commit);
                let detail = l["detail"].as_str().unwrap_or_default();
                return Some(format!("its line names repair {r}, whose done commit {short} ({detail}) is on {branch}"));
            }
        }
    }
    after(line, "key", &key_id)
        .into_iter()
        .find(|k| (at.reviewed)(k))
        .map(|k| format!("its line names guard message key {k}, which {MESSAGES} records PASS"))
}

// The branch of [`BRANCHES`] that holds `commit` in `clone`, none for none.
fn on_branch(clone: &Path, commit: &str) -> Option<&'static str> {
    if commit.is_empty() {
        return None;
    }
    BRANCHES.iter().find_map(|(rev, word)| {
        (git(clone, &["merge-base", "--is-ancestor", commit, rev]).0 == Some(0)).then_some(*word)
    })
}

// The files `commit` changed against its first parent in `clone` (a merge's, what it brought in), none where git cannot say (its
// output then empty).
fn touched_by(clone: &Path, commit: &str) -> Vec<String> {
    let (_, out) = git(
        clone,
        &["diff", "--name-only", &format!("{commit}^1"), commit],
    );
    String::from_utf8_lossy(&out)
        .lines()
        .map(str::to_owned)
        .collect()
}

// The keys [`MESSAGES`] holds `PASS`, read at `staging` where `staged`, else the clone's own file.
fn passed(clone: &Path, staged: bool) -> Vec<String> {
    let text = if staged {
        match git(clone, &["show", &format!("refs/heads/staging:{MESSAGES}")]) {
            (Some(0), out) => String::from_utf8_lossy(&out).into_owned(),
            _ => String::new(),
        }
    } else {
        std::fs::read_to_string(clone.join(MESSAGES)).unwrap_or_default()
    };
    text.lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            let (k, v) = (f.next()?, f.next()?);
            (v == "PASS").then(|| k.to_owned())
        })
        .collect()
}

// The brief's refusal for the first of `lines` (each task and its line, of the feature keyed `key`) whose evidence stands, in the
// clone at `clone` whose git common directory is `common`; with `ok` (`BUILT_OK`) of two words or more, its note instead. None where
// no line names standing evidence.
pub fn refusal(
    clone: &Path,
    common: &Path,
    key: &str,
    lines: &[(&String, String)],
    staged: bool,
    ok: &str,
) -> Option<Result<String, String>> {
    let (task, why) = found(clone, common, key, lines, staged)?;
    if l7r_base::escape::enough(ok) {
        return Some(Ok(format!(
            "builder-brief: {key} {task}: {why}; briefed on BUILT_OK: {ok}\n"
        )));
    }
    Some(Err(format!("builder-brief: refused - {key} {task}: {why} - the work may be built already (477 T159: 481 T22 and T07a were each briefed and withdrawn so). Read that evidence first: built, withdraw it, make task-withdraw F={key} T={task} WHY=\"already built - <the commit or record>\"; not built: BUILT_OK=\"<why, two words or more>\"\n")))
}

// The first of `lines` (each task and its line, of the feature keyed `key`) whose evidence stands, with that evidence in one clause,
// in the clone at `clone` whose git common directory is `common`: what [`refusal`] refuses a brief over, and what `make
// builder-next` and the watchdog pass a pick over by (477 T602, `super::offered`). None where no line names standing evidence.
pub fn found<'a>(
    clone: &Path,
    common: &Path,
    key: &str,
    lines: &'a [(&String, String)],
    staged: bool,
) -> Option<(&'a str, String)> {
    let named = |l: &str| !own_repairs(l).is_empty() || !after(l, "key", &key_id).is_empty();
    if !lines.iter().any(|(_, l)| named(l)) {
        return None;
    }
    let pool = l7r_lane::lane_log::lines_of(&common.join(l7r_base::names::POOL_LOG));
    let keys = passed(clone, staged);
    let at = Reads {
        on: &|c| on_branch(clone, c),
        touched: &|c| touched_by(clone, c),
        tasks_at: &|c| l7r_records::features::tasks::all_text_at(clone, c, key),
        reviewed: &|k| keys.iter().any(|x| x == k),
    };
    lines
        .iter()
        .find_map(|(t, l)| evidence(l, key, t, &pool, &at).map(|why| (t.as_str(), why)))
}
