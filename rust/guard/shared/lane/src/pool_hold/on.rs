// WHAT ENDS A HOLD BY ITSELF: the words of `make pool-hold ON=` and of an entry's `"on"`, read here and judged by the queue
// (`l7r_queue::builder_queue::hold_on`), which reads the questions, the lane's log and the features.
//
// ```text
// GM:<f>#<row>   until the GM answers that question (make gm-question prints its row)
// lane:<id>      until that lane batch, or that repair's batch, lands
// F<n>           until feature <n> closes
// session        the session's own work: no event ends it, make pool-hold CLEAR=1 does
// ```

// The session's own work, held from every builder.
pub const SESSION: &str = "session";

// One word of `ON=`, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    // The GM's open question, by its feature and row.
    Gm(String, usize),
    // A lane batch or repair.
    Lane(String),
    // A feature, by its number.
    Feature(String),
    Session,
}

// The condition `word` names; none for any other word.
#[must_use]
pub fn read(word: &str) -> Option<Cond> {
    if word == SESSION {
        return Some(Cond::Session);
    }
    if let Some((f, row)) = word.strip_prefix("GM:").and_then(|r| r.split_once('#')) {
        return Some(Cond::Gm(feature(f)?, row.parse().ok()?));
    }
    if let Some(id) = word.strip_prefix("lane:") {
        return (!id.is_empty()).then(|| Cond::Lane(id.to_owned()));
    }
    feature(word.strip_prefix('F')?).map(Cond::Feature)
}

// `ON=`'s words, split on spaces and commas, none twice.
//
// # Errors
// The first word that is no condition, with the forms.
pub fn parse(words: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for w in words.split([' ', ',']).filter(|w| !w.is_empty()) {
        if read(w).is_none() {
            return Err(format!("ON={w} is no condition - give GM:<f>#<row>, lane:<batch|repair>, F<n> (until that feature closes) or session"));
        }
        if !out.iter().any(|o| o == w) {
            out.push(w.to_owned());
        }
    }
    Ok(out)
}

// The feature's number `word` is (`384`, `384-the-slug`), the name a whole feature is held by; none for any other word.
#[must_use]
pub fn feature(word: &str) -> Option<String> {
    let key = l7r_base::names::key_of(word);
    let rest = word.get(key.len()..)?;
    (!key.is_empty() && (rest.is_empty() || rest.starts_with('-'))).then_some(key)
}

#[cfg(test)]
mod tests;
