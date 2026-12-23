// What the report prints BESIDE a landed task's minutes: its size, its counts, its turns and its tokens ([`super::sized`],
// [`super::turns`]), and tables of its minutes in seven groups.
//
// A percentage is printed only of time and of tokens; one of a count or of a class of lines says nothing useful. Runs and compiles have
// their minutes per run beside them instead. The figures are raw, with no ratio of lines to minutes and no ranking, because such a figure
// would soon be worked toward for its own sake.

use std::collections::HashMap;
use std::fmt::Write as _;

use super::super::where_time::columns::ran::{self, Counts};
use super::super::where_time::columns::spent::Tok;
use super::super::where_time::columns::SLOT_WAIT;
use super::book::{Cell, Key, Ledger};
use super::sized::{Lines, Size};
use super::turns::{Turns, Unbooked};
use super::{is_gm, m, pct, CARRY};

#[derive(Debug, Default)]
pub struct Extra {
    // Each landed task's size.
    pub sizes: HashMap<Key, Size>,
    // Each task's turns and tokens.
    pub turns: HashMap<Key, Turns>,
    // The main session's model calls inside the window that were booked to no task, with their tokens and why.
    pub unbooked: Unbooked,
    // For a task that was built with others, every task of that group, itself among them ([`bundles`]).
    pub bundles: HashMap<Key, Vec<Key>>,
    // The tokens by model, for each landed task and for the window.
    pub models: super::turns::Split,
    // How many pool trees were held at once over the window, on average over time.
    pub trees: f64,
    // The window's hand-ins by step ([`handed`](super::handed)).
    pub hand_ins: super::handed::HandIns,
    // The window's failed lint runs by clippy lint ([`lints`](super::lints)).
    pub lint_reds: super::lints::Lints,
    // Whether the landed tasks' builders were started afresh or reused ([`reuse`](super::reuse)).
    pub reuse: super::reuse::Reuse,
    // What the lane did of its own accord, as (time, move) (`book::lane::moves_of`).
    pub moves: Vec<(f64, String)>,
    // The coordinator's wakes by kind ([`wakes`](super::wakes)).
    pub wakes: super::wakes::Wakes,
}

// THE BUNDLES: for each landed task that was built together with others, all the tasks of that group. Two kinds of group are found:
// - Tasks for which one pool tree was handed out (`make builder-tree T=a,b`, read from the pool's log by [`held`](super::held)).
// - Tasks that share a commit where at least one of them had no builder of its own, having been built inside another's tree. Tasks that
//   share a commit but each had a builder stay apart.
//
// One builder's lines are filed under the first task of its brief, so without this the other tasks would read as if nobody had worked on
// them. The group's figures are shown whole under each of its tasks and marked, and never split, because no record says which call served
// which task. The minutes stay where they were booked, so no sum counts them twice.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
pub fn bundles(
    holds: &[super::held::Hold],
    landed: &[(f64, Key)],
    (sizes, turns): (&HashMap<Key, Size>, &HashMap<Key, Turns>),
) -> HashMap<Key, Vec<Key>> {
    let mut out: HashMap<Key, Vec<Key>> = HashMap::new();
    let join = |out: &mut HashMap<Key, Vec<Key>>, k: &Key, ms: &[Key]| {
        let group = out.entry(k.clone()).or_default();
        for m in std::iter::once(k).chain(ms) {
            if !group.contains(m) {
                group.push(m.clone());
            }
        }
    };
    for (_, k) in landed {
        let number = k.0.split('-').next().unwrap_or_default();
        for h in holds
            .iter()
            .filter(|h| h.tasks.len() > 1 && h.feature == number && h.tasks.contains(&k.1))
        {
            let ms: Vec<Key> = h.tasks.iter().map(|t| (k.0.clone(), t.clone())).collect();
            join(&mut out, k, &ms);
        }
    }
    let builderless = |k: &Key| turns.get(k).is_none_or(|t| t.builders == 0);
    for (_, k) in landed {
        let shared: Vec<Key> = sizes
            .get(k)
            .map(|s| s.shared.iter().map(|t| (k.0.clone(), t.clone())).collect())
            .unwrap_or_default();
        if !shared.is_empty() && (builderless(k) || shared.iter().any(builderless)) {
            // The groups that these tasks are already in are joined too, so that a task's group holds every task its figures are shared
            // with.
            let more: Vec<Key> = shared
                .iter()
                .flat_map(|m| out.get(m).cloned().unwrap_or_default())
                .collect();
            join(&mut out, k, &[shared, more].concat());
        }
    }
    out
}

