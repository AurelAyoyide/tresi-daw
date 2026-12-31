//! Le phonk brésilien (montagem de São Paulo) et le drift phonk, version 2 : un modèle par morceau, grille lue dans
//! le son comme le funk (`brasil2`) : flux de la page enregistré, énergie en trois bandes repliée sur 32 pas. La
//! version 1 venait de moyennes de kits. Voir `docs/rythmes/PHONK-BRESILIEN.md`.
//!
//! Phonk brésilien (neuf morceaux de 10 à 155 millions de vues) : 130 BPM dans six sur neuf (110 à 132) ; le grave
//! sur chaque temps (avec un 3 en plus) ou une grosse 808 sur le 1 ; la cloche (bande aiguë) en clave 0, 3, 6, 10
//! (plus 12 ou 14) dans cinq morceaux, sur les croches ailleurs ; peu de clap à part.
//!
//! Drift phonk (trois grilles nettes : Kordhell, Interworld) : 105 à 120 BPM, la cloche sur les croches, le clap sur
//! 4 et 12, le kick sur 0 avec des coups 6, 8 ou 14.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, Perc};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{LOUD, MID, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, two};

/// La cloche de deux mesures d'une source, sûre.
pub(crate) const fn bell(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        ..cell(Cowbell, steps, LOUD, MID)
    }
}

/// Le clap de deux mesures d'une source, sûr.
const fn clap(steps: [u8; 32]) -> Part {
    Part {
        vary: 25,
        ..cell(Clap, steps, LOUD, MID)
    }
}

/// Le grave sur chaque temps.
const BEATS: [u8; 16] = at(&[0, 4, 8, 12], 100);

// ---------------------------------------------------------------------------------------------------------------
// Phonk brésilien.

/// Les pistes du phonk brésilien, celles de la version 1.
const BR_TRACKS: &[TrackKey] = &[Kick, Clap, Cowbell, Perc, Bass808];

/// Un modèle du phonk brésilien : la 808 saturée sur les kicks, qui glisse, droit.
pub(crate) const fn montagem(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: BR_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 4, glide: 30 },
        swing: 50,
        degrees: &[0, 0, 1, 7],
    }
}

/// « Montagem Xonada » (MXZI, Dj Samir, DJ Javi26 ; `JjPtDl6EJ3o`, 155 M, 130,02 BPM, très net) : le grave sur
/// chaque temps et un 3 ; la cloche en clave 0, 3, 6, 10, un 14 plus doux.
pub const XONADA: Spec = montagem(&[
    kick(two(plus(BEATS, &[3], 60), plus(BEATS, &[3], 45))),
    off(Clap),
    bell(same(plus(at(&[0, 3, 6, 10], 100), &[14], 50))),
    off(Perc),
]);

/// « Montagem Tomada » (MXZI ; `EYaP4h6njtI`, 21 M, 130,00 BPM) : une grosse 808 sur le 1, des graves doux sur 4 et 9 ;
/// la cloche sur 2, 6, 10 et des croches plus douces ; une frappe médium sur 10.
pub(crate) const TOMADA: Spec = montagem(&[
    kick(same(plus(at(&[0], 100), &[4, 9], 40))),
    light(Clap, same(at(&[10], 80)), 80),
    bell(two(
        plus(at(&[2, 6, 10], 100), &[8, 14], 60),
        plus(at(&[2, 6, 10], 100), &[8, 12], 60),
    )),
    off(Perc),
]);

/// « Montagem Bailão » (`B9KFb_fmvV8`, 128 M, 130,04 BPM) : le grave sur les temps, des croches plus douces ; la cloche
/// sur 0, 2, 4, 8 puis 0, 2, 4, 6, un 15 ou un 13 ; de petites frappes sur 11 et 15.
pub(crate) const BAILAO: Spec = montagem(&[
    kick(same(plus(BEATS, &[6, 14], 45))),
    light(Clap, same(at(&[11, 15], 60)), 60),
    bell(two(
        plus(at(&[0, 2, 4, 8], 100), &[15], 60),
        plus(at(&[0, 2, 4, 6], 100), &[13], 60),
    )),
    off(Perc),
]);

