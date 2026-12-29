// WHAT ENDS A HOLD BY ITSELF: the words of `make pool-hold ON=` and of an entry's `"on"`, read here and judged by the queue
// (`karo_queue::builder_queue::hold_on`), which reads the questions, the lane's log and the features.
//
// ```text
// GM:Q<n>   until the GM answers that question (make gm-question prints its row)
// lane:<id>      until that lane batch, or that repair's batch, lands
// tools:<commit> until the shared tools are built with that commit (one `staging` or `develop` holds)
// F<n>           until feature <n> closes
// run            until no run list stands (make pool-run)
// pause          until the pool's pause is over (make pool-pause), one a standing run list lifted counting as not over yet
// filings        until make pool-hold FILINGS=off
// price          until a feature is within its price again: the lane's runner alone sets it, and takes it off
// session        the session's own work: no event ends it, make pool-hold CLEAR=1 does
// ```

use std::path::Path;

// The run list, the pause and the hold on filing, which hold each task filed under them.
pub const RUN: &str = "run";
pub const PAUSE: &str = "pause";
pub const FILINGS: &str = "filings";

// The session's own work, held from every builder.
pub const SESSION: &str = "session";

// The stop of a feature past its price (`lane_dispatch`'s `priced.rs`).
// PROCESS: WORK_PRICED_BEFORE_START.stop_past_price
pub const PRICE: &str = "price";

// One word of `ON=`, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    // The GM's open question, by its id.
    Gm(String),
    // A lane batch or repair.
    Lane(String),
    // The shared tools built with a commit, by its hash.
    Tools(String),
    // A feature, by its number.
    Feature(String),
    Run,
    Pause,
    Filings,
    Price,
    Session,
}

// Whether `id` is the id of a question of the GM's list: `Q7`, or `449#8` of one asked before the list stood.
#[must_use]
pub fn question(id: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    id.strip_prefix('Q').is_some_and(digits)
        || id
            .split_once('#')
            .is_some_and(|(f, r)| karo_text::names::is_key(f) && digits(r))
}

// The condition `word` names; none for any other word.
#[must_use]
pub fn read(word: &str) -> Option<Cond> {
    match word {
        SESSION => return Some(Cond::Session),
        RUN => return Some(Cond::Run),
        PAUSE => return Some(Cond::Pause),
        FILINGS => return Some(Cond::Filings),
        PRICE => return Some(Cond::Price),
        _ => {}
    }
    if let Some(id) = word.strip_prefix("GM:") {
        return question(id).then(|| Cond::Gm(id.to_owned()));
    }
    if let Some(id) = word.strip_prefix("lane:") {
        return (!id.is_empty()).then(|| Cond::Lane(id.to_owned()));
    }
    if let Some(sha) = word.strip_prefix("tools:") {
        // a word that is no hash would be read as a branch, which moves
        let hash = sha.len() >= 7 && sha.bytes().all(|b| b.is_ascii_hexdigit());
        return hash.then(|| Cond::Tools(sha.to_owned()));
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
            return Err(format!("ON={w} is no condition - give GM:Q<n>, lane:<batch|repair>, tools:<commit> (until the shared tools are built with it), F<n> (until that feature closes), run, pause or filings (until the run list, the pause or FILINGS=on ends) or session"));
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
    let key = karo_text::names::key_of(word);
    let rest = word.get(key.len()..)?;
    (!key.is_empty() && (rest.is_empty() || rest.starts_with('-'))).then_some(key)
}

// What holds the filings under a git common directory: whether a run list, a pause and a hold on filing stand.
#[derive(Debug, Clone, Copy)]
pub struct Filing {
    run: bool,
    pause: bool,
    filings: bool,
}

impl Filing {
    #[must_use]
    pub fn of(common: &Path) -> Self {
        let run = super::run::list(common);
        Self {
            // `make pool-run CLEAR=1` puts back the pause its list lifted
            pause: super::paused(common).is_some()
                || run.as_ref().is_some_and(|r| r.lifted.is_some()),
            run: run.is_some(),
            filings: super::filings(common).is_some(),
        }
    }

    // Whether what `c` names still stands; none for a condition another record answers.
    #[must_use]
    pub const fn holds(&self, c: &Cond) -> Option<bool> {
        match c {
            Cond::Run => Some(self.run),
            Cond::Pause => Some(self.pause),
            Cond::Filings => Some(self.filings),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