// The tasks whose counts, turns and tokens the row of `key` shows: its bundle's, else its own.
fn members(key: &Key, x: &Extra) -> Vec<Key> {
    x.bundles
        .get(key)
        .cloned()
        .unwrap_or_else(|| vec![key.clone()])
}

// What marks a row whose figures are a whole bundle's; empty for a task in none.
fn bundle_mark(key: &Key, x: &Extra) -> String {
    x.bundles.get(key).map_or_else(String::new, |g| {
        let ids: Vec<&str> = g.iter().map(|k| k.1.as_str()).collect();
        format!(
            " (bundle {}: its counts, turns and tokens the bundle's, whole)",
            ids.join(" ")
        )
    })
}

// The minutes per run of `n` runs that took `secs` seconds together, `-` where there was none.
#[must_use]
pub fn per_run(n: usize, secs: f64) -> String {
    if n == 0 {
        return "-".to_owned();
    }
    #[expect(clippy::cast_precision_loss, reason = "a run count")]
    let per = secs / n as f64;
    m(per)
}

// The same as an addition to a printed count; empty where there was no run.
fn each(n: usize, secs: f64) -> String {
    let per = per_run(n, secs);
    if n == 0 {
        String::new()
    } else {
        format!(", {per} min each")
    }
}

// The seconds of the category `cat`, 0 where it has no row.
fn secs(cats: &[(String, Cell)], cat: &str) -> f64 {
    cats.iter()
        .find(|(n, _)| n == cat)
        .map_or(0.0, |(_, v)| v.min)
}

fn lines(l: Lines) -> String {
    format!("+{} -{}", l.add, l.del)
}

// Tokens in thousands, with their share of `of`.
fn tokens(x: f64, of: f64) -> String {
    format!(
        "{}k ({})",
        super::super::events::fixed(x / 1000.0, 1),
        pct(x, of)
    )
}

fn kilo(x: f64) -> String {
    format!("{}k", super::super::events::fixed(x / 1000.0, 1))
}

// The tokens of every kind together.
fn all(t: &Tok) -> f64 {
    t.out + t.fresh + t.cached + t.created
}

// The compiles, test runs and other steps that the runs of the tasks `keys` held, counted by kind, and the number of their make runs.
fn counts_of(l: &Ledger, keys: &[Key]) -> (Counts, usize) {
    let makes = l
        .runs
        .iter()
        .filter(|((k, t), _)| keys.contains(k) && t.starts_with("make "))
        .map(|(_, n)| n)
        .sum();
    let rans = keys.iter().filter_map(|k| l.ran.get(k)).flatten();
    (ran::counts(rans), makes)
}

// A count of runs and the minutes each took on average.
fn runs_each((n, secs): (usize, f64)) -> String {
    format!("{n}{}", each(n, secs))
}

// A task's compiles: how many there were, how many of them compiled anything ([`ran::Ran::worked`]), and the minutes each took.
fn compiles(c: &Counts) -> String {
    format!(
        "{} ({} that compiled){}",
        c.compile.0,
        c.worked,
        each(c.compile.0, c.compile.1)
    )
}

// How many failed links were healed by building again, and their seconds, which are part of the compile minutes already.
fn heals((n, secs): (usize, f64)) -> String {
    if n == 0 {
        "0".to_owned()
    } else {
        format!("{n} ({} s)", super::super::events::fixed(secs, 1))
    }
}

