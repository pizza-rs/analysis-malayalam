//! Malayalam-specific text normalization.
//!
//! Handles:
//! - Malayalam digits ൦-൯ → ASCII 0-9
//! - Chillu letters normalization (atomic forms → consonant + virama)
//! - Zero-width character removal

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Malayalam-specific normalization filter.
///
/// - Normalizes Malayalam digits ൦-൯ (U+0D66-U+0D6F) to ASCII 0-9
/// - Normalizes atomic chillu letters to consonant + chandrakkala sequences
/// - Removes zero-width characters (U+200B, U+200C, U+200D)
///
/// Chillu normalization maps the following atomic chillu codepoints (U+0D7A-U+0D7E)
/// to their canonical consonant + virama (U+0D4D) sequences:
/// - ൺ (U+0D7A) → ണ + ്
/// - ൻ (U+0D7B) → ന + ്
/// - ർ (U+0D7C) → ര + ്
/// - ൽ (U+0D7D) → ല + ്
/// - ൾ (U+0D7E) → ള + ്
#[derive(Clone, Debug, Default)]
pub struct MalayalamNormalizationFilter;

impl MalayalamNormalizationFilter {
    pub fn new() -> Self {
        Self
    }
}

impl TokenFilter for MalayalamNormalizationFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        let text = token.term.as_ref();
        if text.is_empty() {
            return (false, None);
        }

        let needs_work = text.chars().any(|c| {
            let cp = c as u32;
            (0x0D66..=0x0D6F).contains(&cp) // Malayalam digits
                || (0x0D7A..=0x0D7E).contains(&cp) // Chillu letters
                || (0x200B..=0x200D).contains(&cp) // Zero-width chars
        });

        if !needs_work {
            return (false, None);
        }

        let mut result = String::with_capacity(text.len() + 8); // chillu expansion
        let mut changed = false;

        for c in text.chars() {
            let cp = c as u32;
            match cp {
                // Zero-width space, ZWNJ, ZWJ — remove
                0x200B..=0x200D => {
                    changed = true;
                }
                // Malayalam digits ൦-൯ → ASCII 0-9
                0x0D66..=0x0D6F => {
                    result.push(char::from(b'0' + (cp - 0x0D66) as u8));
                    changed = true;
                }
                // Chillu letters → consonant + virama (chandrakkala U+0D4D)
                0x0D7A => {
                    // ൺ → ണ + ്
                    result.push('\u{0D23}');
                    result.push('\u{0D4D}');
                    changed = true;
                }
                0x0D7B => {
                    // ൻ → ന + ്
                    result.push('\u{0D28}');
                    result.push('\u{0D4D}');
                    changed = true;
                }
                0x0D7C => {
                    // ർ → ര + ്
                    result.push('\u{0D30}');
                    result.push('\u{0D4D}');
                    changed = true;
                }
                0x0D7D => {
                    // ൽ → ല + ്
                    result.push('\u{0D32}');
                    result.push('\u{0D4D}');
                    changed = true;
                }
                0x0D7E => {
                    // ൾ → ള + ്
                    result.push('\u{0D33}');
                    result.push('\u{0D4D}');
                    changed = true;
                }
                _ => {
                    result.push(c);
                }
            }
        }

        if changed {
            token.term = Cow::Owned(result);
        }
        (false, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_token(term: &str) -> Token {
        Token {
            term: Cow::Owned(term.to_string()),
            start_offset: 0,
            end_offset: term.len() as u32,
            position: 0,
        }
    }

    #[test]
    fn test_malayalam_digit_normalization() {
        let filter = MalayalamNormalizationFilter::new();
        let mut token = make_token("൧൨൩");
        filter.filter(&mut token);
        assert_eq!(token.term.as_ref(), "123");
    }

    #[test]
    fn test_chillu_normalization() {
        let filter = MalayalamNormalizationFilter::new();
        // ൻ (atomic chillu n) → ന + ്
        let mut token = make_token("ൻ");
        filter.filter(&mut token);
        assert_eq!(token.term.as_ref(), "ന\u{0D4D}");
    }

    #[test]
    fn test_chillu_in_word() {
        let filter = MalayalamNormalizationFilter::new();
        // അവൻ with atomic chillu → should normalize
        let mut token = make_token("അവൻ"); // ൻ = U+0D7B, not ന + ്
                                           // Wait, "ൻ" is U+0D7B — but standard keyboard often produces ന + ്
                                           // Let's test with explicit chillu:
        let mut token2 = make_token("അവ\u{0D7B}");
        filter.filter(&mut token2);
        assert!(token2.term.as_ref().contains('\u{0D4D}'));
    }

    #[test]
    fn test_zero_width_removal() {
        let filter = MalayalamNormalizationFilter::new();
        let mut token = make_token("മല\u{200D}യാളം");
        filter.filter(&mut token);
        assert_eq!(token.term.as_ref(), "മലയാളം");
    }

    #[test]
    fn test_no_change_plain_malayalam() {
        let filter = MalayalamNormalizationFilter::new();
        let mut token = make_token("മലയാളം");
        filter.filter(&mut token);
        assert_eq!(token.term.as_ref(), "മലയാളം");
    }
}