/// « Montagem Mysterious Game » (LXNGVX ; `dJM5DN1mMls`, 10 M, 130,06 BPM) : le grave sur chaque temps et un 3, des
/// coups 10-11 dans la deuxième mesure ; la cloche sur les temps, doublée juste après.
pub(crate) const MYSTERIOUS: Spec = montagem(&[
    kick(two(plus(BEATS, &[3], 55), plus(BEATS, &[3, 10, 11], 45))),
    off(Clap),
    bell(same(plus(BEATS, &[1, 5, 9, 13], 45))),
    light(Perc, two(at(&[15], 40), at(&[7], 40)), 40),
]);

/// « Montagem Coma » (Andromeda ; `Sfv6OmOB1W4`, 69 M, 120,02 BPM) : une 808 sur le 1, des graves doux 3 et 6 ; la
/// cloche en clave 0, 3, 6, 10, 12, 14, avec un 8 dans la deuxième mesure.
pub(crate) const COMA: Spec = montagem(&[
    kick(same(plus(at(&[0], 100), &[3, 6], 55))),
    off(Clap),
    bell(two(at(&[0, 3, 6, 10, 12, 14], 100), at(&[0, 3, 6, 8, 10, 12, 14], 100))),
    off(Perc),
]);

/// « Louca Encubada » (Dj Samir, Rodrecci ; `NWnFhu0JbU0`, 74 M, 130,02 BPM, très net) : le grave fort sur le 1, plus
/// doux sur les autres temps et le 14 ; la cloche sur les croches, avec 5 et 13.
pub(crate) const LOUCA: Spec = montagem(&[
    kick(same(plus(at(&[0], 100), &[4, 8, 12, 14], 55))),
    off(Clap),
    bell(same(plus(at(&[0, 4, 6, 8, 10, 12], 100), &[5, 13], 60))),
    off(Perc),
]);

/// « Funk do Bounce » (Ariis ; `kWW-jZ6H_LE`, 56 M, 124,02 BPM) : le grave sur chaque temps ; la cloche en clave 0, 3,
/// 6, 10, des coups plus doux sur 2, 8 et 14.
pub(crate) const BOUNCE: Spec = montagem(&[
    kick(same(BEATS)),
    off(Clap),
    bell(same(plus(at(&[0, 3, 6, 10], 100), &[2, 8, 14], 70))),
    off(Perc),
]);

/// « Montagem Alquimia » (clip `zHm8GFK0m-E`, 44 M, 110,04 BPM ; le tuto de N1KO `HMZWygADd9s`, 161 k, le refait à
/// 130) : le grave sur chaque temps ; la cloche 0, 3, 6 puis 3, 6, 10, 12, des croches plus douces.
pub(crate) const ALQUIMIA: Spec = montagem(&[
    kick(same(BEATS)),
    off(Clap),
    bell(two(
        plus(at(&[0, 3, 6], 100), &[2, 8, 14], 60),
        plus(at(&[3, 6, 10, 12], 100), &[14], 60),
    )),
    light(Perc, same(at(&[15], 40)), 40),
]);

/// « Lua na Praça » (Dj Samir, Dj Zarek, Dj Duda, Lunxdie ; `iLfVnU23E34`, 32 M, 131,96 BPM) : une 808 tous les deux
/// mesures ; la cloche 0, 10, 12 puis 0, 3, 6, 8, 10, 12.
pub(crate) const LUA: Spec = montagem(&[
    kick(two(at(&[0], 100), at(&[0], 50))),
    off(Clap),
    bell(two(at(&[0, 10, 12], 100), at(&[0, 3, 6, 8, 10, 12], 100))),
    off(Perc),
]);

