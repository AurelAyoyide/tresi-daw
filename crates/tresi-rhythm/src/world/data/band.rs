//! D'autres musiques jouées par un groupe : samba, forró et piseiro, sertanejo, mbalax, gwoka.
//!
//! Une mesure du moteur tient ici deux mesures de 2/4 (la samba). Sources : Wikipedia, « Samba » (le surdo sur le
//! deuxième temps, le tamborim, le ganzá en doubles croches), « Forró » (la zabumba : grave sur le 1 et l'avant du 2,
//! le triangle), « Piseiro » (le forró électronique, 140 à 160), « Sertanejo », « Mbalax » (le sabar de Dakar), « Gwoka »
//! (le boula tient le rythme, le makè improvise). Voir `docs/rythmes/GROUPE.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Conga, Hat, Kick, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "groupe",
    tempo: bpm(90, 100, 110),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; musique de groupe imitée par une batterie ; guides croisés",
    doc: "docs/rythmes/GROUPE.md",
    bass_name: "Bass",
    validated_on: None,
};

const SAMBA: Spec = Spec {
    tracks: &[Kick, Tom, Shaker, Rim, Snare, Bass808],
    parts: &[
        part(Kick, plus(at(&[4, 12], 100), &[0, 8], 50), LOUD, SOFT),
        part(Tom, at(&[0, 3, 6, 8, 11, 14], 70), MID, SOFT),
        part(Shaker, SHAKER, MID, GHOST),
        Part {
            vary: 50,
            ..part(Rim, at(&[2, 5, 7, 10, 13, 15], 50), MID, GHOST)
        },
        part(Snare, at(&[1, 3, 5, 7, 9, 11, 13, 15], 40), SOFT, GHOST),
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 3, 4, 8, 11, 12], 80), at(&[0, 3, 4, 8, 11, 12], 80)),
        len: 1,
        glide: 0,
    },
    swing: 52,
    degrees: &[0, 7, 0, 7, 5],
};

/// La samba, le pagode, l'axé.
pub const SAMBA_META: Meta = Meta {
    id: "samba",
    label: "samba, pagode",
    specs: &[&SAMBA],
    ..BASE
};

const FORRO: Spec = Spec {
    tracks: &[Kick, Rim, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 6, 8, 14], 100), &[3, 11], 30), LOUD, MID),
        part(Rim, at(&[4, 12], 90), MID, SOFT),
        part(
            Hat,
            [99, 60, 100, 60, 99, 60, 100, 60, 99, 60, 100, 60, 99, 60, 100, 60],
            SOFT,
            GHOST,
        ),
        Part {
            presence: 60,
            ..part(Shaker, SHAKER, GHOST, GHOST)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 54,
    degrees: &[0, 7, 0, 5],
};

/// Le forró et le piseiro (Nordeste).
pub const FORRO_META: Meta = Meta {
    id: "forro",
    label: "forró, piseiro",
    tempo: bpm(110, 130, 160),
    specs: &[&FORRO],
    ..BASE
};

const SERTANEJO: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 10, 14], 35), LOUD, MID),
        part(Snare, BACKBEAT, LOUD, MID),
        part(Hat, plus(EIGHTHS, &[3, 7, 11, 15], 25), MID, SOFT),
        Part {
            presence: 50,
            ..part(Shaker, SHAKER, GHOST, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 4, 8, 12], 90), at(&[0, 4, 8, 12], 90)),
        len: 3,
        glide: 0,
    },
    swing: 50,
    degrees: &[0, 7, 5, 0],
};

/// Le sertanejo (Brésil).
pub const SERTANEJO_META: Meta = Meta {
    id: "sertanejo",
    label: "sertanejo",
    tempo: bpm(85, 98, 115),
    specs: &[&SERTANEJO],
    ..BASE
};

const MBALAX: Spec = Spec {
    tracks: &[Kick, Tom, Conga, Rim, Hat, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 90), &[3, 11], 40), MID, SOFT),
        Part {
            vary: 70,
            ..part(Tom, at(&[1, 3, 4, 6, 9, 10, 12, 14, 15], 50), LOUD, MID)
        },
        Part {
            vary: 60,
            ..part(Conga, at(&[2, 5, 7, 11, 13], 50), MID, SOFT)
        },
        part(Rim, at(&[4, 12], 90), MID, SOFT),
        part(Hat, EIGHTHS, SOFT, GHOST),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// Le mbalax (Sénégal).
pub const MBALAX_META: Meta = Meta {
    id: "mbalax",
    label: "mbalax",
    tempo: bpm(110, 120, 135),
    specs: &[&MBALAX],
    ..BASE
};

const GWOKA: Spec = Spec {
    tracks: &[Kick, Conga, Tom, Shaker],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[3, 11], 60), LOUD, MID),
        part(Conga, at(&[0, 3, 6, 8, 11, 14], 90), MID, SOFT),
        Part {
            vary: 80,
            presence: 80,
            ..part(Tom, at(&[2, 5, 7, 10, 13, 15], 45), LOUD, MID)
        },
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: Bass::None,
    swing: 60,
    degrees: &[0],
};

/// Le gwoka et le bèlè (Guadeloupe, Martinique).
pub const GWOKA_META: Meta = Meta {
    id: "gwoka",
    label: "gwoka, bèlè",
    tempo: bpm(100, 115, 130),
    specs: &[&GWOKA],
    ..BASE
};
