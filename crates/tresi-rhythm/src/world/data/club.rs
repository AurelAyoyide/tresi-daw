//! La famille club : jersey club, Baltimore club, footwork, bounce de La Nouvelle-Orléans, jersey drill.
//!
//! Sources : mesures du kit local « HELLSCAPE » (jersey : 808 et kick sur 0, 4, 8, 11, 14 dans 75 à 100 % des
//! cellules) ; `MusicRadar`, « How to make Jersey club » (kick 4-4-3-3-2, 130 à 145 BPM) ; Red Bull Music Academy,
//! « Baltimore club » et « Footwork » (160 BPM, kicks en triolets) ; Wikipedia, « Bounce music » (le rythme
//! « Triggerman », 95 à 105 BPM). Voir `docs/rythmes/CLUB.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::data::jersey2;
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "club",
    tempo: bpm(130, 140, 150),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; le jersey vient d'un kit mesuré, les autres de guides croisés",
    doc: "docs/rythmes/CLUB.md",
    bass_name: "808",
    validated_on: None,
};

/// Le kick du jersey, mesuré : 0, 4, 8 sûrs, 11 et 14 souvent ; la deuxième mesure plus libre.
const JERSEY_KICK: [u8; 32] = two(
    [100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 0, 75, 0, 0, 80, 0],
    [100, 0, 0, 0, 70, 0, 0, 0, 100, 0, 0, 60, 0, 0, 60, 0],
);

const JERSEY: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        cell(Kick, JERSEY_KICK, LOUD, MID),
        cell(
            Snare,
            two(at(&[8, 11], 100), plus(at(&[8, 11], 100), &[10], 70)),
            LOUD,
            MID,
        ),
        part(Hat, plus(at(&[4, 12], 100), &[2, 6, 10, 14], 20), MID, SOFT),
        Part {
            presence: 70,
            vary: 60,
            ..cell(Perc, two(at(&[2, 6], 45), at(&[2, 3, 6], 40)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 15 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5],
};

/// Le jersey club (Newark).
pub const JERSEY_META: Meta = Meta {
    id: "jerseyclub",
    label: "jersey club",
    tempo: bpm(125, 140, 165),
    specs: &[&JERSEY, &jersey2::COLDFISH, &jersey2::COLDFISH, &jersey2::COLDFISH],
    missing: "version 3 : quatre modèles (tutos ColdF1sh, Jay Cactus, Native Instruments ; Lay Bankz lu dans le son), kick du jersey à chaque mesure, tempos mesurés ; validé à l'écoute le 2026-12-29",
    validated_on: Some("2027-01-02"),
    ..BASE
};

/// Le jersey drill : le kick du jersey sous la snare et les charlestons de la drill, à mi-vitesse.
const JDRILL: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        cell(Kick, JERSEY_KICK, LOUD, MID),
        part(Snare, plus(at(&[8], 100), &[11, 14], 25), LOUD, MID),
        Part {
            fill: Fill::Rolls { most: 3, triplet: true },
            ..part(Hat, plus(at(&[0, 3, 6, 10, 12], 99), &[8, 14], 40), MID, SOFT)
        },
        Part {
            presence: 60,
            ..part(Perc, at(&[7, 15], 30), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 35 },
    swing: 50,
    degrees: &[0, 0, 1, -2, 3, 5],
};

/// Le jersey drill (Newark, New York).
pub const JDRILL_META: Meta = Meta {
    id: "jerseydrill",
    label: "jersey drill",
    tempo: bpm(124, 145, 150),
    feel: Feel::HalfTime,
    specs: &[&JDRILL, &jersey2::JAYJERSEY, &jersey2::JAYJERSEY, &jersey2::JAYJERSEY],
    missing: "version 3 : quatre modèles des tutos de Jay Cactus (partie jersey, partie drill, Bandmanrill, Sdot), 808 qui glisse, six tempos mesurés (124 à 145) ; validé à l'écoute le 2026-12-29",
    validated_on: Some("2027-01-02"),
    ..BASE
};

const BALTIMORE: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        part(
            Kick,
            [100, 0, 0, 0, 100, 0, 0, 0, 100, 0, 60, 70, 0, 0, 80, 0],
            LOUD,
            MID,
        ),
        part(Snare, plus(BACKBEAT, &[7, 15], 20), LOUD, SOFT),
        Part {
            presence: 70,
            ..part(Clap, at(&[12], 70), LOUD, MID)
        },
        part(Hat, at(&[2, 6, 10, 14], 100), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7],
};

/// Le Baltimore club.
pub const BALTIMORE_META: Meta = Meta {
    id: "baltimore",
    label: "Baltimore club",
    tempo: bpm(125, 130, 136),
    specs: &[&BALTIMORE],
    ..BASE
};

const FOOTWORK: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Tom, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 80, 0, 0, 80, 0, 0, 0, 60, 0, 70, 0, 0, 0],
                [100, 0, 0, 70, 0, 0, 70, 0, 0, 50, 0, 0, 70, 0, 0, 50],
            ),
            LOUD,
            MID,
        ),
        part(Clap, at(&[8], 100), LOUD, MID),
        Part {
            fill: Fill::Rolls { most: 2, triplet: true },
            ..part(Hat, plus(at(&[2, 6, 10, 14], 99), &[4, 12], 30), SOFT, GHOST)
        },
        Part {
            vary: 60,
            presence: 60,
            ..part(Tom, at(&[5, 11, 13], 35), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 10 },
    swing: 50,
    degrees: &[0, 0, -2, 3],
};

/// Le footwork (Chicago).
pub const FOOTWORK_META: Meta = Meta {
    id: "footwork",
    label: "footwork",
    tempo: bpm(155, 160, 165),
    feel: Feel::HalfTime,
    specs: &[&FOOTWORK],
    ..BASE
};

const BOUNCE: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, OpenHat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 80, 0, 0, 0, 100, 0, 0, 0, 30, 0], LOUD, MID),
        part(Snare, plus(BACKBEAT, &[7, 15], 30), LOUD, SOFT),
        Part {
            vary: 50,
            ..part(Rim, at(&[3, 9, 11, 13], 40), MID, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[5, 13], 30), MID, SOFT),
        Part {
            presence: 40,
            ..part(OpenHat, at(&[7], 50), MID, MID)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 0 },
    swing: 52,
    degrees: &[0, 0, 7, 5],
};

/// La bounce de La Nouvelle-Orléans (le rythme Triggerman).
pub const BOUNCE_META: Meta = Meta {
    id: "bounce",
    label: "bounce (Nouvelle-Orléans)",
    tempo: bpm(95, 100, 106),
    specs: &[&BOUNCE],
    ..BASE
};
