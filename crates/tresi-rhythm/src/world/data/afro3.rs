//! L'afrobeats, version 3 : refaite après le refus à l'écoute des versions 2 (2026-12-26).
//!
//! Sept projets FL Studio lus image par image s'accordent sur le squelette :
//! - « Calm Down » de Rema refait par Manifxt (`bFqbxqdilJw`, 30 k vues, 107 BPM) : kick à chaque temps, rim 0, 3, 6,
//!   11, 14, low perc 6 et 14, une perc rare ; ni clap ni caisse claire ;
//! - « 5 Ultimate Afrobeat Drum Patterns » (`O81Efa5gpwY`, 82 k, 95 BPM) : « constant kick », rim en clave, conga 2,
//!   rim 14, perc 10, shaker « pas obligé », un peu de swing ;
//! - SC Tuts, « 6 Afrobeat drum patterns » (`QzuavrpQkz8`, 104 k, 100 BPM) : kick à chaque temps, rim 0, 3, 6, 8, 11,
//!   14, percs 2, 6 et 10 « qui esquivent le kick » ;
//! - ZUZLAND (`sOuoxAf5jDM`, 444 k), Vesh Beats (`ElV3AlcgYFw`, 143 k), `s44HVZkGVuc` (817 k) : le même kick, le même
//!   rim, congas 6 et 14, shaker 2, 3, 10, 11.
//!
//! La basse, jamais relevée avant : trois vidéos (`W0ucFRSvhpQ`, 12 k ; `pTRnW4n6rUA`, 5 k ; Chopstix, producteur de
//! « Last Last », `CbbPNTrKyW4`, 418 k) montrent une ligne aérée : une note longue au 1 qui suit l'accord, parfois
//! une reprise au 3 ou au 4, ou deux ou trois coups à contretemps. Les croches serrées ne servent qu'aux montées.

use crate::note::TrackKey::{Bass808, Conga, Kick, Perc, Rim, Shaker};
use crate::world::data::grid::{FOUR, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Le rim afro : 0, 3, 6, 11 et 14 toujours, le 8 presque toujours (« Calm Down » l'enlève), le 10 et le 12 rares.
const RIM: [u8; 16] = plus(plus(at(&[0, 3, 6, 11, 14], 100), &[8], 85), &[10, 12], 25);

/// La basse : une note tenue au 1, une reprise au 3 ou au 4, de rares coups à contretemps.
const BASS: Bass = Bass::Own {
    steps: two(
        plus(plus(at(&[0], 100), &[8], 25), &[10, 12], 30),
        plus(plus(at(&[0], 100), &[12], 40), &[14], 25),
    ),
    len: 8,
    glide: 10,
};

/// L'afrobeats, version 3.
pub const AFROBEATS3: Spec = Spec {
    tracks: &[Kick, Rim, Conga, Perc, Shaker, Bass808],
    parts: &[
        Part {
            vary: 0,
            ..part(Kick, FOUR, LOUD, MID)
        },
        Part {
            vary: 25,
            ..part(Rim, RIM, MID, SOFT)
        },
        Part {
            vary: 40,
            ..part(Conga, plus(plus(at(&[6, 14], 99), &[13], 35), &[7], 25), MID, SOFT)
        },
        cell(
            Perc,
            two(
                plus(plus(at(&[2], 99), &[10], 40), &[11], 25),
                plus(plus(at(&[10], 99), &[2], 40), &[13], 25),
            ),
            SOFT,
            SOFT,
        ),
        Part {
            presence: 90,
            ..part(Shaker, plus(at(&[2, 3, 10, 11], 99), &[6, 7, 14, 15], 40), SOFT, GHOST)
        },
    ],
    bass: BASS,
    swing: 54,
    degrees: &[0, 0, 8, 3, 10],
};

/// Le shaker afro, version 4 : trois doubles croches par temps, appuyé sur la croche du milieu et la
/// double croche qui suit, doux sur le temps, qu'il saute parfois (ZUZLAND ne le joue pas) ; la croche du milieu en avance d'un quart de pas. Relevé dans deux
/// shakers écrits note à note (`hrlt4G5vaN8`, `RCtqb3O1Ccw`) ; trois autres projets posent une boucle de shaker
/// continue (`O81Efa5gpwY`, `s44HVZkGVuc`, Chopstix).
const SHAKER4: [u8; 16] = plus(at(&[2, 3, 6, 7, 10, 11, 14, 15], 100), &[0, 4, 8, 12], 60);

/// L'afrobeats, version 4 : la version 3, droite (le swing du moteur retardait la croche du milieu, que les projets
/// avancent), avec le shaker dense des projets ; rim et congas sans les coups ajoutés pour varier (12 au rim, 7 aux
/// congas), qu'aucun projet ne montre.
pub const AFROBEATS4: Spec = Spec {
    tracks: &[Kick, Rim, Conga, Perc, Shaker, Bass808],
    parts: &[
        AFROBEATS3.parts[0],
        Part {
            vary: 25,
            ..part(Rim, plus(at(&[0, 3, 6, 11, 14], 100), &[8], 85), MID, SOFT)
        },
        part(Conga, plus(at(&[6, 14], 99), &[13], 15), MID, SOFT),
        AFROBEATS3.parts[3],
        Part {
            push: [0, 0, -25, 0],
            ..part(Shaker, SHAKER4, MID, SOFT)
        },
    ],
    bass: BASS,
    swing: 50,
    degrees: &[0, 0, 8, 3, 10],
};
