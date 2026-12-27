//! Le rôle d'un accord dans la tonalité, et son chiffrage romain.
//!
//! Dans une gamme de sept notes, les degrés se rangent en trois fonctions : la tonique (I, iii, vi) se pose, la
//! sous-dominante (ii, IV) s'éloigne, la dominante (V, vii) appelle le retour. Le iii est rangé avec la tonique, comme
//! l'enseigne l'harmonie fonctionnelle (il partage deux notes avec I). Le chiffrage romain compte les degrés depuis la
//! gamme majeure de la tonique : en mineur, la suite i – ♭VI – ♭III – ♭VII s'écrit ainsi, comme en pop et en jazz.

use super::has;
use crate::chord::{Chord, ChordKind};
use crate::pitch::PitchClass;
use crate::scale::Scale;

/// Le rôle d'un accord dans la tonalité.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Function {
    /// Le repos : I, iii, vi.
    Tonic,
    /// L'éloignement : ii, IV.
    Subdominant,
    /// L'appel du retour : V, vii.
    Dominant,
}

/// La fonction de `chord` dans `scale` sur `tonic`, par le degré de sa fondamentale. Rien si la gamme n'a pas sept
/// notes ou si la fondamentale n'est pas dans la gamme (un emprunt ou une dominante secondaire).
#[must_use]
pub fn function(scale: &Scale, tonic: PitchClass, chord: &Chord) -> Option<Function> {
    if scale.len() != 7 {
        return None;
    }
    match scale.degree_of(tonic, chord.root)? {
        0 | 2 | 5 => Some(Function::Tonic),
        1 | 3 => Some(Function::Subdominant),
        _ => Some(Function::Dominant),
    }
}

/// Les intervalles de la gamme majeure, qui servent de repère au chiffrage.
const MAJOR: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
const NUMERALS: [&str; 7] = ["I", "II", "III", "IV", "V", "VI", "VII"];

/// Les suffixes du chiffrage, et la casse : vrai pour un chiffre en majuscules.
const SUFFIXES: [(ChordKind, &str, bool); 18] = [
    (ChordKind::Major, "", true),
    (ChordKind::Minor, "", false),
    (ChordKind::Diminished, "°", false),
    (ChordKind::Augmented, "+", true),
    (ChordKind::Sus2, "sus2", true),
    (ChordKind::Sus4, "sus4", true),
    (ChordKind::Power, "5", true),
    (ChordKind::Major7, "maj7", true),
    (ChordKind::Minor7, "7", false),
    (ChordKind::Dominant7, "7", true),
    (ChordKind::HalfDiminished7, "ø7", false),
    (ChordKind::Diminished7, "°7", false),
    (ChordKind::MinorMajor7, "maj7", false),
    (ChordKind::Major9, "maj9", true),
    (ChordKind::Minor9, "9", false),
    (ChordKind::Dominant9, "9", true),
    (ChordKind::Add9, "add9", true),
    (ChordKind::Minor6, "6", false),
];

/// Le chiffrage romain de `chord` sur la tonique `tonic` : « ii7 », « V7 », « ♭VII », « vii° ». Un degré absent de la
/// gamme majeure s'écrit en bémol du degré au-dessus (♭III, ♭VI, ♭VII, ♭II, ♭V).
#[must_use]
pub fn roman(tonic: PitchClass, chord: &Chord) -> String {
    let interval = tonic.interval_to(chord.root);
    let (flat, degree) = MAJOR.iter().position(|&i| i == interval).map_or_else(
        || (true, MAJOR.iter().position(|&i| i == interval + 1).unwrap_or(0)),
        |d| (false, d),
    );
    let (suffix, upper) = SUFFIXES
        .iter()
        .find(|(kind, _, _)| kind.intervals() == chord.intervals.as_slice())
        .map_or_else(|| ("", !has(chord, 3) || has(chord, 4)), |&(_, s, u)| (s, u));
    let numeral = NUMERALS[degree];
    let numeral = if upper {
        numeral.to_owned()
    } else {
        numeral.to_lowercase()
    };
    format!("{}{numeral}{suffix}", if flat { "♭" } else { "" })
}
