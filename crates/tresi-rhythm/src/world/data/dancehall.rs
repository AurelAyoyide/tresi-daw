//! La famille dancehall : la figure de deux croches pointées et une croche (3 + 3 + 2) partagée entre le kick et la
//! snare, et ses enfants : dancehall trap, shatta de Martinique, afro-dancehall, gengetone, reggae.
//!
//! Sources : `MusicRadar`, « How to program dancehall drum patterns » (deux croches pointées puis une croche, répartis
//! librement entre kick et snare, souvent sur un kick à chaque temps) ; Soundtrap, « The Art of Dancehall » (snare ou
//! clap sur 4, 7, 12, 15 en comptant de 1) ; Billboard France, « Shatta, bouyon » (le shatta vient du dancehall, à
//! Fort-de-France) ; tempos du shatta autour de 100 BPM (`SongBPM`, `songdata.io`). Voir `docs/rythmes/DANCEHALL.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Cowbell, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{DEMBOW, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
pub(crate) const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "dancehall",
    tempo: bpm(88, 100, 112),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/DANCEHALL.md",
    bass_name: "808",
    validated_on: None,
};

/// Le kick du dancehall : le 1 et le 3 sûrs, la croche pointée (pas 6) et la fin de mesure souvent.
const KICK: [u8; 16] = [100, 0, 0, 0, 25, 0, 55, 0, 100, 0, 0, 0, 25, 0, 40, 0];

/// Le dancehall d'après `MusicRadar` : le kick sur les 1re et 4e doubles croches du 1 et du 3 (0, 3, 8, 11), la snare
/// sur la dernière croche de chaque groupe (6, 14) ; l'autre forme (snare sur toute la cellule, kick à chaque temps)
/// reste en coups possibles.
const DANCEHALL: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Perc, Bass808],
    parts: &[
        part(
            Kick,
            [100, 0, 0, 80, 20, 0, 0, 0, 100, 0, 0, 80, 20, 0, 0, 0],
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(at(&[6, 14], 100), &[3, 11], 25), LOUD, SOFT)
        },
        Part {
            vary: 45,
            ..part(Rim, at(&[2, 7, 10, 15], 40), MID, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[5, 13], 30), MID, SOFT),
        Part {
            presence: 60,
            ..part(Perc, at(&[7, 15], 14), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 10],
};

/// Le dancehall (Jamaïque).
pub const DANCEHALL_META: Meta = Meta {
    id: "dancehall",
    label: "dancehall",
    tempo: bpm(88, 102, 112),
    specs: &[&DANCEHALL, &crate::world::data::dancehall2::MODERN],
    missing: "positions relevées dans quatre projets `YouTube` (voir `dancehall2.rs`)",
    validated_on: Some("2026-12-26"),
    ..BASE
};

/// Le dancehall trap : la snare du dancehall, les charlestons et la 808 de la trap (roulements, glissés).
/// La dancehall trap : kick sur 0, 6, 10 et snare sur 3 et 12, vers 100 BPM (Jay Cactus, « Trap Dancehall Beats Are
/// Going Crazy »).
const TRAP: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, OpenHat, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 25, 0],
                [100, 0, 0, 30, 0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 40, 0],
            ),
            LOUD,
            MID,
        ),
        part(Snare, plus(at(&[3, 12], 100), &[6, 14], 25), LOUD, SOFT),
        Part {
            presence: 50,
            ..part(Clap, at(&[12], 60), LOUD, MID)
        },
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(Hat, plus(EIGHTHS, &[1, 3, 5, 7, 9, 11, 13, 15], 45), MID, SOFT)
        },
        Part {
            presence: 40,
            ..part(OpenHat, at(&[10], 30), MID, MID)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 35 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5, 7],
};

/// Le dancehall trap (Jamaïque, Ghana).
pub const TRAP_META: Meta = Meta {
    id: "dancehalltrap",
    label: "dancehall trap",
    tempo: bpm(88, 100, 110),
    specs: &[&TRAP, &crate::world::data::dancehalltrap::TRAP2],
    missing: "écoute de l'utilisateur ; positions de trois projets `YouTube` (voir `dancehalltrap.rs`)",
    ..BASE
};

