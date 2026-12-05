//! A FIX-UP CLAIMS NO TASK CLOSED (468 T154): a fix-up's commit ticks nothing - its tasks are the batch's, ticked by the batch's
//! landing - so a message saying `closes <feature> T<n>` claims a tick no step makes. lane-125's fix-up 48c4a2da2d wrote `closes
//! 472 T36's warning`, and T36 stayed open on staging and develop until the tier review's f182 (468 T112) asked it by hand. A
//! decision: the claim is refused, not ticked - a fix-up's tree holds the batch's tasks, not the one it names, and the session that
//! briefed it ticks what it truly finished; refusing is the algorithmically easier route and loses no work.

/// The `close`, `closes` or `closed` words of `message` followed by a task (`T<n>`, a feature before it or not), each as written
/// up to the task's id, the verb trimmed of the punctuation around it, in order.
pub(super) fn claimed(message: &str) -> Vec<String> {
    let words: Vec<&str> = message.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, raw) in words.iter().enumerate() {
        // `(closes`, `Closes:` and `closes,` are the verb too (review f224)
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

/// The task id `word` opens with (`T36` of `T36's`), where it is one: `T`, digits, then no letter or digit.
fn task(word: &str) -> Option<&str> {
    let digits = word.strip_prefix('T')?;
    let n = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let rest = &digits[n..];
    (n > 0 && !rest.starts_with(|c: char| c.is_ascii_alphanumeric())).then(|| &word[..=n])
}

/// The refusal of a fix-up whose `message` claims a task closed, its re-run `again`; none where it claims none.
pub(super) fn refusal(message: &str, at: &str, again: &str) -> Option<String> {
    let claims = claimed(message);
    let first = claims.first()?;
    Some(format!("hand-in: refused - nothing done, the work left in {at} uncommitted: a fix-up ticks no task, and its message says `{first}` (468 T154: lane-125's fix-up said `closes 472 T36's warning` and T36 stayed open until a tier review asked it). Say what it mends without the claim; a task it does finish is the session's to tick - name it in the report's FOR THE SESSION. Then run it again with the claim dropped: {again}\n"))
}
