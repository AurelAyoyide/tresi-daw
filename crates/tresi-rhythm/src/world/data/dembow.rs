//! La famille dembow : le motif 3 + 3 + 2 (tresillo) de la snare sur un kick à chaque temps.
//!
//! Sources : Berklee, « Dembow Explained » ; `MusicRadar`, « How to produce a reggaeton beat » (kick à chaque temps,
//! snare qui coupe chaque demi-mesure en 3 + 3 + 2, 90 à 100 BPM) ; Soundtrap, « The Art of Dancehall » (snare ou
//! clap sur les pas 4, 7, 12 et 15 en comptant de 1). Voir `docs/rythmes/DEMBOW.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{DEMBOW, EIGHTHS, FOUR, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, part, twice};

/// Ce que partagent les fiches de la famille.
pub const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "dembow",
    tempo: bpm(85, 95, 105),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/DEMBOW.md",
    bass_name: "808",
    validated_on: None,
};

/// La basse du dembow : 0 et 8 toujours, le tresillo souvent.
pub const DEMBOW_BASS: Bass = Bass::Own {
    steps: twice([100, 0, 0, 40, 0, 0, 60, 0, 100, 0, 0, 40, 0, 0, 50, 0]),
    len: 3,
    glide: 15,
};

/// La basse du dembow dominicain, mesurée sur 6 boucles de basse (28 mesures, 120 BPM) : 0, 4, 6, 8, 12, 14 dans 50
/// à 64 % des mesures, presque jamais le 3 ni le 11.
pub const DOMINICANO_BASS: Bass = Bass::Own {
    steps: twice([100, 0, 0, 0, 55, 0, 60, 0, 90, 0, 0, 10, 60, 0, 55, 0]),
    len: 2,
    glide: 10,
};

/// Le reggaeton, version 1 (guides croisés, sans projet relevé).
pub const REGGAETON: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Perc, Bass808],
    parts: &[
        part(Kick, plus(FOUR, &[14], 8), (112, 124), (80, 95)),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, DEMBOW, (98, 115), (60, 80))
        },
        Part {
            presence: 60,
            ..part(Clap, at(&[6, 14], 40), (90, 105), (80, 95))
        },
        part(Hat, plus(EIGHTHS, &[3, 7, 11, 15], 20), (70, 88), (45, 65)),
        Part {
            presence: 60,
            vary: 50,
            ..part(Perc, plus(at(&[7], 20), &[15], 25), (80, 95), (60, 80))
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5, 3, -2],
};

/// Le neoperreo : un dembow dépouillé, la snare réduite à son 3 + 3, une 808 lourde.
const NEOPERREO: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Snare, plus(at(&[3, 6], 100), &[11, 14], 60), LOUD, SOFT),
        Part {
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..part(Hat, plus(at(&[0, 4, 8, 12], 99), &[2, 6, 10, 14], 50), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 30 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};

/// Le neoperreo (Porto Rico, Espagne).
pub const NEOPERREO_META: Meta = Meta {
    id: "neoperreo",
    label: "neoperreo",
    tempo: bpm(88, 98, 110),
    specs: &[&NEOPERREO],
    missing: "écoute de l'utilisateur ; aucune position relevée : les tutos (Pr0d.4DF) jouent des boucles ; dembow, charlestons de la trap, 90 BPM",
    ..BASE
};

/// Le dembow dominicain : plus rapide, la snare en 3 + 3 + 2 doublée de percussions en doubles croches.
const DOMINICANO: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Conga, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, DEMBOW, LOUD, SOFT)
        },
        Part {
            vary: 50,
            ..part(Rim, at(&[2, 5, 7, 10, 13, 15], 45), MID, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[1, 5, 9, 13], 20), MID, SOFT),
        Part {
            vary: 50,
            ..part(Conga, plus(at(&[2, 3, 6, 10, 14], 60), &[8, 11, 12], 40), MID, SOFT)
        },
    ],
    bass: DOMINICANO_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// Le dembow dominicain (République dominicaine).
pub const DOMINICANO_META: Meta = Meta {
    id: "dembow",
    label: "dembow dominicain",
    tempo: bpm(110, 120, 135),
    specs: &[&DOMINICANO, &crate::world::data::dembow2::DOMINICANO2],
    missing: "écoute de l'utilisateur ; deux projets `YouTube` (Veguzzi, Las2k) et les boucles WAV de deux packs, voir `dembow2.rs`",
    ..BASE
};

/// Le moombahton : le dembow ralenti à 110, kick à chaque temps, clap sur le 2 et le 4, shaker.
const MOOMBAHTON: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, FOUR, LOUD, MID),
        part(Snare, plus(DEMBOW, &[3, 11], 70), LOUD, SOFT),
        part(Clap, at(&[4, 12], 100), LOUD, MID),
        part(Hat, at(&[2, 6, 10, 14], 100), MID, SOFT),
        Part {
            presence: 70,
            ..part(Shaker, SHAKER, SOFT, GHOST)
        },
    ],
    bass: DEMBOW_BASS,
    swing: 50,
    degrees: &[0, 0, 7, 3],
};

/// Le moombahton (États-Unis, Pays-Bas).
pub const MOOMBAHTON_META: Meta = Meta {
    id: "moombahton",
    label: "moombahton",
    tempo: bpm(96, 105, 118),
    specs: &[&MOOMBAHTON, &crate::world::data::dembow2::MOOMBAHTON2],
    missing: "écoute de l'utilisateur ; deux projets `YouTube` (Veguzzi, Retrohandz), voir `dembow2.rs`",
    ..BASE
};
