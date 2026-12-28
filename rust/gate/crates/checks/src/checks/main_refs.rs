// PROCESS: WORK_COMPARED_WITH_DEVELOP.main_name_refused
// `l7r-gate check tree-scans`' `main-refs`: a source of the gate, the guard or the scripts that names main to git, outside [`LISTED`].
//
// Work is based on, compared with and checked against `develop`, or `staging`, where a hand-in goes. Main moves only when a validation
// lands `develop` on it, so a check that reads its change from main judges everyone's work since the last landing with its own, and one
// that asks main whether work is done is told no for as long as main stands still. The branch is asked of one helper,
// `l7r_os::work_base`, or in a gate's check of `l7r_gate_core::delta_base`, which knows a landing.
//
// A file may name main itself only for a reason in [`LISTED`]: it validates, it lands on main, it reports on main itself, or it reads
// main beside the other branches. Prose is not judged: a message that says `origin/main` asks git nothing.

use std::path::Path;

// The names main goes by, as git is asked for it.
const NAMES: [&str; 2] = ["origin/main", "refs/heads/main"];

// Where the sources judged stand.
const JUDGED: [&str; 3] = ["rust/gate", "rust/guard", "scripts"];

const VALIDATES: &str = "the validation tier, which lands develop on main";
const LANDS: &str = "lands on main";
const REPORTS: &str = "says where main itself stands";
const BESIDE: &str = "reads main beside staging or develop";
const TIERS_OFF: &str = "main only where the tiers are off";
const TESTS: &str = "a test's own repository";

// Each file, or directory (a closing `/`), that may name main to git, and why.
const LISTED: &[(&str, &str)] = &[
    (
        "rust/gate/crates/archive/src/ops.rs",
        "the source archive's own repository, which has main alone",
    ),
    (
        "rust/gate/crates/author/src/claim.rs",
        "a feature's number is taken on any branch or tree",
    ),
    (
        "rust/gate/crates/checks/src/checks/house_style_delta.rs",
        TESTS,
    ),
    (
        "rust/gate/crates/checks/src/checks/main_refs.rs",
        "this list",
    ),
    ("rust/gate/crates/ci/src/ci/features.rs", LANDS),
    ("rust/gate/crates/ci/src/ci/gated.rs", LANDS),
    ("rust/gate/crates/claims/src/claims/carry/more.rs", TESTS),
    ("rust/gate/crates/claims/src/claims/commands/more.rs", TESTS),
    (
        "rust/gate/crates/cohort/src/push.rs",
        "the push's own stamp row: what lands on main",
    ),
    (
        "rust/gate/crates/land_base/src/branches.rs",
        "the name validation and tiers-init read",
    ),
    (
        "rust/gate/crates/land_filing/src/file_staged/replay.rs",
        BESIDE,
    ),
    (
        "rust/gate/crates/land_hand_in/src/hand_in/already_built/moot.rs",
        BESIDE,
    ),
    ("rust/gate/crates/land_run/", LANDS),
    ("rust/gate/crates/lane/src/asks.rs", REPORTS),
    ("rust/gate/crates/lane/src/lane.rs", REPORTS),
    ("rust/gate/crates/lane_base/src/waiting.rs", VALIDATES),
    ("rust/gate/crates/lane_batch/", VALIDATES),
    ("rust/gate/crates/lane_dispatch/src/dispatch/run.rs", BESIDE),
    (
        "rust/gate/crates/lane_dispatch/src/dispatch/run/landing.rs",
        BESIDE,
    ),
    ("rust/gate/crates/lane_dispatch/src/moot.rs", BESIDE),
    ("rust/gate/crates/lane_runner/", VALIDATES),
    ("rust/gate/crates/lane_snapshot/", VALIDATES),
    ("rust/gate/crates/lane_tier/", VALIDATES),
    (
        "rust/gate/crates/lane_watch/src/watchdog/progress/live.rs",
        REPORTS,
    ),
    (
        "rust/gate/crates/measure_lane/src/measure/tier_counts.rs",
        REPORTS,
    ),
    (
        "rust/gate/crates/plan/src/plan/task/pushed.rs",
        "asks at a promotion what validation will ask",
    ),
    (
        "rust/gate/crates/plan_procedure/src/procedure/close/scope.rs",
        BESIDE,
    ),
    ("rust/gate/crates/review_worlds/src/lib.rs", TESTS),
    (
        "rust/gate/crates/reviews/src/reviews/closing/follow_ups.rs",
        BESIDE,
    ),
    ("rust/gate/crates/task_add/src/held.rs", TESTS),
    ("rust/gate/crates/task_base/src/history.rs", BESIDE),
    (
        "rust/gate/crates/task_brief/src/builder_brief/built.rs",
        BESIDE,
    ),
    (
        "rust/gate/crates/task_tree/src/builder_tree/layout.rs",
        "the one-time move to the tiers' layout",
    ),
    (
        "rust/gate/crates/task_tree/src/builder_tree/settled.rs",
        "main where the tiers are off, else beside staging",
    ),
    (
        "rust/gate/crates/task_tree/src/builder_tree/standing.rs",
        VALIDATES,
    ),
    ("rust/gate/crates/task_tree/src/dones/whole.rs", BESIDE),
    ("rust/gate/crates/task_tree/src/told.rs", TESTS),
    ("rust/guard/shared/os/src/work_base.rs", "the helper"),
    (
        "rust/guard/shared/check_rounds/src/checks/rounds/cap.rs",
        "main's reflog, where there is no develop",
    ),
    (
        "rust/guard/shared/held_git/src/state.rs",
        "a new repository's first branch",
    ),
    ("rust/guard/shared/lane/src/clone_refused.rs", BESIDE),
    ("rust/guard/shared/lane/src/lane_wake/heartbeat.rs", REPORTS),
    (
        "rust/guard/shared/lane/src/wait_for.rs",
        "its `landed:` form waits for main itself",
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/branches.rs",
        "the name the queue reads beside develop",
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/policy/kept.rs",
        BESIDE,
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/policy/on_main.rs",
        BESIDE,
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/repairs/alone.rs",
        "whether a validation's snapshot landed",
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/repairs/staged.rs",
        "whether a change a validation held landed",
    ),
    (
        "rust/guard/command_rules/src/guards/readme_hooks/by_merge.rs",
        BESIDE,
    ),
    (
        "rust/guard/tree_rules/src/guards/no_branch_hooks/main_push.rs",
        "refuses a push to main",
    ),
    (
        "rust/guard/upkeep/src/guards/clone_sync_hooks.rs",
        TIERS_OFF,
    ),
    ("scripts/gates/work-range.sh", "the shell's helper"),
    ("scripts/land-tooling.sh", LANDS),
    ("scripts/sync-with-main.sh", LANDS),
];

