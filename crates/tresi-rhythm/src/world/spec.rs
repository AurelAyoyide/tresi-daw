//! La fiche de batterie d'un style du moteur commun : ses pistes, le poids de chaque pas, ses remplissages, sa basse.
//!
//! Une fiche donne d'ordinaire, pour chaque double croche d'une cellule de deux mesures, la part des boucles où le
//! coup joue (une moyenne mesurée ou croisée entre plusieurs guides). Exception : `Fill::Written` et `Bass::Written`
//! rejouent huit mesures d'un vrai morceau, lues dans le MIDI d'un kit de retranscription (rap UK underground 3).

use crate::note::TrackKey;

/// Le remplissage d'une piste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    /// Aucun.
    None,
    /// Deux ou trois roulements par boucle, répartis, partis d'une croche, d'une croche ou d'une noire au plus
    /// (`triplet` : en triolets de doubles croches, sinon en triples croches).
    Rolls {
        /// Le plus de roulements par boucle (2 ou 3).
        most: u8,
        /// Triolets plutôt que triples croches.
        triplet: bool,
    },
    /// Des doubles croches sur le dernier temps des mesures 4 et 8 (fin de phrase).
    PhraseEnd,
    /// Des rafales de trois ou quatre doubles croches collées, une ou deux par mesure, à une place tirée (la
    /// charleston du dancehall trap).
    Bursts,
    /// La piste d'un vrai morceau, jouée telle quelle : ses places sur les huit mesures, en sixièmes de double
    /// croche (triolets et triples croches compris). Le poids des pas ne compte pas.
    Written(&'static [u16]),
}

/// Une piste de batterie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// La piste.
    pub key: TrackKey,
    /// Le poids de chaque pas de la cellule de deux mesures, en % : 100 joue toujours et appuyé, 99 toujours mais
    /// doux, 0 jamais.
    pub steps: [u8; 32],
    /// Force des coups sûrs (poids 100), de .. à.
    pub strong: (u8, u8),
    /// Force des autres coups, de .. à.
    pub weak: (u8, u8),
    /// Part des coups non sûrs tirés à nouveau d'une cellule à l'autre, en %.
    pub vary: u8,
    /// Le remplissage.
    pub fill: Fill,
    /// Part des boucles où la piste joue, en % (100 : toujours).
    pub presence: u8,
    /// Décalage de chaque double croche du temps (0 à 3), en centièmes de pas : négatif en avance, positif en retard.
    pub push: [i8; 4],
}

/// La basse (808, basse ou log drum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bass {
    /// Pas de basse.
    None,
    /// Une note sur chaque kick, tenue jusqu'au kick suivant (`most` pas au plus) ; `glide` : part des changements
    /// de note qui glissent, en %.
    OnKicks {
        /// La plus longue note, en pas.
        most: u8,
        /// Part des glissés, en %.
        glide: u8,
    },
    /// La ligne d'un vrai morceau, jouée telle quelle.
    Written {
        /// Les notes des huit mesures, dans l'ordre : place et longueur en sixièmes de double croche, demi-tons.
        notes: &'static [(u16, u16, i8)],
    },
    /// Une ligne à elle (log drum de l'amapiano, basse du reggaeton) : ses pas et la longueur de ses notes.
    Own {
        /// Le poids de chaque pas de la cellule de deux mesures, en %.
        steps: [u8; 32],
        /// Longueur d'une note, en pas.
        len: u8,
        /// Part des glissés, en %.
        glide: u8,
    },
}

/// La fiche d'un style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    /// Les pistes exportées, dans l'ordre : celles de `parts`, puis la basse s'il y en a une (vérifié par un test).
    pub tracks: &'static [TrackKey],
    /// Les pistes de batterie, dans l'ordre de l'export ; la basse vient après.
    pub parts: &'static [Part],
    /// La basse.
    pub bass: Bass,
    /// Swing des doubles croches, en % (50 : droit).
    pub swing: u32,
    /// Les notes de la basse, en demi-tons depuis la fondamentale ; la première revient le plus.
    pub degrees: &'static [i32],
}

/// Une cellule de deux mesures qui répète la même mesure.
#[must_use]
pub const fn twice(bar: [u8; 16]) -> [u8; 32] {
    two(bar, bar)
}

/// Une cellule de deux mesures.
#[must_use]
pub const fn two(first: [u8; 16], second: [u8; 16]) -> [u8; 32] {
    let mut out = [0; 32];
    let mut i = 0;
    while i < 16 {
        out[i] = first[i];
        out[i + 16] = second[i];
        i += 1;
    }
    out
}

/// Une piste sans remplissage, toujours présente, dont la cellule répète une mesure.
#[must_use]
pub const fn part(key: TrackKey, bar: [u8; 16], strong: (u8, u8), weak: (u8, u8)) -> Part {
    Part {
        key,
        steps: twice(bar),
        strong,
        weak,
        vary: 30,
        fill: Fill::None,
        presence: 100,
        push: [0; 4],
    }
}

/// Une piste sans remplissage, toujours présente, dont la cellule a deux mesures différentes.
#[must_use]
pub const fn cell(key: TrackKey, steps: [u8; 32], strong: (u8, u8), weak: (u8, u8)) -> Part {
    Part {
        steps,
        ..part(key, [0; 16], strong, weak)
    }
}

#[cfg(test)]
mod tests {
    use super::{part, two};
    use crate::note::TrackKey;

    #[test]
    fn a_cell_joins_two_bars() {
        let mut a = [0; 16];
        a[0] = 100;
        let mut b = [0; 16];
        b[4] = 50;
        let cell = two(a, b);
        assert_eq!((cell[0], cell[16], cell[20]), (100, 0, 50));
        let p = part(TrackKey::Kick, a, (100, 120), (60, 80));
        assert_eq!((p.steps[0], p.steps[16]), (100, 100));
    }
}
