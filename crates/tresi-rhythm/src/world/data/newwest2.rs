//! La West Coast trap (new west), version 2 : douze modèles. La version 1 en avait cinq, lus sur quatre morceaux et un
//! tuto de 6 k vues ; la version 2 relit tout avec un enregistrement exact du son (le flux de la page enregistré puis
//! décodé, chaque trame datée à l'échantillon près ; le navigateur caché ne perd plus rien) et ajoute deux morceaux
//! de `PayGotti` et cinq type beats de plus de 60 k vues. Grilles : énergie en trois bandes, attaques repliées sur 16
//! et 32 pas au tempo le plus net, clap calé sur 4 et 12, le 1 là où le grave frappe le plus.
//!
//! Ce que les quatorze sources disent ensemble : clap sur 2 et 4 partout ; aucune charleston régulière (la bande
//! aiguë ne montre que le clap et des percussions) ; kick sur le 1, plus un ou deux coups pris dans 3, 6, 10, 14 ;
//! des percussions sur 3 et 6, souvent 14 ; 85 à 98 BPM (93 au milieu). Voir `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{Hat, OpenHat, Perc, Rim};
use crate::world::data::grid::{at, plus};
use crate::world::data::newwest::{BURN, CLAP, EVIL, IIINFINITE, UBER, kick, light, model, off};
use crate::world::spec::{Spec, two};

/// « GTA » relu (80,5 BPM) : le grave frappe sur 0 et 6 dans les deux mesures, puis 12 ou 9 ; le groupe de coups 12,
/// 13, 14 une mesure sur deux ; aucune charleston.
pub const GTA2: Spec = model(&[
    kick(two(plus(at(&[0, 6], 100), &[12], 50), plus(at(&[0, 6], 100), &[9], 50))),
    CLAP,
    light(Perc, two([0; 16], at(&[12, 13, 14], 100)), 100),
    light(Rim, two(at(&[1, 8], 45), at(&[1, 8], 45)), 60),
    off(Hat),
    off(OpenHat),
]);

/// « Stranger » (instrumentale officielle `uY9WN-n2ayo`, 93 k, 98 BPM) : kick 0 et 10, de petits 3 et 6 ; clap 2 et
/// 4 ; un coup de percussion sur 10 ; rien d'autre.
const STRANGER: Spec = model(&[
    kick(two(plus(at(&[0, 10], 100), &[3, 6], 35), at(&[0, 10], 100))),
    CLAP,
    light(Perc, two(at(&[10], 60), at(&[10], 60)), 70),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// « Little Do You Know » (audio officiel `xoFTTBTGecA`, 93 BPM, lu sous la voix) : kick sur le 1, de petits 3, 6,
/// 12 ; percussions 6 et 10, parfois 14.
const LITTLE: Spec = model(&[
    kick(two(plus(at(&[0], 100), &[3, 6], 40), plus(at(&[0], 100), &[12], 40))),
    CLAP,
    light(
        Perc,
        two(plus(at(&[6, 10], 100), &[14], 50), plus(at(&[6, 10], 100), &[14], 60)),
        100,
    ),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// Type beat « Catch Sum » (GBMP, `PWZt3yzu-jc`, 270 k, 95 BPM) : kick 0, 6, 10 ; clap 2 et 4 ; percussion sur le 3
/// (pas 8), de petits 3 et 6.
const CATCH: Spec = model(&[
    kick(two(
        plus(at(&[0, 6, 10], 100), &[12], 40),
        plus(at(&[0, 6, 10], 100), &[3], 30),
    )),
    CLAP,
    light(
        Perc,
        two(plus(at(&[8], 100), &[3, 6], 50), plus(at(&[8], 100), &[6], 50)),
        100,
    ),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// Type beat « Beggin » (`uSnZRKFJkgw`, 154 k, 93 BPM) : kick 0, 6, 10 puis 0, 6, 10, 14, comme « Uber Eats » ; clap
/// seul en haut ; une percussion rare sur 8.
const BEGGIN: Spec = model(&[
    kick(two(
        plus(at(&[0, 6, 10], 100), &[3], 30),
        plus(at(&[0, 6, 10, 14], 100), &[11], 30),
    )),
    CLAP,
    light(Perc, two(at(&[8], 40), at(&[8], 40)), 50),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// Type beat « intro » (`_a-bDzplQ8M`, 205 k, 90 BPM) : kick 0, 3, 6 (le tresillo) ; percussions 10 et 14, parfois
/// 3.
const INTRO: Spec = model(&[
    kick(two(at(&[0, 3, 6], 100), plus(at(&[0, 3, 6], 100), &[12], 40))),
    CLAP,
    light(
        Perc,
        two(plus(at(&[10], 100), &[14], 50), plus(at(&[10, 14], 100), &[3], 40)),
        100,
    ),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// Type beat « Me and the… » (`PayGotti` x EBK Jaaybo, `v4PWrGlg1qI`, 136 k, 89 BPM) : kick 0 et 10, comme le tuto
/// d'`IIInfinite` ; percussions 6 et 8, parfois 3 et 14.
const JAAYBO: Spec = model(&[
    kick(two(at(&[0, 10], 100), plus(at(&[0, 10], 100), &[15], 40))),
    CLAP,
    light(
        Perc,
        two(plus(at(&[6, 8], 100), &[3], 50), plus(at(&[6], 100), &[3, 14], 50)),
        100,
    ),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// Type beat « Without You » (`qo0Ew3zdMyk`, 66 k, 95 BPM) : presque vide, comme « GTA » : kick sur le 1, un 10 une
/// fois sur deux ; percussions 3 puis 9.
const WITHOUT: Spec = model(&[
    kick(two(plus(at(&[0], 100), &[3, 6], 30), plus(at(&[0], 100), &[10], 60))),
    CLAP,
    light(
        Perc,
        two(plus(at(&[3], 100), &[6], 50), plus(at(&[9], 100), &[10], 50)),
        100,
    ),
    off(Rim),
    off(Hat),
    off(OpenHat),
]);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[
    &GTA2,
    &BURN,
    &UBER,
    &EVIL,
    &IIINFINITE,
    &STRANGER,
    &LITTLE,
    &CATCH,
    &BEGGIN,
    &INTRO,
    &JAAYBO,
    &WITHOUT,
];
