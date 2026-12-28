// The plan section `make task-add` writes: the template, its red exit and, for older stubs, the performance checklist. They stand here, not in the `task_add`
// crate that writes them, since the approach gate and the lint read the same wording ([`crate::plan`]'s sections and lint) and the plan
// crate cannot read that crate.

use std::sync::LazyLock;

// Checklist item 6's red exit. Generic, never one feature's: a wording that names one feature's requirements and decisions is wrong in
// every other feature's section, and a plan review blocks on it there.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.red_exit_routed`
pub const RED_EXIT: &str = "Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.";

// The section `make task-add` writes when no `SECTION=` is given: the alone-off table and checklist item 6's red exit already in place, two
// things a plan review asks for. `{T}` is the id.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_formed`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.class_fix_shown`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.left_out_said`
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

**Left as it is?** <none - or each case left out or exempted: why it cannot be covered, or its open task>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for work that makes something faster its answers to the questions of docs/process/question-lists/speed-ups.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved in docs/process/<IDENT>/measurements/ or its feature's measurements/ (the push refuses one no entry names, 451 T320)>
"#);

// What stands in place of [`TEMPLATE`]'s numbered items in a tooling task's section: part A of the tooling checklist
// (`docs/process/tooling-checklist.md`), under its own numbers, a test of [`super::approach`] holding the two equal.
const TOOLING_ITEMS: &str = "1. **The goal, in the world.** <what will be so when this is done, and for whom>
3. **Where each comes from.** <each constraint it holds to, and its source - G: the GM's words; R: a page; O: a measurement, or ours to move>
9. **Done, measured.** <the measurement that says it is done>
12. **Before any fix.** <what is actually wrong: the finding, check or tool it puts right; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>
";

// The section `make task-add` writes for a task whose line is `line`: a tooling task's asks what [`TOOLING_ITEMS`] holds, a map task's all
// twelve. One that names no domain is refused before it is written (`task_add`'s `kind.rs`).
// PROCESS: `TASK_APPROACH_ANSWERED.checklist_by_domain`
#[must_use]
pub fn section_for(line: &str) -> String {
    if super::tooling_line(line) {
        tooling_template()
    } else {
        TEMPLATE.to_owned()
    }
}

// [`TEMPLATE`] with its numbered items, one line each, given over to [`TOOLING_ITEMS`].
fn tooling_template() -> String {
    let numbered = |l: &&str| l.starts_with(|c: char| c.is_ascii_digit());
    let (before, after) = TEMPLATE.split_once("\n1. ").unwrap_or((TEMPLATE, ""));
    let rest: String = after
        .split_inclusive('\n')
        .skip(1)
        .skip_while(numbered)
        .collect();
    format!("{before}\n{TOOLING_ITEMS}{rest}")
}

// The rule item 12 of [`TEMPLATE`] names, and the rule it named in older stubs, which the open plans still hold and [`stubs`] must still
// know.
const RULE: &str = "(docs/process/feature-work/part-2.md)>";
const RULE_WAS: &str = "(constitution XIV)>";

// The line of [`TEMPLATE`] that asks, before the review does, for what the work leaves out. It stands apart since the stubs filed before S131
// lack it, and [`stubs`] must still know them.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.left_out_said`
const LEFT_OUT: &str = "**Left as it is?** <none - or each case left out or exempted: why it cannot be covered, or its open task>\n\n";

// The line of [`TEMPLATE`] that asks of every task what a speed-up is asked last (`speed-ups.md`), so that a tooling or process change a measurement decided records
// the decision as a `[perf]` task does. It stands apart since older stubs lack it, and [`stubs`] must still know them.
const DECIDED: &str = "\n**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved in docs/process/<IDENT>/measurements/ or its feature's measurements/ (the push refuses one no entry names, 451 T320)>\n";

