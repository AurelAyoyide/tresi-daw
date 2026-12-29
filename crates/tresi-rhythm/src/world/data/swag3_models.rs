//! Les modèles du swag (version 3, 2026-12-29) : le « 2000s swag » d'aujourd'hui, celui de la chaîne prodbycircus et
//! des beats à la Lil Tecca (90 à 110 BPM : « you want to be anywhere from 90 to 110 BPM »). La version 2 (la snap
//! music de 2007) visait la mauvaise cible. Un modèle par tuto, grille lue dans FL Studio ou dans le son de la boucle
//! finale (repli de l'énergie sur 32 pas ; voir `docs/rythmes/RAP-2000.md`) :
//!
//! - prodbycircus, « How to make 2000s swag » (`TQVS2ktgKqM`, 327 k) : 105 BPM, grille lue dans le channel rack ;
//! - shonci et Mayze, « making a 2000s beat » (`b2ggdJB4HdQ`) : 96 BPM, mesuré ;
//! - prodbycircus, « How to make futuristic swag » (`aVbi4otW5ys`) : 109 BPM, mesuré, charleston « two-step » ;
//! - prodbycircus, « How to make 8-bit swag » (`bv1odLVs4SM`) : 99 BPM, mesuré, charleston en croches avec swing ;
//! - prodbycircus, « How to make 90s swag » (`57XWfB2q3bk`) : 93 BPM, mesuré, swing poussé (« cranked ») ;
//! - prodbycircus, « How to make chinese swag » (`guLJvaRTTc4`) : 106 BPM, mesuré, grille lue dans la playlist.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Shaker};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Les pistes, les mêmes pour tous les modèles : le triangle et la cloche jouent sur la piste cowbell.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Shaker, Perc, Cowbell, Bass808];

/// Un kick de deux mesures qui varie peu, avec un coup rare et léger sur ses pas vides en fin de temps.
const fn kick(steps: [u8; 32]) -> Part {
    let mut steps = steps;
    let spare = [3, 15, 19, 31];
    let mut i = 0;
    while i < spare.len() {
        if steps[spare[i]] == 0 {
            steps[spare[i]] = 20;
        }
        i += 1;
    }
    Part {
        vary: 40,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Le clap sur 2 et 4 (« clap on the two and four »).
const CLAP: Part = part(Clap, BACKBEAT, LOUD, MID);

/// Une piste qui ne joue pas dans ce modèle.
const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Une piste de deux mesures, présente dans `presence` % des boucles.
const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 45,
        ..cell(key, steps, MID, GHOST)
    }
}

/// Un modèle : ses sept pistes de batterie, sa 808 courte qui suit le kick (« copy the kick pattern, paste into
/// 808 », decay raccourci), son swing.
const fn model(parts: &'static [Part], swing: u32) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 4, glide: 15 },
        swing,
        degrees: &[0, 0, 5, 7, 8],
    }
}

/// Le tuto « 2000s swag » de prodbycircus (105 BPM), lu dans le channel rack : kick 0, 10 puis 0, 7, 10 ; clap 2 et
/// 4 ; le shaker qui fait le rebond (« this is where the bounce is at ») 0, 3, 6, 7, 10, 14, 15 puis 2, 6, 8, 9, 11,
/// 14, 15 ; une percussion juste après chaque clap (5, 13) ; deux coups sur 2, 3 en début de boucle et trois sur 12,
/// 13, 14 en fin ; un triangle sur 14 ; la charleston ouverte qui mène au clap (2, tenue jusqu'au 4).
pub const CIRCUS: Spec = model(
    &[
        kick(two(at(&[0, 10], 100), at(&[0, 7, 10], 100))),
        CLAP,
        off(Hat),
        light(OpenHat, two(at(&[2], 99), at(&[2], 99)), 90),
        light(
            Shaker,
            two(at(&[0, 3, 6, 7, 10, 14, 15], 99), at(&[2, 6, 8, 9, 11, 14, 15], 99)),
            100,
        ),
        light(
            Perc,
            two(
                plus(at(&[5, 13], 99), &[2, 3], 55),
                plus(at(&[5, 13], 99), &[12, 14], 45),
            ),
            100,
        ),
        light(Cowbell, two(at(&[14], 70), [0; 16]), 70),
    ],
    50,
);

