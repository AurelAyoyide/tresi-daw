//! Les musiques jouées par un groupe en Amérique latine : salsa, bachata, merengue, corridos tumbados.
//!
//! Une mesure du moteur tient ici deux mesures de la musique (la salsa à 190 se lit à 95) : la clave 3-2 entre dans 16
//! doubles croches. Sources : Wikipedia, « Clave (rhythm) », « Tumbao », « Bachata », « Merengue music » (la tambora,
//! la güira) ; `Drumeo`, « Salsa drumming basics » (cascara, conga, bongo martillo) ; Wikipedia, « Corridos
//! tumbados » (le tololoche, la guitare, souvent en 6/8). Les congas, la cloche et les toms jouent les percussions ;
//! la snare la timbale. Voir `docs/rythmes/LATIN.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Cowbell, Hat, Kick, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{CLAVE, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "latin",
    tempo: bpm(85, 95, 110),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés",
    doc: "docs/rythmes/LATIN.md",
    bass_name: "Bass",
    validated_on: None,
};

const SALSA: Spec = Spec {
    tracks: &[Rim, Cowbell, Conga, Tom, Kick, Bass808],
    parts: &[
        part(Rim, CLAVE, MID, SOFT),
        part(Cowbell, at(&[0, 4, 8, 12], 100), MID, SOFT),
        part(Conga, plus(at(&[6, 7, 14, 15], 100), &[4, 12], 70), MID, SOFT),
        Part {
            vary: 50,
            ..part(Tom, at(&[0, 2, 3, 8, 10, 11], 50), SOFT, GHOST)
        },
        part(Kick, at(&[6, 14], 60), MID, SOFT),
    ],
    bass: Bass::Own {
        steps: two(at(&[6, 8, 14], 90), at(&[6, 8, 14], 90)),
        len: 2,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 7, 5, 0, 7],
};

/// La salsa, la timba et le son.
pub const SALSA_META: Meta = Meta {
    id: "salsa",
    label: "salsa, son",
    specs: &[&SALSA],
    ..BASE
};

const BACHATA: Spec = Spec {
    tracks: &[Kick, Shaker, Tom, Conga, Bass808],
    parts: &[
        part(Kick, at(&[0, 8], 90), MID, SOFT),
        part(Shaker, plus(EIGHTHS, &[3, 7, 11, 15], 99), MID, GHOST),
        part(Tom, plus(at(&[0, 4, 8, 12], 100), &[2, 6, 10, 14], 60), MID, SOFT),
        Part {
            vary: 50,
            ..part(Conga, at(&[7, 15], 50), MID, SOFT)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 6, 10, 12], 80), at(&[0, 6, 10, 12], 80)),
        len: 2,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 7, 5, 0],
};

/// La bachata (République dominicaine).
pub const BACHATA_META: Meta = Meta {
    id: "bachata",
    label: "bachata",
    tempo: bpm(120, 130, 140),
    specs: &[&BACHATA],
    ..BASE
};

const MERENGUE: Spec = Spec {
    tracks: &[Snare, Tom, Shaker, Kick, Bass808],
    parts: &[
        part(Snare, at(&[0, 4, 8, 12], 90), MID, SOFT),
        part(Tom, [0, 0, 0, 60, 0, 0, 0, 0, 0, 0, 0, 60, 100, 0, 100, 100], LOUD, MID),
        part(Shaker, SHAKER, MID, GHOST),
        part(Kick, at(&[0, 8], 100), MID, SOFT),
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 4, 8, 12], 90), plus(at(&[0, 4, 8], 90), &[12, 14], 70)),
        len: 2,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 7, 5, 0],
};

/// Le merengue (République dominicaine).
pub const MERENGUE_META: Meta = Meta {
    id: "merengue",
    label: "merengue",
    tempo: bpm(120, 140, 160),
    specs: &[&MERENGUE],
    ..BASE
};

const CORRIDOS: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 14], 30), LOUD, MID),
        part(Snare, plus(at(&[4, 12], 70), &[10], 30), MID, SOFT),
        part(Hat, EIGHTHS, SOFT, GHOST),
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 4, 8, 12], 90), at(&[0, 4, 8, 12], 90)),
        len: 3,
        glide: 0,
    },
    swing: 66,
    degrees: &[0, 7, 0, 7, 5],
};

/// Les corridos tumbados et le regional mexicano (le 6/8 imité par un fort swing).
pub const CORRIDOS_META: Meta = Meta {
    id: "corridos",
    label: "corridos tumbados",
    tempo: bpm(90, 105, 120),
    specs: &[&CORRIDOS],
    ..BASE
};
