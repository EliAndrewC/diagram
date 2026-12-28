// Every verb of the gate either asks whether make started it or says who starts it without one.

// The verbs that run with no make above them, each group with who starts it so. A verb on neither side is refused here, so that a new
// one is put among the operations that ask (`l7r_gate_core::via_make::OPERATIONS`) or named below.
const BARE: [(&str, &[&str]); 5] = [
    (
        "the hooks, the scripts and the lane's detached programs ask it",
        &[
            "backup-push",
            "land",
            "lane-step",
            "meets-staging",
            "own-split",
            "stamp",
            "delta",
            "github-token",
            "push-gate",
            "push-checks",
            "lock",
            "own-make",
            "state",
            "log",
            "escape",
            "json-field",
            "open-features",
            "page-session",
            "preflight",
            "make-docs",
            "layout",
            "find",
            "measure",
        ],
    ),
    (
        "an agent's contract or a procedure runs it",
        &["check", "close-check"],
    ),
    (
        "another program of the gate starts it, the lane's runner among them",
        &["task-add", "content-ids"],
    ),
    ("it asks for itself", &["ci", "switches"]),
    (
        "it answers a question, or writes only what its caller names",
        &[
            "queue",
            "builder-next",
            "open-tasks",
            "builder-brief",
            "builder-done",
            "registry",
            "tunables",
            "word-origin",
            "work-budget-bundle",
            "brief-load",
            "patch",
        ],
    ),
];

// The forms of a verb that is an operation in part, which the make files run and which ask nothing, each group with why. `rust`'s own
// commands are read in the `rustc` crate.
const FORMS: [(&str, &[&str]); 4] = [
    (
        "a hook, a script or a detached program starts it with no make above it",
        &[
            "arbiter gate-held",
            "cohort port",
            "lane watchdog",
            "record check",
            "record money-candidates",
            "record record-owed",
            "reviews ledger-owed",
        ],
    ),
    (
        "it answers a question",
        &[
            "builder-tree layout check",
            "builder-tree list",
            "claims coverage",
            "claims owed",
            "claims report",
            "coord lines",
            "lane restart-reviews",
            "lane segment",
            "lane status",
            "lane tiers",
            "lane wait",
            "lane watchdog report",
            "lane watchdog screen-drawn",
            "lane watchdog screen-turns",
            "lane watchdog slow-run",
            "lane watchdog turns",
            "paperwork-tree list",
            "plan delta",
            "plan section",
            "plan section-sha",
            "record access-tags report",
            "record agent-census",
            "record archive find",
            "record attempts show",
            "record canon",
            "record footnote-census",
            "record found list",
            "record open-questions",
            "record quote-verbatim",
            "record record-prepass",
            "record search",
            "record semantic find",
            "record source-pages",
            "record sources lookup",
            "record stale-terms",
            "record style-prepass",
            "record translation-owed",
            "research-claims query",
            "reviews calibration",
            "reviews census",
            "reviews checkpoint switch",
            "reviews prereq gate-state",
            "reviews review-cost",
            "reviews note-marks",
            "reviews wait-reply",
        ],
    ),
    (
        "it writes a reviewer's bundle alone",
        &[
            "arbiter bundle",
            "claims bundle",
            "claims triage",
            "record check-bundle",
            "record modal-bundle",
            "record modal-triage bundle",
            "reviews coverage-bundle",
        ],
    ),
    (
        "the recipe's variable or condition names the third word, and each one that writes is on the list",
        &["lane review", "plan speed-aims", "record archive", "record uncited"],
    ),
];

fn asks() -> Vec<&'static str> {
    l7r_gate_core::via_make::OPERATIONS
        .iter()
        .map(|(words, _)| words.split(' ').next().unwrap())
        .collect()
}

// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn each_verb_asks_for_make_or_says_who_starts_it_without() {
    let asks = asks();
    let bare: Vec<&str> = BARE.iter().flat_map(|(_, v)| v.iter().copied()).collect();
    let verbs = [
        l7r_gate_program_rest::VERBS,
        l7r_gate_program_checks::VERBS,
        l7r_gate_program_measure::VERBS,
        l7r_gate_program_reviews::VERBS,
        l7r_gate_program_task::VERBS,
        l7r_gate_program_land::VERBS,
        l7r_gate_program_lane::VERBS,
    ]
    .concat();
    for verb in &verbs {
        assert_ne!(asks.contains(verb), bare.contains(verb), "{verb}");
    }
    for verb in asks.iter().chain(&bare) {
        assert!(verbs.contains(verb), "{verb}");
    }
}

// The option of a recipe that names its repository, which the list reads past.
const ROOTS: [&str; 2] = ["--root \"$$(git rev-parse --show-toplevel)\" ", "--root . "];

// Whether `word` is one of a command's own words: no option, no value, no make expression.
fn plain(word: &str) -> bool {
    !word.is_empty()
        && !word.starts_with('-')
        && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

// Whether an operation is told from the other forms of `two`, a verb and its second word, by a third word.
fn by_third(two: &str) -> bool {
    l7r_gate_core::via_make::OPERATIONS.iter().any(|(w, _)| {
        w.strip_prefix(two)
            .and_then(|rest| rest.strip_prefix(' '))
            .is_some_and(plain)
    })
}

// The form of each gate command in the make files' recipes whose second word is a plain one: the verb, that word, and the third where an
// operation is told by one.
fn recipe_forms() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/make");
    let mut out = Vec::new();
    for file in std::fs::read_dir(dir).unwrap() {
        let mut text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        for root in ROOTS {
            text = text.replace(root, "");
        }
        for line in text.lines().filter(|l| l.starts_with('\t')) {
            for call in ["l7r-gate.sh\" ", "l7r-gate.sh ", "\"$$g\" ", "\"$$gate\" "] {
                for rest in line.split(call).skip(1) {
                    let words: Vec<&str> = rest.split([' ', ';', ')']).take(3).collect();
                    let word = |at: usize| words.get(at).copied().filter(|w| plain(w));
                    if let Some(second) = word(1) {
                        let two = format!("{} {second}", words[0]);
                        let third = word(2).filter(|_| by_third(&two));
                        out.push(third.map_or(two.clone(), |w| format!("{two} {w}")));
                    }
                }
            }
        }
    }
    out
}

// Would catch: a new form of a verb that is an operation in part, run by a recipe and put on neither side; and a form named here that no
// recipe runs.
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn each_form_a_recipe_runs_is_on_one_side() {
    let found = recipe_forms();
    assert!(found.len() > 100, "{}", found.len());
    let named: Vec<&str> = FORMS.iter().flat_map(|(_, f)| f.iter().copied()).collect();
    let mut stray = Vec::new();
    for form in &found {
        let verb = form.split(' ').next().unwrap();
        let op = l7r_gate_core::via_make::OPERATIONS
            .iter()
            .any(|(w, _)| w == form || *w == verb);
        if verb != "rust" && asks().contains(&verb) && op == named.contains(&form.as_str()) {
            stray.push(form);
        }
    }
    stray.sort();
    stray.dedup();
    assert_eq!(stray, Vec::<&String>::new());
    let gone: Vec<&str> = named
        .into_iter()
        .filter(|f| !found.iter().any(|x| x == f))
        .collect();
    assert_eq!(gone, Vec::<&str>::new());
}

// Would catch: the make files taken from what this crate declares its tests read, so that a recipe's new form runs none of them and the
// red is laid on a later change (S1852 r750).
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
#[test]
fn a_moved_recipe_runs_these_tests_again() {
    let manifest = include_str!("../../Cargo.toml");
    let reads = manifest
        .lines()
        .find(|l| l.starts_with("reads = "))
        .unwrap();
    assert!(reads.contains("\"scripts/make/\""), "{reads}");
}