// One task's cells of the summary table, in the order of its columns.
fn cells(whole: &Ledger, k: &Key, x: &Extra) -> Vec<String> {
    let s = x.sizes.get(k).cloned().unwrap_or_default();
    let group = members(k, x);
    let t = group
        .iter()
        .filter_map(|m| x.turns.get(m))
        .fold(Turns::default(), Turns::plus);
    let (counted, makes) = counts_of(whole, &group);
    let tok = t.tok();
    let every = all(&tok);
    let shared = if s.shared.is_empty() {
        String::new()
    } else {
        format!(" (shared with {})", s.shared.join(" "))
    };
    vec![
        format!("{}{shared}", s.commits),
        lines(s.test),
        lines(s.code),
        lines(s.prose),
        runs_each(counted.unit),
        runs_each(counted.cover),
        compiles(&counted),
        heals(counted.heal),
        makes.to_string(),
        t.builders.to_string(),
        t.agents.to_string(),
        t.session.to_string(),
        tokens(tok.out, every),
        tokens(tok.fresh, every),
        tokens(tok.cached, every),
        tokens(tok.created, every),
        format!(
            "{} / {} / {}",
            pct(all(&t.builders_tok), every),
            pct(all(&t.agents_tok), every),
            pct(all(&t.session_tok), every)
        ),
    ]
}

// Writes the summary table, and below it where each figure comes from and what it leaves out.
pub fn table(out: &mut String, whole: &Ledger, landed: &[(f64, Key)], x: &Extra) {
    out.push_str(
        "## The landed tasks' size, counts, turns and tokens (451 T512: raw figures, a share only of tokens, for \
         the process review to read beside the minutes, never a target)\n\n\
         | task | commits | test lines | non-test lines | prose lines | unit-test runs | coverage runs | compiles | link heals | make runs | \
         builder turns | review-agent turns | session turns | output | fresh input | cache read | cache write | tokens: builders / \
         review agents / session |\n\
         |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for (_, k) in landed {
        let _ = writeln!(
            out,
            "| {} {}{} | {} |",
            k.0,
            k.1,
            bundle_mark(k, x),
            cells(whole, k, x).join(" | ")
        );
    }
    let _ = writeln!(
        out,
        "\n(a share only of time and of tokens: each token kind's % is of the task's tokens, and the last column each actor's share \
         of them; a count and a line class carry none (451 T521): unit-test runs, coverage runs and compiles carry the minutes \
         each of their own lines' spans held (451 T522), a make target's runs its own row's minutes per run in the task's target table, lines and \
         turns are counts alone) {SOURCES} The main session's calls booked to no task: {}, their tokens {} (output {}, cache read {}); \
         {} replies with no tool call, {} whose tool calls name no task, {} naming a task with no line of theirs, {} after their task's \
         carry (the second tier's).\n",
        x.unbooked.calls,
        kilo(all(&x.unbooked.tok)),
        kilo(x.unbooked.tok.out),
        kilo(x.unbooked.tok.cached),
        x.unbooked.replies,
        x.unbooked.unnamed,
        x.unbooked.unlogged,
        x.unbooked.carried
    );
}

