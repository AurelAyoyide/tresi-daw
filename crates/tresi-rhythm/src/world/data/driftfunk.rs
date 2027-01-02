//! Le drift funk (Eternxlkz, S3BZS, NUEKI) : une recette (`world/recipe.rs`). Le kick tient les quatre temps comme
//! dans le drift phonk, mais le clap et la basse jouent la clave du funk brésilien, 0, 3, 6, 10 (et 12), et une
//! frappe saturée (la piste du tom) marque le 1 de chaque mesure et le 14 une mesure sur deux, à 130 BPM. Mesuré sur
//! huit morceaux, lu dans un remake et deux tutos FL Studio et dans quatre MIDI de cloche du kit `raw-phonk`. Voir
//! `docs/rythmes/DRIFT-PHONK.md`.

use tresi_session::groove::Feel;

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Tom};
use crate::world::data::brasil2::{off, same};
use crate::world::data::drift4::{ending, hard, light, way};
use crate::world::data::grid::{CLAVE, EIGHTHS, FOUR, OFFBEATS, TRESILLO, at, plus};
use crate::world::data::trapvar;
use crate::world::meta::{Meta, bpm};
use crate::world::recipe::{Choice, Ending, Recipe};
use crate::world::spec::{Bass, Fill, Part, Spec, two};

/// Les pistes.
const TRACKS: &[TrackKey] = &[Kick, Clap, Tom, Hat, OpenHat, Perc, Cowbell, Bass808];

/// Le kick : les quatre temps, souvent doublés en 14 de la deuxième mesure ; rarement presque seul sur le 1 (« LIE
/// DOWN! »).
const KICKS: &[Choice] = &[
    way(40, &[hard(Kick, two(FOUR, plus(FOUR, &[14], 25)))]),
    way(30, &[hard(Kick, two(FOUR, plus(FOUR, &[14], 85)))]),
    way(18, &[hard(Kick, two(FOUR, plus(FOUR, &[3, 10], 40)))]),
    way(
        12,
        &[hard(Kick, two(at(&[0], 100), plus(at(&[0], 100), &[12, 14], 55)))],
    ),
];

/// La frappe saturée : le 1 de chaque mesure et le 14 de la deuxième.
const IMPACT: Part = hard(Tom, two(at(&[0], 100), at(&[0, 14], 100)));
/// La même, le 14 dans la première mesure.
const IMPACT_EARLY: Part = hard(Tom, two(at(&[0, 14], 100), at(&[0], 100)));

/// Le clap et la frappe saturée : la clave entière, sans le 1, chargée du 8 et du 14 (« TOKYO DRIFT FUNK », « PR
/// FUNK »), ou la frappe seule avec deux claps en fin de cellule (le tuto sur Eternxlkz).
const BACKBONE: &[Choice] = &[
    way(30, &[hard(Clap, two(CLAVE, plus(CLAVE, &[14], 25))), IMPACT]),
    way(
        20,
        &[
            hard(
                Clap,
                two(at(&[3, 6, 10, 12], 100), plus(at(&[3, 6, 10, 12], 100), &[14], 35)),
            ),
            IMPACT_EARLY,
        ],
    ),
    way(
        25,
        &[hard(Clap, two(plus(CLAVE, &[8, 14], 60), plus(CLAVE, &[8, 14], 60)))],
    ),
    way(
        25,
        &[
            hard(Clap, two([0; 16], plus(at(&[8, 12], 100), &[6], 35))),
            IMPACT_EARLY,
        ],
    ),
];

/// La charleston, discrète : le plus souvent absente, comme dans les trois projets lus.
const HATS: &[Choice] = &[
    way(60, &[]),
    way(18, &[light(Hat, two(OFFBEATS, plus(OFFBEATS, &[15], 35)))]),
    way(12, &[light(OpenHat, same(OFFBEATS))]),
    way(10, &[light(Hat, two(EIGHTHS, plus(EIGHTHS, &[15], 35)))]),
];

/// Les petits sons.
const PERCS: &[Choice] = &[
    way(55, &[]),
    way(25, &[light(Perc, two([0; 16], plus(at(&[14], 90), &[15], 60)))]),
    way(20, &[light(Perc, two(at(&[7], 70), plus(at(&[7], 70), &[13, 15], 45)))]),
];

