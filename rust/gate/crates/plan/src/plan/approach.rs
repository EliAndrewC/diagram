// PROCESS: `TASK_APPROACH_ANSWERED`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.other_holds`
//
// A task's Approach is answered before it is ticked, and answered again after a trigger. A session hyper-focuses when nothing makes it ask,
// in time, where a constraint came from and whether it describes the world there. The checklist asks; this makes the asking happen. The
// cohort's trigger is in `rust/maps/landing/src/cohort/known.rs`.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::now_utc as rfc3339_now;
use super::sections::{heading, in_lines, leading_task, re};
use super::task::active_task;
use karo_records::features::spec_dir;
use karo_text::layout;

// The name each run is recorded under in the `usage_log`, for `make tool-yield`.
pub(super) const USAGE_LOG_TOOL: &str = "approach_gate";
// The two checklists, by the domain a task's kind tag names. Neither stands in for the other: a task that names no domain is refused
// ([`no_domain`]).
const MAP: &str = "docs/process/approach-checklist.md";
const TOOLING: &str = "docs/process/tooling-checklist.md";
const OWED: &str = "approach-owed.json";
const RULED_PREFIXES: [&str; 2] = ["hour:", "red-gate@"];
// Why an owed block goes beside its task's other sections: one appended at the plan's end can stop a carry on a commit's parent, which no
// later edit can fix.
const PLACE: &str =
    "a task's sections stand together, and `make decide` refuses a part B standing apart";

static STAMP: LazyLock<Regex> =
    LazyLock::new(|| re(r"(\d{4})-(\d\d)-(\d\d)T(\d\d):(\d\d)(?::(\d\d))?Z"));
static ITEM: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(\d+)\.\s+\S"));
static STAMPED_HEAD: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?im)^#{3,4}\s+[ST]\d+\w*(?:,\s*[ST]\d+\w*)*\s+(?:part B|Approach)\b.*$")
});
static NEXT_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4}\s"));
// A checklist item marked asked where written: owed only by a section that writes its line, so that a new item does not refuse the sections
// written before it.
static ASKED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(\d+)\.\s.*\(asked where written\)"));
// An item as a section writes it: its number, and its answer to the next item, heading or blank line.
static WRITTEN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^(\d+)\.(.*(?:\n(?!\d+\.\s|#|[ \t]*$).*)*)"));
static BOLD_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"\A\s*\*\*[^*]*\*\*"));

fn heads(part: &str) -> &str {
    if part == "A" {
        "Approach"
    } else if part == "B" {
        "part B"
    } else {
        part
    }
}

fn part_title(part: &str) -> &str {
    if part == "A" {
        "part A - at task start"
    } else if part == "B" {
        "part B - repeated failure to achieve a goal"
    } else {
        part
    }
}

// Days since 1970-01-01 of a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + (yoe * 365 + yoe / 4 - yoe / 100 + doy) - 719_468
}

// The first `YYYY-MM-DDTHH:MM[:SS]Z` in the text, as epoch seconds.
pub(super) fn parse_utc(text: &str) -> Option<i64> {
    let c = STAMP.captures(text).ok().flatten()?;
    let at = |i: usize| c.get(i).map_or(0, |g| g.as_str().parse().unwrap_or(0));
    Some(days_from_civil(at(1), at(2), at(3)) * 86_400 + at(4) * 3600 + at(5) * 60 + at(6))
}

fn minute_of(utc: &str) -> String {
    format!("{}Z", utc.chars().take(16).collect::<String>())
}

// The checklist a task of the domain `domain` is worked under; None in a tree without it. A tree that holds the map page alone, one from
// before there were two, has that one to give.
// PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain
pub(super) fn checklist(root: &Path, domain: Option<&str>) -> Option<PathBuf> {
    let there = |page: &str| Some(root.join(page)).filter(|p| p.is_file());
    let own = domain.filter(|d| *d == "tooling").and(there(TOOLING));
    own.or_else(|| there(MAP))
}

// Why `task`, whose line names no domain, is held where both checklists stand, or None.
// PROCESS: TASK_APPROACH_ANSWERED.no_domain_refused
fn no_domain(root: &Path, task: &str) -> Option<String> {
    let both = [MAP, TOOLING].iter().all(|page| root.join(page).is_file());
    both.then(|| format!("{task} names no domain, so no checklist is its own and none is taken by default - write `kind: <kind>/map` in its file's header for work on the maps ({MAP}), or `kind: <kind>/tooling` for work on how we build them ({TOOLING}), then answer that one's part A"))
}