// Where each figure is read from and what it cannot see, printed below the summary table.
pub const SOURCES: &str = "Sources: LINES from git, each commit whose subject names the task (`451 T510:`, a bundle's `451 T470 \
     T363:` whole under each task it names, marked shared, never split; a coverage repair `451: T490's coverage repair`), a landing's \
     tick commit left out; test = `tests/`, `tests.rs`, `*_tests.rs`, prose = `specs/` and `.md`, an inline `#[cfg(test)]` block \
     counted non-test (its files counted in the task's section); a commit whose subject names no task is in no row. UNIT-TEST RUNS, COVERAGE RUNS \
     and COMPILES are the `Phase` lines its runs held, tied as its minutes are, and its pool tree's pre-warm builds by their own task \
     (451 T522, each listed under the task's tables): a unit-test run a `test` line, a coverage run a `cover-run` line, a compile \
     every compiler invocation - a `build` or `cover-build` line (written only where the binary's key moved, so a kept result is \
     none), each `lint` pass and each `prewarm` - and one counted as having compiled by cargo's own count where its line carries one \
     (`compiled`, a count of crates built, since 451 T528: a `build`, `cover-build`, `lint` or `prewarm` line), else where it ran 1.0 s \
     or more, a shorter one likely cargo finding every crate fresh (a GUESS from its span); a `make quick` or preflight line, which holds \
     its own cargo calls' lines, is counted in none. LINK HEALS are its test builds' `link-heal` lines (471 T10: a link failure healed \
     by dropping the crate's incremental directories and building once more, 451 T336), with their seconds, which sit inside their \
     build's span and so inside the compile minutes, counted as no compile of their own. A pool tree's line goes only to a run of its holder's tasks. MAKE RUNS are its `make` targets' runs. TURNS \
     are model calls, each message id once: a builder's and a review agent's from its transcript over the read-back (the agent under \
     the task its lines name), the main session's from its transcript, each call booked to the first task its own tool calls name \
     (451 T513: its line's `names` - a command's `T=`, a done ref, a dispatch's description, marker or `Blocks:` line - else the same \
     reading of the transcript's call), never the session's `make task-start` mark, a call after the task's carry the second tier's. TOKENS are those calls' usage, the advisor's own calls not in them. A BUNDLE's tasks (one pool tree handed out \
     for several, 451 T514) each read the bundle's counts, make runs, turns and tokens whole, marked `(bundle ...)`, never split; its \
     minutes and its listed lines stay where they were booked.";

// The groups of the minutes tables, in the order of their columns.
pub const GROUPS: [&str; 7] = [
    "builder thinking",
    "code read/write",
    "tests",
    "compile",
    "review",
    "session",
    "other",
];

// The group a category belongs to. The waits on the GM belong to none, being no working time, and neither does a carry, which is on the
// landings' side.
#[must_use]
pub fn group(cat: &str) -> Option<&'static str> {
    const REVIEW: [&str; 7] = [
        "plan review",
        "claims round",
        "record and pop-up checks",
        "the GM's filter",
        "other review agents",
        "map and building reviews",
        "arbiter",
    ];
    if is_gm(cat) || cat == CARRY {
        return None;
    }
    Some(
        if cat.ends_with("reading code")
            || cat.ends_with("writing code")
            || cat == "shell reads and file edits"
        {
            "code read/write"
        } else if cat == "tests" || cat == "hook suites" {
            "tests"
        } else if cat == "compile" || cat == SLOT_WAIT {
            "compile"
        } else if REVIEW.iter().any(|r| cat.starts_with(r)) {
            "review"
        } else if cat.starts_with("builders: ") {
            "builder thinking"
        } else if cat.starts_with("main session: ") {
            "session"
        } else {
            "other"
        },
    )
}

// How the groups are made up, printed above their tables.
pub const GROUPING: &str = "Grouped from the report's own categories: builder thinking = every `builders:` row but its reading and \
     writing code; code read/write = `reading code` and `writing code` (builders' and the session's) and `shell reads and file \
     edits`; tests = `tests` and `hook suites`; compile = `compile` and `waiting on a build slot`; review = the review agents' and \
     their commands' rows (plan review, claims round, record and pop-up checks, the GM's filter, other review agents, map and \
     building reviews, arbiter); session = every other `main session:` row; other = the rest (git, wait loops, programs, research \
     and page sessions, docs, waits). The GM's rows and a carry are left out: each % is of the task's working minutes.";

// The cells of one row: the total of the groups, then each group's minutes and its share of that total.
fn grouped(cats: &[(String, Cell)]) -> String {
    let mut by: HashMap<&str, f64> = HashMap::new();
    for (cat, c) in cats {
        if let Some(g) = group(cat) {
            *by.entry(g).or_default() += c.min;
        }
    }
    // A fold from 0.0 and not `sum`, because an empty `sum` is -0.0 and would be printed with its sign.
    let whole = by.values().fold(0.0, |a, b| a + b);
    let mut out = format!("{} |", m(whole));
    for g in GROUPS {
        let x = by.get(g).copied().unwrap_or(0.0);
        let _ = write!(out, " {} ({}) |", m(x), pct(x, whole));
    }
    out
}

