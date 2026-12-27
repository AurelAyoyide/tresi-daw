//! Les maqamat de la musique arabe et turque, avec leurs quarts de ton, et leur passage en MIDI.
//!
//! Le MIDI n'a que douze notes par octave ; un quart de ton (le mi demi-bémol du rast) se joue par un *pitch bend*
//! de 50 cents sur la note tempérée la plus proche par en dessous. Un pitch bend agit sur tout un canal : les quarts de
//! ton vont aux lignes à une voix (mélodie, contre-chant), jamais aux accords.
//!
//! Valeurs d'usage, en cents depuis la tonique ; le jeu réel varie d'une école à l'autre (le sikah se joue souvent un
//! peu plus bas qu'un quart de ton exact).

use crate::pitch::Pitch;

/// Un maqam : son nom et ses sept degrés, en cents depuis la tonique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Maqam {
    /// Son nom.
    pub name: &'static str,
    /// Ses degrés, en cents depuis la tonique, croissants.
    pub cents: &'static [u16],
}

/// Les maqamat d'usage.
pub const MAQAMAT: [Maqam; 7] = [
    Maqam {
        name: "Rast",
        cents: &[0, 200, 350, 500, 700, 900, 1050],
    },
    Maqam {
        name: "Bayati",
        cents: &[0, 150, 300, 500, 700, 800, 1000],
    },
    Maqam {
        name: "Saba",
        cents: &[0, 150, 300, 400, 700, 800, 1000],
    },
    Maqam {
        name: "Hijaz",
        cents: &[0, 100, 400, 500, 700, 800, 1000],
    },
    Maqam {
        name: "Nahawand",
        cents: &[0, 200, 300, 500, 700, 800, 1100],
    },
    Maqam {
        name: "Kurd",
        cents: &[0, 100, 300, 500, 700, 800, 1000],
    },
    Maqam {
        name: "Ajam",
        cents: &[0, 200, 400, 500, 700, 900, 1100],
    },
];

/// Le maqam nommé `name`, la casse ignorée.
#[must_use]
pub fn find(name: &str) -> Option<&'static Maqam> {
    MAQAMAT.iter().find(|m| m.name.eq_ignore_ascii_case(name))
}

/// La note tempérée et le décalage (de 0 à 99 cents, vers le haut) d'un degré `cents` au-dessus de `tonic`.
#[must_use]
pub fn to_midi(tonic: Pitch, cents: u16) -> Option<(Pitch, u8)> {
    let pitch = tonic.transpose(i32::from(cents / 100))?;
    Some((pitch, u8::try_from(cents % 100).ok()?))
}

/// La valeur de pitch bend MIDI (0 à 16383, 8192 au repos) qui décale une note de `cents` cents, pour une molette
/// réglée à `range` demi-tons de chaque côté (2 d'ordinaire), arrondie vers le bas.
#[must_use]
pub fn pitch_bend(cents: i32, range: u8) -> u16 {
    let span = i32::from(range.max(1)) * 100;
    let value = 8192 + cents.saturating_mul(8192).div_euclid(span);
    u16::try_from(value.clamp(0, 16383)).unwrap_or(8192)
}
