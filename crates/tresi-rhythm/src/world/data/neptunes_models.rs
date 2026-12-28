//! Les modèles du rap des années 2000 (version 4, 2026-12-28) : un par morceau ou boucle dont la grille a été lue,
//! au lieu d'une moyenne. L'utilisateur, à l'écoute de la version 3 : « ils se ressemblent tous », « il n'y en a pas
//! un du style de Grindin' ». Chaque boucle tire un modèle et ne le fait varier qu'un peu (`vary` bas), pour garder
//! son caractère. Sources dans `neptunes.rs` et `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{self, Bass808, Hat, Kick, Perc, Rim, Shaker, Snare};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Les pistes, les mêmes pour tous les modèles.
const TRACKS: &[TrackKey] = &[Kick, Snare, Rim, Hat, Perc, Shaker, Bass808];

/// Un kick de deux mesures qui varie peu : sur ses pas vides en fin de temps (le « a » des temps 2 à 4), un coup
/// rare et léger, pour que les mesures ne se recopient pas.
const fn kick(steps: [u8; 32]) -> Part {
    let mut steps = steps;
    let spare = [7, 11, 15, 23, 27, 31];
    let mut i = 0;
    while i < spare.len() {
        if steps[spare[i]] == 0 {
            steps[spare[i]] = 15;
        }
        i += 1;
    }
    Part {
        vary: 40,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// La snare sèche sur 2 et 4, un rien en retard.
const SNARE: Part = Part {
    push: [6, 0, 0, 0],
    ..part(Snare, BACKBEAT, LOUD, MID)
};

/// La snare sur 2 et 4 pile, pour les modèles droits (sans swing, un retard sortirait de la grille).
const DRY: Part = part(Snare, BACKBEAT, LOUD, MID);

/// Une piste qui ne joue pas dans ce modèle.
const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Une piste discrète de deux mesures, présente dans `presence` % des boucles.
const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 45,
        ..cell(key, steps, MID, GHOST)
    }
}

/// Un modèle : ses six pistes de batterie, sa basse sur les kicks, son swing.
const fn model(parts: &'static [Part], swing: u32) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 4, glide: 0 },
        swing,
        degrees: &[0, 0, 7, 3, 10],
    }
}

/// « Grindin' » (Clipse, 96 BPM) : aucune charleston, le claquement sur 2 et 4, des coups graves en fin de mesure
/// qui retombent sur le 1.
pub const GRINDIN: Spec = model(
    &[
        kick(two(
            plus(plus(at(&[0, 14], 100), &[15], 45), &[7], 20),
            plus(plus(at(&[0, 14], 100), &[15], 60), &[8], 25),
        )),
        DRY,
        off(Rim),
        off(Hat),
        off(Perc),
        off(Shaker),
    ],
    50,
);

/// « I Just Wanna Love U » (Jay-Z, 98 BPM) : kick sur 1 puis 3 et le pas d'après, shaker en doubles croches doux.
const JWLU: Spec = model(
    &[
        kick(two(
            plus(plus(at(&[0, 8], 100), &[9], 60), &[5], 30),
            plus(plus(at(&[0], 100), &[5, 8], 70), &[9], 50),
        )),
        SNARE,
        off(Rim),
        off(Hat),
        off(Perc),
        light(
            Shaker,
            two(
                plus(at(&[0, 8], 70), &[2, 4, 6, 10, 12, 14], 40),
                plus(at(&[0, 8], 70), &[2, 4, 6, 10, 12, 14, 15], 40),
            ),
            90,
        ),
    ],
    54,
);

/// La boucle « 00s » du kit Joshhh Y2K (96 BPM) : kick 0 et 3, puis 6 et 10 de temps en temps ; cloche 6, 10, 11.
const OOS: Spec = model(
    &[
        kick(two(
            plus(plus(at(&[0, 3], 100), &[10], 50), &[6], 35),
            plus(plus(at(&[0, 3], 100), &[10], 60), &[6], 25),
        )),
        SNARE,
        off(Rim),
        light(Hat, two(at(&[2, 6, 10, 14], 30), at(&[2, 6, 10, 14], 30)), 50),
        light(
            Perc,
            two(plus(at(&[6, 11], 60), &[10], 40), plus(at(&[6, 11], 60), &[10], 40)),
            80,
        ),
        off(Shaker),
    ],
    54,
);

/// La boucle « tooswaggy » (97 BPM) : le vide, kick sur le 1 seul, rim juste avant le 3.
const TOOSWAGGY: Spec = model(
    &[
        kick(two(plus(at(&[0], 100), &[13], 30), plus(at(&[0], 100), &[12, 13], 30))),
        SNARE,
        light(Rim, two(at(&[7], 90), plus(at(&[7], 90), &[14], 35)), 100),
        off(Hat),
        off(Perc),
        off(Shaker),
    ],
    52,
);

/// La boucle « neckbreaker » (98 BPM) : kick 0, 2, 6, 9 ; charleston 6, 9, 10, 13, 14.
const NECKBREAKER: Spec = model(
    &[
        kick(two(
            plus(at(&[0, 2, 6, 9], 100), &[12], 25),
            plus(at(&[0, 2, 6, 9], 100), &[12, 13], 35),
        )),
        SNARE,
        off(Rim),
        light(
            Hat,
            two(
                plus(at(&[6, 9, 10], 70), &[13, 14], 50),
                plus(at(&[6, 9, 10], 70), &[13, 14], 60),
            ),
            90,
        ),
        off(Perc),
        off(Shaker),
    ],
    54,
);

/// Le tuto de Hix Dan : kick 0 et 10, cloche 2, 6-7, 14 décalée, charleston rare.
const HIXDAN: Spec = model(
    &[
        kick(two(at(&[0, 10], 100), plus(at(&[0], 100), &[10], 70))),
        SNARE,
        off(Rim),
        light(Hat, two(at(&[0, 8], 50), at(&[0, 8], 50)), 50),
        Part {
            push: [0, 0, 8, 8],
            ..light(
                Perc,
                two(
                    plus(at(&[2, 6, 7], 90), &[14], 70),
                    plus(at(&[2, 6, 7], 90), &[9, 10, 11], 30),
                ),
                100,
            )
        },
        off(Shaker),
    ],
    54,
);

/// Le tuto de Servida : kick 0, 3, 6, 10 puis 0, 3, 6 ; rim 7 et juste après le 12 ; shaker lâche.
const SERVIDA: Spec = model(
    &[
        kick(two(at(&[0, 3, 6, 10], 100), plus(at(&[0, 3, 6], 100), &[10], 30))),
        SNARE,
        Part {
            push: [0, 12, 0, 12],
            ..light(
                Rim,
                two(plus(at(&[7], 90), &[13], 60), plus(at(&[7], 90), &[13], 60)),
                100,
            )
        },
        off(Hat),
        off(Perc),
        Part {
            push: [0, 0, 10, 0],
            ..light(Shaker, two(at(&[2, 6, 10, 14], 50), at(&[2, 6, 10, 14], 50)), 60)
        },
    ],
    56,
);

/// Les modèles de la version 4 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&GRINDIN, &JWLU, &OOS, &TOOSWAGGY, &NECKBREAKER, &HIXDAN, &SERVIDA];
