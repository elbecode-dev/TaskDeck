//! The name the program shows: [`APP_NAME`](crate::APP_NAME), or the one the
//! user gave it. Files and commands keep `taskman` either way.

use std::collections::BTreeSet;
use std::sync::{Mutex, RwLock};

use crate::sync::lock;

/// The longest name a user can give the program, in characters.
pub const MAX_LEN: usize = 40;

static CUSTOM: RwLock<Option<&'static str>> = RwLock::new(None);
static INTERNED: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// A name as typed, fit to be shown and written to a launcher entry: one
/// line, single spaces, no control characters, at most [`MAX_LEN`]. Empty
/// means the default name.
pub fn sanitize(raw: &str) -> String {
    let visible: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let joined = visible.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = joined.chars().take(MAX_LEN).collect();
    cut.trim_end().to_string()
}

/// Translations are `&'static str`; a text carrying the user's name is kept
/// once per distinct text for the life of the process.
fn intern(text: String) -> &'static str {
    let mut set = lock(&INTERNED);
    if let Some(known) = set.get(text.as_str()) {
        return known;
    }
    let text: &'static str = Box::leak(text.into_boxed_str());
    set.insert(text);
    text
}

/// Show the program under `name`; an empty one restores the default.
pub fn set_custom(name: &str) {
    let name = sanitize(name);
    let value = (!name.is_empty()).then(|| intern(name));
    *CUSTOM
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = value;
}

fn custom() -> Option<&'static str> {
    *CUSTOM
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The name to show.
pub fn app_name() -> &'static str {
    custom().unwrap_or(crate::APP_NAME)
}

fn replaced(text: &str, name: &str) -> String {
    text.replace(crate::APP_NAME, name)
}

/// A translated text with the user's name where it spells the default one.
pub(crate) fn personalize(text: &'static str) -> &'static str {
    match custom() {
        Some(name) if text.contains(crate::APP_NAME) => intern(replaced(text, name)),
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_name_becomes_one_short_clean_line() {
        assert_eq!(sanitize("  My\tTask\n  Board "), "My Task Board");
        assert_eq!(sanitize(" \u{7} "), "");
        assert_eq!(sanitize(&"ä".repeat(60)).chars().count(), MAX_LEN);
    }

    #[test]
    fn a_text_takes_the_new_name_once() {
        assert_eq!(replaced("Exit TaskDeck", "My TaskDeck"), "Exit My TaskDeck");
        assert!(std::ptr::eq(
            intern("same".to_string()),
            intern("same".to_string())
        ));
    }
}
