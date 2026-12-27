//! La famille afro : un shaker en doubles croches qui balance, un kick qui évite les temps forts, la clave au rim.
//!
//! Sources : guides de production croisés (`Splice`, `Audeobox`, `Samplefocus`, `RouteNote`) : 95 à 118 BPM, shaker
//! en doubles croches aux forces variées, kick inégal (pas le kick à chaque temps), un motif de clave 3-2 au rim,
//! congas dans les trous ; afro trap : les percussions afro sur la 808 et les charlestons de la trap. Voir
//! `docs/rythmes/AFRO.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, CLAVE, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "afro",
    tempo: bpm(95, 105, 118),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI (le kit « Afrobeat Drumkit » n'a que des sons)",
    doc: "docs/rythmes/AFRO.md",
    bass_name: "808",
    validated_on: None,
};

/// Le kick de l'afrobeats : le 1 sûr, puis des coups qui évitent les temps.
const KICK: [u8; 16] = [100, 0, 0, 30, 0, 0, 60, 0, 45, 0, 40, 0, 0, 0, 20, 0];
/// La basse de l'afrobeats, qui répond aux trous du kick.
const BASS: Bass = Bass::Own {
    steps: two(
        [100, 0, 0, 40, 0, 0, 70, 0, 40, 0, 60, 0, 0, 0, 30, 0],
        [100, 0, 0, 40, 0, 0, 70, 0, 0, 0, 60, 0, 40, 0, 30, 0],
    ),
    len: 2,
    glide: 10,
};
/// Les congas dans les trous.
const CONGA: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 50, 0, 40, 0, 55];

/// Le kick de l'afrobeats d'après Audeobox : le 1, le « et » du 2, le 3 plus doux, le « et » du 4 une mesure sur deux.
/// Le kick de l'afrobeats : à chaque temps (« constant kick », dans deux tutos `YouTube`), avec les coups de plus
/// d'Audeobox (6, 10, 14) en légères variantes.
const AFROBEATS_KICK: [u8; 32] = two(
    [100, 0, 0, 0, 100, 0, 25, 0, 100, 0, 20, 0, 100, 0, 15, 0],
    [100, 0, 0, 0, 100, 0, 25, 0, 100, 0, 20, 0, 100, 0, 40, 0],
);

const AFROBEATS: Spec = Spec {
    tracks: &[Kick, Rim, Clap, Shaker, Conga, Hat, Bass808],
    parts: &[
        cell(Kick, AFROBEATS_KICK, LOUD, MID),
        part(Rim, plus(at(&[0, 3, 6, 8, 11, 14], 100), &[10, 12], 20), MID, SOFT),
        part(Clap, plus(BACKBEAT, &[13], 20), LOUD, MID),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            vary: 50,
            presence: 80,
            ..part(Conga, CONGA, MID, SOFT)
        },
        Part {
            presence: 60,
            ..part(Hat, at(&[0, 2, 4, 6, 8, 10, 12, 14], 60), SOFT, GHOST)
        },
    ],
    bass: BASS,
    swing: 54,
    degrees: &[0, 0, 7, 5, 10, 3],
};

/// L'afrobeats (Nigeria).
pub const AFROBEATS_META: Meta = Meta {
    id: "afrobeats",
    label: "afrobeats",
    specs: &[
        &AFROBEATS,
        &crate::world::data::afro2::AFROBEATS2,
        &crate::world::data::afro3::AFROBEATS3,
        &crate::world::data::afro3::AFROBEATS4,
    ],
    tempo: bpm(95, 100, 118),
    missing: "écoute de l'utilisateur (version 4 : shaker dense et croche avancée relevés dans cinq projets ; versions 1 à 3 \
              refusées ou mises de côté à l'écoute)",
    ..BASE
};

/// L'afroswing : l'afrobeats de Londres, un peu de dancehall (rim en 3 + 3 + 2) et une 808 qui glisse.
const AFROSWING: Spec = Spec {
    tracks: &[Kick, Rim, Clap, Shaker, Hat, Bass808],
    parts: &[
        part(Kick, KICK, LOUD, MID),
        part(Rim, at(&[3, 6, 11, 14], 90), MID, SOFT),
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, plus(EIGHTHS, &[7, 15], 30), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 30 },
    swing: 54,
    degrees: &[0, 0, 7, 5, -2],
};