/// Les modèles du phonk brésilien, version 2 ; le premier est la fiche de la version.
pub const BR_MODELS: &[&Spec] = &[
    &XONADA,
    &TOMADA,
    &BAILAO,
    &MYSTERIOUS,
    &COMA,
    &LOUCA,
    &BOUNCE,
    &ALQUIMIA,
    &LUA,
];

// ---------------------------------------------------------------------------------------------------------------
// Drift phonk.

/// Les pistes du drift phonk, celles de la version 1.
const DRIFT_TRACKS: &[TrackKey] = &[Kick, Clap, Hat, Cowbell, Bass808];

/// Un modèle du drift phonk : la 808 longue qui glisse, droit.
const fn drift(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: DRIFT_TRACKS,
        parts,
        bass: Bass::OnKicks { most: 8, glide: 30 },
        swing: 50,
        degrees: &[0, 0, 1, 3, 7, -2],
    }
}

/// La charleston, discrète : la cloche tient les croches.
const HAT: Part = light(Hat, same(at(&[0, 4, 8, 12], 60)), 40);

/// « Murder in My Mind » (Kordhell ; `w-sQRS-Lc9k`, 244 M, 120,02 BPM ; 160 est l'écho des triolets) : kick 0, des
/// coups 6 et 14 ; clap 4 et 12 ; la cloche sur les croches sauf 0 et 8.
pub const MURDER: Spec = drift(&[
    kick(two(plus(at(&[0], 100), &[6, 14], 50), plus(at(&[0], 100), &[14], 60))),
    clap(same(at(&[4, 12], 100))),
    HAT,
    bell(two(
        at(&[2, 4, 6, 10, 12, 14], 100),
        plus(at(&[2, 4, 6, 10, 12, 14], 100), &[0], 70),
    )),
]);

/// « Live Another Day » (Kordhell ; `7pmUQJ5KAlU`, 70 M, 115,00 BPM ; 153 est l'écho) : kick sur chaque temps, puis 0
/// avec des coups 6 et 10 ; clap 4 et 12 ; la cloche 0, 2, 6, 8, 10, 14.
const LIVE: Spec = drift(&[
    kick(two(BEATS, plus(at(&[0], 100), &[6, 10], 45))),
    clap(same(at(&[4, 12], 100))),
    HAT,
    bell(same(at(&[0, 2, 6, 8, 10, 14], 100))),
]);

/// « Rapture » (Interworld ; `i5zR6toPVQ8`, 60 M, 105,02 BPM ; 140 est l'écho) : kick 0 et 8, des coups 5 et 13, puis
/// sur chaque temps ; clap 4 et 12 ; la cloche 2, 6, 10, 14 et plus doux 4 et 12.
const RAPTURE: Spec = drift(&[
    kick(two(plus(at(&[0, 8], 100), &[5, 13], 60), plus(BEATS, &[1], 45))),
    clap(same(at(&[4, 12], 100))),
    HAT,
    bell(same(plus(at(&[2, 6, 10, 14], 100), &[4, 12], 60))),
]);

/// Les modèles du drift phonk, version 2 ; le premier est la fiche de la version.
pub const DRIFT_MODELS: &[&Spec] = &[&MURDER, &LIVE, &RAPTURE];

#[cfg(test)]
mod tests {
    use super::{BR_MODELS, DRIFT_MODELS, MURDER, XONADA, bell, clap, drift, montagem};
    use crate::note::TrackKey::{Clap, Cowbell};

    #[test]
    fn every_model_keeps_the_tracks_of_the_first() {
        assert_eq!(montagem(XONADA.parts).tracks, XONADA.tracks);
        assert_eq!(drift(MURDER.parts).tracks, MURDER.tracks);
        assert_eq!(bell([0; 32]).key, Cowbell);
        assert_eq!(clap([0; 32]).key, Clap);
        for (list, first) in [(BR_MODELS, &XONADA), (DRIFT_MODELS, &MURDER)] {
            assert!(
                list.iter()
                    .all(|m| m.tracks == first.tracks && m.parts.len() == first.parts.len())
            );
        }
    }
}
