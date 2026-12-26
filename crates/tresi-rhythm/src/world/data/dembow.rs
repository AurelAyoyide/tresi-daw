//! La famille dembow : le motif 3 + 3 + 2 (tresillo) sur un kick à chaque temps.
//!
//! Sources : Berklee, « Dembow Explained » ; `MusicRadar`, « How to produce a reggaeton beat » (kick à chaque temps,
//! snare qui coupe chaque demi-mesure en 3 + 3 + 2, 90 à 100 BPM) ; Soundtrap, « The Art of Dancehall » (snare ou
//! clap sur les pas 4, 7, 12 et 15 en comptant de 1). Voir `docs/rythmes/DEMBOW.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Snare};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, part, twice};

const DOC: &str = "docs/rythmes/DEMBOW.md";
const MISSING: &str = "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés";

/// Le kick à chaque temps, et un rare coup sur le dernier contretemps.
const FOUR: [u8; 16] = [100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 8, 0];
/// Le dembow : 3 + 3 + 2 dans chaque demi-mesure (pas 3, 6, 11, 14).
const DEMBOW: [u8; 16] = [0, 0, 0, 100, 0, 0, 100, 0, 0, 0, 0, 100, 0, 0, 100, 0];
/// Les croches, quelques doubles croches.
const EIGHTHS: [u8; 16] = [90, 10, 85, 20, 90, 10, 85, 20, 90, 10, 85, 20, 90, 10, 85, 30];

const REGGAETON_PARTS: [Part; 5] = [
    part(Kick, FOUR, (112, 124), (80, 95)),
    Part {
        fill: Fill::PhraseEnd,
        ..part(Snare, DEMBOW, (98, 115), (60, 80))
    },
    Part {
        presence: 60,
        ..part(
            Clap,
            [0, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 40, 0],
            (90, 105),
            (80, 95),
        )
    },
    part(Hat, EIGHTHS, (78, 95), (45, 65)),
    Part {
        presence: 60,
        vary: 50,
        ..part(
            Perc,
            [0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 25],
            (80, 95),
            (60, 80),
        )
    },
];

const REGGAETON: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Perc, Bass808],
    parts: &REGGAETON_PARTS,
    bass: Bass::Own {
        steps: twice([100, 0, 0, 40, 0, 0, 60, 0, 100, 0, 0, 40, 0, 0, 50, 0]),
        len: 3,
        glide: 15,
    },
    swing: 50,
    degrees: &[0, 0, 7, 5, 3, -2],
};

/// Le reggaeton (Porto Rico, monde latin).
pub const REGGAETON_META: Meta = Meta {
    id: "reggaeton",
    label: "reggaeton",
    family: "dembow",
    tempo: bpm(85, 95, 105),
    feel: Feel::Normal,
    specs: &[&REGGAETON],
    missing: MISSING,
    doc: DOC,
    bass_name: "808",
};
