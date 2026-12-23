//! Le texte du JavaScript : `String.prototype.trim` et la classe `\d` (sans drapeau `u`).

/// Les espaces que `String.prototype.trim` enlève (`WhiteSpace` et `LineTerminator` d'ECMAScript).
///
/// Ce n'est pas `char::is_whitespace` : le JavaScript enlève U+FEFF et garde U+0085, Rust fait l'inverse.
#[must_use]
const fn is_js_space(c: char) -> bool {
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

/// `text.trim()` du JavaScript.
#[must_use]
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// Vrai si `text` n'a que des chiffres ASCII (`\d` du JavaScript sans drapeau `u`) et au moins un.
#[must_use]
pub fn is_ascii_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{is_ascii_digits, trim};

    #[test]
    fn trims_like_javascript() {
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
