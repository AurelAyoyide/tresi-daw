//! Le rap de Memphis des années 90, version 2 : les grosses caisses de la version 1, sans les rafales de charleston
//! (qui le faisaient sonner trap), avec la cloche dans chaque boucle et une charleston ouverte rare. Voir
//! `docs/rythmes/MEMPHIS.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat};
use crate::world::data::brasil2::{kick, light, same};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, two};

/// Les pistes de la version 2.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Cowbell, Bass808];

/// Le clap sur le 3 de chaque mesure.
const CLAP: Part = Part {
    vary: 0,
    ..cell(Clap, same(at(&[8], 100)), LOUD, MID)
};

/// La charleston de deux mesures, sans remplissage.
const fn hats(steps: [u8; 32]) -> Part {
    Part {
        vary: 40,
        ..cell(Hat, steps, MID, SOFT)
    }
}

/// Les croches, avec de temps en temps les deux doublées de la première source.
const DOUBLES: [u8; 32] = two(plus(EIGHTHS, &[13], 40), plus(EIGHTHS, &[3], 40));

/// L'ouverte de fin de cellule (rack « DJ Squeeky », `0kCXV8Yo5W4`), dans une boucle sur deux.
const OPEN: Part = light(OpenHat, two([0; 16], at(&[14], 100)), 50);

/// La cloche, présente dans chaque boucle, sans tirage.
const fn bell(steps: [u8; 32]) -> Part {
    Part {
        vary: 0,
        ..cell(Cowbell, steps, MID, SOFT)
    }
}

/// Un modèle : la 808 longue sur les kicks, droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 16, glide: 0 },
        swing: 50,
        degrees: &[0, 0, 1, 3, 7],
    }
}

/// La cloche tous les trois pas de `m6lXfuxrU6E`.
const EVERY_THREE: Part = bell(two(at(&[0, 6, 12], 100), at(&[2, 8], 100)));

/// La cloche de « Shake It, Move It » (MIDI du kit local `raw-phonk`).
const SHAKE: Part = bell(two(at(&[0, 4, 7, 10, 14], 100), at(&[0, 4, 6, 14], 100)));

/// La grosse caisse de `Pj2TSdcG8yc`, avec ses deux charlestons doublées.
pub const FROM_SCRATCH: Spec = model(&[
    kick(two(at(&[0, 12, 14], 100), at(&[2, 6, 12], 100))),
    CLAP,
    hats(two(plus(EIGHTHS, &[13], 80), plus(EIGHTHS, &[3], 80))),
    OPEN,
    SHAKE,
]);

/// La grosse caisse de `SmgGO_wgh6I`.
const THREE_SIX: Spec = model(&[
    kick(two(at(&[0, 6], 100), at(&[2, 6], 100))),
    CLAP,
    hats(DOUBLES),
    OPEN,
    SHAKE,
]);

/// `m6lXfuxrU6E`, première moitié.
const BELL_A: Spec = model(&[
    kick(two(at(&[0, 4, 14], 100), at(&[6, 10, 14], 100))),
    CLAP,
    hats(DOUBLES),
    OPEN,
    EVERY_THREE,
]);

/// `m6lXfuxrU6E`, seconde moitié.
const BELL_B: Spec = model(&[
    kick(two(at(&[0, 4, 6, 14], 100), at(&[2, 4, 14], 100))),
    CLAP,
    hats(DOUBLES),
    OPEN,
    EVERY_THREE,
]);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const MEMPHIS90_MODELS_2: &[&Spec] = &[&FROM_SCRATCH, &THREE_SIX, &BELL_A, &BELL_B];

#[cfg(test)]
mod tests {
    use super::{MEMPHIS90_MODELS_2, TRACKS, bell, hats, model};
    use crate::world::spec::Fill;

    #[test]
    fn every_model_has_a_bell_and_no_roll() {
        let parts = Box::leak(Box::new([hats([0; 32]), bell([0; 32])]));
        assert_eq!(model(parts).tracks, TRACKS);
        for spec in MEMPHIS90_MODELS_2 {
            assert_eq!(spec.tracks, TRACKS);
            assert_eq!(spec.parts[4].presence, 100);
            assert!(spec.parts.iter().all(|p| p.fill == Fill::None));
        }
    }
}
