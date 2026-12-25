// WHAT WAS READ OF THE LAST FEW COMMITS. A commit's id names its content, so what was read of one never goes stale; a filing reads its two
// ends in turn for each feature it moves, and one kept answer was thrown away at every turn. Only a few are kept, since a long-lived
// process (the lane's) would else hold a listing for each commit it ever met.

// How many: the two ends of a filing and the commits it makes of them. It moves cost alone.
// PROCESS: GUESS
pub const KEPT: usize = 4;

// Whether `rev` is a commit named by its whole id, not a branch or a short name that may come to mean another.
#[must_use]
pub fn is_id(rev: &str) -> bool {
    rev.len() >= 40 && rev.bytes().all(|b| b.is_ascii_hexdigit())
}

// At most [`KEPT`] values by their keys, the one asked longest ago first.
pub struct Recent<K, V>(Vec<(K, V)>);

impl<K: PartialEq, V: Clone> Recent<K, V> {
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    // The value of `key`, now the last asked.
    pub fn get(&mut self, key: &K) -> Option<V> {
        let at = self.0.iter().position(|(k, _)| k == key)?;
        let kept = self.0.remove(at);
        let value = kept.1.clone();
        self.0.push(kept);
        Some(value)
    }

    // `value` kept under `key`, in place of what stood there; past [`KEPT`], the one asked longest ago is dropped.
    pub fn put(&mut self, key: K, value: V) {
        self.0.retain(|(k, _)| *k != key);
        self.0.push((key, value));
        if self.0.len() > KEPT {
            self.0.remove(0);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &(K, V)> {
        self.0.iter()
    }
}

impl<K: PartialEq, V: Clone> Default for Recent<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
