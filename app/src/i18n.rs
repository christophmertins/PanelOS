//! The interface language: Slint translates the .slint strings from the
//! catalogues embedded at build time; `t` does the same for the messages the
//! Rust side builds.

use std::sync::atomic::{AtomicBool, Ordering};

include!(concat!(env!("OUT_DIR"), "/translations.rs"));

static GERMAN: AtomicBool = AtomicBool::new(false);

/// Select the language: the one set on the panel, else the system locale,
/// else English. Slint needs an existing window for this, so it is called
/// right after the first one is created.
pub fn init(configured: &str) {
    let lang = pick(configured);
    let german = lang.starts_with("de");
    GERMAN.store(german, Ordering::Relaxed);
    match slint::select_bundled_translation(if german { "de" } else { "en" }) {
        Ok(()) => eprintln!("nspanel-app: interface language: {lang}"),
        Err(error) => eprintln!("nspanel-app: interface language {lang}: {error:?}"),
    }
}

pub fn german() -> bool {
    GERMAN.load(Ordering::Relaxed)
}

pub fn pick(configured: &str) -> String {
    let configured = configured.trim().to_ascii_lowercase();
    if !configured.is_empty() {
        return configured;
    }
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim().to_ascii_lowercase();
            if !value.is_empty() {
                return value;
            }
        }
    }
    "en".into()
}

/// A message the Rust side builds, in the panel's language.
pub fn t(text: &'static str) -> &'static str {
    if GERMAN.load(Ordering::Relaxed) {
        TRANSLATIONS.iter().find(|(key, _)| *key == text).map(|(_, value)| *value).unwrap_or(text)
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_language_wins() {
        assert_eq!(pick("DE"), "de");
        assert_eq!(pick(" en "), "en");
    }

    #[test]
    fn english_without_a_setting() {
        assert_eq!(pick(""), "en");
    }
}
