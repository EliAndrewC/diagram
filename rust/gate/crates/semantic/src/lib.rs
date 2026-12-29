// The research search. A text search finds a term and misses the same idea in other words or in another language, so a question is answered
// by meaning as well: each passage of the record's pages and of the archive's texts is a BGE-M3 vector, and a question finds the passages
// nearest it. [`search`] runs both searches in one call, because each finds sources the other misses.
//
// [`text`] reads a page and cuts it into passages, [`corpus`] lists the files by shard, [`index`] builds, finds and commits, [`npz`] is a
// shard's file, [`lag`] says what the index lacks and adds what is archived, [`embed`] gets the vectors from the `l7r-embed` program, [`rank`] orders by similarity, and [`cli`] holds the command
// lines.

pub mod cli;
pub mod corpus;
pub mod embed;
pub mod index;
pub mod lag;
pub mod npz;
pub mod rank;
pub mod search;
pub mod text;

pub use karo_gate_core::Reply;

// What failed, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

// In order: the model's name in each passage's fingerprint, its folder under the index, its vectors' length, the index's folder in the
// archive's working copy, and the downloaded model's folder beside that working copy.
pub const MODEL: &str = "Xenova/bge-m3-int8";
pub const MODEL_DIR: &str = "bge-m3-int8";
pub const DIM: usize = 1024;
pub const INDEX_DIR: &str = "semantic-index";
pub const CACHE: &str = "model-cache";
// About 150 words of English; Chinese and Japanese are cut at the same length. Passages of 1,800 characters were embedded at the same
// number of characters a second, so longer ones save no time.
pub const PASSAGE_CHARS: usize = 900;
pub const RECORD_SHARD: i64 = 100;
pub const QUESTIONS: &str = "research/questions";

// Where the index lives in the archive's working copy `archive_dir`.
#[must_use]
pub fn index_dir(archive_dir: &std::path::Path) -> std::path::PathBuf {
    archive_dir.join(INDEX_DIR).join(MODEL_DIR)
}

// How many of `len` items the first `k` are; a negative `k` leaves that many off the end.
#[must_use]
pub fn head(len: usize, k: i64) -> usize {
    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
    let n = if k < 0 {
        (len_i + k).max(0)
    } else {
        k.min(len_i)
    };
    usize::try_from(n).unwrap_or(0)
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
pub(crate) mod testkit;

#[cfg(test)]
mod tests;