/// L'afroswing (Royaume-Uni).
pub const AFROSWING_META: Meta = Meta {
    id: "afroswing",
    label: "afroswing",
    tempo: bpm(88, 100, 112),
    specs: &[
        &AFROSWING,
        &crate::world::data::afro2::AFROSWING2,
        &crate::world::data::afro4::AFROSWING3,
    ],
    missing: "le « bounce », cinq projets lus, basse comprise (version 3)",
    validated_on: Some("2026-12-27"),
    ..BASE
};

/// L'azonto : l'afro-pop ghanéen, plus rapide, snare sur le 2 et le 4, toms qui répondent.
const AZONTO: Spec = Spec {
    tracks: &[Kick, Snare, Shaker, Tom, Conga, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 70, 0, 100, 0, 0, 0, 0, 0, 50, 0], LOUD, MID),
        part(Snare, at(&[4, 12], 100), LOUD, MID),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Tom, at(&[3, 7, 11, 15], 40), MID, SOFT)
        },
        part(Conga, CONGA, MID, SOFT),
    ],
    bass: BASS,
    swing: 53,
    degrees: &[0, 0, 7, 5],
};

/// L'azonto (Ghana).
pub const AZONTO_META: Meta = Meta {
    id: "azonto",
    label: "azonto",
    tempo: bpm(110, 120, 128),
    specs: &[&AZONTO],
    ..BASE
};

/// L'afro trap : la 808, le clap et les charlestons de la trap, les congas et le rim de l'afrobeats.
const AFROTRAP: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Hat, Conga, Bass808],
    parts: &[
        part(Kick, plus(KICK, &[8], 70), LOUD, MID),
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        part(Rim, plus(CLAVE, &[0], 50), MID, SOFT),
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 40), MID, SOFT)
        },
        Part {
            vary: 50,
            ..part(Conga, CONGA, MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 30 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};

/// L'afro trap (France, MHD).
pub const AFROTRAP_META: Meta = Meta {
    id: "afrotrap",
    label: "afro trap",
    tempo: bpm(95, 122, 130),
    specs: &[
        &AFROTRAP,
        &crate::world::data::afro2::AFROTRAP2,
        &crate::world::data::afro5::AFROTRAP3,
    ],
    missing: "écoute de l'utilisateur (version 3 : quatre projets lus, basse comprise ; versions 1 et 2 refusées ou \
              mises de côté à l'écoute)",
    ..BASE
};

/// Le bongo flava : afrobeats et zouk de Tanzanie, plus lent et plus doux.
const BONGO: Spec = Spec {
    tracks: &[Kick, Rim, Shaker, Conga, Bass808],
    parts: &[
        part(Kick, KICK, MID, SOFT),
        part(Rim, at(&[3, 6, 10, 12], 85), MID, SOFT),
        part(Shaker, SHAKER, SOFT, GHOST),
        part(Conga, CONGA, MID, SOFT),
    ],
    bass: BASS,
    swing: 55,
    degrees: &[0, 0, 7, 5, 9],
};

/// Le bongo flava (Tanzanie).
pub const BONGO_META: Meta = Meta {
    id: "bongoflava",
    label: "bongo flava",
    tempo: bpm(90, 98, 108),
    specs: &[&BONGO],
    ..BASE
};

/// La champeta : le soukous de Carthagène, kick sur le 1 et le 3, snare sur le 2 et le 4, toms en contretemps.
const CHAMPETA: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Tom, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 14], 35), LOUD, MID),
        part(Snare, plus(at(&[4, 12], 100), &[7, 15], 25), LOUD, SOFT),
        part(Hat, plus(EIGHTHS, &[3, 11], 30), MID, SOFT),
        Part {
            vary: 50,
            ..part(Tom, at(&[2, 6, 10, 13], 45), MID, SOFT)
        },
    ],
    bass: BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// La champeta (Colombie).
pub const CHAMPETA_META: Meta = Meta {
    id: "champeta",
    label: "champeta",
    tempo: bpm(105, 115, 125),
    specs: &[&CHAMPETA],
    ..BASE
};
