//! Les modèles de la West Coast d'aujourd'hui (version 2, 2026-12-29) : le son de Shoreline Mafia et Fenix Flexin
//! d'un côté, celui de Larry June de l'autre (l'utilisateur, 2026-12-26 : « Larry June, Payso, Fenix Flexin »). Un
//! modèle par morceau ou tuto lu (voir `docs/rythmes/RAP-2000.md`) :
//!
//! - `IIInfinite`, « Shoreline Mafia type beat in under 3 minutes » (`prVE8TKGBKs`, 55 k) : « 2 step hi hats » ; kick
//!   0, 6 puis 0, 3, 6, 10 ;
//! - `IIInfinite` et Foley, le producteur de Larry June (`VHMXOlyZmuE`, 33 k) : accords de neuvième mineure ;
//!   charlestons d'abord ; percussions « live » : rimshot, clap, cowbell (« obligatoire ») ;
//! - Jay Cactus, « Hard West-Coast beats » (`GCWSN8qQoD0`, 61 k) : clap 2 et 4, charleston clairsemée, shaker de deux
//!   coups ;
//! - le son des morceaux (repli de l'énergie sur 32 pas) : « Bands » (Shoreline Mafia, avec Fenix Flexin) 100 BPM ;
//!   « Smoothies in 1991 » (Larry June) 92 BPM.

use crate::note::TrackKey::{self, Bass808, Clap, Cowbell, Hat, Kick, Rim, Shaker, Snare};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Les pistes, les mêmes pour tous les modèles.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Rim, Cowbell, Shaker, Bass808];

/// Un kick de deux mesures qui varie peu, avec un coup rare et léger sur ses pas vides en fin de temps.
const fn kick(steps: [u8; 32]) -> Part {
    let mut steps = steps;
    let spare = [3, 11, 19, 27];
    let mut i = 0;
    while i < spare.len() {
        if steps[spare[i]] == 0 {
            steps[spare[i]] = 20;
        }
        i += 1;
    }
    Part {
        vary: 40,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Le clap sur 2 et 4.
const CLAP: Part = part(Clap, BACKBEAT, LOUD, MID);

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

/// Un modèle : ses sept pistes de batterie, sa 808 qui glisse un peu, son swing.
const fn model(parts: &'static [Part], swing: u32) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 6, glide: 20 },
        swing,
        degrees: &[0, 0, 7, 10, 5],
    }
}

/// « Bands » (Shoreline Mafia, 100 BPM, mesuré) : kick 0, 6 puis 0, 6, 14 ; clap 2 et 4 et des fantômes sur 6 et
/// 10 ; la charleston « 2 step » de Los Angeles : 0, 3, 10, 11, 14 (2 en plus en seconde mesure).
pub const BANDS: Spec = model(
    &[
        kick(two(at(&[0, 6], 100), plus(at(&[0, 6], 100), &[14], 80))),
        CLAP,
        light(Snare, two(at(&[6, 10], 35), at(&[6, 10], 35)), 70),
        light(
            Hat,
            two(at(&[0, 3, 10, 11, 14], 85), at(&[0, 2, 3, 10, 11, 14], 85)),
            100,
        ),
        off(Rim),
        off(Cowbell),
        off(Shaker),
    ],
    50,
);

/// Le tuto Shoreline Mafia de `IIInfinite` : kick 0, 6 puis 0, 3, 6, 10 ; clap 2 et 4 ; charleston sur les
/// contretemps de croche (le « 2 step »).
const SHORELINE: Spec = model(
    &[
        kick(two(at(&[0, 6], 100), at(&[0, 3, 6, 10], 100))),
        CLAP,
        off(Snare),
        light(
            Hat,
            two(
                plus(at(&[2, 6, 10, 14], 75), &[0, 8], 35),
                plus(at(&[2, 6, 10, 14], 75), &[0, 8], 35),
            ),
            100,
        ),
        off(Rim),
        off(Cowbell),
        off(Shaker),
    ],
    50,
);

/// « Smoothies in 1991 » (Larry June, 92 BPM, mesuré) et le tuto de Foley : kick 0, 6, 8 puis 0, 2, 9, un coup
/// d'élan sur 15 ; clap 2 et 4 ; presque pas de charleston ; cowbell, rimshot discrets.
const LARRY: Spec = model(
    &[
        kick(two(
            plus(at(&[0, 6, 8], 100), &[15], 70),
            plus(at(&[0, 2, 9], 100), &[15], 70),
        )),
        CLAP,
        off(Snare),
        light(Hat, two(at(&[0, 8], 30), at(&[0, 8], 30)), 40),
        light(Rim, two(at(&[7], 50), plus(at(&[7], 50), &[13], 30)), 60),
        light(Cowbell, two(at(&[2, 10], 55), plus(at(&[2, 10], 55), &[14], 35)), 80),
        off(Shaker),
    ],
    54,
);

/// Le tuto de Jay Cactus : clap 2 et 4 ; charleston clairsemée ; shaker de deux coups ; kick 0, 6, 8.
const CACTUS: Spec = model(
    &[
        kick(two(at(&[0, 6, 8], 100), plus(at(&[0, 6], 100), &[8], 60))),
        CLAP,
        off(Snare),
        light(
            Hat,
            two(
                plus(at(&[2, 10], 60), &[6, 14], 30),
                plus(at(&[2, 10], 60), &[6, 14], 30),
            ),
            90,
        ),
        off(Rim),
        off(Cowbell),
        light(Shaker, two(at(&[6, 14], 60), at(&[6, 14], 60)), 70),
    ],
    52,
);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&BANDS, &SHORELINE, &LARRY, &CACTUS];
