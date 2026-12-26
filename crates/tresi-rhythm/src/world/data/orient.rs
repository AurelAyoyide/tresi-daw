//! Les rythmes arabes, turcs et maghrébins : le maqsum (dum, tek, tek, dum, tek) et ses cousins ; raï, chaabi,
//! mahraganat, khaleeji, pop turque.
//!
//! Sources : Wikipedia, « Maqsum » et « Arabic rhythm » (dum sur le 1 et le 3 en croches : D T - T D - T -) ;
//! `MusicRadar`, « Middle Eastern percussion » ; Wikipedia, « Raï », « Chaabi (Algeria) », « Mahraganat » (électro
//! populaire du Caire, 120 à 140 BPM), « Khaleeji » (la frappe de mains en triolets). Le dum joue au kick, le tek au rim
//! (la darbouka). Voir `docs/rythmes/ORIENT.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{EIGHTHS, FOUR, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, part};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "orient",
    tempo: bpm(95, 105, 118),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/ORIENT.md",
    bass_name: "Bass",
    validated_on: None,
};

/// Le dum du maqsum : le 1 et le 3, l'avant du 3 parfois.
const DUM: [u8; 16] = [100, 0, 0, 0, 0, 0, 30, 0, 100, 0, 0, 0, 0, 0, 0, 0];
/// Le tek du maqsum : la croche après le 1, le 2 et demi, le 4 ; les doubles croches en ornement.
const TEK: [u8; 16] = [0, 0, 100, 0, 0, 0, 100, 0, 0, 0, 40, 0, 100, 0, 30, 25];
/// La basse sur le dum.
const BASS: Bass = Bass::OnKicks { most: 4, glide: 10 };

const RAI: Spec = Spec {
    tracks: &[Kick, Rim, Clap, Shaker, Bass808],
    parts: &[
        part(Kick, DUM, LOUD, MID),
        part(Rim, TEK, MID, SOFT),
        part(Clap, at(&[4, 12], 70), MID, SOFT),
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: BASS,
    swing: 56,
    degrees: &[0, 0, 1, 5, 7],
};

/// Le raï (Oran).
pub const RAI_META: Meta = Meta {
    id: "rai",
    label: "raï",
    specs: &[&RAI],
    ..BASE
};

const CHAABI: Spec = Spec {
    tracks: &[Kick, Rim, Tom, Clap, Bass808],
    parts: &[
        part(Kick, DUM, LOUD, MID),
        part(Rim, plus(TEK, &[3, 9], 35), MID, GHOST),
        Part {
            vary: 50,
            ..part(Tom, at(&[5, 11, 13], 40), MID, SOFT)
        },
        part(Clap, at(&[4, 10, 12], 60), MID, SOFT),
    ],
    bass: BASS,
    swing: 66,
    degrees: &[0, 0, 1, 5, 7],
};

/// Le chaabi (Alger, Casablanca), roulé presque en triolets.
pub const CHAABI_META: Meta = Meta {
    id: "chaabi",
    label: "chaabi",
    tempo: bpm(100, 112, 125),
    specs: &[&CHAABI],
    ..BASE
};

const MAHRAGANAT: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Hat, Bass808],
    parts: &[
        part(Kick, plus(FOUR, &[6, 14], 30), LOUD, LOUD),
        part(Rim, TEK, LOUD, MID),
        part(Snare, at(&[4, 12], 80), LOUD, MID),
        part(Hat, plus(EIGHTHS, &[3, 11], 40), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 4, glide: 20 },
    swing: 50,
    degrees: &[0, 0, 1, 3, 7],
};

/// Le mahraganat (Le Caire).
pub const MAHRAGANAT_META: Meta = Meta {
    id: "mahraganat",
    label: "mahraganat",
    tempo: bpm(120, 128, 140),
    specs: &[&MAHRAGANAT],
    bass_name: "808",
    validated_on: None,
    ..BASE
};

const KHALEEJI: Spec = Spec {
    tracks: &[Kick, Clap, Rim, Conga, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[6, 14], 40), LOUD, MID),
        part(Clap, at(&[3, 6, 11, 14], 90), LOUD, MID),
        part(Rim, plus(TEK, &[9], 30), MID, SOFT),
        Part {
            vary: 50,
            ..part(Conga, at(&[5, 7, 13, 15], 40), MID, SOFT)
        },
    ],
    bass: BASS,
    swing: 64,
    degrees: &[0, 0, 1, 5, 7],
};

/// Le khaleeji et la pop du Golfe.
pub const KHALEEJI_META: Meta = Meta {
    id: "khaleeji",
    label: "khaleeji, pop arabe",
    tempo: bpm(90, 100, 112),
    specs: &[&KHALEEJI],
    ..BASE
};

const TURK: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Shaker, Tom, Bass808],
    parts: &[
        part(Kick, plus(DUM, &[10], 40), LOUD, MID),
        part(Rim, TEK, MID, SOFT),
        part(Snare, at(&[4, 12], 90), LOUD, MID),
        part(Shaker, SHAKER, GHOST, GHOST),
        Part {
            presence: 60,
            vary: 50,
            ..part(Tom, at(&[13, 14, 15], 35), MID, SOFT)
        },
    ],
    bass: BASS,
    swing: 52,
    degrees: &[0, 0, 1, 5, 7, 3],
};

/// La pop turque dansante.
pub const TURK_META: Meta = Meta {
    id: "popturque",
    label: "pop turque",
    tempo: bpm(100, 112, 128),
    specs: &[&TURK],
    ..BASE
};
