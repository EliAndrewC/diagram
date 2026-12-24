// A task section's own decisions in the plan review's bundle: in a task section that writes its own decisions `T369-D1`, a bare `D1` is the
// section's, not the spec's, so the bundle carries no spec text for it; the spec's are cited there as `spec D5`, `plan D5`, `the plan's D6`
// or `451 D7`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use super::super::sections::{leading_tasks, re, task_sections};
use super::{named, read, ID, NAMED, QUALIFIED, RUN_ON};

// A heading line of a block, its title group 1: the task a block stands in is the one its heading leads with.
static BLOCK_HEAD: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,4}\s+(.*)$"));
// A decision a block defines with its task's label, `- **T306-D2. ...**` or `### T306-D2 - ...`, the task group 1.
static LABEL_DEFINED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*(?:#{2,4} |- \*\*|\*\*)([ST]\d+[a-z]?)-D\d+[a-z]?\b"));
// A bare decision id, which `section_ids_out` takes out of a labeled task section's text.
static BARE_DECISION: LazyLock<Regex> = LazyLock::new(|| re(r"\bD\d+[a-z]?\b"));
// A run of decisions named as the spec's in so many words, `spec D5`, `plan D5, D6`, `plan.md D7`: kept in a labeled task section, where a
// bare one is the section's own.
static SPEC_RUN: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?<![\w.-])(?:spec|plan)(?:\.md)?\s+{ID}\b{RUN_ON}"
    ))
});
// The possessives that name a task section's own decisions, not the spec's: "the section's D4" in a labeled section.
const SECTION_NAMES: [&str; 3] = ["section", "task", "block"];

// The tasks in whose sections a block stands, where those sections label their decisions `T<n>-D<k>`: each task a heading of `body` leads
// with (`leading_tasks`: a bundle's heading names several), where the block itself or that task's section in `sections` (the plan's) holds
// such a label. Empty for a block of no task's section and for a section labeling none - an older feature's task section, which defines and
// cites the plan's own decisions bare.
pub(super) fn labeled_owners(sections: &BTreeMap<String, String>, body: &str) -> Vec<String> {
    let mut owners: Vec<String> = Vec::new();
    for head in BLOCK_HEAD.captures_iter(body).map_while(Result::ok) {
        for task in leading_tasks(head[1].trim()) {
            let label = format!("{task}-D");
            let labeled = |text: &str| {
                text.match_indices(&label).any(|(at, _)| {
                    text[at + label.len()..].starts_with(|c: char| c.is_ascii_digit())
                        && !text[..at].ends_with(|c: char| c.is_ascii_alphanumeric())
                })
            };
            if !owners.iter().any(|o| o == task)
                && (labeled(body) || sections.get(task).is_some_and(|s| labeled(s)))
            {
                owners.push(task.to_owned());
            }
        }
    }
    owners
}

// The tasks whose section `body` is a block of: each task a heading of it leads with, and each task a decision it defines is labeled with
// (`- **T306-D2. ...**`). A `T<n>-D<k>` label of one of these is the block's own; another task's is that task's.
pub(super) fn own_tasks(body: &str) -> BTreeSet<String> {
    let mut own: BTreeSet<String> = BLOCK_HEAD
        .captures_iter(body)
        .map_while(Result::ok)
        .flat_map(|h| {
            leading_tasks(h[1].trim())
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    own.extend(
        LABEL_DEFINED
            .captures_iter(body)
            .map_while(Result::ok)
            .map(|c| c[1].to_owned()),
    );
    own
}

// Each block of `under`: the labeled task sections it stands in, by the feature's plan.md (`labeled_owners`), and the decisions its task
// sections write for themselves there (`pattern`, the bundle's `SECTION_DECISION`): a bare one is its section's own wherever in the section
// the block stands, an Approach block's D1 its section's other block's.
pub(super) fn owners_of(
    spec_dir: &Path,
    under: &[(String, String)],
    pattern: &Regex,
) -> Vec<(Vec<String>, BTreeSet<String>)> {
    let sections = task_sections(&read(&spec_dir.join("plan.md")));
    under
        .iter()
        .map(|(_, body)| {
            let mut defined = BTreeSet::new();
            for head in BLOCK_HEAD.captures_iter(body).map_while(Result::ok) {
                for task in leading_tasks(head[1].trim()) {
                    let section = sections.get(task).map_or("", String::as_str);
                    defined.extend(
                        pattern
                            .captures_iter(section)
                            .map_while(Result::ok)
                            .map(|c| c[1].to_owned()),
                    );
                }
            }
            (labeled_owners(&sections, body), defined)
        })
        .collect()
}

// Each block of `under` with its text as this feature's ids read it, the amendment it answers read from those alone: another feature's "449
// FR-023" answers no amendment of this one, nor does a labeled section's own bare D1.
pub(super) fn ours(
    feature: &str,
    under: &[(String, String)],
    owners: &[(Vec<String>, BTreeSet<String>)],
) -> Vec<(String, String)> {
    let own_no: String = feature.chars().take(3).collect();
    under
        .iter()
        .zip(owners)
        .map(|((k, b), (owned, _))| (k.clone(), named(b, &own_no, owned).bare))
        .collect()
}

// Whether `word` is a task's name, `t295` or `t12a`, lowercased (`named`'s possessive rule reads it too). Its possessive decision in a
// labeled section is that task's own, `T295's D3` its `T295-D3`, never the spec's.
pub(super) fn is_task(word: &str) -> bool {
    let digits = word.strip_prefix(['t', 's']).unwrap_or("");
    let digits = digits
        .strip_suffix(|c: char| c.is_ascii_lowercase())
        .unwrap_or(digits);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

// `text` (its ranges written out) with each bare decision id taken out, for a block of a labeled task section (`labeled_owners` names it),
// whose bare "(D1)" is its own T369-D1. Kept, to be read as anywhere else: a run named as the spec's (`spec D5`, `plan D5, D6`), one a
// feature number names (`451 D7`, or with a task's possessive `451 T183's D10`, which `QUALIFIED` reads), and one a possessive names (`the
// plan's D6`, `house style's D11`, a task's `T295's D3`) - except the section's own possessives, `the section's D4`. A requirement (`FR-`,
// `SC-`) is always the spec's and never taken out.
pub(super) fn section_ids_out(text: &str) -> String {
    let spans = |pattern: &Regex| -> Vec<(usize, usize)> {
        pattern
            .find_iter(text)
            .map_while(Result::ok)
            .map(|m| (m.start(), m.end()))
            .collect()
    };
    let mut kept = spans(&SPEC_RUN);
    // A feature's number before a task's possessive, `451 T183's D10`, names that task's own decision, which the bundle reads from that
    // task's section.
    kept.extend(spans(&QUALIFIED));
    kept.extend(
        NAMED
            .captures_iter(text)
            .map_while(Result::ok)
            .filter(|c| {
                let word = c[2].to_lowercase();
                !SECTION_NAMES.contains(&word.as_str())
            })
            .filter_map(|c| c.get(0).map(|m| (m.start(), m.end()))),
    );
    BARE_DECISION
        .replace_all(text, |c: &Captures<'_>| {
            let at = c.get(0).map_or(0, |m| m.start());
            if kept.iter().any(|&(a, b)| a <= at && at < b) {
                c[0].to_owned()
            } else {
                String::new()
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests;
