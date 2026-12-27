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
    /// Sa famille : le *jins* (le tétracorde ou trichorde) du bas, qui lui donne sa couleur.
    pub family: &'static str,
}

/// Les maqamat d'usage, rangés par famille.
pub const MAQAMAT: [Maqam; 15] = [
    m("Rast", &[0, 200, 350, 500, 700, 900, 1050], "Rast"),
    m("Suznak", &[0, 200, 350, 500, 700, 800, 1100], "Rast"),
    m("Bayati", &[0, 150, 300, 500, 700, 800, 1000], "Bayati"),
    m("Husseini", &[0, 150, 300, 500, 700, 850, 1000], "Bayati"),
    m("Saba", &[0, 150, 300, 400, 700, 800, 1000], "Saba"),
    m("Hijaz", &[0, 100, 400, 500, 700, 800, 1000], "Hijaz"),
    m("Hijazkar", &[0, 100, 400, 500, 700, 800, 1100], "Hijaz"),
    m("Nahawand", &[0, 200, 300, 500, 700, 800, 1100], "Nahawand"),
    m("Kurd", &[0, 100, 300, 500, 700, 800, 1000], "Kurd"),
    m("Ajam", &[0, 200, 400, 500, 700, 900, 1100], "Ajam"),
    m("Jiharkah", &[0, 200, 400, 500, 700, 900, 1050], "Ajam"),
    m("Sikah", &[0, 150, 350, 550, 700, 850, 1050], "Sikah"),
    m("Huzam", &[0, 150, 350, 450, 750, 850, 1050], "Sikah"),
    m("Nikriz", &[0, 200, 300, 600, 700, 900, 1000], "Nikriz"),
    m("Nawa Athar", &[0, 200, 300, 600, 700, 800, 1100], "Nikriz"),
];

const fn m(name: &'static str, cents: &'static [u16], family: &'static str) -> Maqam {
    Maqam { name, cents, family }
}

/// Les maqamat de la famille `family` (le jins du bas), la casse ignorée.
#[must_use]
pub fn family(family: &str) -> Vec<&'static Maqam> {
    MAQAMAT
        .iter()
        .filter(|m| m.family.eq_ignore_ascii_case(family))
        .collect()
}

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