// Whether `path` is a source this judges: Rust, or a script by its suffix or by having none; no test and nothing a test alone builds.
fn judged(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    let test = |part: &str| {
        let part = part.trim_end_matches(".rs");
        ["tests", "testkit", "fixture", "fixtures", "case_tables"].contains(&part)
            || part.ends_with("_tests")
    };
    let kind = name.rsplit_once('.').map(|(_, k)| k);
    matches!(kind, None | Some("rs" | "sh" | "py")) && !path.split('/').any(test)
}

// Whether a line of code names main to git: in Rust as a word of its own string, since prose has spaces; in a script anywhere.
fn names_main(rust: bool, line: &str) -> bool {
    let code = line.trim_start();
    if !NAMES.iter().any(|n| code.contains(n)) || code.starts_with(if rust { "//" } else { "#" }) {
        return false;
    }
    !rust
        || code
            .split('"')
            .skip(1)
            .step_by(2)
            .any(|s| !s.contains(' ') && NAMES.iter().any(|n| s.contains(n)))
}

// The numbers of the lines of `text` that name main to git, a file's unit tests, which end it, left out.
fn lines_of(path: &str, text: &str) -> Vec<usize> {
    let rust = path.ends_with(".rs");
    let lines: Vec<&str> = text.lines().collect();
    let tests = lines.windows(2).position(|w| {
        w[0].trim() == "#[cfg(test)]" && w[1].contains("mod ") && w[1].ends_with('{')
    });
    lines[..tests.unwrap_or(lines.len())]
        .iter()
        .enumerate()
        .filter(|(_, l)| names_main(rust, l))
        .map(|(n, _)| n + 1)
        .collect()
}

// Each source that names main to git and is not `listed`, by its lines, and each row of the list that no source answers any more.
fn over(root: &Path, listed: &[(&str, &str)]) -> Vec<String> {
    let covers =
        |row: &str, path: &str| row == path || (row.ends_with('/') && path.starts_with(row));
    let mut met = vec![false; listed.len()];
    let mut bad = Vec::new();
    let sources = l7r_base::untracked::with_tracked(root, &JUDGED).unwrap_or_default();
    for path in sources.iter().filter(|p| judged(p)) {
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        let named = lines_of(path, &text);
        if named.is_empty() {
            continue;
        }
        if let Some(at) = listed.iter().position(|(row, _)| covers(row, path)) {
            met[at] = true;
            continue;
        }
        for n in named {
            bad.push(format!("{path}:{n}: names main - work is compared with develop: ask l7r_os::work_base (`of`, `merge_base`), in a gate's check l7r_gate_core::delta_base (`of`, `range`), in a script scripts/gates/work-range.sh; a file that lands on main or reports on it goes into LISTED in rust/gate/crates/checks/src/checks/main_refs.rs with its reason"));
        }
    }
    let gone = listed.iter().zip(&met).filter(|(_, met)| !**met);
    bad.extend(gone.map(|((row, _), _)| {
        format!("{row}: names main no more - take its row out of LISTED in rust/gate/crates/checks/src/checks/main_refs.rs")
    }));
    bad
}

// The scan of the tree at `root`.
pub(super) fn scan(root: &Path) -> Vec<String> {
    over(root, LISTED)
}

#[cfg(test)]
mod tests;
