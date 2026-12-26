// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT
//
// The audit register: a mechanism that costs a session time or tokens is recorded with the reason for it, the measurement behind it and
// what would show that it is a bad idea, so that it can be judged again later. There is one Markdown file per entry under
// `docs/process/audits/`, its fields a front matter of `key: value` lines between `---` lines and its reasoning the prose below. It is
// Markdown because an entry is mostly prose, which JSON would hold as escaped strings. An entry is of one of two kinds (`kind:`):
// `adopted`, a mechanism in force, or `declined`, an option weighed and not built, so that the reasons against it can be looked up; a
// declined entry's `measurement` is what spoke against it and its `falsifier` what would reopen it.
//
// `l7r-gate check audit-register`:
//
// - `--delta ROOT` (`make static` and the push): every entry the delta changes or leans on is well formed, each mechanism it adds (`detect.rs` says what counts as
//   one) is named by an entry's `covers:` line, and each measurement it saves is named by a process decision
//   or an audit entry and stands with what it was made for (`measured.rs`). Otherwise the delta is refused, with the entry to write. `AUDIT_ENTRY_OK="<reason>"` passes
//   it, recorded in the guard log. An entry the delta leaves as it was is told where it is malformed, and refuses nothing;
// - `--range BASE HEAD [--root R] [--empty-register]`: the same over a past delta, the register read from HEAD (or taken as empty): a
//   replay that measures whether the check fires on correct work;
// - `--list [--root R] [--today YYYY-MM-DD]` (`make audits`): every entry, the overdue first by its cadence, each with its falsifier and
//   last audit, then the mechanisms in force that no entry names;
// - `--selftest`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_gate_core::record::args::given_root;
use serde_json::{json, Value};

use super::Outcome;

mod detect;
mod measured;

use detect::{Head, Item};

// The name its runs are recorded under in the `usage_log`.
pub(super) const USAGE_LOG_TOOL: &str = "check-audit-register";
// The register's directory.
const DIR: &str = "docs/process/audits";
// git's empty tree: `make audits` compares the whole tree with it, to list every mechanism that no entry names yet.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
// The escape, whose value is its reason.
const ESCAPE: &str = "AUDIT_ENTRY_OK";
// How a line opens that tells of an older entry's fault: a filing passes such lines on (`land_filing`'s `register.rs`).
pub const TOLD: &str = "audit-register: told, not refused - ";
// The fields every entry holds, in the order an entry writes them.
const FIELDS: [&str; 11] = [
    "kind",
    "title",
    "for",
    "measured",
    "measurement",
    "command",
    "falsifier",
    "threshold",
    "cost",
    "last-audited",
    "cadence-days",
];

// One entry, as read.
#[derive(Debug, Default)]
struct Entry {
    file: String,
    fields: Vec<(String, String)>,
    covers: Vec<String>,
}

impl Entry {
    fn get(&self, key: &str) -> &str {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map_or("", |(_, v)| v.as_str())
    }
}