// The seconds of the builders' OWN PATH by category, the largest first, over the keys that `pick` takes. They stand in the cells' `min`.
#[must_use]
pub fn own_cats(l: &Ledger, pick: &dyn Fn(&Key) -> bool) -> Vec<(String, Cell)> {
    cats_of(&l.own, pick)
}

// The same of the stretches in which the builders were stopped.
pub fn stopped_cats(l: &Ledger, pick: &dyn Fn(&Key) -> bool) -> Vec<(String, Cell)> {
    cats_of(&l.stopped, pick)
}

// The rows of either of those two maps.
fn cats_of(
    map: &HashMap<(Key, String, String), f64>,
    pick: &dyn Fn(&Key) -> bool,
) -> Vec<(String, Cell)> {
    let mut by: HashMap<&str, f64> = HashMap::new();
    for ((_, cat, _), s) in map.iter().filter(|((k, _, _), _)| pick(k)) {
        *by.entry(cat).or_default() += s;
    }
    let mut rows: Vec<(String, Cell)> = by
        .into_iter()
        .filter(|(_, s)| *s > 0.0)
        .map(|(c, s)| {
            let cell = Cell {
                min: s,
                ..Cell::default()
            };
            (c.to_owned(), cell)
        })
        .collect();
    rows.sort_by(|a, b| b.1.min.total_cmp(&a.1.min).then(a.0.cmp(&b.0)));
    rows
}

// A way to read category rows from a ledger, for the keys that a pick takes.
type Rows = dyn Fn(&Ledger, &dyn Fn(&Key) -> bool) -> Vec<(String, Cell)>;

// Writes one table by group: a row for each landed task over its whole time, and last the window's tasks' side.
fn grouped_table(
    out: &mut String,
    (whole, l): (&Ledger, &Ledger),
    landed: &[(f64, Key)],
    (what, rows): (&str, &Rows),
) {
    let _ = write!(out, "| task | {what} |");
    for g in GROUPS {
        let _ = write!(out, " {g} |");
    }
    out.push_str("\n|---|---|---|---|---|---|---|---|---|\n");
    for (_, k) in landed {
        let _ = writeln!(
            out,
            "| {} {} | {}",
            k.0,
            k.1,
            grouped(&rows(whole, &|x| x == k))
        );
    }
    let side = rows(l, &|x| !super::is_tier(x));
    let _ = writeln!(out, "| the window, the tasks' side | {}\n", grouped(&side));
}

// Writes each landed task's minutes by group, three times: machine minutes, own-path minutes and stopped minutes. The own path is shown
// because work that runs beside other work takes machine minutes but rarely holds the task up.
pub fn groups(out: &mut String, ledgers: (&Ledger, &Ledger), landed: &[(f64, Key)]) {
    let _ = write!(
        out,
        "## Each landed task's minutes by group, each its % of the task (451 T512)\n\n{GROUPING}\n\nMachine minutes (overlapping):\n\n"
    );
    let machine = |l: &Ledger, pick: &dyn Fn(&Key) -> bool| super::sums(l, pick).0;
    grouped_table(out, ledgers, landed, ("working minutes", &machine));
    out.push_str(OWN_PATH);
    grouped_table(out, ledgers, landed, ("own-path minutes", &own_cats));
    out.push_str(STOPPED_BESIDE);
    grouped_table(out, ledgers, landed, ("stopped minutes", &stopped_cats));
}

// What the stopped minutes are, printed above their table.
pub const STOPPED_BESIDE: &str = "Beside its own path, never in it: each builder's STOPPED stretches (its turn ended, outside its \
     spans), each second booked by the same descent to what was in flight - its own background test, compile or review, a shell \
     read - or to waiting to be resumed with nothing in flight. By the GM's blocking (request.md, 2026-11-25 (l)) a builder stopped \
     on its own review is waiting on it; the report cannot tell whether its next step needed that work (451 T512's plan review).\n\n";