/// shonci et Mayze (96 BPM, mesuré sur la boucle finale) : kick 0, 10 et un coup sur 14 en seconde mesure ; clap 2
/// et 4 ; un coup aigu fort sur 7, avant le 3 ; une charleston légère sur 2 et 10.
const SHONCI: Spec = model(
    &[
        kick(two(at(&[0, 10], 100), plus(at(&[0, 10], 100), &[14], 60))),
        CLAP,
        light(Hat, two(at(&[2, 10], 45), at(&[2, 10], 45)), 60),
        off(OpenHat),
        off(Shaker),
        light(Perc, two(at(&[7], 99), at(&[7], 99)), 100),
        off(Cowbell),
    ],
    52,
);

/// Le « futuristic swag » (109 BPM, mesuré) : kick 0, 11 puis 0, 7, 11 ; clap 2 et 4 ; la charleston « two-step »
/// sur les contretemps (2, 6, 10, 14) ; l'ouverte qui s'arrête au clap (2) et une en fin de mesure (14) ; un shaker
/// sur les temps, un coup sur deux plus doux ; des percussions doublées sur le kick.
const FUTURE: Spec = model(
    &[
        kick(two(at(&[0, 11], 100), at(&[0, 7, 11], 100))),
        CLAP,
        light(Hat, two(at(&[2, 6, 10, 14], 99), at(&[2, 6, 10, 14], 99)), 100),
        light(OpenHat, two(at(&[2], 80), plus(at(&[2], 80), &[14], 70)), 80),
        light(Shaker, two(at(&[0, 4, 8, 12], 60), at(&[0, 4, 8, 12], 60)), 70),
        light(Perc, two(at(&[0, 11], 50), at(&[0, 7, 11], 50)), 60),
        off(Cowbell),
    ],
    50,
);

/// Le « 8-bit swag » (99 BPM, mesuré) : kick 0, 10 puis 0, 2, 9 ; clap 2 et 4 ; « really simple hats » en croches,
/// avec le swing de FL ; une ouverte rare en fin de mesure.
const EIGHTBIT: Spec = model(
    &[
        kick(two(at(&[0, 10], 100), at(&[0, 2, 9], 100))),
        CLAP,
        light(Hat, two(EIGHTHS, EIGHTHS), 100),
        light(OpenHat, two([0; 16], at(&[14], 60)), 50),
        off(Shaker),
        off(Perc),
        off(Cowbell),
    ],
    58,
);

/// Le « 90s swag » (93 BPM, mesuré) : le boom bap de New York revu swag, swing poussé ; kick 0, 7 et parfois 14 ;
/// caisse claire (piste clap) 2 et 4 ; charleston en croches appuyée sur le 3 ; un triangle ou un stomp rare.
const NINETIES: Spec = model(
    &[
        kick(two(at(&[0, 7], 100), plus(at(&[0, 7], 100), &[14], 50))),
        CLAP,
        light(Hat, two(plus(EIGHTHS, &[8], 99), plus(EIGHTHS, &[8], 99)), 100),
        off(OpenHat),
        off(Shaker),
        light(Perc, two(at(&[6], 40), at(&[6], 40)), 50),
        off(Cowbell),
    ],
    62,
);

/// Le « chinese swag » (106 BPM, mesuré ; grille lue dans la playlist) : kick 0, 5, 8, 13 puis 0, 5, 8, 15 ; clap 2
/// et 4 ; coups sur les contretemps de croche ; une boucle de shaker douce ; des « 2000s perks » rares.
const CHINESE: Spec = model(
    &[
        kick(two(
            plus(at(&[0, 8], 100), &[5, 13], 75),
            plus(at(&[0, 8], 100), &[5, 15], 75),
        )),
        CLAP,
        light(Hat, two(at(&[2, 6, 10, 14], 99), at(&[2, 6, 10, 14], 99)), 100),
        off(OpenHat),
        light(Shaker, two(EIGHTHS, EIGHTHS), 60),
        light(Perc, two(at(&[3, 11], 40), at(&[3, 11], 40)), 50),
        off(Cowbell),
    ],
    52,
);

/// Les modèles de la version 3 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&CIRCUS, &SHONCI, &FUTURE, &EIGHTBIT, &NINETIES, &CHINESE];
