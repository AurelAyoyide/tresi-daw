//! Les codes de rythme : `style-version-graine-tempo-énergie-tonalité`, tout ce qu'il faut pour rejouer une boucle.

use tresi_core::text::{is_ascii_digits, trim_code};

use crate::error::RhythmError;
use crate::settings::{RawSettings, Settings};
use crate::style::Style;

/// Un code lu et validé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RhythmCode {
    /// Le style du code.
    pub style: Style,
    /// Ses réglages validés.
    pub settings: Settings,
}

/// Lit un code de n'importe quel style.
///
/// # Errors
///
/// [`RhythmError::InvalidCode`] si le texte n'a pas la forme d'un code, sinon la première règle non respectée.
pub fn parse_code(text: &str) -> Result<RhythmCode, RhythmError> {
    let text = trim_code(text);
    let style = style_of(text).ok_or(RhythmError::InvalidCode)?;
    let raw = raw_settings(style, text).ok_or(RhythmError::InvalidCode)?;
    Ok(RhythmCode {
        style,
        settings: Settings::validate(style, raw)?,
    })
}

/// Le code canonique d'une boucle : sans zéro de tête ni espace.
#[must_use]
pub fn format_code(code: &RhythmCode) -> String {
    let s = &code.settings;
    format!(
        "{}-{}-{}-{}-{}-{}",
        code.style.id(),
        s.version,
        s.seed.get(),
        s.tempo,
        s.energy,
        s.key
    )
}

/// Le style d'un code : les lettres minuscules avant le premier tiret (`styleOfCode`).
fn style_of(text: &str) -> Option<Style> {
    let (prefix, _) = text.split_once('-')?;
    let letters = !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_lowercase());
    if letters { Style::from_prefix(prefix) } else { None }
}

/// Les cinq nombres, si chacun a le bon nombre de chiffres ASCII.
fn raw_settings(style: Style, text: &str) -> Option<RawSettings> {
    let parts: Vec<&str> = text.split('-').collect();
    let [_, version, seed, tempo, energy, key] = parts.as_slice() else {
        return None;
    };
    let (tempo_min, tempo_max) = style.tempo_digits();
    let ok = digits(version, 1, usize::MAX)
        && digits(seed, 1, 16)
        && digits(tempo, tempo_min, tempo_max)
        && digits(energy, 1, 3)
        && digits(key, 1, 2);
    if !ok {
        return None;
    }
    Some(RawSettings {
        version: version.parse().ok(),
        seed: seed.parse().ok()?,
        tempo: tempo.parse().ok()?,
        energy: energy.parse().ok()?,
        key: key.parse().ok()?,
    })
}

fn digits(part: &str, min: usize, max: usize) -> bool {
    is_ascii_digits(part) && (min..=max).contains(&part.len())
}

#[cfg(test)]
mod tests {
    use super::{format_code, parse_code};
    use crate::{error::RhythmError, style::Style};

    #[test]
    fn reads_and_rewrites() {
        let code = parse_code(" trap-004-0123-140-050-07\n").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(code.style, Style::Trap);
        assert_eq!(format_code(&code), "trap-4-123-140-50-7");
    }

    #[test]
    fn refusals() {
        assert_eq!(parse_code("jazz-1-1-140-50-0"), Err(RhythmError::InvalidCode));
        assert_eq!(parse_code("drill-2-1-99-50-0"), Err(RhythmError::InvalidCode));
        assert_eq!(parse_code("drill-5-1-140-50-0"), Err(RhythmError::UnknownVersion));
        // Retirée : elle recopiait des morceaux. Sa voisine garde son numéro.
        assert_eq!(parse_code("ukunder-3-1-140-50-0"), Err(RhythmError::UnknownVersion));
        assert!(parse_code("ukunder-4-1-140-50-0").is_ok());
        assert_eq!(
            parse_code("drill-99999999999-1-140-50-0"),
            Err(RhythmError::UnknownVersion)
        );
        assert_eq!(parse_code("drill-2-١-140-50-0"), Err(RhythmError::InvalidCode));
    }
}
