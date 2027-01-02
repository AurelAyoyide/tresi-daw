//! Le rap de Memphis, version 4 : les ingrédients des quatre modèles de la version 2, assemblés en recette avec une
//! forme (`world/form.rs`). La version 3 mélangeait les mêmes modèles, mais répétait ses deux mesures quatre fois.
//! Voir `docs/rythmes/MEMPHIS.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat};
use crate::world::data::brasil2::{kick, same};
use crate::world::data::grid::{CLAP_ON_THREE, EIGHTHS, MID, SOFT, at, plus};
use crate::world::data::memphis::{KICK_BELL_A, KICK_BELL_B, KICK_FROM_SCRATCH, KICK_THREE_SIX};
use crate::world::data::memphis2;
use crate::world::recipe::{Choice, Ending, Recipe, ending, light, way};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Cowbell, Bass808];

/// Les quatre grosses caisses lues.
const KICKS: &[Choice] = &[
    way(25, &[kick(KICK_FROM_SCRATCH)]),
    way(25, &[kick(KICK_THREE_SIX)]),
    way(25, &[kick(KICK_BELL_A)]),
    way(25, &[kick(KICK_BELL_B)]),
];

const CLAPS: &[Choice] = &[way(100, &[CLAP_ON_THREE])];

/// La charleston : des croches, avec une double ici ou là ; jamais de rafale.
const HATS: &[Choice] = &[
    way(35, &[light(Hat, same(EIGHTHS))]),
    way(
        35,
        &[light(Hat, two(plus(EIGHTHS, &[13], 70), plus(EIGHTHS, &[3], 70)))],
    ),
    way(15, &[light(Hat, two(EIGHTHS, plus(EIGHTHS, &[3], 80)))]),
    way(15, &[light(Hat, two(plus(EIGHTHS, &[13], 80), EIGHTHS))]),
];

/// L'ouverte de fin de cellule, une fois sur deux.
const OPENS: &[Choice] = &[way(50, &[]), way(50, &[light(OpenHat, two([0; 16], at(&[14], 100)))])];

/// Une cloche de deux mesures.
const fn bell(steps: [u8; 32]) -> Part {
    cell(Cowbell, steps, MID, SOFT)
}

/// Les deux mesures de « Shake It, Move It » et celles de `m6lXfuxrU6E`.
const SHAKE_1: [u8; 16] = at(&[0, 4, 7, 10, 14], 100);
const SHAKE_2: [u8; 16] = at(&[0, 4, 6, 14], 100);
const THREES_1: [u8; 16] = at(&[0, 6, 12], 100);
const THREES_2: [u8; 16] = at(&[2, 8], 100);

/// La cloche, toujours là : les deux phrases lues, ou une de leurs mesures et sa réponse plus courte.
const BELLS: &[Choice] = &[
    way(35, &[bell(two(SHAKE_1, SHAKE_2))]),
    way(35, &[bell(two(THREES_1, THREES_2))]),
    way(15, &[bell(two(SHAKE_1, plus(at(&[0, 4, 7], 100), &[10], 60)))]),
    way(15, &[bell(two(THREES_1, plus(at(&[0, 6], 100), &[12], 60)))]),
];

/// La 808 longue, sur la grosse caisse.
const LONG: Bass = Bass::OnKicks { most: 16, glide: 0 };

/// Aucun remplissage : les sources finissent sans roulement. La forme coupe une piste à la place.
const ENDINGS: &[Ending] = &[ending(100, Clap, Fill::None)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, CLAPS, HATS, OPENS, BELLS],
    basses: &[(100, LONG)],
    endings: ENDINGS,
};

/// La fiche de la version, celle de la version 2.
pub const BASE: Spec = memphis2::FROM_SCRATCH;

#[cfg(test)]
mod tests {
    use super::{BASE, BELLS, LONG, TRACKS, bell};
    use crate::note::TrackKey::Cowbell;

    #[test]
    fn a_bell_rings_on_the_one_of_every_way() {
        assert_eq!(bell([0; 32]).key, Cowbell);
        assert!(BELLS.iter().all(|c| c.parts.iter().any(|p| p.steps[0] == 100)));
        assert!(BASE.tracks == TRACKS && BASE.bass == LONG);
    }
}
