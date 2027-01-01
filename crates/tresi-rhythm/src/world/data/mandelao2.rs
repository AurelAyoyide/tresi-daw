//! Le mandelão et l'automotivo (São Paulo), version 2 : un modèle par base ou morceau, grille lue dans le son, comme
//! le funk de Rio (`brasil2`). L'automotivo met le kick sur chaque temps (deux sources sur deux, comme le dit PMM),
//! le mandelão un grave sur 0 et 8 ou 0, 4 et 10 ; les frappes 3, 6, 10, 12 restent. Aucune cloche en clave
//! (version 1) dans les sources : la piste Cowbell se tait. Voir `docs/rythmes/FUNK-BRESILIEN.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Kick, Perc};
use crate::world::data::brasil2::{kick, light, off, same, slap};
use crate::world::data::grid::{FOUR, at, plus};
use crate::world::spec::{Bass, Part, Spec, two};

/// Les pistes du mandelão, celles de la version 1.
const MANDELAO_TRACKS: &[TrackKey] = &[Kick, Clap, Cowbell, Perc, Bass808];

/// Un modèle du mandelão : la 808 sur les kicks, qui glisse un peu, droit.
const fn mandela(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: MANDELAO_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 4, glide: 30 },
        swing: 50,
        degrees: &[0, 0, 1, -2],
    }
}

/// « Base de funk beat mandelão » (DJ Miltim, `IlKLiRRw3yg`, 5,7 M, 130,00 BPM, net) : grave 0 et 8, puis 10 et 12
/// dans la deuxième mesure ; frappes 3, 6, 10, 12, une plus douce sur 8.
pub const MILTIM: Spec = mandela(&[
    kick(two(at(&[0, 8], 100), plus(at(&[0, 8], 100), &[10, 12], 50))),
    slap(same(at(&[3, 6, 10, 12], 100))),
    off(Cowbell),
    light(Perc, same(at(&[8], 70)), 80),
]);

/// « Base de funk mandelão (2020-2021) » (`ksByu2ZbXjM`, 177 k, 132,00 BPM, très net) : grave 0, 4 et 10 ; frappe
/// forte sur 12 ; des coups plus doux sur 2, 6, 7, 8 et 14.
const MANDELA_2021: Spec = mandela(&[
    kick(same(at(&[0, 4, 10], 100))),
    slap(same(at(&[12], 100))),
    off(Cowbell),
    light(Perc, same(plus(at(&[2, 7], 60), &[6, 8, 14], 45)), 100),
]);

/// « Automotivo Bibi Fogosa » (Bibi Babydoll, DJ Brunin XM, instrumentale `MW2r0fwDfMI`, 3,9 M, 135,00 BPM) : le kick
/// doux sur chaque temps sous une basse saturée, une levée 14 parfois ; frappes 3, 6, 10, un 12 plus rare ; un coup
/// sur 8.
const BIBI: Spec = mandela(&[
    kick(two(FOUR, plus(FOUR, &[14], 40))),
    slap(same(plus(at(&[3, 6, 10], 100), &[12], 50))),
    off(Cowbell),
    light(Perc, same(at(&[8], 45)), 100),
]);

/// « Base de funk berimbau automotivo » (DJ Miltim, `TsWaVDoLTlk`, 345 k, 130,00 BPM, net) : kick sur chaque temps et un 7 doux
/// dans la deuxième mesure ; frappes 3, 6, 10 ; un 9 dans la deuxième mesure, de petits 12 et 14.
const BERIMBAU: Spec = mandela(&[
    kick(two(FOUR, plus(FOUR, &[7], 35))),
    slap(same(at(&[3, 6, 10], 100))),
    off(Cowbell),
    light(Perc, two(at(&[12, 14], 40), plus(at(&[9], 60), &[14], 40)), 100),
]);

/// « Baile de Favela » (MC João, instrumentale `jNqpMv5wBG8`, 370 k, 130,00 BPM, net) : grave sur le 1 et en levée
/// sur le 15, un 10 de temps en temps dans la deuxième mesure ; frappes 3, 6, 10, 12.
const FAVELA: Spec = mandela(&[
    kick(two(at(&[0, 15], 100), plus(at(&[0, 15], 100), &[10], 40))),
    slap(same(at(&[3, 6, 10, 12], 100))),
    off(Cowbell),
    off(Perc),
]);

/// Les modèles du mandelão, version 2 ; le premier est la fiche de la version.
pub const MANDELAO_MODELS: &[&Spec] = &[&MILTIM, &MANDELA_2021, &BIBI, &BERIMBAU, &FAVELA];

#[cfg(test)]
mod tests {
    use super::{MANDELAO_MODELS, MILTIM, mandela};

    #[test]
    fn every_model_keeps_the_tracks_of_the_first() {
        assert_eq!(mandela(MILTIM.parts).tracks, MILTIM.tracks);
        assert!(
            MANDELAO_MODELS
                .iter()
                .all(|m| m.tracks == MILTIM.tracks && m.parts.len() == MILTIM.parts.len())
        );
    }
}
