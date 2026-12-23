//! La lecture des codes : quels espaces on enlève, quels chiffres on accepte.

/// Les espaces enlevés autour d'un code collé : ceux d'ECMAScript (`WhiteSpace` et `LineTerminator`).
///
/// Ce n'est pas `char::is_whitespace` : U+FEFF (marque d'ordre des octets) est enlevé, U+0085 est gardé.
#[must_use]
const fn is_code_space(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

/// `text` sans les espaces de [`is_code_space`] au début et à la fin.
#[must_use]
pub fn trim_code(text: &str) -> &str {
    text.trim_matches(is_code_space)
}

/// Vrai si `text` n'a que des chiffres ASCII (pas les chiffres arabes ni les autres) et au moins un.
#[must_use]
pub fn is_ascii_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{is_ascii_digits, trim_code as trim};

    #[test]
    fn trims_code_spaces() {
        assert_eq!(trim(" \t\u{FEFF}code\u{3000}\n"), "code");
        assert_eq!(trim("\u{0085}code"), "\u{0085}code");
    }

    #[test]
    fn digits_are_ascii_only() {
        assert!(is_ascii_digits("0123"));
        assert!(!is_ascii_digits(""));
        assert!(!is_ascii_digits("١٢"));
        assert!(!is_ascii_digits("+1"));
    }
}
