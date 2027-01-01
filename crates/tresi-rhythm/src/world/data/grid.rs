//! Les mesures et les forces que les fiches partagent. Une mesure compte 16 doubles croches : le pas 0 est le 1, le
//! pas 4 le 2, le pas 8 le 3, le pas 12 le 4.

use crate::note::TrackKey::Clap;
use crate::world::spec::{Part, cell, twice};

/// Un coup appuyé.
pub const LOUD: (u8, u8) = (105, 122);
/// Un coup moyen.
pub const MID: (u8, u8) = (85, 105);
/// Un coup doux.
pub const SOFT: (u8, u8) = (55, 78);
/// Une note fantôme.
pub const GHOST: (u8, u8) = (35, 55);

/// Le kick à chaque temps.
pub const FOUR: [u8; 16] = [100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 0];
/// Le contretemps sur le 2 et le 4.
pub const BACKBEAT: [u8; 16] = [0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0];
/// Le contretemps sur le 3 (mi-vitesse).
pub const THREE: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0];
/// Le clap sur le 3 de chaque mesure, dans chaque boucle et sans tirage (les styles de la famille trap à mi-vitesse).
pub const CLAP_ON_THREE: Part = Part {
    vary: 0,
    ..cell(Clap, twice(THREE), LOUD, MID)
};
/// Les croches, sûres.
pub const EIGHTHS: [u8; 16] = [100, 0, 100, 0, 100, 0, 100, 0, 100, 0, 100, 0, 100, 0, 100, 0];
/// Les croches entre les temps (la charleston ouverte de la house).
pub const OFFBEATS: [u8; 16] = [0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 100, 0];
/// Les doubles croches, appuyées entre les temps et douces ailleurs.
pub const SHAKER: [u8; 16] = [99, 99, 100, 99, 99, 99, 100, 99, 99, 99, 100, 99, 99, 99, 100, 99];
/// Le tresillo de chaque demi-mesure (3 + 3 + 2) : pas 3, 6, 11, 14, comme le dembow.
pub const DEMBOW: [u8; 16] = [0, 0, 0, 100, 0, 0, 100, 0, 0, 0, 0, 100, 0, 0, 100, 0];
/// Deux tresillos par mesure, partis des temps forts (3 + 3 + 2) : pas 0, 3, 6 puis 8, 11, 14.
pub const TRESILLO: [u8; 16] = [100, 0, 0, 100, 0, 0, 100, 0, 100, 0, 0, 100, 0, 0, 100, 0];
/// La clave son 3-2 sur une mesure : pas 0, 3, 6, 10, 12.
pub const CLAVE: [u8; 16] = [100, 0, 0, 100, 0, 0, 100, 0, 0, 0, 100, 0, 100, 0, 0, 0];

/// Une mesure de poids `w` aux pas donnés, vide ailleurs.
#[must_use]
pub const fn at(steps: &[usize], w: u8) -> [u8; 16] {
    let mut out = [0; 16];
    let mut i = 0;
    while i < steps.len() {
        out[steps[i]] = w;
        i += 1;
    }
    out
}

/// La mesure `bar` où les pas donnés prennent le poids `w`.
#[must_use]
pub const fn plus(bar: [u8; 16], steps: &[usize], w: u8) -> [u8; 16] {
    let mut out = bar;
    let mut i = 0;
    while i < steps.len() {
        out[steps[i]] = w;
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{FOUR, at, plus};

    #[test]
    fn steps_are_placed() {
        assert_eq!(at(&[0, 8], 50)[8], 50);
        assert_eq!(plus(FOUR, &[14], 20)[14], 20);
        assert_eq!(plus(FOUR, &[14], 20)[0], 100);
    }
}
