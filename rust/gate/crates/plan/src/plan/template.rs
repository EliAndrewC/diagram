// The plan section `make task-add` writes (feature 426 D6, feature 435 D2): the template, its red exit and the performance checklist.
// Here since feature 449 T135 (`ask:449-phase3-remainder`): `task-add.py`'s port (`l7r-gate task-add`, the `task` crate) writes them,
// and the approach gate reads the template's own wording of items 6 and 9 in process ([`crate::plan`]'s sections), where it read
// `task-add.py`'s source text for them; the lint's hint is the same red exit (one text, FR-003).

// Checklist item 6's red exit (feature 426, D6): the wording T48's and T50's plan reviews each blocked a round on. Generic, never one
// feature's: the first form copied feature 417's D35 ("FR-008 green ... placed correctly ... (D11, D35)"), and feature 427's first plan
// review blocked on that text in a profiling tool's section (2026-10-26).
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.red_exit_routed`
pub const RED_EXIT: &str = "Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.";

// The section `make task-add` writes when no `SECTION=` is given (feature 426, D6): the alone-off table and checklist item 6's red exit
// already in place, the two things the plan reviews kept asking for. `{T}` is the id.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_formed`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.class_fix_shown`
pub const TEMPLATE: &str = concat!(r#"### {T} (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### {T} Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. "#, "Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.", r#"
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>
"#);

// The rule item 12 of [`TEMPLATE`] names, and the constitution's principle it named until 496 T12 (the constitution was retired).
// Kept so [`stubs`] still knows a stub written before the change, which the open plans hold.
const RULE: &str = "(docs/process/feature-work/part-2.md)>";
const RULE_WAS: &str = "(constitution XIV)>";

// The line [`TEMPLATE`] gained with 451 T320 (the GM 2026-11-26: "we should incorporate this step into that checklist-based process"):
// checklist question 7 asked of every task, so a tooling or process tweak a measurement decided records the decision as a `[perf]` task
// does. Kept so [`stubs`] still knows a stub written before it.
const DECIDED: &str = "\n**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>\n";

// What the template's "Performance work?" prompt said of a `[perf]` task until feature 451 T410, and what it says since: FR-013's
// measurement clause named. WHY: the prompt defined performance work only as what makes something faster, and on 2026-11-26/27
// five plan reviews blocked a round on a section answering "no: a measurement" (T315, T274, T301 and two headed off by brief),
// against FR-013 - work that measures where the time goes counts as performance work for the ordering. Kept so [`stubs`] still
// knows a stub written before the change.
const FASTER_WAS: &str = "the builders' loop faster), and for";
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf`
const FASTER: &str = "the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for";

// What `make task-add ... PERF=1` appends to a performance task's section (feature 435, D2; the GM 2026-10-27: the checklist helps "us
// not forget steps as we work towards our goal, rather than the checklist items being taken as if they are themselves the goal").
pub const PERFORMANCE: &str = r"
### {T} Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>
7. **What was decided, and where is it recorded?** <adopted, declined, or left for more data: its entry in docs/process/process-decisions.md
   or docs/process/audits/<slug>.md, naming each results file under docs/records/measurements/ - the push refuses one no entry names (451 T320)>
";

// Question 7 of [`PERFORMANCE`], added by 451 T320 (docs/process/performance-checklist.md's question 7, written 2026-11-26); a stub written
// before it is the checklist without it.
const QUESTION_7: &str = "7. **What was decided, and where is it recorded?** <adopted, declined, or left for more data: its entry in docs/process/process-decisions.md
   or docs/process/audits/<slug>.md, naming each results file under docs/records/measurements/ - the push refuses one no entry names (451 T320)>
";

// The unfilled section `make task-add` writes for `task`, in its two forms: with the performance checklist (`PERF=1`), the longer
// and so the first, and without - then the same two as they were written before 496 T12 ([`RULE_WAS`]), before 451 T320 added [`DECIDED`] and [`QUESTION_7`], and
// before that as before feature 451 T410 changed the "Performance work?" prompt ([`FASTER_WAS`]), which the plans still hold (a stub is matched byte for byte, so a changed template would orphan every
// stub filed before it). THE ONE STUB TEST (feature 451 T359): `make task-withdraw` removes a section only where it is one
// of these byte for byte, and the plan gate owes nothing for a withdrawn task's removed block only where it was a block of one
// ([`stub_block`]) - a section somebody filled in is a decision, whatever form its task's box takes.
#[must_use]
pub fn stubs(task: &str) -> [String; 8] {
    let cited = TEMPLATE.replace(RULE, RULE_WAS);
    let before = cited.replace(DECIDED, "");
    let checklist_before = PERFORMANCE.replace(QUESTION_7, "");
    let was = before.replace(FASTER, FASTER_WAS);
    [
        format!("{TEMPLATE}{PERFORMANCE}"),
        TEMPLATE.to_owned(),
        format!("{cited}{PERFORMANCE}"),
        cited,
        format!("{before}{checklist_before}"),
        before,
        format!("{was}{checklist_before}"),
        was,
    ]
    .map(|t| t.replace("{T}", task))
}