fn numbers(text: &str) -> Vec<u32> {
    ITEM.captures_iter(text)
        .map_while(Result::ok)
        .map(|c| c[1].parse().unwrap_or(0))
        .collect()
}

fn part_text<'a>(list: &'a str, part: &str) -> &'a str {
    re(&format!(r"(?ms)^## {part}\..*?(?=^## |\z)"))
        .find(list)
        .ok()
        .flatten()
        .map_or("", |m| m.as_str())
}

fn part_items(list: &str, part: &str) -> Vec<u32> {
    numbers(part_text(list, part))
}

// The domain the kind tag of a task's line names, `map` or `tooling`; None where it has no tag that reads.
fn domain_in(line: &str) -> Option<&'static str> {
    karo_os::change_kind::of(line)?.ok().map(|t| t.domain)
}

// Whether the task whose line is `line` is tooling work by its kind tag (`[kind: <kind>/tooling]`), which never owes a part B.
// PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain
#[must_use]
pub fn tooling_line(line: &str) -> bool {
    domain_in(line) == Some("tooling")
}

// [`domain_in`] the line of `task` of the feature at `dir`, open or closed.
fn domain_of(root: &Path, dir: &Path, task: &str) -> Option<&'static str> {
    let open = format!("- [ ] {task} ");
    let tasks = super::once::tasks(dir);
    if let Some(line) = tasks.lines().find(|l| l.starts_with(&open)) {
        return domain_in(line);
    }
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    karo_gate_core::change_kind::lines(root, &name)
        .get(&karo_records::features::tasks::id_key(task))
        .and_then(|line| domain_in(line))
}

// [`split_items`] as a task is asked them. A tooling task is asked few, so each of them left at its placeholder is unanswered too.
// PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain
fn asked_items(list: &str, part: &str, tooling: bool) -> (Vec<u32>, Vec<u32>) {
    let (owed, asked) = split_items(list, part);
    if tooling {
        (owed.clone(), [owed, asked].concat())
    } else {
        (owed, asked)
    }
}

// (the items every section of `part` owes, the items asked only where a section writes them).
// PROCESS: TASK_APPROACH_ANSWERED.asked_where_written
fn split_items(list: &str, part: &str) -> (Vec<u32>, Vec<u32>) {
    let asked: Vec<u32> = ASKED
        .captures_iter(part_text(list, part))
        .map_while(Result::ok)
        .map(|c| c[1].parse().unwrap_or(0))
        .collect();
    let owed = part_items(list, part)
        .into_iter()
        .filter(|n| !asked.contains(n))
        .collect();
    (owed, asked)
}

// Those of `asked` a section writes but leaves empty: nothing after the number and its bold heading, on its line or those under it, or
// only a `<...>` placeholder.
// PROCESS: TASK_APPROACH_ANSWERED.asked_where_written
fn left_empty(body: &str, asked: &[u32]) -> Vec<u32> {
    WRITTEN
        .captures_iter(body)
        .map_while(Result::ok)
        .filter_map(|c| {
            let n: u32 = c[1].parse().unwrap_or(0);
            let rest = c[2].to_owned();
            let answer = BOLD_HEAD.replace(&rest, "");
            let answer = answer.trim();
            (asked.contains(&n)
                && (answer.is_empty() || (answer.starts_with('<') && answer.ends_with('>'))))
            .then_some(n)
        })
        .collect()
}

fn task_blocks(plan: &str, task: &str, part: &str) -> Vec<(String, String)> {
    let head = re(&format!(
        r"(?im)^#{{3,4}}\s+(?:[ST]\d+[a-z]?,\s*)*{}(?:,\s*[ST]\d+[a-z]?)*\s+{}\b.*$",
        fancy_regex::escape(task),
        fancy_regex::escape(heads(part))
    ));
    in_lines(plan, |l| heading(l) && l.contains(task), &head)
        .filter_map(|(at, c)| Some((at, c.get(0)?)))
        .map(|(at, m)| {
            let rest = &plan[at + m.end()..];
            let body = NEXT_HEAD
                .find(rest)
                .ok()
                .flatten()
                .map_or(rest, |n| &rest[..n.start()]);
            (m.as_str().to_owned(), body.to_owned())
        })
        .collect()
}

