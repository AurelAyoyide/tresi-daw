//! La drill planante de Brooklyn (Sleepy Hallow, Sheff G, souvent produits par Great John, 2019 et après) : le
//! squelette de la drill de New York, mais lent et aéré, pour laisser respirer une mélodie triste de guitare ou de
//! piano. Une caisse claire toutes les trois secondes environ (le 3 d'une mesure à 70 à 90 BPM), la seconde souvent
//! retardée (le « et » du 4) ; un kick rare doublé au début de la mesure ; une charleston clairsemée avec un petit
//! roulement de trois doubles croches avant le temps ; une cymbale qui marque le début de la phrase ; la 808 posée
//! sur les kicks. Voir `docs/rythmes/DRILL.md`.
//!
//! Sources, lues dans la grille de pas ou le piano roll (aucun motif recopié) : Music Nick, « comment Great John fait
//! ses instrus pour Sleepy Hallow » (`UddKcV8PBRY`, 21 k : snare sur le 3 de chaque mesure, une fois le « et » du 4
//! en quatre mesures ; kick 0, 2 puis 0, 3 puis 0, 1 puis 0, 3, 6 ; charleston 0, 2, 6, 12, 13, 14 puis 0, 3, 8, 9,
//! 12, 13, 14 ; une charleston ouverte au début) ; Ayy Walker, « pour Sheff G et Sleepy Hallow » (`WX5R6t4O_QQ`,
//! 8,4 k, 134 BPM : « le rebond classique de New York », kick 0 puis 8, clap 8 puis 12, pas de charleston, la sub
//! copiée sur le kick, glissés ajoutés) ; Jay Cactus, « Sheff G, drill de Brooklyn » (`2YPo_sIT_6I`, 29 k,
//! 144 BPM : « la seconde snare plus retardée », snare 8 puis 14 ; kick 0 puis 10 ou 12 ; charleston par paires ;
//! cymbale 0 et 8 coupée par la snare ; 808 sur la fondamentale avec glissés ; « un ou deux instruments »). Le tempo,
//! mesuré sur l'audio : la phrase de batterie revient toutes les 3,43 s dans « Everything Lit » (Sheff G, 70 BPM) et
//! toutes les 2,98 s dans « 2055 » (Sleepy Hallow, 81 BPM) ; le projet de Music Nick est à 90 BPM. L'utilisateur
//! entend ces morceaux plus lents et plus planants que la drill de New York : la première version, à 150 BPM, était
//! trop rapide.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Le kick : le début de la mesure, souvent doublé juste après (2 ou 3) ; dans la seconde mesure, un coup décalé.
const KICK: [u8; 32] = two(
    plus(plus(at(&[0], 100), &[2], 35), &[3], 25),
    plus(plus(at(&[10], 45), &[12], 40), &[0, 8], 25),
);

/// La caisse claire : le 3 de la première mesure ; dans la seconde, le « et » du 4, parfois le 3 comme la première.
const SNARE: [u8; 32] = two(at(&[8], 100), plus(at(&[14], 100), &[8], 20));

/// La charleston clairsemée : 0 et 6 posés, quelques coups entre, trois doubles croches avant le temps (12 à 14).
const HAT: [u8; 32] = two(
    [100, 0, 35, 35, 0, 0, 100, 0, 25, 0, 0, 0, 60, 45, 60, 0],
    [100, 0, 0, 70, 0, 0, 35, 0, 70, 45, 0, 0, 60, 45, 60, 0],
);

/// La drill planante de Brooklyn.
pub const DRILLPLANANTE: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 35,
            ..cell(Kick, KICK, LOUD, MID)
        },
        Part {
            vary: 25,
            ..cell(Snare, SNARE, LOUD, GHOST)
        },
        Part {
            vary: 40,
            presence: 85,
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..cell(Hat, HAT, MID, SOFT)
        },
        Part {
            vary: 40,
            presence: 70,
            ..cell(Perc, two(plus(at(&[0], 60), &[8], 25), [0; 16]), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 8, glide: 35 },
    swing: 50,
    degrees: &[0, 0, 0, 3, -2, 5, 7, 8],
};

/// La drill planante de Brooklyn.
pub const DRILLPLANANTE_META: Meta = Meta {
    id: "drillplanante",
    label: "drill planante de Brooklyn",
    family: "drill",
    tempo: bpm(70, 80, 92),
    feel: Feel::HalfTime,
    specs: &[&DRILLPLANANTE],
    missing: "écoute de l'utilisateur ; trois projets lus, tempo mesuré sur deux morceaux ; la seconde caisse claire varie (8, 12 ou 14)",
    doc: "docs/rythmes/DRILL.md",
    bass_name: "808",
    validated_on: None,
};
