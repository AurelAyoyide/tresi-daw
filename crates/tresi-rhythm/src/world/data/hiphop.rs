//! Le rap des années 2000 et la côte Ouest : le son des Neptunes, le « swag » de la fin des années 2000, Compton,
//! West Coast d'aujourd'hui, G-funk.
//!
//! Sources : mesures du kit local « IMPERIUM II COMPTON 2000s » (20 batteries, 94 à 101 BPM : clap sur 4, 7, 12,
//! kick sur 0, 10, 13 puis 0, 3, 8, 10, 11, 14, shaker en doubles croches) : des moyennes, aucun motif recopié ;
//! `MusicRadar`, « Pioneers: Pharrell » et `RouteNote`, « Producer profile: Pharrell Williams » (snares et charlestons
//! courtes et aiguës, kick tenu, peu de réverbération, beaucoup de vide) ; Wikipedia, « G-funk » (85 à 100 BPM, swing).
//! Voir `docs/rythmes/RAP-2000.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "rap 2000",
    tempo: bpm(88, 96, 106),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune batterie MIDI des Neptunes, des guides croisés",
    doc: "docs/rythmes/RAP-2000.md",
    bass_name: "Bass",
    validated_on: None,
};

const NEPTUNES: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Perc, Bass808],
    parts: &[
        cell(
            Kick,
            two(
                [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0],
                [100, 0, 0, 60, 0, 0, 0, 0, 0, 0, 70, 0, 0, 40, 0, 0],
            ),
            LOUD,
            MID,
        ),
        part(Snare, BACKBEAT, LOUD, MID),
        Part {
            vary: 50,
            ..part(Rim, at(&[3, 7, 9, 14], 45), MID, GHOST)
        },
        part(
            Hat,
            plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99), &[5, 13], 40),
            SOFT,
            GHOST,
        ),
        Part {
            presence: 60,
            vary: 60,
            ..part(Perc, at(&[6, 11, 15], 35), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 54,
    degrees: &[0, 0, 7, 3, 10],
};

/// Le rap des années 2000 à la Pharrell (les Neptunes).
pub const NEPTUNES_META: Meta = Meta {
    id: "neptunes",
    label: "Neptunes (boom bap léger et futuriste des années 2000 : Clipse, Nelly, Jay-Z)",
    tempo: bpm(88, 98, 108),
    specs: &[
        &NEPTUNES,
        &crate::world::data::neptunes::NEPTUNES2,
        &crate::world::data::neptunes::NEPTUNES3,
        &crate::world::data::neptunes_models::GRINDIN,
        &crate::world::data::neptunes_models::GRINDIN,
    ],
    missing: "validée le 2026-12-29 (version 4, sept modèles d'après les morceaux) ; l'utilisateur a laissé trancher, sur la foi des sources ; sons à faire",
    validated_on: Some("2027-01-02"),
    ..BASE
};

const SWAG: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Hat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 30], LOUD, MID),
        part(Clap, BACKBEAT, LOUD, MID),
        Part {
            presence: 60,
            ..part(Snare, at(&[12], 80), LOUD, MID)
        },
        part(Hat, plus(EIGHTHS, &[3, 11], 30), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 8, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 3, 7],
};

/// Le « swag » : depuis la version 3, le « 2000s swag » d'aujourd'hui (prodbycircus, beats à la Lil Tecca, 90 à 110
/// BPM) ; les versions 1 et 2 visaient la snap music de 2007 (mauvaise cible, gardées pour leurs codes).
pub const SWAG_META: Meta = Meta {
    id: "swag",
    label: "2000s swag (son prodbycircus, Lil Tecca : stabs, shakers qui rebondissent, 90-110 BPM)",
    tempo: bpm(68, 104, 112),
    missing: "batterie validée le 2026-12-29 (version 3, six modèles d'après les tutos prodbycircus), sur la foi des sources ; mélodies à écouter ; sons à faire",
    specs: &[
        &SWAG,
        &crate::world::data::swag_models::CRANK,
        &crate::world::data::swag3_models::CIRCUS,
        &crate::world::data::swag3_models::CIRCUS,
    ],
    bass_name: "808",
    validated_on: Some("2027-01-02"),
    ..BASE
};