fn unanswered(body: &str, items: &[u32]) -> Vec<u32> {
    let got = numbers(body);
    items.iter().copied().filter(|n| !got.contains(n)).collect()
}

// The headings of `plan` stamped after `now`, of those that list a task `whose` answers true for.
fn future_stamps(plan: &str, now: &str, whose: &dyn Fn(&str) -> bool) -> Vec<String> {
    let clock = parse_utc(&minute_of(now)).unwrap_or(0);
    // a stamp ends in `Z`
    in_lines(plan, |l| heading(l) && l.contains('Z'), &STAMPED_HEAD)
        .filter_map(|(_, c)| c.get(0))
        .filter(|m| parse_utc(m.as_str()).is_some_and(|t| t > clock))
        .filter(|m| {
            let title = m.as_str().trim_start_matches('#').trim();
            karo_os::plan_text::leading_tasks(title)
                .into_iter()
                .any(whose)
        })
        .map(|m| m.as_str().to_owned())
        .collect()
}

// The refusal for a plan with a heading stamped in the future, or None: a stamp typed ahead of the clock would let "written after its
// trigger" pass without being so. Only a heading of a task `whose` answers true for is read: another task's stamp is its own builder's.
// PROCESS: TASK_APPROACH_ANSWERED.stamp_not_ahead
pub(super) fn future_refusal(
    plan: &str,
    now: Option<&str>,
    whose: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let clock = now.map_or_else(rfc3339_now, str::to_owned);
    let ahead = future_stamps(plan, &clock, whose);
    if ahead.is_empty() {
        return None;
    }
    Some(format!("stamped after the clock ({}Z): {} - stamp a part B with the time it is written (feature 385 T50)", clock.chars().take(16).collect::<String>(), ahead.join("; ")))
}

// Whose blocks answer for `task`: its own, or, where it is built inside `host`'s section, those of the host's that name it outside a
// `Built here:` line - a heading naming it would fill the stub its tick removes, and that line says what was built, not what it stands on.
#[derive(Clone, Copy)]
struct Whose<'a> {
    task: &'a str,
    host: Option<&'a str>,
}

impl Whose<'_> {
    // The task whose section holds the blocks.
    fn home(&self) -> &str {
        self.host.unwrap_or(self.task)
    }

    // Whether a block of the home's answers for the task.
    // PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
    fn answered_by(&self, body: &str) -> bool {
        self.host.is_none() || {
            let built: Vec<usize> = super::inside::named(body).iter().map(|n| n.0).collect();
            let name = re(&format!(r"\b{}\b", fancy_regex::escape(self.task)));
            let mut at = 0;
            body.split_inclusive('\n').any(|line| {
                let start = at;
                at += line.len();
                !built.contains(&start) && name.is_match(line).unwrap_or(false)
            })
        }
    }
}

// (a block exists, the items the most complete block stamped at or after `since` leaves unanswered): every one of `items`, and
// each of `asked` the block writes but leaves empty.
fn best(
    plan: &str,
    whose: Whose<'_>,
    part: &str,
    (items, asked): (&[u32], &[u32]),
    since: Option<i64>,
) -> (bool, Vec<u32>) {
    let found: Vec<Vec<u32>> = task_blocks(plan, whose.home(), part)
        .iter()
        .filter(|(_, b)| whose.answered_by(b))
        .filter(|(h, _)| since.is_none_or(|s| parse_utc(h).is_some_and(|t| t >= s)))
        .map(|(_, b)| {
            let mut left = unanswered(b, items);
            left.extend(left_empty(b, asked));
            left.sort_unstable();
            left.dedup();
            left
        })
        .collect();
    let exists = !found.is_empty();
    (
        exists,
        found
            .into_iter()
            .min_by_key(Vec::len)
            .unwrap_or_else(|| items.to_vec()),
    )
}

// Where `approach-owed.json` lives: the repository's common git directory, which every worktree shares, so a block owed in a builder's pool
// tree is still owed where the task lands. It is read from the files by the layout resolver, no git spawned; `<root>/.git` outside a
// repository.
// PROCESS: TASK_APPROACH_ANSWERED.trigger_answered
fn git_dir(root: &Path) -> PathBuf {
    layout::common_dir(root).unwrap_or_else(|| root.join(".git"))
}

