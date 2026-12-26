//! L'Asie du Sud et du Sud-Est : le dhol du bhangra (chaal), la pop indienne et pendjabie, le dangdut et son kendang,
//! le budots.
//!
//! Sources : Wikipedia, « Bhangra (music) » et « Dhol » (le chaal : la peau grave sur le temps, l'aiguë entre, un
//! roulé en triolets) ; `MusicRadar`, « How to program bhangra beats » ; Wikipedia, « Dangdut » (le kendang :
//! « tak » aigu et « dut » grave, 120 à 150 BPM pour le koplo) et « Budots » (Davao, 2000). Le kick joue la peau grave,
//! le rim ou le tom l'aiguë. Voir `docs/rythmes/ASIE.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Conga, Hat, Kick, Rim, Shaker, Snare, Tom};
use crate::world::data::grid::{BACKBEAT, EIGHTHS, FOUR, GHOST, LOUD, MID, SHAKER, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Part, Spec, part};

/// Ce que partagent les fiches de la famille.
const BASE: Meta = Meta {
    id: "",
    label: "",
    family: "asie",
    tempo: bpm(90, 98, 110),
    feel: Feel::Normal,
    specs: &[],
    missing: "écoute de l'utilisateur ; aucune source MIDI, les poids viennent de guides croisés",
    doc: "docs/rythmes/ASIE.md",
    bass_name: "Bass",
    validated_on: None,
};

/// La peau grave du dhol : le 1, l'avant du 2, le 3.
const DHOL_LOW: [u8; 16] = [100, 0, 0, 0, 0, 0, 80, 0, 100, 0, 0, 0, 0, 0, 50, 0];
/// La peau aiguë du dhol : entre les coups graves.
const DHOL_HIGH: [u8; 16] = [0, 0, 90, 40, 100, 0, 0, 0, 0, 0, 90, 40, 100, 0, 0, 0];

const BHANGRA: Spec = Spec {
    tracks: &[Kick, Tom, Clap, Shaker, Bass808],
    parts: &[
        part(Kick, DHOL_LOW, LOUD, MID),
        part(Tom, DHOL_HIGH, MID, SOFT),
        part(Clap, at(&[4, 12], 80), LOUD, MID),
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 64,
    degrees: &[0, 0, 7, 5, 10],
};

/// Le bhangra (Pendjab, Royaume-Uni).
pub const BHANGRA_META: Meta = Meta {
    id: "bhangra",
    label: "bhangra",
    specs: &[&BHANGRA],
    ..BASE
};

const PUNJABI: Spec = Spec {
    tracks: &[Kick, Tom, Snare, Hat, Bass808],
    parts: &[
        part(Kick, plus(DHOL_LOW, &[10], 40), LOUD, MID),
        part(Tom, DHOL_HIGH, MID, SOFT),
        part(Snare, BACKBEAT, LOUD, MID),
        part(Hat, plus(EIGHTHS, &[3, 11], 25), SOFT, GHOST),
    ],
    bass: Bass::OnKicks { most: 6, glide: 25 },
    swing: 58,
    degrees: &[0, 0, 7, 5, 3],
};

/// La pop pendjabie (le dhol sur une batterie hip-hop).
pub const PUNJABI_META: Meta = Meta {
    id: "punjabi",
    label: "pop pendjabie",
    tempo: bpm(88, 96, 106),
    specs: &[&PUNJABI],
    bass_name: "808",
    validated_on: None,
    ..BASE
};

const BOLLY: Spec = Spec {
    tracks: &[Kick, Snare, Tom, Conga, Shaker, Bass808],
    parts: &[
        part(Kick, plus(FOUR, &[6, 14], 30), LOUD, MID),
        part(Snare, BACKBEAT, LOUD, MID),
        part(Tom, DHOL_HIGH, MID, SOFT),
        Part {
            vary: 50,
            ..part(Conga, at(&[3, 7, 11, 15], 40), MID, SOFT)
        },
        part(Shaker, SHAKER, GHOST, GHOST),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 54,
    degrees: &[0, 0, 7, 5],
};

/// Le Bollywood dansant.
pub const BOLLY_META: Meta = Meta {
    id: "bollywood",
    label: "Bollywood dansant",
    tempo: bpm(100, 115, 130),
    specs: &[&BOLLY],
    ..BASE
};

/// Le « dut » grave du kendang et le « tak » aigu.
const DUT: [u8; 16] = [100, 0, 0, 0, 0, 0, 90, 0, 0, 0, 60, 0, 0, 0, 90, 0];
const TAK: [u8; 16] = [0, 0, 60, 0, 100, 0, 0, 40, 0, 0, 0, 0, 100, 0, 0, 40];

const DANGDUT: Spec = Spec {
    tracks: &[Kick, Tom, Rim, Hat, Bass808],
    parts: &[
        part(Kick, plus(at(&[0, 8], 100), &[4, 12], 40), MID, SOFT),
        part(Tom, DUT, LOUD, MID),
        part(Rim, TAK, MID, SOFT),
        part(Hat, EIGHTHS, SOFT, GHOST),
    ],
    bass: Bass::OnKicks { most: 4, glide: 0 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 3],
};

/// Le dangdut et le dangdut koplo (Indonésie).
pub const DANGDUT_META: Meta = Meta {
    id: "dangdut",
    label: "dangdut, koplo",
    tempo: bpm(120, 135, 150),
    specs: &[&DANGDUT],
    ..BASE
};

const BUDOTS: Spec = Spec {
    tracks: &[Kick, Snare, Rim, Hat, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 60, 0, 0, 70, 0, 100, 0, 0, 0, 0, 0, 60, 0], LOUD, MID),
        part(Snare, BACKBEAT, LOUD, MID),
        Part {
            vary: 60,
            ..part(Rim, at(&[2, 7, 10, 13, 15], 40), MID, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[1, 5, 9, 13], 30), MID, SOFT),
    ],
    bass: Bass::OnKicks { most: 3, glide: 0 },
    swing: 50,
    degrees: &[0, 0, 7],
};

/// Le budots (Philippines).
pub const BUDOTS_META: Meta = Meta {
    id: "budots",
    label: "budots",
    tempo: bpm(100, 110, 120),
    specs: &[&BUDOTS],
    bass_name: "808",
    validated_on: None,
    ..BASE
};