/// La cloche : la clave avant tout (les quatre MIDI de funk du kit), sinon les façons du drift phonk.
const BELLS: &[Choice] = &[
    way(40, &[hard(Cowbell, two(CLAVE, plus(CLAVE, &[14], 50)))]),
    way(20, &[hard(Cowbell, two(EIGHTHS, plus(EIGHTHS, &[5, 9], 35)))]),
    way(
        20,
        &[hard(
            Cowbell,
            two(
                at(&[0, 3, 6, 8, 10, 12, 14], 100),
                plus(at(&[0, 3, 6, 8, 10, 12], 100), &[14, 15], 50),
            ),
        )],
    ),
    way(20, &[hard(Cowbell, two(TRESILLO, plus(TRESILLO, &[2, 12], 40)))]),
];

/// La basse sur 0, 3, 6, 10 (les trois basses du remake de « Brodyaga Funk »).
const CLAVE_BASS: Bass = Bass::Own {
    steps: two(at(&[0, 3, 6, 10], 100), plus(at(&[0, 3, 6, 10], 100), &[14], 20)),
    len: 6,
    glide: 10,
};

/// Une basse tenue qui change de note sur le 10 : les deux tutos sur Eternxlkz.
const fn held(second: [u8; 16]) -> Bass {
    Bass::Own {
        steps: two(at(&[0, 10], 100), second),
        len: 10,
        glide: 10,
    }
}

/// Les lignes de basse.
const BASSES: &[(u8, Bass)] = &[
    (40, CLAVE_BASS),
    (15, held(plus(at(&[0, 3], 100), &[14], 70))),
    (15, held(plus(at(&[0, 10], 100), &[12, 14], 70))),
    (20, Bass::OnKicks { most: 4, glide: 15 }),
    (10, held([0; 16])),
];

/// Les fins de phrase.
const ENDINGS: &[Ending] = &[ending(70, Clap, Fill::None), ending(30, Clap, Fill::PhraseEnd)];

/// La recette.
pub const RECIPE: Recipe = Recipe {
    tracks: TRACKS,
    ingredients: &[KICKS, BACKBONE, HATS, PERCS, BELLS],
    basses: BASSES,
    endings: ENDINGS,
};

/// La fiche de la version : chaque ingrédient dans sa première façon (pistes exportées et réglages).
const BASE: Spec = Spec {
    tracks: TRACKS,
    parts: &[
        hard(Kick, same(FOUR)),
        hard(Clap, same(CLAVE)),
        IMPACT,
        off(Hat),
        off(OpenHat),
        off(Perc),
        hard(Cowbell, same(CLAVE)),
    ],
    bass: CLAVE_BASS,
    swing: 50,
    degrees: &[0, 0, 0, 3, -2, 1],
};

/// Le drift funk : sept des huit morceaux mesurés sont à 130 BPM, l'autre à 128.
pub const DRIFTFUNK_META: Meta = Meta {
    id: "driftfunk",
    label: "drift funk",
    tempo: bpm(120, 130, 140),
    feel: Feel::Normal,
    specs: &[&BASE],
    missing: "arrangement ; sons",
    validated_on: Some("2027-01-02"),
    doc: "docs/rythmes/DRIFT-PHONK.md",
    ..trapvar::BASE
};

#[cfg(test)]
mod tests {
    use super::{BACKBONE, CLAVE_BASS, held};
    use crate::note::TrackKey::{Clap, Tom};

    /// Chaque boucle a un clap ; sans la clave entière, la frappe saturée tient le 1.
    #[test]
    fn the_first_beat_is_always_marked() {
        assert_ne!(held([0; 16]), CLAVE_BASS);
        for choice in BACKBONE {
            assert!(choice.parts.iter().any(|p| p.key == Clap));
            assert!(
                choice
                    .parts
                    .iter()
                    .any(|p| matches!(p.key, Clap | Tom) && p.steps[0] == 100),
                "le 1 est marqué"
            );
        }
    }
}