fn owed_entries(root: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(git_dir(root).join(OWED)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn joined(items: &[u32]) -> String {
    items
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

// Record that `task` owes `part` after `trigger`; the message naming the part and the block to write.
pub(super) fn owe(
    root: &Path,
    feature: &str,
    task: &str,
    trigger: &str,
    part: &str,
    now: Option<&str>,
) -> String {
    owe_all(root, feature, &[task.to_owned()], trigger, part, now)
}

// Where a section of `task` is written, from the feature directory `dir`: its own file while it is open, else plan.md, where a finished
// task's stands and one's with no file. Nobody reads an open task's section in plan.md.
fn written_in(dir: &Path, task: &str) -> String {
    use karo_records::features::{archive::plan_parts::PLAN, task_view};
    let own = task_view::file_of(dir, task).filter(|(_, open)| *open);
    let own =
        own.and_then(|(at, _)| Some(at.strip_prefix(dir).ok()?.to_string_lossy().into_owned()));
    own.unwrap_or_else(|| PLAN.to_owned())
}

// Record that each of `tasks` owes `part` after `trigger`; the message naming the one block that answers for them all - a bundle heading,
// `### T1, T2 part B (<UTC>)`, which [`task_blocks`] reads as each task's - or "" where none owes it: `tasks` is empty, or `part` is
// B and all of them are tooling work.
// PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain
// PROCESS: TASK_APPROACH_ANSWERED.trigger_answered
fn owe_all(
    root: &Path,
    feature: &str,
    tasks: &[String],
    trigger: &str,
    part: &str,
    now: Option<&str>,
) -> String {
    let home = super::task::feature_home(root, feature);
    let owing: Vec<String> = tasks
        .iter()
        .filter(|t| part != "B" || domain_of(root, &root.join(&home), t) != Some("tooling"))
        .cloned()
        .collect();
    let tasks = owing.as_slice();
    let Some(first) = tasks.first() else {
        return String::new();
    };
    let when = now.map_or_else(rfc3339_now, str::to_owned);
    let mut rows = owed_entries(root);
    let before = rows.len();
    for task in tasks {
        let same =
            |r: &Value| r["feature"] == feature && r["task"] == *task && r["trigger"] == trigger;
        if !rows.iter().any(same) {
            rows.push(json!({"feature": feature, "task": task, "trigger": trigger, "part": part, "utc": when}));
        }
    }
    if rows.len() > before {
        let _ = std::fs::write(git_dir(root).join(OWED), super::pretty(&Value::Array(rows)));
    }
    let minute = when.chars().take(16).collect::<String>();
    let named = tasks.join(", ");
    let head = if part == "B" {
        format!("### {named} part B ({minute}Z)")
    } else {
        format!("### {named} Approach (re-answered {minute}Z)")
    };
    let title = part_title(part);
    let place = format!("to {home}/{} directly after {first}'s other sections (never at the plan's end: {PLACE}), every item of part {part} it is asked numbered", written_in(&root.join(&home), first));
    if tasks.len() == 1 {
        return format!("approach owed: {trigger} - {first} owes the checklist's {title}, answered before the next attempt: add `{head}` {place}; `make tick` refuses {first} until it is there");
    }
    format!("approach owed: {trigger} - {named} owe the checklist's {title}, answered before the next attempt: add ONE section `{head}` {place} - it answers for all {}, since a red gate's record names its failing steps, never their files, so no task's share can be told (451 T472), and a task built inside another's section is left out of it (451 T307 part 2); `make tick` refuses each until it is there", tasks.len())
}

static PART_B_HEAD: LazyLock<Regex> =
    LazyLock::new(|| re(r"^### ([ST]\d+[a-z]?)(?:,\s*[ST]\d+[a-z]?)*\s+part B\b"));

// Why `make decide` refuses `tasks`: a part B section of theirs stands apart from its task's other sections ([`PLACE`]), the `### T<n>`
// heading before it naming another task or there being none (a bundle's part B is its first task's). None where none does.
// PROCESS: TASK_APPROACH_ANSWERED.beside_its_task
pub(super) fn apart(plan: &str, tasks: &[String]) -> Option<String> {
    let part_b = |line: &str| {
        let found = PART_B_HEAD.captures(line).ok().flatten()?;
        Some(found[1].to_owned())
    };
    let mut before: Option<&str> = None;
    let mut found = Vec::new();
    for line in plan.lines() {
        let Some(id) = line.strip_prefix("### ").and_then(leading_task) else {
            continue;
        };
        if line.contains("part B")
            && part_b(line).is_some_and(|b| tasks.contains(&b))
            && before != Some(id)
        {
            found.push(format!("`{line}`"));
        }
        before = Some(id);
    }
    (!found.is_empty()).then(|| {
        format!(
            "{} stand(s) apart from its task's other sections - move each to directly after them ({PLACE}; 451 T419)",
            found.join(", ")
        )
    })
}

// Why `make tick` may not tick `task`: a heading is stamped in the future, its Approach block is missing or leaves an item unanswered, or a
// trigger's block is still owed. None where nothing holds it, or the tree has no checklist.
// PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
// PROCESS: TASK_APPROACH_ANSWERED.trigger_answered
pub(super) fn refusal(spec_dir: &Path, root: &Path, task: &str) -> Option<String> {
    refusal_of(spec_dir, root, task, None, true)
}

// [`refusal`] of `task`, built inside `host`'s section where one is given: the host's blocks that name it answer for it. Without
// `part_a`, where no section is owed (past review-tier `builder`, or a procedure in the plan review's place), only what a trigger owes is
// asked.
// PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
// PROCESS: TASK_APPROACH_ANSWERED.trigger_answered
pub(super) fn refusal_of(
    spec_dir: &Path,
    root: &Path,
    task: &str,
    host: Option<&str>,
    part_a: bool,
) -> Option<String> {
    let text = super::once::text(&spec_dir.join("plan.md"));
    let domain = domain_of(root, spec_dir, task);
    let path = checklist(root, domain)?;
    if let Some(ahead) = future_refusal(&text, None, &|t| t == task || Some(t) == host) {
        return Some(ahead);
    }
    let lines = std::fs::read_to_string(path).unwrap_or_default();
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    // A bundle's part B stands with its first task's sections, which that task's tick may archive before the others', as a host's tick
    // does its Approach.
    let done = super::once::plan_done(spec_dir);
    let both = format!("{text}\n{done}");
    let whose = Whose { task, host };
    let tooling = domain == Some("tooling");
    if part_a {
        if let Some(why) = no_domain(root, task).filter(|_| domain.is_none()) {
            return Some(why);
        }
        let part_a_text = if host.is_some() { &both } else { &text };
        if let Some(why) = part_a_refusal(part_a_text, &lines, (whose, tooling), spec_dir) {
            return Some(why);
        }
    }
    for row in owed_entries(root) {
        if row["feature"] != *name || row["task"] != task {
            continue;
        }
        // a part B charged before a tooling task was asked none
        // PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain
        if tooling && row["part"] != "A" {
            continue;
        }
        if let Some(why) = owed_refusal(&both, &lines, (whose, tooling), &row) {
            return Some(why);
        }
    }
    None
}

// Why no block of `text` answers the checklist's part A for the task, or None.
// PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
fn part_a_refusal(
    text: &str,
    lines: &str,
    (whose, tooling): (Whose<'_>, bool),
    spec_dir: &Path,
) -> Option<String> {
    let (items, asked) = asked_items(lines, "A", tooling);
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let place = |of: &str| format!("{name}/{}", written_in(spec_dir, of));
    let task = whose.task;
    let (exists, missing) = best(text, whose, "A", (&items, &asked), None);
    if let Some(host) = whose.host.filter(|_| !exists || !missing.is_empty()) {
        let what = if exists {
            format!("leaves part A item(s) {} unanswered", joined(&missing))
        } else {
            format!("does not name {task}")
        };
        return Some(format!("{task} is built inside {host}'s section, whose Approach block {what} - in `### {host} Approach` of {} answer part A for {task} too, naming it in the items its own constraints touch", place(host)));
    }
    if !exists {
        return Some(format!("{task} has no `### {task} Approach` block in {} - answer every item of the checklist's part A ({}) before it is ticked (feature 385 D8)", place(task), joined(&items)));
    }
    if !missing.is_empty() {
        return Some(format!(
            "{task}'s Approach block leaves part A item(s) {} unanswered (feature 385 D8)",
            joined(&missing)
        ));
    }
    None
}

// Why no block of `text` answers what `row`'s trigger owes the task, or None.
// PROCESS: TASK_APPROACH_ANSWERED.trigger_answered
fn owed_refusal(
    text: &str,
    lines: &str,
    (whose, tooling): (Whose<'_>, bool),
    row: &Value,
) -> Option<String> {
    let part = row["part"]
        .as_str()
        .filter(|p| !p.is_empty())
        .unwrap_or("B");
    let utc = row["utc"].as_str().unwrap_or("None");
    let (owed, asked) = asked_items(lines, part, tooling);
    let since = parse_utc(&minute_of(utc));
    let (exists, missing) = best(text, whose, part, (&owed, &asked), since);
    if exists && missing.is_empty() {
        return None;
    }
    let what = if exists {
        format!("item(s) {} unanswered", joined(&missing))
    } else {
        "no block stamped after it".to_owned()
    };
    let (task, home) = (whose.task, whose.home());
    let naming = whose
        .host
        .map_or_else(String::new, |_| format!(", naming {task} in its items"));
    Some(format!("{} at {utc} owes {task} the checklist's {}: {what} - add `### {home} {} (<UTC>)` stamped at or after it{naming}, directly after {home}'s other sections (feature 385 D9; {PLACE})", row["trigger"].as_str().unwrap_or("None"), part_title(part), heads(part)))
}

// When a task of the feature at `dir` was last ticked, in seconds, wherever the feature stood then; 0 where none was.
fn last_tick(root: &Path, dir: &Path) -> i64 {
    let name = spec_dir::name(dir);
    // A tick of a task that is a file of its own writes in the tasks' folder.
    let paths =
        ["tasks.md", karo_records::features::tasks::DIR].map(|f| spec_dir::places(&name, f));
    let mut args = vec!["log", "-1", "--format=%ct", "--grep=ticked", "--"];
    args.extend(paths.iter().flatten().map(String::as_str));
    if karo_records::features::lookup::is_home_dir(dir) {
        args.extend(karo_records::features::task_diff::STANDALONE_FILES);
    }
    super::git_line(root, &args).parse().unwrap_or(0)
}

// Every task a trigger charges: the active task, and each open task of the feature started since its last tick, since the work that
// resisted may be any of them.
// PROCESS: TASK_APPROACH_ANSWERED.every_task_in_flight
fn in_flight(root: &Path, dir: &Path, active: &str) -> Vec<String> {
    let tasks = super::once::tasks(dir);
    let since = last_tick(root, dir);
    let path = git_dir(root).join("task-starts.jsonl");
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let mut out = vec![active.to_owned()];
    // A start and its `make task-unstart` read as no start.
    let starts = karo_records::features::marks::live_starts(
        &std::fs::read_to_string(path).unwrap_or_default(),
    );
    for raw in starts.lines() {
        let row: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
        let task = row["task"].as_str().unwrap_or("");
        let open = re(&format!(r"(?m)^- \[ \] {}\b", fancy_regex::escape(task)));
        if row["feature"] == *name
            && !task.is_empty()
            && !out.iter().any(|t| t == task)
            && parse_utc(row["utc"].as_str().unwrap_or("")).unwrap_or(0) >= since
            && open.is_match(&tasks).unwrap_or(false)
        {
            out.push(task.to_owned());
        }
    }
    out
}

// The active feature's directory, its name and the in-flight tasks, or None when no task is active.
fn flight(root: &Path) -> Option<(PathBuf, String, Vec<String>)> {
    let (dir, task) = active_task(root);
    let dir = dir.filter(|d| {
        !task.is_empty()
            && karo_records::features::spec_dir::has_plan(d)
            && checklist(root, None).is_some()
    })?;
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let tasks = in_flight(root, &dir, &task);
    Some((dir, name, tasks))
}

// Charge the trigger to every in-flight task of the active feature; the messages, or None when no task is active or none of them owes the
// part.
pub(super) fn owe_in_flight(
    root: &Path,
    trigger: &str,
    part: &str,
    now: Option<&str>,
) -> Option<String> {
    let (_, name, tasks) = flight(root)?;
    Some(
        tasks
            .iter()
            .map(|t| owe(root, &name, t, trigger, part, now))
            .filter(|said| !said.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .filter(|said| !said.is_empty())
}

// The round arbiter ruled: an `hour:` or `red-gate@` ruling owes part B. A red gate's owes one section for the batch: the run log keeps a
// red's failing steps alone (`result: failed: static`, no test or file), so its failures cannot be tied to a task's files, and a section a
// task would give the same answers over and over. A task a `Built here:` line names is left out, judged by its host: a heading naming it
// would fill its stub.
// PROCESS: TASK_APPROACH_ANSWERED.trigger_owes
// PROCESS: TASK_APPROACH_ANSWERED.one_section_a_gate
pub(super) fn ruled(root: &Path, trigger: &str, now: Option<&str>) -> Option<String> {
    if !RULED_PREFIXES.iter().any(|p| trigger.starts_with(p)) {
        return None;
    }
    if !trigger.starts_with("red-gate@") {
        return owe_in_flight(root, trigger, "B", now);
    }
    let (dir, name, tasks) = flight(root)?;
    let own: Vec<String> = tasks
        .into_iter()
        .filter(|t| super::inside::built_inside(&dir, t).is_none())
        .collect();
    Some(owe_all(root, &name, &own, trigger, "B", now))
}

// [`ruled`] for a ruling filed in `home`: a red gate's naming its landing's `tasks` owes one part B section, in `home`, for those still
// open there and not built inside another's - nothing where all have landed. It charges no task of the tree's active feature, which
// [`flight`] would find and which may have nothing to do with that landing. A ruling naming no tasks is [`ruled`]'s.
// PROCESS: TASK_APPROACH_ANSWERED.one_section_a_gate
pub(super) fn ruled_for(
    root: &Path,
    trigger: &str,
    home: &Path,
    tasks: &[String],
    now: Option<&str>,
) -> Option<String> {
    if !trigger.starts_with("red-gate@") || tasks.is_empty() {
        return ruled(root, trigger, now);
    }
    checklist(root, None)?;
    let listed = super::once::tasks(home);
    let own: Vec<String> = tasks
        .iter()
        .filter(|t| {
            re(&format!(r"(?m)^- \[ \] {}\b", fancy_regex::escape(t)))
                .is_match(&listed)
                .unwrap_or(false)
                && super::inside::built_inside(home, t).is_none()
        })
        .cloned()
        .collect();
    let name = home.file_name().unwrap_or_default().to_string_lossy();
    Some(owe_all(root, &name, &own, trigger, "B", now))
}

// Whether the ruling of `trigger` still stands for `task` of feature `name`: a ruling of `dir` on the trigger names
// the task in its `tasks`, or the trigger is an hour ruling of that feature. A red gate's ruling naming no tasks cannot be told to stand
// for any one task - whichever task was active was charged - so only the withdrawal's recorded reason vouches for it.
// PROCESS: TASK_APPROACH_ANSWERED.misfiled_withdrawn
fn stands(dir: &Path, name: &str, task: &str, trigger: &str) -> bool {
    if trigger.starts_with(&format!("hour:{name}@")) {
        return true;
    }
    let log = karo_records::features::rulings::text(dir);
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| r["trigger"] == trigger)
        .any(|r| {
            r["tasks"]
                .as_array()
                .is_some_and(|ts| ts.iter().any(|t| t == task))
        })
}

// Withdraw the part B `task` of `dir`'s feature owes after `trigger`, an owing a misfiled ruling charged. The message names the row, or why
// not: no such owing, a trigger no round arbiter's ruling owes (answered by its part B), or a ruling that still stands for the task
// ([`stands`]).
// PROCESS: TASK_APPROACH_ANSWERED.misfiled_withdrawn
pub(super) fn withdraw(
    root: &Path,
    dir: &Path,
    task: &str,
    trigger: &str,
) -> Result<String, String> {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if !RULED_PREFIXES.iter().any(|p| trigger.starts_with(p)) {
        return Err(format!("{trigger} is owed by no round arbiter's ruling - answer it with {task}'s section (feature 385 D9)"));
    }
    if stands(dir, &name, task, trigger) {
        return Err(format!("the ruling of {trigger} still stands for {task} in {} - answer its part B (feature 385 D9)", karo_records::features::lookup::place_of(dir).1));
    }
    let mut rows = owed_entries(root);
    let same = |r: &Value| r["feature"] == *name && r["task"] == task && r["trigger"] == trigger;
    let before = rows.len();
    rows.retain(|r| !same(r));
    if rows.len() == before {
        return Err(format!("no owing of {name} {task} by {trigger} in {OWED}"));
    }
    let _ = std::fs::write(git_dir(root).join(OWED), super::pretty(&Value::Array(rows)));
    Ok(format!("withdrawn: {name} {task} part B owed by {trigger}"))
}

#[cfg(test)]
mod tests;