// What the template's "Performance work?" prompt says of a `[perf]` task in older stubs, and what it says now. The words added name
// measurement: work that only measures where time goes counts as performance work, and the old prompt, which speaks only of making
// something faster, leads its builder to answer no. The old words are kept so that [`stubs`] still knows a stub that holds them.
const FASTER_WAS: &str = "the builders' loop faster), and for";
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf`
const FASTER: &str = "the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for";

// What those two prompts said while a performance task was asked the seven questions of `docs/process/performance-checklist.md`, and what
// they say now: older stubs hold the old words.
const LISTED_WAS: &str =
    "an engine-speed task its answers to docs/process/performance-checklist.md below";
const LISTED: &str = "work that makes something faster its answers to the questions of docs/process/question-lists/speed-ups.md below";
const NAMED_WAS: &str = "no entry names; checklist question 7, 451 T320)";
const NAMED: &str = "no entry names, 451 T320)";

// Where the template said a measurement is saved while every one stood in one folder, and what it says now: older stubs hold the old words.
pub(super) const SAVED_WAS: &str = "saved under docs/records/measurements/ (the push refuses";
const SAVED: &str =
    "saved in docs/process/<IDENT>/measurements/ or its feature's measurements/ (the push refuses";

// Where the template's paths stood before 2026-12-08, when 484 T13 moved those folders: the path the kept wordings name, and the older
// one, which stubs filed before that day hold. That move rewrote the paths in this file too, the kept wordings with them, and orphaned
// each such stub (S1517). So an older path is written in two pieces here, which no search for it finds.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
const PATHS_WAS: [(&str, &str); 4] = [
    (
        "docs/process/performance-checklist.md",
        concat!("docs/", "performance-checklist.md"),
    ),
    (
        "docs/process/process-decisions.md",
        concat!("docs/", "process-decisions.md"),
    ),
    ("docs/process/audits/", concat!("dev/", "audits/")),
    (
        "docs/records/measurements/",
        concat!("dev/", "measurements/"),
    ),
];

// What `make task-add ... PERF=1` appended until the Speed-up list took its place ([`super::questions`]). Nothing writes it now: it is
// kept so that [`stubs`] knows a stub that holds it.
pub const PERFORMANCE_WAS: &str = r"
### {T} Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a building-map stage)>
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

// Question 7 of [`PERFORMANCE_WAS`]; an older stub's checklist lacks it.
const QUESTION_7: &str = "7. **What was decided, and where is it recorded?** <adopted, declined, or left for more data: its entry in docs/process/process-decisions.md
   or docs/process/audits/<slug>.md, naming each results file under docs/records/measurements/ - the push refuses one no entry names (451 T320)>
";

// The unfilled section `make task-add` writes for `task`: a tooling task's and any other's ([`section_for`]). After them each older wording the
// plans still hold, twice, with the performance checklist (`PERF=1`), the longer and so the first, and without: with [`LISTED_WAS`] and
// [`NAMED_WAS`], then also with [`RULE_WAS`], then also without [`DECIDED`] and [`QUESTION_7`], then also with [`FASTER_WAS`]; last a tooling
// task's two with the first of these, and the two of today with [`SAVED_WAS`] and without [`LEFT_OUT`], as every older one is; after those the eight that are neither a tooling
// task's nor today's, with [`PATHS_WAS`]; and the two of today without [`LEFT_OUT`] alone. A stub is matched byte for byte, so a template changed without its old wording kept here would orphan
// every stub filed before the change.
//
// THE ONE STUB TEST: `make task-withdraw` removes a section only where it is one of these byte for byte, and the plan gate owes nothing for
// a withdrawn task's removed block only where it was a block of one ([`stub_block`]) - a section somebody filled in is a decision, whatever
// form its task's box takes.
#[must_use]
pub fn stubs(task: &str) -> [String; 24] {
    // the wordings are made once a process: a gate reading a plan asks for them at every section in it
    static WORDINGS: LazyLock<[String; 24]> = LazyLock::new(wordings);
    WORDINGS.each_ref().map(|t| t.replace("{T}", task))
}

// [`stubs`] of no task yet, `{T}` standing for its id.
fn wordings() -> [String; 24] {
    let unasked = |text: &str| text.replace(LEFT_OUT, "");
    let saved = |text: &str| unasked(text).replace(SAVED, SAVED_WAS);
    let seven = |text: &str| {
        saved(text)
            .replace(LISTED, LISTED_WAS)
            .replace(NAMED, NAMED_WAS)
    };
    let tooling = tooling_template();
    let tooling_was = seven(&tooling);
    let listed = seven(TEMPLATE);
    let cited = listed.replace(RULE, RULE_WAS);
    let before = cited.replace(&seven(DECIDED), "");
    let checklist_before = PERFORMANCE_WAS.replace(QUESTION_7, "");
    let was = before.replace(FASTER, FASTER_WAS);
    let (tooling_saved, plain_saved) = (saved(&tooling), saved(TEMPLATE));
    let (tooling_unasked, plain_unasked) = (unasked(&tooling), unasked(TEMPLATE));
    let older = [
        format!("{listed}{PERFORMANCE_WAS}"),
        listed,
        format!("{cited}{PERFORMANCE_WAS}"),
        cited,
        format!("{before}{checklist_before}"),
        before,
        format!("{was}{checklist_before}"),
        was,
    ];
    let unmoved = older.each_ref().map(|text| {
        let paths = PATHS_WAS.iter();
        paths.fold(text.clone(), |t, (now, then)| t.replace(now, then))
    });
    let [a, b, c, d, e, f, g, h] = older;
    let [i, j, k, l, m, n, o, p] = unmoved;
    [
        tooling,
        TEMPLATE.to_owned(),
        a,
        b,
        c,
        d,
        e,
        f,
        g,
        h,
        format!("{tooling_was}{PERFORMANCE_WAS}"),
        tooling_was,
        tooling_saved,
        plain_saved,
        i,
        j,
        k,
        l,
        m,
        n,
        o,
        p,
        tooling_unasked,
        plain_unasked,
    ]
}

// Is `block` - a heading line and the text to the next heading - a block of `task`'s unfilled stub ([`stubs`]), byte for byte? The newlines
// that end it aside: a stub's last block ends where its section does, and a plan's runs on to the next heading. So too the tick's archive
// markers on its tail (`<!-- plan-archive: ... -->`, written where the sections after it stood): nobody wrote them, and a stub taken for a
// written section because of a marker would ride in every `make plan-delta` bundle.
#[must_use]
pub fn stub_block(task: &str, block: &str) -> bool {
    // the filing checklist as `make task-add` wrote it, its last item still the builder's; and the question lists as it wrote them, none answered
    let block = bare(block);
    if super::checklist::filed(block, task).is_some_and(|f| f == block)
        || super::questions::filed(block, task)
    {
        return true;
    }
    STUB_BLOCKS.iter().any(|b| b.reads(task, block))
}

// `text` without the newlines and the archive's markers that end it.
fn bare(text: &str) -> &str {
    let mut text = text.trim_end_matches('\n');
    while let Some(at) = text.rfind('\n').filter(|at| {
        text[at + 1..]
            .trim_start()
            .starts_with("<!-- plan-archive:")
    }) {
        text = text[..at].trim_end_matches('\n');
    }
    text
}

// One block of a stub's wordings, cut where the task's id stands.
struct StubBlock(Vec<String>);

impl StubBlock {
    // Whether `block` is this one written for `task`.
    fn reads(&self, task: &str, block: &str) -> bool {
        let mut parts = self.0.iter().map(String::as_str);
        let Some(mut left) = parts.next().and_then(|p| block.strip_prefix(p)) else {
            return false;
        };
        for part in parts {
            let after = left.strip_prefix(task).and_then(|l| l.strip_prefix(part));
            let Some(after) = after else { return false };
            left = after;
        }
        left.is_empty()
    }
}

// Each block of the stub's wordings, once. WHY: the plan gate asks [`stub_block`] of every block of a plan, and the standalone tasks' is
// their hundreds of files as one. Writing the wordings for the task and parsing them at each ask was most of a tick (2026-12-25).
static STUB_BLOCKS: LazyLock<Vec<StubBlock>> = LazyLock::new(|| {
    let wordings = wordings();
    let blocks = wordings.iter().flat_map(|w| l7r_os::plan_text::blocks(w));
    let bodies: std::collections::BTreeSet<String> = blocks
        .filter(|(key, ..)| key != "preamble")
        .map(|(_, body, _)| bare(&body).to_owned())
        .collect();
    let cut = |b: &String| StubBlock(b.split("{T}").map(str::to_owned).collect());
    bodies.iter().map(cut).collect()
});

// Whether `line` is one of the stub's own lines, its `<...>` not filled in, byte for byte. A heading is none: a section stands under it.
#[must_use]
pub(super) fn unfilled_line(line: &str) -> bool {
    static LINES: LazyLock<std::collections::BTreeSet<String>> = LazyLock::new(|| {
        let wordings = wordings();
        let lines = wordings.iter().flat_map(|w| w.lines());
        lines
            .filter(|l| l.contains('<') && !l.starts_with('#'))
            .map(str::to_owned)
            .collect()
    });
    LINES.contains(line)
}

// `plan` without the task's unfilled stub: `Ok(None)` where the plan holds no section of it, `Err` where what it holds is not the stub
// alone (filled in, or more than the template under the task's headings). THE ONE COPY: `make task-withdraw` removes a stub by it, and the
// tick of a task built inside another task's section ([`crate::plan::built_inside`]) asks it and removes one by it; here, beside [`stubs`],
// since the plan crate cannot read the crates that ask it.
//
// # Errors
// `Err(())` where the task's section is not its unfilled stub alone.
#[expect(
    clippy::result_unit_err,
    reason = "the one answer its callers read is whether the section is the stub alone; there is nothing more to say"
)]
pub fn without_stub(plan: &str, task: &str) -> Result<Option<String>, ()> {
    let heading = l7r_text::regex::build(&format!(
        r"(?m)^#{{2,6}} (?:[ST][0-9]+[a-z]?, )*{}\b",
        fancy_regex::escape(task)
    ))
    .unwrap_or_else(|e| unreachable!("{e}"));
    let headed = |text: &str| heading.is_match(text).unwrap_or(false);
    if !headed(plan) {
        return Ok(None);
    }
    // the filing checklist and the question lists as filed go with the stub they were written after
    let plan = super::checklist::without_filed(plan, task);
    let plan = &super::questions::without_filed(&plan, task);
    // each wording a stub may stand in, removed only where it is found byte for byte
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
    use super::{bare, stub_block, stubs, without_stub, PERFORMANCE_WAS, TEMPLATE};

    // Would catch a change of the template, or a move that rewrites every path it finds, changing a wording that older stubs hold, which
    // orphans them (S1517). RED HERE: leave these figures, and keep the words as they were beside the new ones; a wording added at the
    // end adds its own figure.
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn an_older_wording_is_never_changed() {
        let held = stubs("T07").map(|s| s.len());
        let pinned = [
            3777, 2468, 3758, 2449, 3126, 2103, 3051, 2028, 3276, 1967, 1977, 2478, 3709, 2434,
            3690, 2415, 3110, 2095, 3035, 2020, 2013, 2514,
        ];
        assert_eq!(held[2..], pinned);
    }

    // Would catch a stub's block told apart by the cut wordings where the wording written for the task holds it, or the other way.
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn a_block_is_a_stub_s_exactly_where_a_wording_written_for_its_task_holds_it() {
        let held = |task: &str, block: &str| {
            let stubs = stubs(task);
            let mut theirs = stubs.iter().flat_map(|s| l7r_os::plan_text::blocks(s));
            theirs.any(|(key, body, _)| key != "preamble" && bare(&body) == bare(block))
        };
        let mut asked = 0;
        for stub in stubs("S15") {
            for (_, body, _) in l7r_os::plan_text::blocks(&stub) {
                let end = bare(&body);
                let cut = end.replacen(' ', "", 1);
                let changed = [
                    body.clone(),
                    format!("{end} more"),
                    cut,
                    body.replace("S15", "S151"),
                    body.replacen("S15", "S1", 1),
                    body.replacen('<', "", 1),
                ];
                for block in &changed {
                    for task in ["S15", "S1", "S151"] {
                        let want = held(task, block);
                        assert_eq!(stub_block(task, block), want);
                        asked += usize::from(want);
                    }
                }
            }
        }
        assert!(asked > 0);
    }

    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn a_stub_s_blocks_are_the_template_s_with_the_id_filled() {
        let [_, now, perf, plain, cited_perf, cited, before_perf, before, was_perf, was_plain, ..] =
            stubs("T07");
        // a stub filed while the seven questions were asked, and its checklist, are stubs still, and the section written now names their list
        assert_eq!(now, TEMPLATE.replace("{T}", "T07"));
        assert!(now.contains("the questions of docs/process/question-lists/speed-ups.md below"));
        assert!(!now.contains("performance-checklist") && !now.contains("question 7"));
        assert!(plain.contains("docs/process/performance-checklist.md below"));
        assert!(plain.contains("; checklist question 7, 451 T320)>"));
        assert_eq!(without_stub(&perf, "T07"), Ok(Some(String::new())));
        // item 12 names the file that holds its rule, and a stub that names the older rule is a stub still
        assert!(plain.contains("restate the claim (docs/process/feature-work/part-2.md)>"));
        assert_eq!(plain.replace(super::RULE, super::RULE_WAS), cited);
        assert_eq!(perf.replace(super::RULE, super::RULE_WAS), cited_perf);
        assert!(stub_block(
            "T07",
            &cited[cited.find("### T07 Approach").unwrap()..]
        ));
        assert_eq!(without_stub(&cited_perf, "T07"), Ok(Some(String::new())));
        // the decision's line and checklist question 7, and the stubs without them stubs still
        assert!(plain.contains("**Decided by a measurement?**") && !before.contains("Decided by"));
        assert!(perf.contains("7. **What was decided") && !before_perf.contains("7. **What"));
        assert_eq!(before.replace(super::FASTER, super::FASTER_WAS), was_plain);
        // Asserts PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf.
        // the prompt says that a measurement task counts, and a stub without those words is a stub still
        let prompt = "(a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task";
        assert!(plain.contains(prompt), "{plain}");
        let was = "the builders' loop faster), and for an engine-speed task";
        assert!(was_plain.contains(was) && !plain.contains(was));
        assert_eq!(was_plain.replace(super::FASTER_WAS, super::FASTER), before);
        assert_eq!(
            before.clone()
                + &super::DECIDED
                    .replace(super::NAMED, super::NAMED_WAS)
                    .replace(super::SAVED, super::SAVED_WAS),
            cited
        );
        let checklist_before = PERFORMANCE_WAS
            .replace(super::QUESTION_7, "")
            .replace("{T}", "T07");
        assert_eq!(was_perf, format!("{was_plain}{checklist_before}"));
        assert_eq!(before_perf, format!("{before}{checklist_before}"));
        // an older section's blocks and its unfilled checklist without question 7 are stubs still
        let old_checklist = &before_perf[before_perf.find("### T07 Performance").unwrap()..];
        assert!(stub_block("T07", old_checklist));
        let approach = "### T07 Approach (checklist part A)";
        let old_block = &was_plain[was_plain.find(approach).unwrap()..];
        assert!(
            stub_block("T07", old_block) && old_block != &plain[plain.find(approach).unwrap()..]
        );
        // the guard's copy of the first heading's title is this template's
        let first = format!("### T07 {}\n", l7r_os::plan_text::STUB_TITLE);
        assert!(now.starts_with(&first), "{now}");
        assert_eq!(
            perf,
            format!("{plain}{}", PERFORMANCE_WAS.replace("{T}", "T07"))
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
        // the tick's archive marker on its tail is no writing; among its words, or on a filled block, it is no stub
        let marker = "<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->\n";
        assert!(stub_block("T07", &format!("{block}\n{marker}\n\n")));
        let filled = block.replace("<the place as it should be>", "the wells drawn");
        assert!(!stub_block("T07", &format!("{filled}\n{marker}")));
        let amid = block.replacen('\n', &format!("\n{marker}"), 1);
        assert!(!stub_block("T07", &amid));
    }

    // The two lines as the stubs filed before 2026-12-08 hold them, copied from 476 T74 and F452.T18 with their paths in two pieces. Would
    // catch such a stub taken for a section somebody wrote (S1517).
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn a_stub_filed_before_the_documents_moved_is_a_stub() {
        let decided = concat!("in docs/", "process-decisions.md or dev/", "audits/<slug>.md, naming each results file the task saved under dev/", "measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>\n");
        let faster = concat!("measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/", "performance-checklist.md below");
        let first = concat!(
            "the builders' loop faster), and for an engine-speed task its answers to docs/",
            "performance-checklist.md below"
        );
        let all = stubs("T07");
        let filed = all.iter().find(|s| s.ends_with(decided)).unwrap();
        assert!(filed.contains(faster));
        assert_eq!(without_stub(filed, "T07"), Ok(Some(String::new())));
        assert!(all[14..].iter().any(|s| s.contains(first)));
    }

    // Would catch a section filed with no question on what the work leaves out, and a stub filed before the question taken for a section
    // somebody wrote.
    // Asserts PLAN_LINTED_BEFORE_REVIEW.left_out_said.
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn a_section_asks_what_the_work_leaves_out_and_a_stub_without_the_question_is_one_still() {
        let all = stubs("T07");
        for line in ["[kind: fix/tooling] a check", "[kind: local/map] a well"] {
            let now = super::section_for(&format!("- [ ] T07 {line}")).replace("{T}", "T07");
            assert_eq!(now.matches(super::LEFT_OUT).count(), 1);
            assert!(super::unfilled_line(super::LEFT_OUT.trim_end()));
            let was = now.replace(super::LEFT_OUT, "");
            assert!(all[22..].contains(&was));
            assert_eq!(without_stub(&was, "T07"), Ok(Some(String::new())));
        }
        assert!(all[2..].iter().all(|s| !s.contains("**Left as it is?**")));
    }

    // A tooling task is asked four questions and a map or untagged one all twelve, nothing else of the section differing, and both are
    // stubs `make task-withdraw` takes back.
    // Asserts TASK_APPROACH_ANSWERED.checklist_by_domain.
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn a_tooling_task_s_section_asks_four_questions_and_is_a_stub_too() {
        let numbered = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
                .map(|l| l.split('.').next().unwrap().to_owned())
                .collect()
        };
        let tooling = super::section_for("- [ ] T07 [kind: mechanism/tooling] a check");
        assert_eq!(numbered(&tooling), ["1", "3", "9", "12"]);
        for other in ["- [ ] T07 [kind: local/map] a well", "- [ ] T07 untagged"] {
            assert_eq!(super::section_for(other), TEMPLATE);
        }
        let bare = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| !l.starts_with(|c: char| c.is_ascii_digit()))
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(bare(&tooling), bare(TEMPLATE));
        let filed = tooling.replace("{T}", "T07");
        assert_eq!(without_stub(&filed, "T07"), Ok(Some(String::new())));
        let was = &stubs("T07")[11];
        assert_eq!(numbered(was), ["1", "3", "9", "12"]);
        assert_ne!(*was, filed);
        let timed = format!("{was}{}", PERFORMANCE_WAS.replace("{T}", "T07"));
        assert_eq!(without_stub(&timed, "T07"), Ok(Some(String::new())));
        assert!(stub_block(
            "T07",
            &filed[filed.find("### T07 Approach").unwrap()..]
        ));
    }

    // The one stub test, which `make task-withdraw` and the tick of a task built inside another both ask.
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    #[test]
    fn a_plan_without_a_stub_is_the_plan_with_the_template_alone_removed() {
        let [_, plain, perf, ..] = stubs("T07");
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
