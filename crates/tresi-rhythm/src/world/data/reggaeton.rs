//! Les reggaetons, relevés image par image dans des projets FL Studio sur `YouTube` (2026-12-26). Une grille de FL a
//! des groupes de quatre pas gris (0 à 3, 8 à 11) et rouges (4 à 7, 12 à 15).
//!
//! Les trois dembows des années 2000, d'après deux sources qui s'accordent :
//! - Crivas, « Los 3 mejores DEMBOWS de REGGAETON » (70 k vues, 90 à 95 BPM) : le dembow « de toujours » (un kick sur
//!   0 et 8, un second sur 4 et 12, le palito sur 2 et 10, la snare sur 3, 6, 11, 14) ; le « Rich » de « Rakata »
//!   (kick à chaque temps, shaker sur les kicks, un tic sur 0, 1, 4, 5, 8, 9, 12, 13) ; le plus ancien (snare sur 0,
//!   3, 6, 8, 11, 14, charleston sur chaque pas jusqu'à la dernière snare). Le reggaeton d'aujourd'hui n'a plus de
//!   palito ni de second kick ;
//! - `CarlitosWayz12`, « 3 Types Reggaeton Beat Dembows » (199 k vues, 95 BPM) : les mêmes trois, nommés « pareo »
//!   (charleston en croches, timbales, roulement de timbal), « classic » (« Tiburón », snare sur 0, 3, 6, 8, 11, 14,
//!   conga sur 2, 7, 10, 15) et « rich » (une cloche deux pas sur quatre, parfois trois).
//!
//! Le reggaeton moderne : Tainy (« Falta », Pitchfork, 1,2 M de vues) à 82 BPM, kick en deux sons sur 0 et 8 puis 4
//! et 12 ; Servida Music (532 k vues) : kick à chaque temps qui avance au pas 11 en fin de cellule, deux snares sur
//! 3, 6, 11, 14, un shaker et une perc.

use crate::note::TrackKey::{Bass808, Conga, Cowbell, Hat, Kick, Perc, Rim, Shaker, Snare};
use crate::world::data::dembow::{BASE, DEMBOW_BASS};
use crate::world::data::grid::{DEMBOW, FOUR, GHOST, LOUD, MID, SOFT, TRESILLO, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Fill, Part, Spec, cell, part, two};

/// Le reggaeton classique (dembow « pareo ») : kick à chaque temps, palito sur 2 et 10, snare du dembow et son
/// roulement de fin de phrase, charleston en croches, timbal rare.
pub const CLASSIC: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Hat, Perc, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            presence: 80,
            vary: 40,
            ..part(Rim, plus(at(&[2, 10], 99), &[6, 14], 12), MID, SOFT)
        },
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, DEMBOW, LOUD, SOFT)
        },
        Part {
            vary: 50,
            ..part(Hat, plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 85), &[7, 15], 12), MID, SOFT)
        },
        Part {
            presence: 60,
            vary: 60,
            ..cell(Perc, two(at(&[15], 8), at(&[7, 13, 15], 18)), MID, SOFT)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5, 3, -2],
};

/// Le reggaeton des années 2000, version 2 : le dembow « pareo » de Crivas et de `CarlitosWayz12`.
pub const REGGAETON_META: Meta = Meta {
    id: "reggaeton",
    label: "reggaeton classique",
    specs: &[&crate::world::data::dembow::REGGAETON, &CLASSIC],
    missing: "positions de deux projets `YouTube` (Crivas, CarlitosWayz12), voir `reggaeton.rs`",
    ..BASE
};

/// Le dembow « Rich » (« Rakata ») : kick à chaque temps, shaker avec lui, un tic par paires, la snare du dembow.
const RICH: Spec = Spec {
    tracks: &[Kick, Snare, Shaker, Cowbell, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, DEMBOW, LOUD, SOFT)
        },
        Part {
            vary: 40,
            ..part(Shaker, plus(at(&[0, 4, 8, 12], 85), &[2, 10], 15), SOFT, GHOST)
        },
        Part {
            vary: 50,
            ..cell(
                Cowbell,
                two(
                    plus(at(&[0, 4, 8, 12], 100), &[1, 5, 9, 13], 80),
                    plus(plus(at(&[0, 4, 8, 12], 100), &[1, 5, 9, 13], 80), &[2, 14], 25),
                ),
                MID,
                SOFT,
            )
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 3, -2],
};

/// Le dembow « Rich » (Porto Rico, années 2000).
pub const RICH_META: Meta = Meta {
    id: "reggaetonrich",
    label: "reggaeton rich",
    tempo: bpm(88, 95, 102),
    specs: &[&RICH],
    missing: "positions de deux projets `YouTube` (Crivas, CarlitosWayz12)",
    ..BASE
};

/// Le plus ancien dembow (« Tiburón ») : snare sur 0, 3, 6, 8, 11, 14, charleston en doubles croches jusqu'à la
/// dernière snare de chaque demi-mesure, conga sur 2, 7, 10, 15.
const OLD: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Conga, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            vary: 50,
            ..cell(Snare, two(TRESILLO, plus(TRESILLO, &[15], 25)), LOUD, SOFT)
        },
        Part {
            vary: 50,
            ..part(
                Hat,
                plus(
                    plus(at(&[0, 2, 4, 8, 10, 12], 99), &[1, 3, 5, 9, 11, 13], 70),
                    &[6, 14],
                    20,
                ),
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 70,
            vary: 50,
            ..part(Conga, plus(at(&[2, 10], 80), &[7, 15], 55), MID, SOFT)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// Le reggaeton old school (Porto Rico, Panama, années 1990).
pub const OLD_META: Meta = Meta {
    id: "reggaetonoldschool",
    label: "reggaeton old school",
    tempo: bpm(85, 92, 100),
    specs: &[&OLD, &crate::world::data::reggaeton2::OLD2],
    missing: "écoute de la version 2 (le tom de Crivas) ; positions de deux projets `YouTube` (Crivas, CarlitosWayz12)",
    validated_on: None,
    ..BASE
};

/// Le reggaeton moderne : un seul kick à chaque temps (il avance parfois au pas 11), la snare du dembow sans palito,
/// un shaker léger, une charleston rare.
const MODERN: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Shaker, Perc, Bass808],
    parts: &[
        Part {
            vary: 50,
            ..cell(Kick, two(FOUR, plus(plus(FOUR, &[12], 75), &[11], 25)), LOUD, MID)
        },
        part(Snare, DEMBOW, LOUD, SOFT),
        Part {
            presence: 50,
            vary: 50,
            ..part(Hat, plus(at(&[2, 6, 10, 14], 70), &[0, 8], 30), MID, SOFT)
        },
        Part {
            presence: 80,
            vary: 50,
            ..part(
                Shaker,
                plus(at(&[2, 6, 10, 14], 85), &[0, 4, 8, 12, 3, 11], 30),
                SOFT,
                GHOST,
            )
        },
        Part {
            presence: 60,
            vary: 60,
            ..cell(Perc, two([0; 16], at(&[7, 15], 22)), MID, SOFT)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5, 3, -2],
};

/// Le reggaeton moderne (Porto Rico, Colombie, depuis 2017).
pub const MODERN_META: Meta = Meta {
    id: "reggaetonmoderne",
    label: "reggaeton moderne",
    tempo: bpm(80, 90, 100),
    specs: &[&MODERN, &crate::world::data::reggaeton2::MODERN2],
    missing: "écoute de la version 2 (sans charleston) ; Tainy (Pitchfork), Servida Music et Crivas, voir `reggaeton2.rs`",
    validated_on: None,
    ..BASE
};
