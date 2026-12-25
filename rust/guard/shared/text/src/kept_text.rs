// What a file's text parsed to, kept for the text it came from. A settings file or a registry is asked many times in one step of a tool,
// by readers that are each handed a path alone, and it seldom changes between two of them.
//
// The whole text is the key and the caller reads the file at every call, so a change is seen at once and no kept value can go stale.
// Comparing two texts costs far less than parsing one.

use std::cell::RefCell;
use std::sync::Arc;

// The last text parsed and what it gave: a reader keeps one a thread, in a `thread_local`.
pub type Last<T> = RefCell<Option<(String, Arc<T>)>>;

// What `text` parses to: the value `last` keeps where it is the same text, else what `parse` gives, kept in its place. None, and
// nothing new kept, where it does not parse.
pub fn kept<T>(
    last: &Last<T>,
    text: String,
    parse: impl FnOnce(&str) -> Option<T>,
) -> Option<Arc<T>> {
    if let Some((_, value)) = last.borrow().as_ref().filter(|(was, _)| *was == text) {
        return Some(Arc::clone(value));
    }
    let value = Arc::new(parse(&text)?);
    *last.borrow_mut() = Some((text, Arc::clone(&value)));
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a text parsed again while it is unchanged, a kept value that answers for another text, and one lost to a text that does
    // not parse.
    #[test]
    fn a_text_is_parsed_once_and_answers_for_itself_alone() {
        let last: Last<u32> = Last::default();
        let read = |text: &str| kept(&last, text.to_owned(), |t| t.parse().ok());
        let one = read("1").unwrap();
        assert!(Arc::ptr_eq(&one, &read("1").unwrap()));
        assert_eq!(read("x"), None);
        assert!(Arc::ptr_eq(&one, &read("1").unwrap()));
        assert_eq!(read("2").as_deref(), Some(&2));
        assert_eq!(read("1").as_deref(), Some(&1));
    }
}
