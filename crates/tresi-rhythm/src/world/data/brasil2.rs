//! Le funk brésilien de Rio (funk carioca, funk 150), version 2 (le mandelão est dans `mandelao2`) : un modèle par base ou morceau, grille lue dans le son (flux de la page
//! enregistré, daté à l'échantillon, énergie en trois bandes repliée sur 32 pas). La version 1 venait de guides
//! écrits.
//!
//! Ce que les sources disent ensemble (voir `docs/rythmes/FUNK-BRESILIEN.md`) :
//! - Rio, 128 à 130 BPM : la cellule de PMM partout, une marque grave sur le 1 (et le 10), des frappes aiguës sur 3, 6
//!   et 12 ; le tamborzão « plein » ajoute des frappes plus douces sur 4, 8, 10 et 14 ;
//! - Rio, 150 BPM : la même cellule (le 1 est le début de la figure « x..x..x »), plus serrée ;
//! - São Paulo, 130 à 135 BPM : l'automotivo met le kick sur chaque temps (deux sources sur deux, comme le dit PMM),
//!   le mandelão un grave sur 0 et 8 ou 0, 4 et 10 ; la cellule aiguë 3, 6, 10, 12 reste.
//!
//! Aucune source ne montre de charleston régulière : la bande aiguë suit les frappes.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Snare, Tom};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Le kick (le grave) de deux mesures d'une source.
pub(crate) const fn kick(steps: [u8; 32]) -> Part {
    Part {
        vary: 40,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Les frappes aiguës de la cellule, sûres.
pub(crate) const fn slap(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        ..cell(Clap, steps, LOUD, MID)
    }
}

/// Une piste de deux mesures, présente dans `presence` % des boucles.
pub(crate) const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 50,
        ..cell(key, steps, MID, SOFT)
    }
}

/// Une piste qui ne joue pas dans ce modèle.
pub(crate) const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Une cellule qui répète la même mesure.
pub(crate) const fn same(bar: [u8; 16]) -> [u8; 32] {
    two(bar, bar)
}

// ---------------------------------------------------------------------------------------------------------------
// Funk carioca (Rio, 130).

/// Les pistes du funk carioca, celles de la version 1.
const CARIOCA_TRACKS: &[TrackKey] = &[Kick, Clap, Tom, Hat, Perc, Bass808];

/// Un modèle du funk carioca : la 808 sur les kicks, droit.
const fn carioca(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: CARIOCA_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 6, glide: 10 },
        swing: 50,
        degrees: &[0, 0, 7, 5],
    }
}

/// « Base de funk tamborzinho 130 BPM » (`gvNttM2eIsQ`, 1,46 M de vues, 130,00 BPM, très net) : la cellule de PMM
/// à la lettre ; grave 0 et 10, un petit 12 ; frappes 3, 6, 12 ; rien d'autre.
pub const TAMBORZINHO: Spec = carioca(&[
    kick(two(
        plus(at(&[0, 10], 100), &[12], 45),
        plus(at(&[0, 10], 100), &[12], 30),
    )),
    slap(same(at(&[3, 6, 12], 100))),
    light(Tom, two(at(&[8], 30), at(&[14], 30)), 50),
    off(Hat),
    light(Perc, two([0; 16], at(&[15], 40)), 50),
]);

/// « Base beat de funk seca 130 BPM » (`S0waggyiDpE`, 813 k, 130,00 BPM, très net) : grave sur le 1 seul, de petits
/// graves sous 3 et 6 dans la deuxième mesure ; frappes 3, 6, 12.
const SECA: Spec = carioca(&[
    kick(two(at(&[0], 100), plus(at(&[0], 100), &[3, 6], 40))),
    slap(same(at(&[3, 6, 12], 100))),
    off(Tom),
    off(Hat),
    light(Perc, two([0; 16], at(&[14], 40)), 40),
]);

/// « Base de funk - Tamborzão » (`fZNvDz4p2sQ`, 2 M, 128 BPM, net) : le tamborzão plein ; grave 0, puis 4 et 10,
/// des 6 et 8 ; frappes fortes 3 et 6, douces 4, 8, 10, 12, un peu de 14.
const TAMBORZAO_PLEIN: Spec = carioca(&[
    kick(same(plus(plus(at(&[0], 100), &[4, 10], 70), &[6, 8], 45))),
    slap(same(plus(at(&[3, 6], 100), &[12], 99))),
    light(Tom, same(plus(at(&[8, 10], 99), &[4, 14], 60)), 100),
    off(Hat),
    light(Perc, two([0; 16], at(&[15], 35)), 40),
]);

/// « Base de funk - tamborzão raiz » (`yv9dXwWucc0`, 247 k, 130,00 BPM, net) : le même tamborzão, grave 0, 4, 6
/// et 10 ; frappes 3 et 6, douces 4, 8, 10, 12, 14.
const RAIZ: Spec = carioca(&[
    kick(same(plus(at(&[0], 100), &[4, 6, 10], 55))),
    slap(same(plus(at(&[3, 6], 100), &[12], 99))),
    light(Tom, same(plus(at(&[4, 8, 10], 99), &[14], 55)), 100),
    off(Hat),
    off(Perc),
]);

