// What a landing may refuse or run, added without its entry: a step, a phase, a refusal, and a script the recipe, the push or another
// script calls.

use super::*;

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_step_newly_named_is_refused() {
    let dir = base("steps");
    put(
        &dir,
        "rust/gate/crates/cohort/src/push.rs",
        "// the table\n    Row(\"old\", Tool::Gate),\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_run/src/cheap.rs",
        "const GATES: [&str; 2] = [\n    \"a-gate.sh\",\n    \"c-gate.sh\",\n];\nconst CLAIMS: &str = \"c-gate.sh\";\n",
    );
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(
        &dir,
        "rust/gate/crates/cohort/src/push.rs",
        "    Row(\"old\", Tool::Gate),\n    Row(\"new-row\", Tool::Gate),\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_run/src/lib.rs",
        "        self.phase(\"after\", || {\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_run/src/cheap.rs",
        "const GATES: [&str; 3] = [\n    \"a-gate.sh\",\n    // not \"d-gate.sh\"\n    \"b-gate.sh\",\n    \"c-gate.sh\",\n];\nconst CLAIMS: &str = \"e-gate.sh\";\n",
    );
    let said = judged(&dir);
    for name in [
        "push check new-row",
        "landing phase after",
        "landing gate b-gate.sh",
    ] {
        assert!(said.stderr.contains(&format!("`{name}`")), "{name}");
    }
    for name in ["push check old", "gate a-", "gate c-", "gate d-", "gate e-"] {
        assert!(!said.stderr.contains(name), "{name}: {}", said.stderr);
    }
}