// Is `block` - a heading line and the text to the next heading - a block of `task`'s unfilled stub ([`stubs`]), byte for byte? The
// newlines that end it aside: a stub's last block ends where its section does, and a plan's runs on to the next heading. So too the
// tick's archive markers on its tail (`<!-- plan-archive: ... -->`, written where the sections after it stood): no one's writing.
// WHY (477 T316, 2026-12-09): the plan's last stub carried the marker, was read written, and rode in every `make plan-delta` bundle
// in place of the asking builder's section (T313's for 477 T292's and T315's builders).
#[must_use]
pub fn stub_block(task: &str, block: &str) -> bool {
    let bare = |text: &str| {
        let mut text = text.trim_end_matches('\n');
        while let Some(at) = text.rfind('\n').filter(|at| {
            text[at + 1..]
                .trim_start()
                .starts_with("<!-- plan-archive:")
        }) {
            text = text[..at].trim_end_matches('\n');
        }
        text.to_owned()
    };
    // 489 T89: the filing checklist as `make task-add` wrote it, its last item still the builder's
    let block = bare(block);
    if super::checklist::filed(&block, task).is_some_and(|f| f == block) {
        return true;
    }
    let stubs = stubs(task);
    let mut theirs = stubs.iter().flat_map(|s| l7r_base::plan_text::blocks(s));
    theirs.any(|(key, body, _)| key != "preamble" && bare(&body) == block)
}

// `plan` without the task's unfilled stub: `Ok(None)` where the plan holds no section of it, `Err` where what it holds is not the
// stub alone (filled in, or more than the template under the task's headings). THE ONE COPY (451 T307 part 2): `make task-withdraw`
// removes a stub by it, and the tick of a task built inside another task's section ([`crate::plan::built_inside`]) asks it and removes
// one by it; here, beside [`stubs`], since the plan crate cannot read the task crate.
//
// # Errors
// `Err(())` where the task's section is not its unfilled stub alone.
#[expect(
    clippy::result_unit_err,
    reason = "the one answer its callers read is whether the section is the stub alone; there is nothing more to say"
)]
pub fn without_stub(plan: &str, task: &str) -> Result<Option<String>, ()> {
    let heading = l7r_base::regex::build(&format!(
        r"(?m)^#{{2,6}} (?:T[0-9]+[a-z]?, )*{}\b",
        fancy_regex::escape(task)
    ))
    .unwrap_or_else(|e| unreachable!("{e}"));
    let headed = |text: &str| heading.is_match(text).unwrap_or(false);
    if !headed(plan) {
        return Ok(None);
    }
    // 489 T89: the filing checklist as filed goes with the stub it was written after
    let plan = &super::checklist::without_filed(plan, task);
    // the one stub test, which the plan gate asks of a withdrawn task's removed block too (`template::stub_block`, T359-D15b)
    for stub in stubs(task) {
        let stub = stub.trim_end_matches('\n');
        let Some(at) = plan.find(stub) else {
            continue;
        };
        // the blank line `make task-add` put after it goes with it
        let end = at + stub.len();
        let gap = plan[end..]
            .bytes()
            .take(2)
            .take_while(|b| *b == b'\n')
            .count();
        let left = format!("{}{}", &plan[..at], &plan[end + gap..]);
        if !headed(&left) {
            return Ok(Some(left));
        }
    }
    Err(())
}

#[cfg(test)]
mod tests {
    use super::{stub_block, stubs, without_stub, PERFORMANCE, TEMPLATE};

