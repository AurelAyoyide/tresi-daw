//! Le drift phonk (Russie, monde) : sa fiche d'identité et sa version 1 (moyennes par pas du kit `raw-phonk`).
//! Versions 2 et 3 : `phonk2.rs` ; version 4, la recette : `drift4.rs`. Voir `docs/rythmes/DRIFT-PHONK.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, THREE, at, plus};
use crate::world::data::trapvar::BASE;
use crate::world::data::{drift4, phonk2};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Spec, part};

const DRIFT: Spec = Spec {
    tracks: &[Kick, Clap, Hat, Cowbell, Bass808],
    parts: &[
        part(Kick, [100, 0, 0, 0, 0, 0, 60, 0, 0, 0, 70, 0, 0, 0, 40, 0], LOUD, MID),
        part(Clap, THREE, LOUD, MID),
        part(Hat, EIGHTHS, MID, SOFT),
        part(Cowbell, plus(at(&[0, 6], 100), &[2, 8, 10, 12, 14], 70), LOUD, MID),
    ],
    bass: Bass::OnKicks { most: 4, glide: 25 },
    swing: 50,
    degrees: &[0, 0, 1, 3, 7, -2],
};

/// Le drift phonk : tempo médian de 120 morceaux du kit `raw-phonk`, 125 BPM.
pub const DRIFT_META: Meta = Meta {
    id: "driftphonk",
    label: "drift phonk",
    tempo: bpm(105, 124, 140),
    feel: Feel::Normal,
    specs: &[
        &DRIFT,
        &phonk2::MURDER,
        &phonk2::MURDER,
        &drift4::BASE,
        &drift4::BASE,
        &drift4::BASE,
    ],
    missing: "écoute de la version avec une forme (la version d'avant est validée)",
    validated_on: None,
    doc: "docs/rythmes/DRIFT-PHONK.md",
    ..BASE
};
