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
