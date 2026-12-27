//! La Winners Circle drill : le son de Brooklyn de Sleepy Hallow et Sheff G (le label Winners Circle), produit le
//! plus souvent par Great John. Le tempo de la drill de New York (140 à 161 BPM), mais une batterie vide qui laisse
//! respirer la mélodie : la caisse claire devant (le 3 de la première mesure, le 4 ou le « et » du 4 de la seconde),
//! un kick rare qu'on entend seul, une charleston très clairsemée (des noires, ou un coup toutes les six doubles
//! croches), aucun roulement ou presque, une cymbale au début de la phrase, une 808 longue posée sur les kicks.
//! Voir `docs/rythmes/DRILL.md`.
//!
//! Sources. Mesuré sur l'audio des instrumentales (aucun motif recopié) : « 2055 » (Sleepy Hallow, Great John) à
//! 161 BPM, caisse claire 8 puis 28 (écarts de 1,86 et 1,12 s), charleston sur les noires ; « Everything Lit »
//! (Sheff G, Great John) à 140 BPM, caisse claire 8 puis 30, charleston toutes les six doubles croches, grave toutes
//! les dix. Lu dans trois projets : Music Nick sur Great John (`UddKcV8PBRY` : charleston clairsemée, kick doublé),
//! Ayy Walker (`WX5R6t4O_QQ`, 134 BPM : kick 0 puis 8, clap 8 puis 12, aucune charleston, sub copiée sur le kick),
//! Jay Cactus (`2YPo_sIT_6I`, 144 BPM : « la seconde snare plus retardée », 8 puis 14 ; cymbale 0 et 8). Ce que
//! l'utilisateur entend : « il joue plus sur la snare que sur les kicks », « tu entends le kick, boum, après tu
//! entends les snares », une prod qui respire.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Hat, Kick, Perc, Snare};
use crate::world::data::grid::{GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Le kick : seul au début de la phrase, puis un coup dans la seconde mesure (10 le plus souvent).
const KICK: [u8; 32] = two(
    plus(at(&[0], 100), &[3], 15),
    plus(plus(at(&[10], 60), &[0], 25), &[8], 15),
);

/// La caisse claire, devant : le 3, puis le « et » du 4 (parfois aussi le 4, doublé comme à New York).
const SNARE: [u8; 32] = two(at(&[8], 100), plus(at(&[14], 100), &[12], 35));

/// La charleston très clairsemée : 0, 6 et 12 (un coup toutes les six doubles croches), parfois les noires 4 et 8.
const HAT: [u8; 32] = two(
    [100, 0, 0, 0, 30, 0, 80, 0, 30, 0, 0, 0, 80, 0, 0, 0],
    [100, 0, 0, 0, 30, 0, 80, 0, 30, 0, 0, 0, 80, 0, 0, 0],
);

/// La Winners Circle drill.
pub const WINNERS: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 25,
            ..cell(Kick, KICK, LOUD, MID)
        },
        Part {
            vary: 20,
            ..cell(Snare, SNARE, LOUD, GHOST)
        },
        Part {
            vary: 30,
            presence: 90,
            fill: Fill::Rolls {
                most: 1,
                triplet: false,
            },
            ..cell(Hat, HAT, MID, SOFT)
        },
        Part {
            vary: 30,
            presence: 70,
            ..cell(Perc, two(at(&[0], 60), [0; 16]), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 16, glide: 30 },
    swing: 50,
    degrees: &[0, 0, 0, 3, -2, 5, 7, 8],
};

/// La Winners Circle drill.
pub const WINNERS_META: Meta = Meta {
    id: "winnersdrill",
    label: "Winners Circle drill (Brooklyn aérée)",
    family: "drill",
    tempo: bpm(138, 150, 162),
    feel: Feel::HalfTime,
    specs: &[&WINNERS],
    missing: "validée à l'écoute ; tempo et caisse claire mesurés sur deux instrumentales, kick et charleston moins sûrs",
    doc: "docs/rythmes/DRILL.md",
    bass_name: "808",
    validated_on: Some("2026-12-27"),
};
