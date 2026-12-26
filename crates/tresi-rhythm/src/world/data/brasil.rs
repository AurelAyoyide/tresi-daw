//! Le funk brésilien : le tamborzão (le « grand tambour » du surdo) et ses enfants : funk 150, mandelão, brega funk.
//!
//! Sources : `musicproductionwiki`, « How to make Brazilian funk » (cellule syncopée de kick et de clap tirée du surdo,
//! sub saturé, 125 à 135 BPM, environ 130 pendant des décennies) ; Wikipedia, « Funk carioca » (le Voltmix de DJ
//! Battery Brain, puis le tamborzão de DJ Luciano Oliveira vers 1998) ; `Melodigging`, « Tamborzão » ; mesures du
//! phonk brésilien local (cloche 0, 3, 6, 10, 12). Voir `docs/rythmes/FUNK-BRESILIEN.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, Perc, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, CLAVE, EIGHTHS, GHOST, LOUD, MID, SOFT, TRESILLO, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "funk brésilien",
    tempo: bpm(125, 130, 136),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/FUNK-BRESILIEN.md",
    bass_name: "808",
};

/// Le kick du tamborzão : le 1, l'avant du 2, le 3, l'avant du 4.
const TAMBOR_KICK: [u8; 32] = two(
    [100, 0, 0, 0, 0, 0, 85, 0, 100, 0, 0, 0, 0, 0, 60, 0],
    [100, 0, 0, 0, 0, 0, 85, 0, 100, 0, 0, 40, 0, 0, 70, 0],
);
/// Le clap du tamborzão : entre les kicks (pas 3, 10, 12).
const TAMBOR_CLAP: [u8; 16] = [0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 90, 0, 60, 0, 0, 0];

const TAMBORZAO: Spec = Spec {
    tracks: &[Kick, Clap, Tom, Hat, Perc, Bass808],
    parts: &[
        cell(Kick, TAMBOR_KICK, LOUD, MID),
        part(Clap, TAMBOR_CLAP, LOUD, MID),
        Part {
            vary: 50,
            ..part(Tom, at(&[2, 5, 13], 40), MID, SOFT)
        },
        part(Hat, plus(EIGHTHS, &[3, 11], 20), SOFT, GHOST),
        Part {
            presence: 60,
            vary: 60,
            ..part(Perc, at(&[7, 9, 15], 35), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 50,
    degrees: &[0, 0, 7, 5],
};

/// Le funk carioca (Rio de Janeiro).
pub const TAMBORZAO_META: Meta = Meta {
    id: "funkcarioca",
    label: "funk carioca (tamborzão)",
    specs: &[&TAMBORZAO],
    ..BASE
};

/// Le funk 150 : le tamborzão accéléré, plus sec.
const FUNK150: Spec = Spec {
    tracks: &[Kick, Clap, Snare, Hat, Bass808],
    parts: &[
        cell(Kick, TAMBOR_KICK, LOUD, MID),
        part(Clap, TAMBOR_CLAP, LOUD, MID),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Snare, at(&[15], 15), MID, SOFT)
        },
        part(Hat, at(&[2, 6, 10, 14], 70), SOFT, GHOST),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7],
};

/// Le funk 150 BPM (Rio).
pub const FUNK150_META: Meta = Meta {
    id: "funkcent",
    label: "funk 150",
    tempo: bpm(145, 150, 155),
    specs: &[&FUNK150],
    ..BASE
};

const MANDELAO: Spec = Spec {
    tracks: &[Kick, Clap, Cowbell, Perc, Bass808],
    parts: &[
        part(Kick, plus(TRESILLO, &[12], 40), LOUD, LOUD),
        part(Clap, plus(BACKBEAT, &[10], 50), LOUD, MID),
        part(Cowbell, CLAVE, LOUD, MID),
        Part {
            vary: 60,
            ..part(Perc, at(&[1, 7, 9, 15], 35), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 3, glide: 30 },
    swing: 50,
    degrees: &[0, 0, 1, -2],
};

/// Le funk mandelão et l'automotivo (São Paulo).
pub const MANDELAO_META: Meta = Meta {
    id: "mandelao",
    label: "mandelão, automotivo",
    tempo: bpm(125, 130, 140),
    specs: &[&MANDELAO],
    ..BASE
};

const BREGA: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        part(Kick, TRESILLO, LOUD, MID),
        part(Snare, BACKBEAT, LOUD, MID),
        Part {
            presence: 60,
            ..part(Clap, at(&[12], 70), LOUD, MID)
        },
        part(Hat, plus(EIGHTHS, &[1, 5, 9, 13], 30), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 3, glide: 15 },
    swing: 50,
    degrees: &[0, 0, 7, 5, 3],
};

/// Le brega funk (Recife).
pub const BREGA_META: Meta = Meta {
    id: "bregafunk",
    label: "brega funk",
    tempo: bpm(150, 160, 170),
    specs: &[&BREGA],
    ..BASE
};
