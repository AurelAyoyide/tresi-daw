//! Le West Coast bounce : le son de YG sur « Still Brazy » (2016 : « FDT », « Twist My Fingaz », « Why You Always
//! Hatin? », « Police Get Away wit Murder »), produit surtout par Swish, Terrace Martin et Ty Dolla $ign. Plus funk
//! et plus rebondi que le son club de DJ Mustard (`ratchet`). Voir `docs/rythmes/RAP-2000.md`.
//!
//! Sources (2026-12-28), grilles lues au canvas dans le navigateur :
//!
//! - Busy Works Beats, « YG California style tutorial » (`m9cVOycuJgk`, 70 k, 2016, 95 BPM, swing à 0) : kick 0, 6,
//!   8, 9 puis 0, 6, 8, 9, 12, 14 ; clap 4, 12 ; charleston en grappes 1, 3, 4 et 9, 11, 12 (le rebond qui mène au
//!   clap) ;
//! - Jay Cactus, « Hard West-Coast beats from scratch » (`GCWSN8qQoD0`, 61 k, « autour de 100 ») : clap 4, 12 ;
//!   charleston clairsemée avec un roulement ; shaker « juste deux coups » ; stomp, ride, percussion en ornement ;
//! - Servida, « West Coast beats are in » (`DSF-3BLoHpQ`, 135 k) : kick 0, 6, 8 ; gros claps sur 2 et 4 ;
//! - tempo MESURÉ sur les instrumentales (autocorrélation, `WebAudio`) : « Still Brazy » 107, « Twist My Fingaz »
//!   100, « FDT » 98 ;
//! - version 3 : grille LUE DANS LE SON des trois morceaux (repli de l'énergie sur 32 pas, trois bandes, chaque
//!   tampon daté par `playbackTime`, clap calé sur 4, 12, 20, 28) : « FDT » 97 BPM, charleston en croches, accent
//!   sur le 3 ; « Still Brazy » (refait de Reggie Beatz, `Io7NR1gS0Z8`) 106 BPM, kick 0, 6, 8 puis 2, 6, 8,
//!   charleston sur 2 et 10, puis par paires collées 6-7 et 14-15 ; « Twist My Fingaz » 99 BPM, charleston sur les
//!   noires et croches légères. Aucun des trois n'a les grappes de doubles croches 1, 3, 4 du tuto.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Shaker};
use crate::world::data::grid::{LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Le kick : 0, 6 et 8 (trois sources), le 9 collé (Busy Works Beats), 12 et 14 en seconde mesure.
const KICK: [u8; 32] = two(
    plus(plus(plus(at(&[0], 100), &[6], 85), &[8], 75), &[9], 50),
    plus(plus(plus(at(&[0], 100), &[6, 8], 75), &[9], 40), &[12, 14], 40),
);

/// La charleston : les grappes 1, 3, 4 et 9, 11, 12, et des croches douces tirées entre elles.
const HAT: [u8; 16] = plus(at(&[1, 3, 4, 9, 11, 12], 90), &[0, 2, 6, 8, 10, 14], 30);

/// Le West Coast bounce, version 1.
pub const WESTBOUNCE: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Shaker, Perc, Bass808],
    parts: &[
        Part {
            vary: 45,
            ..cell(Kick, KICK, LOUD, MID)
        },
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        Part {
            vary: 40,
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, HAT, MID, SOFT)
        },
        Part {
            presence: 40,
            ..part(OpenHat, at(&[14], 30), MID, SOFT)
        },
        Part {
            presence: 50,
            ..part(Shaker, at(&[6, 14], 45), SOFT, SOFT)
        },
        Part {
            presence: 55,
            vary: 70,
            ..cell(Perc, two(at(&[7], 15), plus(at(&[15], 40), &[7], 15)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 25 },
    swing: 50,
    degrees: &[0, 0, 7, 10, 5, 3],
};

/// Version 2, après l'écoute du 2026-12-28 (« c'est trop, ça ne me laisse pas respirer » ; « deux coups ensemble et
/// un troisième un peu éloigné ») : la charleston joue seulement ses grappes 1, 3, 4 et 9, 11, 12, comme dans la
/// grille de Busy Works Beats, sans croches tirées ni roulement ; le kick perd ses coups ajoutés ; plus de shaker
/// ni d'ouverte ; la percussion reste rare.
const KICK2: [u8; 32] = two(
    plus(plus(plus(at(&[0], 100), &[6], 90), &[8], 70), &[10, 14], 20),
    plus(plus(plus(at(&[0], 100), &[6], 90), &[8, 9], 45), &[3, 14], 20),
);

/// Le West Coast bounce, version 2 : de l'air entre les coups.
pub const WESTBOUNCE2: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 55,
            ..cell(Kick, KICK2, LOUD, MID)
        },
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        Part {
            vary: 35,
            ..part(Hat, plus(at(&[1, 3, 4, 9, 11, 12], 100), &[7, 15], 12), MID, SOFT)
        },
        Part {
            presence: 40,
            vary: 60,
            ..cell(Perc, two(at(&[7], 10), at(&[15], 35)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 3, glide: 25 },
    swing: 50,
    degrees: &[0, 0, 7, 10, 5, 3],
};

/// Version 3, d'après les trois morceaux eux-mêmes : kick 0, 6, 8 puis 2, 6, 8 (« Still Brazy ») ; charleston sur la
/// grille des croches, clairsemée : 2 et 10 en première mesure, paires collées 6-7 et 14-15 en seconde, noires
/// légères (« FDT », « Twist My Fingaz ») ; pas de roulement, pas de shaker ni d'ouverte.
const KICK3: [u8; 32] = two(
    plus(at(&[0, 6, 8], 100), &[9, 14], 15),
    plus(plus(plus(at(&[6], 100), &[8], 75), &[0, 2], 55), &[11, 14], 15),
);

/// La charleston de la version 3.
const HAT3: [u8; 32] = two(
    plus(plus(at(&[2, 10], 99), &[0, 8], 35), &[6, 14], 12),
    plus(plus(plus(at(&[6, 14], 99), &[7, 15], 80), &[2], 40), &[0, 8], 25),
);

/// Le West Coast bounce, version 3 : la grille des morceaux.
pub const WESTBOUNCE3: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 30,
            ..cell(Kick, KICK3, LOUD, MID)
        },
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        Part {
            vary: 35,
            ..cell(Hat, HAT3, MID, SOFT)
        },
        Part {
            presence: 35,
            vary: 60,
            ..cell(Perc, two(at(&[7], 10), at(&[15], 30)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 3, glide: 25 },
    swing: 50,
    degrees: &[0, 0, 7, 10, 5, 3],
};

/// Le West Coast bounce (YG, « Still Brazy », 2016).
pub const WESTBOUNCE_META: Meta = Meta {
    id: "westbounce",
    label: "West Coast bounce (son YG « Still Brazy », 2016)",
    family: "rap 2000",
    tempo: bpm(92, 99, 110),
    feel: Feel::Normal,
    specs: &[&WESTBOUNCE, &WESTBOUNCE2, &WESTBOUNCE3],
    missing: "validée à l'écoute le 2026-12-28 (version 3, grille lue dans le son des morceaux) ; sons et basse funk à faire",
    doc: "docs/rythmes/RAP-2000.md",
    bass_name: "Bass",
    validated_on: Some("2026-12-28"),
};
