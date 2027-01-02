//! Le rap de Memphis des années 90 (Three 6 Mafia, Tommy Wright III, DJ Squeeky) : un modèle par grille lue dans un
//! projet de tuto. Voir `docs/rythmes/MEMPHIS.md`.
//!
//! Ce que les sources disent ensemble : mi-vitesse autour de 144 BPM, clap seul sur le 3, charleston en croches, une
//! grosse caisse irrégulière sur deux mesures, parfois une cloche.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{CLAP_ON_THREE, EIGHTHS, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes du style.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, Cowbell, Bass808];

/// La grosse caisse lue dans `Pj2TSdcG8yc`.
pub(super) const KICK_FROM_SCRATCH: [u8; 32] = two(at(&[0, 12, 14], 100), at(&[2, 6, 12], 100));
/// La grosse caisse lue dans `SmgGO_wgh6I`.
pub(super) const KICK_THREE_SIX: [u8; 32] = two(at(&[0, 6], 100), at(&[2, 6], 100));
/// La grosse caisse lue dans `m6lXfuxrU6E`, première moitié.
pub(super) const KICK_BELL_A: [u8; 32] = two(at(&[0, 4, 14], 100), at(&[6, 10, 14], 100));
/// La grosse caisse lue dans `m6lXfuxrU6E`, seconde moitié.
pub(super) const KICK_BELL_B: [u8; 32] = two(at(&[0, 4, 6, 14], 100), at(&[2, 4, 14], 100));

/// La charleston de deux mesures, avec des rafales en fin de phrase.
const fn hats(steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        fill: Fill::Rolls {
            most: 2,
            triplet: false,
        },
        ..cell(Hat, steps, MID, SOFT)
    }
}

/// Un modèle : la 808 longue sur les kicks, droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 16, glide: 5 },
        swing: 50,
        degrees: &[0, 0, 1, 3, 7],
    }
}

/// La cloche du modèle « 31 secondes » : une note tous les trois pas de la grille à 69 BPM.
const BELL: Part = light(Cowbell, two(at(&[0, 6, 12], 100), at(&[2, 8], 100)), 100);

/// « From Scratch: Memphis rap » (`Pj2TSdcG8yc`, 104 k, 144 BPM) : grosse caisse, caisse claire et charleston lues
/// dans le piano roll.
const FROM_SCRATCH: Spec = model(&[
    kick(KICK_FROM_SCRATCH),
    CLAP_ON_THREE,
    hats(two(plus(EIGHTHS, &[13], 80), plus(EIGHTHS, &[3], 80))),
    off(Cowbell),
]);

/// « Making a Three 6 Mafia Type Beat » (`SmgGO_wgh6I`, 50 k, 74 BPM compté droit) : grosse caisse lue dans le rack.
const THREE_SIX: Spec = model(&[kick(KICK_THREE_SIX), CLAP_ON_THREE, hats(same(EIGHTHS)), off(Cowbell)]);

/// « Making a Memphis Rap Beat in 31 Seconds » (`m6lXfuxrU6E`, 417 k, 69 BPM compté droit), première moitié.
const BELL_A: Spec = model(&[kick(KICK_BELL_A), CLAP_ON_THREE, hats(same(EIGHTHS)), BELL]);

/// Le même projet, seconde moitié.
const BELL_B: Spec = model(&[kick(KICK_BELL_B), CLAP_ON_THREE, hats(same(EIGHTHS)), BELL]);

/// Les modèles de la version 1 ; le premier est la fiche de la version.
pub const MEMPHIS90_MODELS: &[&Spec] = &[&FROM_SCRATCH, &THREE_SIX, &BELL_A, &BELL_B];

/// Le rap de Memphis des années 90.
pub const MEMPHIS90_META: Meta = Meta {
    id: "memphis",
    label: "Memphis rap (années 90)",
    family: "trap",
    tempo: bpm(130, 144, 160),
    feel: Feel::HalfTime,
    specs: &[
        &FROM_SCRATCH,
        &super::memphis2::FROM_SCRATCH,
        &super::memphis2::FROM_SCRATCH,
        &super::memphis4::BASE,
    ],
    missing: "écoute de la version avec une forme (la version d'avant est validée)",
    doc: "docs/rythmes/MEMPHIS.md",
    bass_name: "808",
    validated_on: None,
};

#[cfg(test)]
mod tests {
    use super::{MEMPHIS90_MODELS, TRACKS, hats, model};

    #[test]
    fn every_model_claps_on_three() {
        let parts = Box::leak(Box::new([hats([0; 32])]));
        assert_eq!(model(parts).tracks, TRACKS);
        for spec in MEMPHIS90_MODELS {
            assert_eq!(spec.tracks, TRACKS);
            assert_eq!((spec.parts[1].steps[8], spec.parts[1].steps[24]), (100, 100));
        }
    }
}
