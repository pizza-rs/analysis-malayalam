//! Malayalam stop word filter.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use hashbrown::HashSet;
use once_cell::sync::Lazy;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Standard Malayalam stop words — pronouns, postpositions, conjunctions, auxiliaries.
static DEFAULT_STOP_WORDS: &[&str] = &[
    // Pronouns
    "ഞാൻ",
    "നീ",
    "അവൻ",
    "അവൾ",
    "അത്",
    "ഞങ്ങൾ",
    "നിങ്ങൾ",
    "അവർ",
    "ഇത്",
    "അവ",
    "ഇവ",
    "താൻ",
    "നാം",
    // Demonstratives & question words
    "എന്ത്",
    "ആര്",
    "എവിടെ",
    "എപ്പോൾ",
    "എങ്ങനെ",
    "എന്തുകൊണ്ട്",
    // Postpositions / case markers
    "ഇൽ",
    "ക്ക്",
    "ഓട്",
    "ൽ",
    "മേൽ",
    "കീഴിൽ",
    "കുറിച്ച്",
    "വഴി",
    "വരെ",
    "പോലെ",
    "അടുത്ത്",
    // Conjunctions & connectors
    "ഒപ്പം",
    "അല്ലെങ്കിൽ",
    "പക്ഷേ",
    "അതിനാൽ",
    "അതുകൊണ്ട്",
    "കാരണം",
    "എങ്കിലും",
    "എന്നിരുന്നാലും",
    "എന്നാൽ",
    // Auxiliaries & copulas
    "ആണ്",
    "ഉണ്ട്",
    "ഇല്ല",
    "അല്ല",
    "ആകുന്നു",
    "ആയിരുന്നു",
    "ആകും",
    "വേണം",
    "കഴിയും",
    // Common verb forms
    "ചെയ്ത്",
    "ചെയ്ത",
    "ചെയ്യുന്ന",
    "വന്ന്",
    "വരുന്ന",
    "പോയി",
    "എന്ന്",
    "എന്ന",
    "ആയ",
    "ആയി",
    // Particles & determiners
    "ഒരു",
    "ആ",
    "ഈ",
    "ഏത്",
    "എല്ലാ",
    "ചില",
    "വളരെ",
    "ഇവിടെ",
    "അവിടെ",
    "ഇപ്പോൾ",
    "അപ്പോൾ",
    "മാത്രം",
    "കൂടി",
    "പോലെ",
    "പോൽ",
    // Numbers & quantifiers
    "എല്ലാവരും",
    "ഓരോ",
    "കുറച്ച്",
    "എത്ര",
    "അത്രയും",
    "ഇത്രയും",
    // Common adverbs
    "വീണ്ടും",
    "ഇനിയും",
    "അങ്ങനെ",
    "ഇങ്ങനെ",
    // Relative & other
    "അവരുടെ",
    "അതിന്റെ",
    "ഇതിന്റെ",
    "കൊണ്ട്",
    "ആയത്",
    "ആയതിനാൽ",
];

static STOP_SET: Lazy<HashSet<&'static str>> =
    Lazy::new(|| DEFAULT_STOP_WORDS.iter().copied().collect());

/// Filters out common Malayalam stop words.
#[derive(Clone, Debug)]
pub struct MalayalamStopFilter {
    custom: Option<HashSet<String>>,
}

impl Default for MalayalamStopFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl MalayalamStopFilter {
    pub fn new() -> Self {
        Self { custom: None }
    }

    /// Create with a custom stop word list.
    pub fn with_words(words: &[&str]) -> Self {
        let set: HashSet<String> = words.iter().map(|w| w.to_string()).collect();
        Self { custom: Some(set) }
    }

    fn is_stop(&self, word: &str) -> bool {
        if let Some(ref custom) = self.custom {
            custom.contains(word)
        } else {
            STOP_SET.contains(word)
        }
    }
}

impl TokenFilter for MalayalamStopFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        (self.is_stop(token.term.as_ref()), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stop_word_detected() {
        let filter = MalayalamStopFilter::new();
        let mut token = Token {
            term: Cow::Borrowed("ഒപ്പം"),
            start_offset: 0,
            end_offset: 0,
            position: 0,
        };
        let (removed, _) = filter.filter(&mut token);
        assert!(removed);
    }

    #[test]
    fn test_non_stop_word() {
        let filter = MalayalamStopFilter::new();
        let mut token = Token {
            term: Cow::Borrowed("സർവകലാശാല"),
            start_offset: 0,
            end_offset: 0,
            position: 0,
        };
        let (removed, _) = filter.filter(&mut token);
        assert!(!removed);
    }
}