    #[test]
    fn a_stub_s_blocks_are_the_template_s_with_the_id_filled() {
        let [perf, plain, cited_perf, cited, before_perf, before, was_perf, was_plain] =
            stubs("T07");
        // 496 T12: item 12 names the file that holds its rule, and a stub that cites the constitution is a stub still
        assert!(plain.contains("restate the claim (docs/process/feature-work/part-2.md)>"));
        assert_eq!(plain.replace(super::RULE, super::RULE_WAS), cited);
        assert_eq!(perf.replace(super::RULE, super::RULE_WAS), cited_perf);
        assert!(stub_block(
            "T07",
            &cited[cited.find("### T07 Approach").unwrap()..]
        ));
        assert_eq!(without_stub(&cited_perf, "T07"), Ok(Some(String::new())));
        // 451 T320: the decision's line and checklist question 7, and the stubs written before them stubs still
        assert!(plain.contains("**Decided by a measurement?**") && !before.contains("Decided by"));
        assert!(perf.contains("7. **What was decided") && !before_perf.contains("7. **What"));
        assert_eq!(before.replace(super::FASTER, super::FASTER_WAS), was_plain);
        // Asserts PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf.
        // the prompt names FR-013's measurement clause (451 T410; PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf), and a stub written before it did is a stub still
        let prompt = "(a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task";
        assert!(plain.contains(prompt), "{plain}");
        let was = "the builders' loop faster), and for an engine-speed task";
        assert!(was_plain.contains(was) && !plain.contains(was));
        assert_eq!(was_plain.replace(super::FASTER_WAS, super::FASTER), before);
        assert_eq!(before.clone() + super::DECIDED, cited);
        let checklist_before = PERFORMANCE
            .replace(super::QUESTION_7, "")
            .replace("{T}", "T07");
        assert_eq!(was_perf, format!("{was_plain}{checklist_before}"));
        assert_eq!(before_perf, format!("{before}{checklist_before}"));
        // a section filled before T320 and its unfilled checklist without question 7 are stubs still
        let old_checklist = &before_perf[before_perf.find("### T07 Performance").unwrap()..];
        assert!(stub_block("T07", old_checklist));
        let approach = "### T07 Approach (checklist part A)";
        let old_block = &was_plain[was_plain.find(approach).unwrap()..];
        assert!(
            stub_block("T07", old_block) && old_block != &plain[plain.find(approach).unwrap()..]
        );
        assert_eq!(plain, TEMPLATE.replace("{T}", "T07"));
        // the guard's copy of the first heading's title (451 T462) is this template's
        let first = format!("### T07 {}\n", l7r_base::plan_text::STUB_TITLE);
        assert!(plain.starts_with(&first), "{plain}");
        assert_eq!(
            perf,
            format!("{plain}{}", PERFORMANCE.replace("{T}", "T07"))
        );
        let head = "### T07 Approach (checklist part A)";
        let block = &plain[plain.find(head).unwrap()..];
        assert!(stub_block("T07", block) && stub_block("T07", &format!("{block}\n\n")));
        // the performance form's own block, and the template's last block as that form holds it
        let checklist = &perf[perf.find("### T07 Performance checklist").unwrap()..];
        assert!(
            stub_block("T07", checklist)
                && stub_block(
                    "T07",
                    &perf[perf.find(head).unwrap()..perf.find("\n### T07 Performance").unwrap()]
                )
        );
        // another task's stub, a block filled in, a heading alone and the empty text before a stub's first heading are none
        assert!(!stub_block("T08", block));
        assert!(!stub_block(
            "T07",
            &block.replace("<the place as it should be>", "the wells drawn")
        ));
        assert!(!stub_block("T07", head) && !stub_block("T07", ""));
        // the tick's archive marker on its tail is no writing (477 T316); among its words, or on a filled block, it is no stub
        let marker = "<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->\n";
        assert!(stub_block("T07", &format!("{block}\n{marker}\n\n")));
        let filled = block.replace("<the place as it should be>", "the wells drawn");
        assert!(!stub_block("T07", &format!("{filled}\n{marker}")));
        let amid = block.replacen('\n', &format!("\n{marker}"), 1);
        assert!(!stub_block("T07", &amid));
    }

    // The one stub test (451 T307 part 2: moved here from `make task-withdraw`, which the tick of a task built inside another asks too).
    #[test]
    fn a_plan_without_a_stub_is_the_plan_with_the_template_alone_removed() {
        let [perf, plain, ..] = stubs("T07");
        assert_eq!(without_stub("### T08 (names T07)\n\nx\n", "T07"), Ok(None));
        let whole = format!("### T06 (a)\n\nx\n\n{plain}\n### T08 (b)\n\ny\n");
        assert_eq!(
            without_stub(&whole, "T07"),
            Ok(Some("### T06 (a)\n\nx\n\n### T08 (b)\n\ny\n".to_owned()))
        );
        assert_eq!(
            without_stub(perf.trim_end(), "T07"),
            Ok(Some(String::new()))
        );
        let filled = plain.replace("<the place as it should be>", "the wells drawn");
        assert_eq!(without_stub(&filled, "T07"), Err(()));
        // the template's text with a second heading of the task left after it is not the stub alone
        assert_eq!(
            without_stub(&format!("{plain}\n### T07 part B\n\nz\n"), "T07"),
            Err(())
        );
    }
}