/// Le shatta : le dancehall de Martinique, kick lourd et sec, snare et rim en 3 + 3 + 2, 808 qui glisse, percussions
/// courtes.
/// Le shatta relevé dans deux tutos `YouTube` (SKT KOSMO à 101 BPM, « SHATTA BLAIZ FAYAH » à 98) : la cellule 3 + 3 + 2
/// (0, 3, 6, 8, 11, 14) à la charleston chez l'un, à la snare chez l'autre ; snare sur 3, 11 et 14 ; cloche sur les
/// pas du dembow (3, 6, 11, 14) ; slap sur 6 et 14, joué au rim (le « rim sec qui répond au kick » de Mandragonbeat,
/// et la perc reste un ornement rare) ; kick sur le 1, le 3 et le 4 (« pas sur le deuxième temps »),
/// absent chez le second, où la basse porte le grave ; basse courte (« le truc le plus important »), trois doubles
/// croches au plus, rarement glissée.
const SHATTA: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Cowbell, Rim, Shaker, Bass808],
    parts: &[
        part(Kick, at(&[0, 8, 12], 100), LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, plus(at(&[3, 11, 14], 100), &[0, 6, 8], 35), LOUD, MID)
        },
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, plus(at(&[0, 3, 6, 8, 11, 14], 100), &[2, 10], 20), MID, SOFT)
        },
        Part {
            presence: 70,
            ..part(Cowbell, at(&[3, 6, 11, 14], 85), MID, SOFT)
        },
        part(Rim, at(&[6, 14], 90), MID, SOFT),
        Part {
            presence: 60,
            vary: 50,
            ..part(Shaker, at(&[6, 7, 8, 11, 14], 70), SOFT, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 3, glide: 15 },
    swing: 50,
    degrees: &[0, 0, 7, 3, 5, -2],
};

/// Le shatta (Martinique).
pub const SHATTA_META: Meta = Meta {
    id: "shatta",
    label: "shatta",
    tempo: bpm(92, 100, 110),
    specs: &[&SHATTA],
    missing: "positions relevées dans deux tutos (SKT KOSMO, SHATTA BLAIZ FAYAH), aucun MIDI",
    validated_on: Some("2026-12-26"),
    ..BASE
};

/// L'afro-dancehall : la snare du dancehall sur le shaker et les congas de l'afrobeats.
const AFRO: Spec = Spec {
    tracks: &[Kick, Snare, Shaker, Conga, Hat, Bass808],
    parts: &[
        part(Kick, KICK, LOUD, MID),
        part(Snare, plus(DEMBOW, &[3, 11], 80), LOUD, SOFT),
        part(Shaker, SHAKER, SOFT, GHOST),
        Part {
            vary: 50,
            ..part(Conga, at(&[7, 10, 13, 15], 45), MID, SOFT)
        },
        part(Hat, at(&[2, 6, 10, 14], 70), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 15 },
    swing: 54,
    degrees: &[0, 0, 7, 5, 10],
};

/// L'afro-dancehall (Nigeria, Ghana).
pub const AFRO_META: Meta = Meta {
    id: "afrodancehall",
    label: "afro-dancehall",
    tempo: bpm(92, 97, 112),
    specs: &[&AFRO, &crate::world::data::dancehall2::BADMAN],
    missing: "positions de « BADMAN GANGSTA » relevées dans un seul projet (DJ Toka)",
    validated_on: Some("2026-12-26"),
    ..BASE
};

/// Le gengetone : le dancehall de Nairobi, plus sec, clap sur le 2 et le 4.
const GENGETONE: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        part(Kick, KICK, LOUD, MID),
        part(Snare, plus(DEMBOW, &[3, 11], 70), MID, SOFT),
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        part(Hat, plus(EIGHTHS, &[3, 11], 40), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 50,
    degrees: &[0, 0, 5, 7],
};

/// Le gengetone (Kenya).
pub const GENGETONE_META: Meta = Meta {
    id: "gengetone",
    label: "gengetone",
    tempo: bpm(95, 104, 115),
    specs: &[&GENGETONE],
    ..BASE
};

/// Le reggae one drop : le kick et le rim ensemble sur le 3 seulement, la charleston en croches, la basse à elle.
const REGGAE: Spec = Spec {
    tracks: &[Kick, Rim, Hat, Bass808],
    parts: &[
        part(Kick, at(&[8], 100), LOUD, MID),
        part(Rim, plus(at(&[8], 100), &[14], 15), LOUD, SOFT),
        part(Hat, plus(EIGHTHS, &[7, 15], 25), MID, SOFT),
    ],
    bass: Bass::Own {
        steps: two(
            [100, 0, 0, 0, 0, 0, 60, 0, 0, 0, 50, 0, 70, 0, 0, 0],
            [100, 0, 0, 0, 0, 0, 60, 0, 0, 0, 0, 40, 70, 0, 30, 0],
        ),
        len: 2,
        glide: 0,
    },
    swing: 58,
    degrees: &[0, 0, 7, 5, 3, 10],
};

/// Le reggae one drop (Jamaïque).
pub const REGGAE_META: Meta = Meta {
    id: "reggae",
    label: "reggae one drop",
    tempo: bpm(66, 76, 90),
    specs: &[&REGGAE],
    bass_name: "Bass",
    validated_on: None,
    ..BASE
};