// An entry's text read: its front matter's fields, its `covers:` lines apart.
fn parse(file: &str, text: &str) -> Entry {
    let mut entry = Entry {
        file: file.to_owned(),
        ..Entry::default()
    };
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("---") {
        return entry;
    }
    for line in lines {
        if line.trim() == "---" {
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let (key, value) = (key.trim().to_owned(), value.trim().to_owned());
        if key == "covers" {
            if !value.is_empty() {
                entry.covers.push(value);
            }
        } else {
            entry.fields.push((key, value));
        }
    }
    entry
}

// The days since 1970-01-01 of a `YYYY-MM-DD` date, or None.
fn days(date: &str) -> Option<i64> {
    let mut parts = date.splitn(3, '-').map(str::parse::<i64>);
    let (y, m, d) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    if date.len() != 10 || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant's `days_from_civil`
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let month_shift = (m + 9) % 12;
    let day_of_year = (153 * month_shift + 2) / 5 + d - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.entry_whole
// What is wrong with an entry's form: each a line, empty when it is well formed.
fn problems(entry: &Entry) -> Vec<String> {
    let mut out = Vec::new();
    for key in FIELDS {
        if entry.get(key).is_empty() {
            out.push(format!("{}: `{key}:` is missing or empty", entry.file));
        }
    }
    let kind = entry.get("kind");
    if !kind.is_empty() && kind != "adopted" && kind != "declined" {
        out.push(format!("{}: `kind:` is `adopted` (in force) or `declined` (weighed and not built), not `{kind}`", entry.file));
    }
    let measured = entry.get("measured");
    if measured == "unmeasured" {
        if entry.get("first-audit").is_empty() {
            out.push(format!("{}: `measured: unmeasured` names its first audit in `first-audit:` (the measurement that will be its first)", entry.file));
        }
    } else if !measured.is_empty() && days(measured).is_none() {
        out.push(format!(
            "{}: `measured:` is a date YYYY-MM-DD or `unmeasured`, not `{measured}`",
            entry.file
        ));
    }
    let last = entry.get("last-audited");
    if !last.is_empty() && last != "never" && days(last).is_none() {
        out.push(format!(
            "{}: `last-audited:` is a date YYYY-MM-DD or `never`, not `{last}`",
            entry.file
        ));
    }
    let cadence = entry.get("cadence-days");
    if !cadence.is_empty() && cadence.parse::<u32>().map_or(true, |c| c == 0) {
        out.push(format!(
            "{}: `cadence-days:` is a whole number of days above 0, not `{cadence}`",
            entry.file
        ));
    }
    out
}

// The register's entries in the working tree, by file name.
fn read_tree(root: &Path) -> Vec<Entry> {
    let Ok(dir) = std::fs::read_dir(root.join(DIR)) else {
        return Vec::new();
    };
    let mut files: Vec<String> = dir
        .map_while(Result::ok)
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter(|n| detect::is_markdown(n))
        .collect();
    files.sort();
    files
        .iter()
        .map(|f| {
            let rel = format!("{DIR}/{f}");
            parse(
                &rel,
                &std::fs::read_to_string(root.join(&rel)).unwrap_or_default(),
            )
        })
        .collect()
}

// What a git call printed, or None where it failed.
fn answered(root: &Path, args: &[&str]) -> Option<String> {
    l7r_os::spawn::output(Command::new("git").arg("-C").arg(root).args(args))
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

fn git(root: &Path, args: &[&str]) -> String {
    answered(root, args).unwrap_or_default()
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.entry_whole
// What is malformed in the entries, as (what the delta from `base` to `head` answers for, what it is only told). It answers for an entry
// it changes and for one that covers an item it adds, since a stub would otherwise silence the check; of any other it is told. A base git
// cannot compare with vouches for no entry, so there each is the delta's.
fn faults(
    root: &Path,
    base: &str,
    head: &Head<'_>,
    entries: &[Entry],
    items: &[Item],
) -> (Vec<String>, Vec<String>) {
    let malformed: Vec<(&Entry, Vec<String>)> = entries
        .iter()
        .map(|e| (e, problems(e)))
        .filter(|(_, found)| !found.is_empty())
        .collect();
    if malformed.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut args = vec!["diff", "--no-renames", "--name-only", base];
    if let Head::Rev(rev) = head {
        args.push(rev);
    }
    args.extend(["--", DIR]);
    let changed = answered(root, &args).map(|said| {
        let mut paths: Vec<String> = said.lines().map(str::to_owned).collect();
        if let Head::Tree = head {
            paths.extend(l7r_base::untracked::under(root, &[DIR]));
        }
        paths
    });
    let (mut own, mut older) = (Vec::new(), Vec::new());
    for (entry, found) in malformed {
        let its = changed.as_ref().map_or(true, |c| c.contains(&entry.file))
            || items.iter().any(|i| entry.covers.contains(&i.name));
        if its { &mut own } else { &mut older }.extend(found);
    }
    (own, older)
}

// The lines a passing or refusing delta is told of older entries, each opening with [`TOLD`].
fn told(older: &[String]) -> String {
    older.iter().fold(String::new(), |mut out, fault| {
        let _ = writeln!(
            out,
            "{TOLD}{fault} - an older entry this work leaves as it was; it needs mending"
        );
        out
    })
}

// The register's entries at a commit.
fn read_rev(root: &Path, rev: &str) -> Vec<Entry> {
    git(root, &["ls-tree", "--name-only", &format!("{rev}:{DIR}")])
        .lines()
        .filter(|n| detect::is_markdown(n))
        .map(|n| {
            let path = format!("{DIR}/{n}");
            parse(&path, &git(root, &["show", &format!("{rev}:{path}")]))
        })
        .collect()
}

// The items no entry's `covers:` line names.
fn uncovered(items: Vec<Item>, entries: &[Entry]) -> Vec<Item> {
    items
        .into_iter()
        .filter(|i| !entries.iter().any(|e| e.covers.contains(&i.name)))
        .collect()
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last
// The refusal: its findings - each malformed entry, each item with no entry with the file adding it, each measurement - all but the last,
// then the entry to write (for a measurement too), then the last finding. The findings stand at both ends because the landing's first pass
// shows only a long refusal's first three lines and its last (`cohort/src/push.rs`, `bounded`), and the lane finds the change to blame by a
// path named there: so up to four findings are shown whole, and past four the rest are counted.
fn refusal(bad: &[String], missing: &[Item], unnamed: &[String]) -> String {
    let mut found: Vec<String> = bad.iter().map(|l| format!("audit-register: {l}")).collect();
    found.extend(missing.iter().map(finding));
    found.extend(unnamed.iter().map(|u| measured::finding(u)));
    let last = found.pop();
    let mut err = String::new();
    for line in &found {
        let _ = writeln!(err, "{line}");
    }
    if !missing.is_empty() || !unnamed.is_empty() {
        let _ = writeln!(err, "audit-register: write {DIR}/<slug>.md (or add a `covers:` line to the entry it belongs to), as the others are written:");
        let _ = writeln!(err, "---");
        for key in FIELDS {
            let _ = writeln!(err, "{key}: <{}>", hint(key));
        }
        for item in missing {
            let _ = writeln!(err, "covers: {}", item.name);
        }
        let _ = writeln!(err, "---\n<the reasoning: why it exists, what was weighed>");
    }
    if !unnamed.is_empty() {
        let _ = writeln!(err, "{}", measured::advice());
    }
    let _ = writeln!(err, "audit-register: an optimization or procedure that costs time or tokens arrives with its measurement and its falsifier (451 T259, the GM 2026-11-25); `make audits` lists the register. A thing this misreads as one: {ESCAPE}=\"<reason>\" (recorded)");
    err.push_str(&last.map(|l| l + "\n").unwrap_or_default());
    err
}

// A mechanism's kind, name and the file adding it, said once where the name is the file.
fn named(item: &Item) -> String {
    let at = if item.file.is_empty() || item.file == item.name {
        String::new()
    } else {
        format!(" ({})", item.file)
    };
    format!("{} `{}`{at}", item.kind, item.name)
}

// The refusal's line for a mechanism no entry covers.
fn finding(item: &Item) -> String {
    format!("audit-register: REFUSED - this delta adds a {} that no entry under {DIR}/ names in a `covers:` line", named(item))
}

// What a field holds, for the refusal's skeleton.
fn hint(key: &str) -> &'static str {
    match key {
        "kind" => "adopted (in force) or declined (weighed and not built: then measurement is what declined it, falsifier what would reopen it)",
        "title" => "what it is, in a few words",
        "for" => "the outcome it buys, in the world",
        "measured" => "YYYY-MM-DD of the measurement that justified it, or unmeasured (then first-audit: <the measurement that will be>)",
        "measurement" => "the figures, with their method",
        "command" => "the command that reproduces it",
        "falsifier" => "the measurement that would show it costs more than it saves",
        "threshold" => "the falsifier's number (GUESS where no record states one)",
        "cost" => "where make task-time books its cost",
        "last-audited" => "YYYY-MM-DD, or never",
        _ => "a whole number of days between audits",
    }
}

// Today's date, `YYYY-MM-DD`, in UTC.
fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d, ..) = l7r_os::log::civil(secs);
    format!("{y:04}-{m:02}-{d:02}")
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.overdue_listed
// `make audits`: every entry, the overdue first (most overdue first), then by the day each falls due.
fn list(entries: &[Entry], today: &str, backfill: &[Item]) -> String {
    let now = days(today).unwrap_or_default();
    let mut rows: Vec<(i64, &Entry)> = entries
        .iter()
        .map(|e| {
            let cadence = e.get("cadence-days").parse::<i64>().unwrap_or(1);
            let due = days(e.get("last-audited")).map_or(i64::MIN, |d| d + cadence);
            (due, e)
        })
        .collect();
    rows.sort_by_key(|(due, e)| (*due, e.file.clone()));
    let overdue = rows.iter().filter(|(due, _)| *due < now).count();
    let mut out = format!(
        "audits: {} entries in {DIR}/, {overdue} overdue (today {today})\n",
        rows.len()
    );
    for (due, e) in rows {
        let when = if due == i64::MIN {
            "NEVER AUDITED".to_owned()
        } else if due < now {
            format!("OVERDUE by {} d", now - due)
        } else {
            format!("due in {} d", due - now)
        };
        let _ = writeln!(
            out,
            "\n{when}  [{}] {}  ({})",
            e.get("kind"),
            e.get("title"),
            e.file
        );
        let _ = writeln!(
            out,
            "    last audited {}, every {} d; measured {}",
            e.get("last-audited"),
            e.get("cadence-days"),
            e.get("measured")
        );
        let _ = writeln!(out, "    falsifier: {}", e.get("falsifier"));
        let _ = writeln!(out, "    threshold: {}", e.get("threshold"));
        for bad in problems(e) {
            let _ = writeln!(out, "    MALFORMED: {bad}");
        }
    }
    if !backfill.is_empty() {
        let _ = writeln!(out, "\nBACKFILL: {} mechanism(s) in force that no entry names yet (the detectors over the whole tree, {EMPTY_TREE}..the tree; agenda item 13's backfill, to be written by cost):", backfill.len());
        for item in backfill {
            let _ = writeln!(out, "    {}: {}", item.kind, item.name);
        }
    }
    out
}

// A refusal: the text shown, and what it refused, one short line each, for the guard log.
struct Refused {
    text: String,
    what: Vec<String>,
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last
// What a refusal refused, the thing before its file: the log cuts a detail at 200 characters, so a line opens with what tells it apart.
fn refused(bad: &[String], missing: &[Item], unnamed: &[String]) -> Vec<String> {
    let mut what: Vec<String> = missing.iter().map(named).collect();
    what.extend(unnamed.iter().map(|u| format!("measurement {u}")));
    what.extend(bad.iter().map(|b| format!("malformed {b}")));
    what
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.entry_whole
// The judgment over a delta's items, a register, the measurements no entry names (`measured::judge`'s) and what is malformed in the
// entries the delta changes ([`faults`]).
fn judge(
    items: Vec<Item>,
    entries: &[Entry],
    unnamed: &[String],
    bad: &[String],
) -> Result<usize, Refused> {
    let count = items.len();
    let missing = uncovered(items, entries);
    if bad.is_empty() && missing.is_empty() && unnamed.is_empty() {
        Ok(count)
    } else {
        Err(Refused {
            text: refusal(bad, &missing, unnamed),
            what: refused(bad, &missing, unnamed),
        })
    }
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.delta_alone
// The merge base the push judges against (HEAD where there is none); at a hand-in, the base it names (`l7r_gate_core::delta_base`).
fn base(root: &Path) -> String {
    let base = l7r_gate_core::delta_base::of(root);
    let base = base.trim();
    if base.is_empty() {
        "HEAD".to_owned()
    } else {
        base.to_owned()
    }
}

// `--delta ROOT`, the escape read from `escape`.
fn delta(root: &Path, escape: Option<&str>, log: &Path) -> Outcome {
    let entries = read_tree(root);
    let base = base(root);
    let (saved, unnamed) = measured::judge(root, &base, &Head::Tree, true);
    let items = detect::items(root, &base, &Head::Tree);
    let (bad, older) = faults(root, &base, &Head::Tree, &entries, &items);
    let told = told(&older);
    let mut outcome = match judge(items, &entries, &unnamed, &bad) {
        Ok(n) => Outcome::out(format!("audit-register: {} entries, those the delta changes well formed; the delta's {n} mechanism(s) each named by one, its {saved} measurement(s) each named by an entry\n", entries.len())),
        Err(Refused { text: why, what }) => match escape {
            Some(reason) if l7r_base::escape::enough(reason) => {
                record(root, log, "escaped", reason, json!({ "refused": what }));
                Outcome::out(format!("audit-register: ESCAPED ({ESCAPE}: {reason}) - it would have refused:\n{why}"))
            }
            // PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last
            // said first, so that the refusal still ends with a finding
            Some(reason) => {
                let context = json!({ "refused": what, "reason": reason });
                record(root, log, "blocked", &detail(&what), context);
                Outcome::refuse(format!("audit-register: {ESCAPE} needs a reason of two words and eight characters, not `{reason}`\n{why}"))
            }
            None => {
                record(root, log, "blocked", &detail(&what), json!({ "refused": what }));
                Outcome::refuse(why)
            }
        },
    };
    outcome.stdout.insert_str(0, &told);
    outcome
}

// PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last
// A refusal's detail in the guard log: how many things it refused, then each, so a list the log cuts still says its length.
fn detail(what: &[String]) -> String {
    format!("{} refused: {}", what.len(), what.join("; "))
}

// A firing, recorded in the guard log. Its context holds everything refused, uncut, for an escape too: whether a refusal was false is
// judged from what it named, and the tree judged tells a test's fixture from work.
fn record(root: &Path, log: &Path, event: &str, detail: &str, context: Value) {
    let _ = l7r_os::log::write_at(
        log,
        &l7r_os::log::Entry {
            guard: "audit-register",
            event,
            detail,
            rule: "an-entry-per-mechanism",
            context: Some(context),
            input: &json!({ "cwd": root.to_string_lossy() }),
            session_name: "",
        },
        std::time::SystemTime::now(),
    );
}

// `--range BASE HEAD`: the replay over a past delta.
fn range(root: &Path, base: &str, head: &str, empty: bool) -> Outcome {
    let entries = if empty {
        Vec::new()
    } else {
        read_rev(root, head)
    };
    let items = detect::items(root, base, &Head::Rev(head));
    let mut out = format!("audit-register: {base}..{head}: {} item(s)\n", items.len());
    for item in &items {
        let _ = writeln!(out, "  {}: {}", item.kind, item.name);
    }
    let unnamed = measured::judge(root, base, &Head::Rev(head), !empty).1;
    for unit in &unnamed {
        let _ = writeln!(out, "  measurement: {unit}");
    }
    let (bad, older) = faults(root, base, &Head::Rev(head), &entries, &items);
    out.push_str(&told(&older));
    match judge(items, &entries, &unnamed, &bad) {
        Ok(_) => Outcome::out(out),
        Err(why) => Outcome {
            stdout: out,
            stderr: why.text,
            code: 1,
        },
    }
}

// The self-test: the readers on known text.
fn selftest() -> Outcome {
    let make = "done: export X := 1\ndone: static ## help\n\t$(MAKE) --no-print-directory _quick || exit 1\n_quick:\n\t@true\nstatic:\n\t@x\nother:\n\t@y\n";
    let reach = detect::chain_reach(make);
    let entry = parse("e.md", "---\nkind: adopted\ntitle: t\nfor: f\nmeasured: unmeasured\nmeasurement: m\ncommand: c\nfalsifier: f\nthreshold: t\ncost: c\nlast-audited: never\ncadence-days: 7\ncovers: CAP_X\n---\nwhy\n");
    let passed = detect::const_name("pub(crate) const CAP_X: u64 = 3;") == Some("CAP_X")
        && detect::const_name("    const CAP_X: u64 = 3;").is_none()
        && detect::const_name("const NAME: &str = \"x\";").is_none()
        && detect::is_guard_module("rust/guard/src/guards/x_hooks.rs")
        && detect::is_guard_module("rust/guard/shared/hooks/src/guards/x_hooks.rs")
        && detect::is_guard_module("rust/guard/shared/queue/src/guards/x_hooks.rs")
        && detect::is_guard_module("rust/guard/session/src/guards/x_hooks.rs")
        && !detect::is_guard_module("rust/guard/src/guards/x_hooks/part.rs")
        && reach.contains("_quick")
        && !reach.contains("other")
        && problems(&entry).len() == 1
        && uncovered(
            vec![Item {
                kind: "numeric constant",
                name: "CAP_X".to_owned(),
                file: String::new(),
            }],
            &[entry],
        )
        .is_empty();
    Outcome::selftest(passed, "audit-register selftest passed\n", "audit-register selftest FAILED - the check itself is broken; fix rust/gate/crates/checks/src/checks/audit_register.rs\n".to_owned())
}

// `l7r-gate check audit-register --delta ROOT | --range BASE HEAD [--root R] [--empty-register] | --list [--root R] [--today D] | --selftest`.
pub(super) fn cli(args: &[String], root: &Path) -> Outcome {
    let after = |flag: &str, n: usize| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|at| args.get(at + n))
            .map(String::as_str)
    };
    let given = after("--root", 1);
    if let Some(Err(said)) = given.map(given_root) {
        return Outcome {
            stdout: said.stdout,
            stderr: said.stderr,
            code: said.code,
        };
    }
    let root = given.map_or(root, Path::new);
    match args.first().map(String::as_str) {
        Some("--selftest") => selftest(),
        Some("--delta") => match args.get(1) {
            Some(r) => l7r_base::untracked::held(|| delta(Path::new(r), std::env::var(ESCAPE).ok().as_deref(), &l7r_os::log::dir())),
            None => Outcome::usage("usage: l7r-gate check audit-register --delta ROOT\n"),
        },
        Some("--range") => match (args.get(1), args.get(2)) {
            (Some(b), Some(h)) => range(root, b, h, args.iter().any(|a| a == "--empty-register")),
            _ => Outcome::usage("usage: l7r-gate check audit-register --range BASE HEAD [--root R] [--empty-register]\n"),
        },
        Some("--list") => {
            let entries = read_tree(root);
            let backfill = uncovered(detect::items(root, EMPTY_TREE, &Head::Tree), &entries);
            Outcome::out(list(&entries, after("--today", 1).map_or_else(today, str::to_owned).as_str(), &backfill))
        }
        _ => Outcome::usage("usage: l7r-gate check audit-register --delta ROOT | --range BASE HEAD [--root R] [--empty-register] | --list [--root R] [--today YYYY-MM-DD] | --selftest\n"),
    }
}

#[cfg(test)]
mod tests;