// What the own-path minutes are, printed above their table.
pub const OWN_PATH: &str = "On its own path: each builder's own clock, each second booked once to what its next step waited on - its \
     own turn, a foreground test or compile, a slot wait, a wait loop, a review agent it waited on - by the descent the main \
     session's blocking takes; a run beside its turn (backgrounded, or a check a monitor watches while it reads or edits) counts \
     in machine minutes only; a stretch its builder was stopped (its own work in flight, or waiting to be resumed) is in the stopped \
     table below, not here: the path is the builder's spans, each second its own task's, summing to its builder minutes. The main session's own clock is its \
     blocking, not in these rows (451 T512, the GM 2026-11-27).\n\n";

// Writes a landed task's own path by category, and how long its builders were stopped.
pub fn own_table(out: &mut String, whole: &Ledger, key: &Key) {
    let rows = own_cats(whole, &|x| x == key);
    let all = rows.iter().fold(0.0, |a, (_, c)| a + c.min);
    let _ = write!(
        out,
        "Its own path (451 T512): {} min.\n\n| category | own-path minutes | % of its own path |\n|---|---|---|\n",
        m(all)
    );
    for (cat, c) in &rows {
        let _ = writeln!(out, "| {cat} | {} | {} |", m(c.min), pct(c.min, all));
    }
    let stopped = stopped_cats(whole, &|x| x == key);
    let each: Vec<String> = stopped
        .iter()
        .map(|(c, v)| format!("{c} {}", m(v.min)))
        .collect();
    let _ = writeln!(
        out,
        "\nBeside its path, its builders stopped (451 T512): {} min - {}.",
        m(stopped.iter().fold(0.0, |a, (_, c)| a + c.min)),
        each.join(" - ")
    );
    out.push('\n');
}

// The line above a landed task's tables: its test and compile minutes, its runs, its size, its turns and its tokens.
#[must_use]
pub fn line(whole: &Ledger, key: &Key, cats: &[(String, Cell)], x: &Extra) -> String {
    let group = members(key, x);
    let (n, _) = counts_of(whole, &group);
    let rans: Vec<&ran::Ran> = group
        .iter()
        .filter_map(|k| whole.ran.get(k))
        .flatten()
        .collect();
    let step = |s: &str| rans.iter().filter(|r| r.step == s).count();
    let c = cells(whole, key, x);
    let inline = x.sizes.get(key).map_or(0, |s| s.inline);
    format!(
        "Beside its minutes (451 T512){}: `tests` {} min, `compile` {} min; its counted lines (451 T522, listed under its tables): {} \
         unit-test runs{}, {} coverage runs{}, {} compiles ({} that compiled){} - {} builds, {} coverage builds, {} lint passes, {} pre-warm builds; \
         {} link heals ({} s, inside their builds' spans); {} make \
         runs (each target's in the runs column below, with its minutes per run); {} commits: test {}, non-test {}, prose {}, \
         {inline} of its non-test `.rs` files holding an inline test block; turns: builders {}, review agents {}, session {}; tokens: \
         output {}, fresh input {}, cache read {}, cache write {}; by actor (builders / review agents / session) {}.\n",
        bundle_mark(key, x),
        m(secs(cats, "tests")),
        m(secs(cats, "compile")),
        n.unit.0,
        each(n.unit.0, n.unit.1),
        n.cover.0,
        each(n.cover.0, n.cover.1),
        n.compile.0,
        n.worked,
        each(n.compile.0, n.compile.1),
        step("build"),
        step("cover-build"),
        step("lint"),
        step(ran::PREWARM),
        n.heal.0,
        super::super::events::fixed(n.heal.1, 1),
        c[8],
        c[0],
        c[1],
        c[2],
        c[3],
        c[9],
        c[10],
        c[11],
        c[12],
        c[13],
        c[14],
        c[15],
        c[16]
    )
}