/// Le kick de Compton, mesuré.
const COMPTON_KICK: [u8; 32] = two(
    [100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 70, 0, 0],
    [100, 0, 0, 50, 0, 0, 0, 0, 60, 0, 70, 40, 0, 0, 40, 0],
);

const COMPTON: Spec = Spec {
    tracks: &[Kick, Clap, Shaker, Hat, Bass808],
    parts: &[
        cell(Kick, COMPTON_KICK, LOUD, MID),
        part(Clap, plus(at(&[4, 12], 100), &[7], 60), LOUD, MID),
        part(Shaker, SHAKER, GHOST, GHOST),
        part(Hat, EIGHTHS, MID, SOFT),
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 10, 13], 90), plus(at(&[0], 90), &[2, 10], 70)),
        len: 3,
        glide: 15,
    },
    swing: 52,
    degrees: &[0, 0, 7, 5, 3],
};

/// La West Coast des années 2000, le son de Dr. Dre et de The Game. Le préfixe de code reste `compton-` (le nom
/// du dossier du kit) pour que les codes déjà donnés rejouent leur boucle ; le nom affiché est le vrai nom du son.
pub const COMPTON_META: Meta = Meta {
    id: "compton",
    label: "2000s West Coast",
    tempo: bpm(90, 97, 104),
    missing: "validée à l'écoute le 2026-12-27 sur la foi des sources (un seul kit) ; charleston en croches à trancher",
    specs: &[&COMPTON, &crate::world::data::hiphop2::COMPTON2],
    bass_name: "808",
    validated_on: Some("2026-12-27"),
    ..BASE
};

const WESTCOAST: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Bass808],
    parts: &[
        cell(Kick, COMPTON_KICK, LOUD, MID),
        part(Clap, BACKBEAT, LOUD, MID),
        Part {
            presence: 50,
            ..part(Snare, at(&[7, 15], 30), MID, SOFT)
        },
        part(Hat, plus(plus(EIGHTHS, &[3, 11], 25), &[14], 0), MID, SOFT),
        Part {
            presence: 50,
            ..part(OpenHat, at(&[14], 60), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 20 },
    swing: 54,
    degrees: &[0, 0, 7, 10, 5],
};

/// La West Coast d'aujourd'hui (Larry June, Shoreline Mafia).
pub const WESTCOAST_META: Meta = Meta {
    id: "westcoast",
    label: "West Coast d'aujourd'hui (Shoreline Mafia, Fenix Flexin, Larry June)",
    tempo: bpm(88, 98, 120),
    missing: "validée le 2026-12-29 (version 2, quatre modèles d'après les morceaux et les tutos) ; aimée à l'écoute ; sons à faire",
    specs: &[
        &WESTCOAST,
        &crate::world::data::westcoast_models::BANDS,
        &crate::world::data::westcoast_models::BANDS,
    ],
    bass_name: "808",
    validated_on: Some("2027-01-02"),
    ..BASE
};

const GFUNK: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Shaker, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 0, 40, 0, 0, 80, 0, 0, 0, 0, 0], LOUD, MID),
        part(Snare, plus(BACKBEAT, &[15], 15), LOUD, SOFT),
        part(
            Hat,
            plus(at(&[0, 2, 4, 6, 8, 10, 12, 14], 99), &[3, 11], 30),
            SOFT,
            GHOST,
        ),
        Part {
            presence: 60,
            ..part(Shaker, SHAKER, GHOST, GHOST)
        },
    ],
    bass: Bass::Own {
        steps: two(at(&[0, 3, 7, 10], 80), plus(at(&[0, 7, 10], 80), &[12, 14], 50)),
        len: 2,
        glide: 30,
    },
    swing: 58,
    degrees: &[0, 0, 7, 10, 5, 3],
};

/// Le G-funk des années 90.
pub const GFUNK_META: Meta = Meta {
    id: "gfunk",
    tempo: bpm(85, 92, 100),
    label: "G-funk des années 90",
    missing: "validée à l'écoute le 2026-12-27 (version 2, trois tutos) ; variantes = basse et claviers",
    specs: &[&GFUNK, &crate::world::data::hiphop2::GFUNK2],
    validated_on: Some("2026-12-27"),
    ..BASE
};
