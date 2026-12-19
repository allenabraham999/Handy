//! Spotting a transcript in the wrong alphabet. Some models (Parakeet v3)
//! take a language but don't apply it, and on a short clip can write English
//! speech in Cyrillic.

use transcribe_cpp::RunOptions;

/// Silence added to each end of a clip that came out in the wrong alphabet.
/// Speech cut close to its edges is what trips the model.
const RETRY_PADDING_SAMPLES: usize = 16_000 / 2;

/// Languages written only in the Latin alphabet, among those the models that
/// ignore the language support.
const LATIN_LANGUAGES: &[&str] = &[
    "cs", "da", "de", "en", "es", "et", "fi", "fr", "hr", "hu", "it", "lt", "lv", "mt", "nl", "pl",
    "pt", "ro", "sk", "sl", "sv",
];

/// Whether a run's text must be in the Latin alphabet, going by the language
/// it was asked to write. False when the model was left to pick.
pub(super) fn expects_latin(run: &RunOptions) -> bool {
    run.target_language
        .as_deref()
        .or(run.language.as_deref())
        .and_then(|language| language.split(['-', '_']).next())
        .is_some_and(|language| LATIN_LANGUAGES.contains(&language))
}

/// Whether `text` has a word in Cyrillic or Greek, even among Latin ones
/// ("Open код"). A lone letter is a symbol, like "π" or the "μ" in "μm".
pub(super) fn has_cyrillic_or_greek_word(text: &str) -> bool {
    text.split(|c: char| !(c.is_alphabetic() && matches!(c, '\u{0370}'..='\u{052F}')))
        .any(|word| word.chars().nth(1).is_some())
}

/// `pcm` with silence at both ends.
pub(super) fn padded(pcm: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0; pcm.len() + 2 * RETRY_PADDING_SAMPLES];
    out[RETRY_PADDING_SAMPLES..][..pcm.len()].copy_from_slice(pcm);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(language: Option<&str>, target: Option<&str>) -> RunOptions {
        RunOptions {
            language: language.map(str::to_string),
            target_language: target.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn only_a_latin_output_language_expects_latin() {
        assert!(expects_latin(&run(Some("en"), None)));
        assert!(expects_latin(&run(Some("pt-BR"), None)));
        assert!(expects_latin(&run(Some("ru"), Some("en"))));
        assert!(!expects_latin(&run(Some("ru"), None)));
        assert!(!expects_latin(&run(Some("en"), Some("ru"))));
        assert!(!expects_latin(&run(None, None)));
    }

    #[test]
    fn tells_a_wrong_alphabet_from_a_stray_letter() {
        assert!(has_cyrillic_or_greek_word("Опен код."));
        assert!(has_cyrillic_or_greek_word("Open код."));
        assert!(has_cyrillic_or_greek_word("Καλημέρα"));
        assert!(!has_cyrillic_or_greek_word("Open code."));
        assert!(!has_cyrillic_or_greek_word("Déjà vu, π is 5 μm"));
        assert!(!has_cyrillic_or_greek_word("123."));
        assert!(!has_cyrillic_or_greek_word(""));
    }
}