// A phase written in any file of a landing crate is read, on one line or with its name on the next, by `phase` or `phase_line`; one that
// moves between those files, one in a comment, a test's own and another crate's are not new.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_phase_written_outside_the_crates_lib_is_refused() {
    let dir = base("phases");
    let run = "rust/gate/crates/land_run/src";
    put(
        &dir,
        &format!("{run}/lib.rs"),
        "        self.phase(\"old\", || {\n",
    );
    commit(&dir);
    put(&dir, &format!("{run}/lib.rs"), "mod long_runs;\n");
    put(
        &dir,
        &format!("{run}/long_runs.rs"),
        "        self.phase(\"old\", || {\n        // self.phase(\"said\", || {\n        self.phase(step, go);\n",
    );
    put(
        &dir,
        &format!("{run}/long_runs/tests.rs"),
        "    land.phase(\"tested\", || Ok(0));\n",
    );
    put(
        &dir,
        "rust/gate/crates/pool/src/draw.rs",
        "    self.phase(\"drawn\", 0);\n",
    );
    let moved = judged(&dir);
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    put(
        &dir,
        &format!("{run}/carry_done.rs"),
        "        self.phase(\"one-line\", || {\n        land.phase(\n            \"next-line\",\n            || Ok(0),\n        );\n",
    );
    put(
        &dir,
        "rust/gate/crates/land_carry/src/lib.rs",
        "        self.phase_line(\"by-line\", began, code);\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    for (name, file) in [
        ("one-line", "land_run/src/carry_done.rs"),
        ("next-line", "land_run/src/carry_done.rs"),
        ("by-line", "land_carry/src/lib.rs"),
    ] {
        let line = said
            .stderr
            .lines()
            .find(|l| l.contains(&format!("`landing phase {name}`")));
        assert!(line.is_some_and(|l| l.contains(file)), "{}", said.stderr);
    }
    for name in ["old", "said", "tested", "drawn"] {
        assert!(!said.stderr.contains(&format!("landing phase {name}")));
    }
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_refusal_added_is_refused_by_its_number() {
    let dir = base("refusals");
    let cheap = "rust/gate/crates/land_run/src/cheap.rs";
    put(&dir, cheap, "stops.push(a);\n");
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(&dir, cheap, "stops.push(a);\nstops.push(b);\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("`landing refusal land/cheap.rs #2`"),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("#1"), "{}", said.stderr);
    assert!(super::super::detect::refusal_items("land/cheap.rs", "stops.push(a);", "").is_empty());
}

// A base from before the landing's files moved out of the one `land` crate is read at the old paths, so the steps and refusals it already
// held are not new, and one added after the move still is.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.delta_alone.
#[test]
fn a_landing_file_moved_out_of_the_one_land_crate_is_read_at_its_old_path_in_the_base() {
    let dir = base("refusals-moved");
    let (was, now) = (
        "rust/gate/crates/land_run/src/cheap.rs",
        "rust/gate/crates/land_run/src/cheap.rs",
    );
    let (lib_was, lib_now) = (
        "rust/gate/crates/land_run/src/lib.rs",
        "rust/gate/crates/land_run/src/lib.rs",
    );
    put(&dir, was, "stops.push(a);\n");
    put(&dir, lib_was, "        self.phase(\"first\", || {\n");
    commit(&dir);
    std::fs::remove_file(dir.join(was)).unwrap();
    std::fs::remove_file(dir.join(lib_was)).unwrap();
    put(&dir, now, "stops.push(a);\n");
    put(&dir, lib_now, "        self.phase(\"first\", || {\n");
    let moved = judged(&dir);
    assert_eq!(moved.code, 0, "{}", moved.stderr);
    put(&dir, now, "stops.push(a);\nstops.push(b);\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    assert!(
        said.stderr.contains("`landing refusal land/cheap.rs #2`"),
        "{}",
        said.stderr
    );
    assert!(
        !said.stderr.contains("#1`") && !said.stderr.contains("landing phase first"),
        "{}",
        said.stderr
    );
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_refusal_before_the_first_pass_is_a_landing_refusal_too() {
    // the refusal of an unfinished carry-over stands in a file of its own, before the first pass, so reading `cheap.rs` alone misses it
    let dir = base("refusals-unfinished");
    let unfinished = "rust/gate/crates/land_base/src/unfinished.rs";
    put(
        &dir,
        "rust/gate/crates/land_run/src/cheap.rs",
        "stops.push(a);\n",
    );
    commit(&dir);
    put(&dir, unfinished, "stops.push(a);\nstops.push(b);\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{}", said.stderr);
    for k in [1, 2] {
        assert!(
            said.stderr
                .contains(&format!("`landing refusal land/unfinished.rs #{k}`")),
            "{}",
            said.stderr
        );
    }
    assert!(!said.stderr.contains("land/cheap.rs"), "{}", said.stderr);
}

// A landing's rule in the Makefile, and one recipe line, `T258`, that newly calls a script no entry names.
const LAND: &str = "LAND_RUN = \"$$(git rev-parse --show-toplevel)/scripts/gates/l7r-gate.sh\" land\nland: export LAND_NOTE = $(NOTE)\nland:           ## [project] land one task\n\t@$(LAND_RUN) \"$(F)\" \"$(T)\"; rc=$$?; \\\n";
const LAND_END: &str = "\t  $(SCRATCH_TREES); exit $$rc\n";
const T258: &str = "\t  if [ $$rc = 0 ] || [ $$rc = 3 ]; then \"$$(git rev-parse --show-toplevel)/scripts/state-sync.sh\" push --detach || :; fi; \\\n";

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_script_newly_called_from_make_lands_recipe_is_refused_until_an_entry_covers_it() {
    let dir = base("callee");
    put(&dir, "Makefile", &format!("{MAKE}{LAND}{LAND_END}"));
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(&dir, "Makefile", &format!("{MAKE}{LAND}{T258}{LAND_END}"));
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    assert!(
        said.stderr
            .contains("adds a landing script `landing script scripts/state-sync.sh`"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr
            .contains("covers: landing script scripts/state-sync.sh"),
        "{}",
        said.stderr
    );
    assert!(!said.stderr.contains("l7r-gate.sh"), "{}", said.stderr);
    put(
        &dir,
        "docs/process/audits/x.md",
        &ENTRY.replace(
            "rust/guard/src/guards/new_hooks.rs",
            "landing script scripts/state-sync.sh",
        ),
    );
    assert_eq!(judged(&dir).code, 0);
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_landing_script_is_read_through_a_variable_and_the_push_scripts_by_name_over_them_all() {
    let dir = base("callee-forms");
    // another target's roster names a script no landing calls, and no landing recipe expands UNUSED
    let other =
        "roster:\n\t@for h in scripts/roster-only.sh; do :; done\n\nUNUSED := scripts/unused.sh\n";
    put(
        &dir,
        "Makefile",
        &format!("{MAKE}{LAND}{LAND_END}{other}land-tooling:\n\t@scripts/moved.sh\n"),
    );
    put(
        &dir,
        "scripts/land-tooling.sh",
        "# calls scripts/commented.sh\n",
    );
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    // a call moved from a recipe into the push's script adds nothing; a variable's value held over two lines, a variable that one
    // expands, a recipe after a blank line and the push scripts' own lines are each read; a recipe after a comment, a glob, a
    // directory, a path with a variable in it and a comment name no script
    let vars = "SCRATCH_TREES = \"$$root/scripts/sweep.sh\" \\\n  $(DEEP) $(DEEP) $(NONE)\nDEEP ?= scripts/deep.sh.\n";
    put(
        &dir,
        "Makefile",
        &format!("{MAKE}{LAND}{LAND_END}{other}{vars}land-tooling:\n\n\t@scripts/land-tooling.sh\n# after\n\t@scripts/after-a-comment.sh\n"),
    );
    put(
        &dir,
        "scripts/land-tooling.sh",
        "# calls scripts/commented.sh\nscripts/moved.sh\ncase x in scripts/*|scripts/gates/) \"$ROOT/scripts/gates/$g.sh\";; esac\n",
    );
    put(
        &dir,
        "scripts/sync-with-main.sh",
        "\"$ROOT/scripts/hooks/new-push.sh\" --go\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let named: Vec<&str> = said
        .stderr
        .lines()
        .filter_map(|l| l.strip_prefix("covers: landing script "))
        .collect();
    let want = "scripts/deep.sh scripts/hooks/new-push.sh scripts/land-tooling.sh scripts/sweep.sh";
    assert_eq!(named.join(" "), want, "{}", said.stderr);
}

// What the landing's first pass shows of a long refusal (`cohort/src/push.rs`, `bounded`): its first three lines and its last, each cut to
// its first 240 characters. The lane finds the change to blame by a path there.
fn shown(said: &Outcome) -> Vec<String> {
    let lines: Vec<&str> = said.stderr.lines().filter(|l| !l.is_empty()).collect();
    let (last, body) = lines.split_last().unwrap();
    let kept = body.iter().take(3).chain([last]);
    kept.map(|l| l.chars().take(240).collect()).collect()
}

// Would catch a refusal whose findings stand where the landing cuts them away, behind the skeleton or the advice.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.adder_named_last.
#[test]
fn what_the_landing_shows_of_a_refusal_names_each_file_at_fault() {
    let dir = base("tries");
    let knob = "rust/gate/crates/lane_batch/src/fixup_carry.rs";
    let saved = "docs/process/NO_POLLING/measurements/2026-12-01/levers/";
    put(&dir, knob, "// a knob\nconst TRIES: usize = 3;\n");
    let said = judged(&dir);
    assert_eq!(said.code, 1);
    let named = format!("numeric constant `TRIES` ({knob})");
    assert!(shown(&said)[3].contains(&named), "{}", said.stderr);
    // a measurement beside it: both are shown, the advice on neither's place
    put(&dir, &format!("{saved}results.md"), "x\n");
    let said = judged(&dir);
    assert!(shown(&said)[0].contains(&named), "{}", said.stderr);
    assert!(shown(&said)[3].contains(saved), "{}", said.stderr);
    // four findings of three kinds: each is shown, and nothing else
    put(&dir, "rust/guard/src/guards/new_hooks.rs", "// new\n");
    put(
        &dir,
        "docs/process/audits/bad.md",
        &ENTRY
            .replace("kind: adopted", "kind: maybe")
            .replace("new_hooks.rs", "gone_hooks.rs"),
    );
    let said = judged(&dir);
    let seen = shown(&said);
    for want in ["audits/bad.md", knob, "guards/new_hooks.rs", saved] {
        let times = seen.iter().filter(|l| l.contains(want)).count();
        assert_eq!(times, 1, "{want}: {seen:?}");
    }
    // an escape whose reason is too short does not push the one finding off the end
    let short = delta(&dir, Some("no"), &dir.join(".git/log"));
    assert!(short
        .stderr
        .starts_with("audit-register: AUDIT_ENTRY_OK needs a reason"));
    assert!(short.stderr.ends_with(&said.stderr));
}

// The landing scripts a refusal asks an entry for, in its order.
fn scripts_asked(said: &Outcome) -> String {
    said.stderr
        .lines()
        .filter_map(|l| l.strip_prefix("covers: landing script "))
        .collect::<Vec<_>>()
        .join(" ")
}

const GATES: &str = "  local gates=(entry-gate claims-gate) gdir g failed=()\n  [ \"$route\" = GATED ] && gates+=(cohort-gate)\n  for g in \"${gates[@]}\"; do ( \"$ROOT/scripts/gates/$g.sh\" > \"$gdir/$g.log\" ) & done\n";

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_gate_added_to_the_pushs_gates_array_is_a_landing_script() {
    // `scripts/gates/$g.sh` names no one script: the gates are the words of `gates=(...)` and `gates+=(...)`
    let dir = base("gates-array");
    put(&dir, "scripts/sync-with-main.sh", GATES);
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(
        &dir,
        "scripts/sync-with-main.sh",
        &GATES
            .replace("claims-gate)", "claims-gate \"new-gate\")")
            .replace("gates+=(cohort-gate)", "gates+=(cohort-gate later-gate)"),
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let (got, why) = (scripts_asked(&said), said.stderr);
    let want = "scripts/gates/later-gate.sh scripts/gates/new-gate.sh";
    assert_eq!(got, want, "{why}");
    // a loop over plain words binds them too; a loop over `$@` binds nothing
    put(
        &dir,
        "scripts/sync-with-main.sh",
        &format!("{GATES}for s in one \"two\"; do scripts/each/$s.sh; done\nfor f in \"$@\"; do scripts/x/${{f}}.sh; done\n"),
    );
    assert_eq!(
        scripts_asked(&judged(&dir)),
        "scripts/each/one.sh scripts/each/two.sh",
    );
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_script_called_by_its_callers_own_directory_is_a_landing_script() {
    // `"$(dirname "${BASH_SOURCE[0]}")/state-sync.sh"` is no path written `scripts/...`
    let dir = base("own-dir");
    put(&dir, "scripts/sync-with-main.sh", "true\n");
    commit(&dir);
    put(
        &dir,
        "scripts/sync-with-main.sh",
        concat!(
            "\"$(dirname \"${BASH_SOURCE[0]}\")/state-sync.sh\" restore\n",
            "\"$(dirname \"$0\")/gates/review-gate.sh\" || exit 1\n",
            "G=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)/gates/l7r-gate.sh\"\n",
            "R=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")/..\" && pwd)/scripts/up.sh\"\n",
        ),
    );
    assert_eq!(
        scripts_asked(&judged(&dir)),
        "scripts/gates/l7r-gate.sh scripts/gates/review-gate.sh scripts/state-sync.sh scripts/up.sh",
    );
    // in the Makefile's recipes `$0` is no script's: nothing resolves
    put(&dir, "scripts/sync-with-main.sh", "true\n");
    put(
        &dir,
        "Makefile",
        &format!("{MAKE}{LAND}\t  \"$$(dirname \"$$0\")/nowhere.sh\"; \\\n{LAND_END}"),
    );
    assert_eq!(scripts_asked(&judged(&dir)), "scripts/gates/l7r-gate.sh");
}

// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_script_a_called_script_calls_is_a_landing_script() {
    // what a landing script calls in its turn, to any depth, a cycle read once
    let dir = base("transitive");
    put(
        &dir,
        "scripts/sync-with-main.sh",
        "\"$ROOT/scripts/helper.sh\" go\n",
    );
    put(&dir, "scripts/helper.sh", "scripts/sync-with-main.sh\n");
    commit(&dir);
    assert_eq!(judged(&dir).code, 0);
    put(
        &dir,
        "scripts/helper.sh",
        "scripts/sync-with-main.sh\n\"$(dirname \"$0\")/lib/deeper.sh\"\n",
    );
    // a data file a script names is no landing script
    put(
        &dir,
        "scripts/lib/deeper.sh",
        "scripts/deepest.sh\nSOURCES=(\"$TREE\"/scripts/container/x.pin)\n",
    );
    let said = judged(&dir);
    assert_eq!(said.code, 1, "{said:?}");
    let (got, why) = (scripts_asked(&said), said.stderr);
    assert_eq!(got, "scripts/deepest.sh scripts/lib/deeper.sh", "{why}");
    // the replay reads the callees at the commit, not the tree
    commit(&dir);
    let out = cli(
        &owned(&["--range", "HEAD~1", "HEAD", "--empty-register"]),
        &dir,
    );
    let read = out.stdout.contains("landing script scripts/deepest.sh");
    assert!(read, "{out:?}");
}