/// « Tá OK » (Dennis, Kevin O Chris, 2021, 200 M de vues ; instrumentale `LQhOgfUQSdA`, 68 k, 130,00 BPM, net) : le
/// tamborzão plein sous une 808 ; grave 0, de petits 2, 4 et 10 ; frappes 3 et 6, douces 4, 8, 10, 12, un 14.
const TAOK: Spec = carioca(&[
    kick(same(plus(plus(at(&[0], 100), &[4, 10], 50), &[2], 40))),
    slap(same(plus(at(&[3, 6], 100), &[12], 99))),
    light(Tom, same(plus(at(&[4, 8, 10], 99), &[14], 55)), 100),
    off(Hat),
    light(Perc, two([0; 16], at(&[15], 35)), 40),
]);

/// Les modèles du funk carioca, version 2 ; le premier est la fiche de la version.
pub const CARIOCA_MODELS: &[&Spec] = &[&TAMBORZINHO, &SECA, &TAMBORZAO_PLEIN, &RAIZ, &TAOK];

// ---------------------------------------------------------------------------------------------------------------
// Funk 150 (Rio).

/// Les pistes du funk 150, celles de la version 1.
const CENT_TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Bass808];

/// Un modèle du funk 150 : la 808 courte sur les kicks, droit.
const fn cent(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: CENT_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 4, glide: 0 },
        swing: 50,
        degrees: &[0, 0, 7],
    }
}

/// « Medley da Gaiola » (Kevin O Chris, Dennis DJ, 2019, 85 M de vues ; instrumentale `7xFW58YGz4Y`, 152,02 BPM,
/// très net, 76 en demi-tempo) : grave sûr sur 0 et 12, plus léger sur 4, 6, 8 et 14 ; frappes fortes 6 et 12, douces
/// 8 et 10, des 3 et 14 plus rares.
pub const GAIOLA: Spec = cent(&[
    kick(same(plus(at(&[0, 12], 100), &[4, 6, 8, 14], 50))),
    slap(same(plus(at(&[6, 12], 100), &[3], 50))),
    light(Snare, same(plus(at(&[8, 10], 99), &[2, 14], 45)), 100),
    off(Hat),
]);

/// « Base de funk 150 BPM » (Rei dos Beats, `dxqd2Ye3SSM`, 84 k, 150,00 BPM, net ; le 1 pris au début de la figure
/// « x..x..x ») : frappes 0, 3, 6, 8, 10, 12 ; grave 0, puis 3, 8 et 12.
const REI: Spec = cent(&[
    kick(same(plus(at(&[0], 100), &[3, 8, 12], 60))),
    slap(same(at(&[3, 6, 12], 100))),
    light(Snare, same(at(&[8, 10], 99)), 100),
    off(Hat),
]);

/// « Base tamborzão puro, beat funk RJ 150 BPM » (`c8KROlQ7h-0`, 37 k, 150,00 BPM, très net ; le 1 pris au début de
/// la figure « x..x..x ») : grave 0 et 4, un 7,
/// un 12 ; frappes fortes 0, 3, 6, 10, plus douces 12, 8 et 14.
const PURO: Spec = cent(&[
    kick(same(plus(at(&[0, 4], 100), &[7, 12], 60))),
    slap(same(at(&[3, 6, 10], 100))),
    light(Snare, same(plus(at(&[12], 99), &[8, 14], 50)), 100),
    off(Hat),
]);

/// Les modèles du funk 150, version 2 ; le premier est la fiche de la version.
pub const CENT_MODELS: &[&Spec] = &[&GAIOLA, &REI, &PURO];

#[cfg(test)]
mod tests {
    use super::{CARIOCA_MODELS, CENT_MODELS, TAMBORZINHO, carioca, kick, light, off, same, slap};
    use crate::note::TrackKey::{Hat, Perc, Tom};
    use crate::world::data::grid::at;

    #[test]
    fn the_builders_give_the_first_model() {
        let parts = [
            kick(TAMBORZINHO.parts[0].steps),
            slap(same(at(&[3, 6, 12], 100))),
            light(Tom, TAMBORZINHO.parts[2].steps, 50),
            off(Hat),
            light(Perc, TAMBORZINHO.parts[4].steps, 50),
        ];
        assert_eq!(parts[1].steps, TAMBORZINHO.parts[1].steps);
        assert_eq!(parts[3].presence, 0);
        let leaked: &'static [_] = Box::leak(Box::new(parts));
        assert_eq!(carioca(leaked).tracks, TAMBORZINHO.tracks);
    }

    #[test]
    fn every_model_keeps_the_tracks_of_its_style() {
        for list in [CARIOCA_MODELS, CENT_MODELS] {
            assert!(
                list.iter()
                    .all(|m| m.tracks == list[0].tracks && m.parts.len() == list[0].parts.len())
            );
        }
    }
}
