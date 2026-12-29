// `--rule "<IDENT>[.<rule>] ..."` (`make process-rule RULES=`): what a citation names, printed without loading the decision's files
// whole. It gives a rule with its reason: the decision's title, the rule's line on its card and what why.md says of it.
//
// Per `<IDENT>.<rule>`, in the order given:
// - the decision's title: a new-layout card's first line, its summary; in the old layout, decision.md's heading without the ident;
// - the card's list item `` - `<rule>`: ``;
// - the why.md item whose bold head names `` `<rule>` `` (a head may name several).
//
// An item is printed with its continuation lines and sub-items: every line indented past its own, to the first blank line. A rule
// that no why.md item names prints its card item and says so, since judging a decision's form is `check process-idents`' work and not
// this command's. A bare `<IDENT>` prints its title alone. The rules are `rules.rs`'s reading of the card, so a name it refuses is no
// rule here either. An unknown ident is refused, and so is a rule that the card does not name, with the rules it does name; an
// old-layout decision names none. The others asked for still print.

use std::path::Path;

use super::{place, rules};
use crate::checks::Outcome;

// The item opening at `lines[at]`, with every following line indented past it, to the first blank line.
fn item(lines: &[&str], at: usize) -> String {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let own = indent(lines[at]);
    let mut out = vec![lines[at]];
    out.extend(
        lines[at + 1..]
            .iter()
            .take_while(|l| !l.trim().is_empty() && indent(l) > own),
    );
    out.join("\n")
}

// why.md's item whose bold head names `` `rule` ``, and its line (1-based).
fn why(text: &str, rule: &str) -> Option<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let named = format!("`{rule}`");
    let at = lines.iter().position(|l| {
        l.trim_start()
            .strip_prefix("- **")
            .and_then(|r| r.split_once("**"))
            .is_some_and(|(head, _)| head.contains(&named))
    })?;
    Some((at + 1, item(&lines, at)))
}

// PROCESS: PROCESS_CITATION_FORM.citation_bare
// One spec's block, or its refusal.
fn expand(root: &Path, spec: &str) -> Result<String, String> {
    let (name, rule) = spec
        .split_once('.')
        .map_or((spec, None), |(n, r)| (n, Some(r)));
    let dir = place(name);
    let upper = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    if name.is_empty() || !name.chars().all(upper) || !root.join(&dir).is_dir() {
        return Err(format!("{spec}: no decision {name} - {dir} does not exist"));
    }
    let read = |file: &str| std::fs::read_to_string(root.join(format!("{dir}{file}")));
    let card = read("CLAUDE.md").ok();
    let title = card.as_deref().map_or_else(
        || {
            let decision = read("decision.md").unwrap_or_default();
            let head = decision
                .lines()
                .find_map(|l| l.strip_prefix("# "))
                .unwrap_or_default();
            head.strip_prefix(&format!("{name}: "))
                .unwrap_or(head)
                .to_owned()
        },
        |c| c.lines().next().unwrap_or_default().to_owned(),
    );
    let Some(rule) = rule else {
        return Ok(format!("{spec} - {title}\n"));
    };
    let known = card
        .as_ref()
        .map(|_| rules::card(root, name, &mut Vec::new()))
        .unwrap_or_default();
    let Some((_, line)) = known.iter().find(|(r, _)| r == rule) else {
        let named = if known.is_empty() {
            let at = if card.is_some() {
                format!("its card, {dir}CLAUDE.md")
            } else {
                format!("an old-layout decision, {dir}decision.md")
            };
            format!("it names none ({at})")
        } else {
            let names: Vec<&str> = known.iter().map(|(r, _)| r.as_str()).collect();
            format!("its rules are {}", names.join(", "))
        };
        return Err(format!("{spec}: no rule of {name} - {named}"));
    };
    let card = card.unwrap_or_default();
    let lines: Vec<&str> = card.lines().collect();
    let mut out = format!(
        "{spec} - {title}\ncard, {dir}CLAUDE.md:{line}:\n{}\n",
        item(&lines, line - 1)
    );
    out += &why(&read("why.md").unwrap_or_default(), rule).map_or_else(
        || format!("why: no bullet of {dir}why.md names `{rule}`\n"),
        |(n, text)| format!("why, {dir}why.md:{n}:\n{text}\n"),
    );
    Ok(out)
}

// `check process-idents --rule "<specs>" [ROOT]`: the specs split on white space and commas.
pub(super) fn run(root: &Path, specs: &str) -> Outcome {
    let specs: Vec<&str> = specs
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();
    if specs.is_empty() {
        return Outcome::usage("usage: karo-gate check process-idents --rule \"IDENT[.rule] ...\" [ROOT] - name at least one\n");
    }
    let (blocks, refused): (Vec<_>, Vec<_>) = specs
        .iter()
        .map(|s| expand(root, s))
        .partition(Result::is_ok);
    let stdout = blocks
        .into_iter()
        .filter_map(Result::ok)
        .collect::<Vec<_>>()
        .join("\n");
    let refused: Vec<String> = refused
        .into_iter()
        .filter_map(Result::err)
        .map(|e| format!("check-process-idents: {e}\n"))
        .collect();
    Outcome {
        stdout,
        stderr: refused.concat(),
        code: i32::from(!refused.is_empty()),
    }
}
