// A fix-up claims no task closed. Its commit ticks nothing, since its tasks are the batch's, each ticked by its own hand-in, so a
// message saying `closes <feature> T<n>` claims a tick no step makes, and the task would stay open unnoticed. A decision: the claim
// is refused and not ticked, the easier route. A fix-up's tree does not hold the task it names, and the session that briefed it
// ticks what it truly finished.

// The `close`, `closes` or `closed` words of `message` followed by a task (`T<n>`, a feature before it or not), each as written
// up to the task's id, the verb trimmed of the punctuation around it, in order.
pub(super) fn claimed(message: &str) -> Vec<String> {
    let words: Vec<&str> = message.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, raw) in words.iter().enumerate() {
        // `(closes`, `Closes:` and `closes,` are the verb too
        let word = raw.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if !matches!(
            word.to_ascii_lowercase().as_str(),
            "close" | "closes" | "closed"
        ) {
            continue;
        }
        let next = words.get(i + 1).copied().unwrap_or_default();
        let task = if task(next).is_some() {
            task(next).map(|t| format!("{word} {t}"))
        } else if next.starts_with(|c: char| c.is_ascii_digit()) {
            let after = words.get(i + 2).copied().unwrap_or_default();
            task(after).map(|t| format!("{word} {next} {t}"))
        } else {
            None
        };
        out.extend(task);
    }
    out
}

// The task id `word` opens with (`T36` of `T36's`), where it is one: `T`, digits, then no letter or digit.
fn task(word: &str) -> Option<&str> {
    let digits = word.strip_prefix(['T', 'S'])?;
    let n = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let rest = &digits[n..];
    (n > 0 && !rest.starts_with(|c: char| c.is_ascii_alphanumeric())).then(|| &word[..=n])
}

// The refusal of a fix-up whose `message` claims a task closed, its re-run `again`; none where it claims none.
pub fn refusal(message: &str, at: &str, again: &str) -> Option<String> {
    let claims = claimed(message);
    let first = claims.first()?;
    Some(format!("hand-in: refused - nothing done, the work left in {at} uncommitted: a fix-up ticks no task, and its message says `{first}` (468 T154: lane-125's fix-up said `closes 472 T36's warning` and T36 stayed open until a tier review asked it). Say what it mends without the claim; a task it does finish is the session's to tick - name it in the report's FOR THE SESSION. Then run it again with the claim dropped: {again}\n"))
}
