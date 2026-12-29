// A quiz run recorded: each agent's token counts, read off its transcript as `make review-cost` reads one
// (`karo_records::ledger::cost`), and the grades counted by reader - the run's `tokens.tsv` and `summary.md`.

use std::fmt::Write as _;
use std::path::Path;

use karo_records::ledger::cost::{cost, read_segments, transcript, Cost};

use super::form::{scenarios, Question, GRADES};
use super::Reader;

// The recorded counts: each role with its agent and cost, and the TSV written.
pub(super) struct Tokens {
    pub rows: Vec<(String, String, Cost)>,
    pub tsv: String,
}

// `AGENTS=`'s `<role>=<agent id>` pairs read and each agent's transcript summed: every reader of the run and the grader required,
// the writer taken where named.
pub(super) fn tokens(
    agents: &str,
    readers: &[Reader],
    transcripts: &Path,
) -> Result<Tokens, String> {
    let mut roles: Vec<&str> = vec!["writer"];
    roles.extend(readers.iter().map(|r| r.word()));
    roles.push("grader");
    let mut named: Vec<(&str, &str)> = Vec::new();
    for pair in agents.split_whitespace() {
        let Some((role, id)) = pair
            .split_once('=')
            .filter(|(r, id)| roles.contains(r) && !id.is_empty())
        else {
            return Err(format!(
                "AGENTS= names \"{pair}\" - each is <role>=<agent id>, a role one of {}",
                roles.join(", ")
            ));
        };
        named.push((role, id));
    }
    let missing: Vec<&str> = roles[1..]
        .iter()
        .filter(|r| !named.iter().any(|(n, _)| n == *r))
        .copied()
        .collect();
    if !missing.is_empty() {
        return Err(format!("AGENTS= names no agent for {} - each dispatch's token counts are the run's record (spec SC-017)", missing.join(", ")));
    }
    let mut out = Tokens {
        rows: Vec::new(),
        tsv: "role\tagent\tcalls\tinput\tcache_read\tcache_write\toutput\ttotal\twall_s\n"
            .to_owned(),
    };
    for role in roles {
        let Some((_, id)) = named.iter().find(|(n, _)| *n == role) else {
            continue;
        };
        let path = transcript(id, transcripts).ok_or_else(|| {
            format!(
                "no transcript for the {role}'s agent {id} under {}",
                transcripts.display()
            )
        })?;
        let parts = read_segments(&path)?;
        let all: Vec<String> = parts.concat();
        let c = cost(&all)?;
        let _ = writeln!(
            out.tsv,
            "{role}\t{id}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.calls,
            c.input,
            c.cache_read,
            c.cache_write,
            c.output,
            c.input + c.output,
            c.wall_s
        );
        out.rows.push((role.to_owned(), (*id).to_owned(), c));
    }
    Ok(out)
}

// The run's `summary.md`: its questions by kind, each reader's grades counted, the bar (PASS where no answer of the blind reader is
// confidently wrong, else the questions that are), then each agent's tokens.
// PROCESS: DECISION_TESTED_BY_BLIND_QUIZ.graded_on_key_alone
pub(super) fn summary(
    ident: &str,
    at: &str,
    (readers, questions): (&[Reader], &[Question]),
    graded: &[Vec<&'static str>],
    tokens: &Tokens,
) -> String {
    let s = scenarios(questions);
    let mut out = format!(
        "# {ident}: the decision quiz, run {}\n\n{} question(s), {s} scenario, {} history. Grades by reader:\n\n| reader | {} |\n|---|{}\n",
        at.rsplit('/').next().unwrap_or(at),
        graded.len(),
        questions.len() - s,
        GRADES.join(" | "),
        "---|".repeat(GRADES.len()),
    );
    for (i, r) in readers.iter().enumerate() {
        let counts: Vec<String> = GRADES
            .iter()
            .map(|g| {
                graded
                    .iter()
                    .filter(|row| row.get(i) == Some(g))
                    .count()
                    .to_string()
            })
            .collect();
        let _ = writeln!(out, "| {} | {} |", r.word(), counts.join(" | "));
    }
    if let Some(i) = readers.iter().position(|r| *r == Reader::Blind) {
        let wrong: Vec<&str> = questions
            .iter()
            .zip(graded)
            .filter(|(_, row)| row.get(i) == Some(&GRADES[2]))
            .map(|(q, _)| q.id.as_str())
            .collect();
        let verdict = if wrong.is_empty() {
            "PASS - none confidently wrong".to_owned()
        } else {
            format!("FAIL - confidently wrong: {}", wrong.join(", "))
        };
        let _ = writeln!(
            out,
            "\nThe bar (spec US8 scenario 4), the reader's answers: {verdict}"
        );
    }
    out.push_str("\nTokens by agent (input counts cache reads and writes; `tokens.tsv` holds each column):\n\n| role | agent | input | output | total |\n|---|---|---|---|---|\n");
    for (role, id, c) in &tokens.rows {
        let _ = writeln!(
            out,
            "| {role} | {id} | {} | {} | {} |",
            c.input,
            c.output,
            c.input + c.output
        );
    }
    out
}
