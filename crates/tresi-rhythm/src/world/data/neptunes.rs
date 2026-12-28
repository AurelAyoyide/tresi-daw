//! Le rap des années 2000 des Neptunes, version 2 (2026-12-28) : trois tutos `YouTube` et la grille lue dans le son
//! de quatre morceaux. Voir `docs/rythmes/RAP-2000.md`.
//!
//! Tutos, grilles lues au canvas :
//!
//! - Hix Dan, « The correct way to make 2000's beats like the Neptunes » (`pf_GW9UDVNA`, 53 k) : kick et snare très
//!   secs ; kick 0, 10 ; snare 4, 12 ; charleston et cloche panoramiques, décalées hors de la grille, sur 2, 6, 7,
//!   14 (variantes 9, 10, 11) ; coups isolés sur 10 et 14 une mesure sur deux ;
//! - Servida, « 2000s beats are in » (`EbqmgiRAjtU`, 283 k) : 90 à 105 BPM, « vraiment swingué », petits décalages ;
//!   kick 0, 3, 6, 10 ; snare 4, 12 ; rim 7 et juste après le 12 ; shaker et triangle lâches ; « très ouvert, pas de
//!   charleston à chaque pas » ;
//! - Snapp Makes Beats, « How to make a Neptunes type beat » (`QU2FnoB44C0`, 70 k) : graves 0, 3, 8, 11.
//!
//! Morceaux (repli de l'énergie sur 32 pas, trois bandes, tampons datés par `playbackTime`) : « Grindin' » 96 BPM,
//! aucune charleston, clap 2 et 4, graves groupés en fin de mesure ; « I Just Wanna Love U » 98, kick sur 8-9 ;
//! « Hot in Herre » 106, grille brouillée par le piano. Tempos : 96 à 107.

use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Le kick : 0 toujours, 10 toujours en première mesure ; 3, 6, 8 de temps en temps ; la fin de la seconde mesure
/// peut s'alourdir (14, 15 : « Grindin' »).
const KICK: [u8; 32] = two(
    plus(plus(plus(at(&[0, 10], 100), &[3], 40), &[6], 30), &[8], 20),
    plus(plus(plus(at(&[0], 100), &[3, 10], 55), &[6], 30), &[14, 15], 20),
);

/// La cloche (piste perc) de Hix Dan : 2, 6-7 collés, 14 ; des variantes sur 9, 10, 11 en seconde mesure.
const BELL: [u8; 32] = two(
    plus(at(&[2, 6, 7], 70), &[14], 50),
    plus(plus(at(&[2, 6, 7], 70), &[9, 10, 11], 25), &[14], 35),
);

/// Les Neptunes, version 2 : du vide, une snare sèche, des percussions décalées.
pub const NEPTUNES2: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Perc, Shaker, Bass808],
    parts: &[
        Part {
            vary: 40,
            ..cell(Kick, KICK, LOUD, MID)
        },
        Part {
            push: [6, 0, 0, 0],
            ..part(Snare, BACKBEAT, LOUD, MID)
        },
        Part {
            vary: 50,
            push: [0, 0, 0, 12],
            ..part(Rim, plus(at(&[7], 60), &[15], 25), MID, GHOST)
        },
        Part {
            presence: 65,
            vary: 40,
            ..part(Hat, plus(at(&[0, 8], 70), &[4, 12, 14], 25), SOFT, GHOST)
        },
        Part {
            presence: 60,
            vary: 50,
            push: [0, 0, 8, 8],
            ..cell(Perc, BELL, MID, SOFT)
        },
        Part {
            presence: 40,
            vary: 60,
            push: [0, 0, 10, 0],
            ..part(Shaker, at(&[2, 6, 10, 14], 35), SOFT, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 54,
    degrees: &[0, 0, 7, 3, 10],
};

/// Le kick de la version 3, d'après les boucles de batterie du kit « Joshhh Y2K `MultiKit` » (audio, tempo dans le
/// nom, début sur le temps ; attaques lues pas par pas, grave contre bruit) : « 00s » 96 BPM kick 0, 3, puis 6 et 10
/// de temps en temps ; « tooswaggy » 97 et « 2019 Pharrell » 110 kick sur le 1 seul ; « neckbreaker » 98 kick 0, 2,
/// 6, 9. Le 3 revient plus souvent, le 10 n'est plus sûr, le 9 s'y substitue parfois.
const KICK3: [u8; 32] = two(
    plus(plus(plus(plus(at(&[0], 100), &[10], 75), &[3], 55), &[6], 30), &[9], 20),
    plus(
        plus(plus(plus(at(&[0], 100), &[3], 50), &[10], 45), &[6, 9], 25),
        &[2, 14, 15],
        15,
    ),
);

/// Les Neptunes, version 3 : le kick d'après les boucles audio, le reste comme la version 2.
pub const NEPTUNES3: Spec = Spec {
    parts: &[
        Part {
            vary: 40,
            ..cell(Kick, KICK3, LOUD, MID)
        },
        Part {
            push: [6, 0, 0, 0],
            ..part(Snare, BACKBEAT, LOUD, MID)
        },
        Part {
            vary: 50,
            push: [0, 0, 0, 12],
            ..part(Rim, plus(at(&[7], 60), &[15], 25), MID, GHOST)
        },
        Part {
            presence: 65,
            vary: 40,
            ..part(Hat, plus(at(&[0, 8], 70), &[4, 12, 14], 25), SOFT, GHOST)
        },
        Part {
            presence: 60,
            vary: 50,
            push: [0, 0, 8, 8],
            ..cell(Perc, BELL, MID, SOFT)
        },
        Part {
            presence: 40,
            vary: 60,
            push: [0, 0, 10, 0],
            ..part(Shaker, at(&[2, 6, 10, 14], 35), SOFT, GHOST)
        },
    ],
    ..NEPTUNES2
};
