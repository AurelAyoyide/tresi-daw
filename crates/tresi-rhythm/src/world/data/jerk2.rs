//! Le jerk récent, version 2 : un modèle par source lue pas par pas (MIDI de kits et d'album, grilles de tutos).
//! La version 1 venait de moyennes qui mélangeaient la basse et la caisse claire. Voir `docs/rythmes/JERK.md`.
//!
//! Ce que les sources disent ensemble : la caisse claire sur deux mesures, 0, 6, 12 puis 2, 4, 10 (ou 4, 10) ; un
//! clap sur le 3, ou sur chaque temps ; le grave seul (la 808 est le kick), sur le 1, parfois le 4, puis sur le 2 de
//! la mesure suivante ; souvent aucune charleston.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};
use crate::world::data::brasil2::{kick, light, off, same};
use crate::world::data::grid::{LOUD, MID, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, two};

/// Les pistes de la version 2.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, OpenHat, Perc, Bass808];

/// Les frappes (clap ou caisse claire) de deux mesures d'une source.
const fn hits(key: TrackKey, steps: [u8; 32]) -> Part {
    Part {
        vary: 30,
        ..cell(key, steps, LOUD, MID)
    }
}

/// Un modèle : la 808 longue sur les kicks, droit.
const fn jerk(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 16, glide: 20 },
        swing: 50,
        degrees: &[0, 0, 7, 12, 3],
    }
}

/// Le clap sur le 3 de chaque mesure (Money Pack « JERK CLAP », album « Rebel »).
const ON_THREE: [u8; 32] = same(at(&[8], 100));
/// Le clap sur chaque temps (deux tutos).
const ON_BEATS: [u8; 32] = same(at(&[0, 4, 8, 12], 100));
/// La figure de caisse claire du jerk (« Jerk Snare », « CALI MAN », « LV SANDALS »).
const FIGURE: [u8; 32] = two(at(&[0, 6, 12], 100), at(&[2, 4, 10], 100));
/// Le grave qui rebondit (« Simple Jerk Bounce », Money Pack « -HOLIC ») : 0 et 12, puis 4.
const BOUNCE: [u8; 32] = two(at(&[0, 12], 100), at(&[4], 100));

/// LEGION : « Jerk Snare » et « Simple Jerk Bounce » (150 BPM).
pub const LEGION: Spec = jerk(&[
    kick(BOUNCE),
    light(Clap, ON_THREE, 80),
    hits(Snare, two(at(&[0, 6, 12], 100), plus(at(&[2, 4, 10], 100), &[14], 35))),
    off(Hat),
    off(OpenHat),
    off(Perc),
]);

/// « Rebel », « CALI MAN » et « LV SANDALS » : un grave toutes les deux mesures, un tom parfois sur le 1.
const REBEL: Spec = jerk(&[
    kick(two(plus(at(&[0], 100), &[14], 30), at(&[4], 30))),
    hits(Clap, ON_THREE),
    hits(Snare, FIGURE),
    off(Hat),
    off(OpenHat),
    light(Perc, same(at(&[0], 60)), 35),
]);

/// Money Pack « HOODTRAP JERK SNARE » : la figure, avec des rappels sur 12 et 14.
const HOODTRAP: Spec = jerk(&[
    kick(BOUNCE),
    hits(Clap, ON_THREE),
    hits(
        Snare,
        two(
            plus(at(&[0, 6, 12], 100), &[14], 70),
            plus(at(&[2, 4, 10], 100), &[12, 14], 55),
        ),
    ),
    off(Hat),
    off(OpenHat),
    off(Perc),
]);

/// « Rebel », « PHANTOM » : la deuxième mesure sur 4, 8, 10, et une ouverte sur le 2.
const PHANTOM: Spec = jerk(&[
    kick(two(at(&[0], 100), at(&[4], 100))),
    hits(Clap, ON_THREE),
    hits(Snare, two(at(&[0, 6, 12], 100), plus(at(&[4, 8, 10], 100), &[2], 40))),
    off(Hat),
    light(OpenHat, two([0; 16], at(&[4], 70)), 80),
    off(Perc),
]);

/// Tuto de `SlipperyHaze` (`9A5phzdIe54`, 72 k) : clap sur les temps, tambourin sur le 3, roulement de fin.
const TUTO: Spec = jerk(&[
    kick(BOUNCE),
    light(Clap, ON_BEATS, 100),
    hits(Snare, two(at(&[0, 6, 12], 100), plus(at(&[4, 10], 100), &[8, 9], 30))),
    off(Hat),
    off(OpenHat),
    light(Perc, two(at(&[8], 70), at(&[0, 8], 70)), 80),
]);

/// Tuto « dark sampled jerk » (`vagqoJ-qAas`, 57 k) : 0, 6, 14 puis 4, 10.
const DARK: Spec = jerk(&[
    kick(BOUNCE),
    hits(Clap, ON_THREE),
    hits(Snare, two(plus(at(&[0, 6], 100), &[14], 90), at(&[4, 10], 100))),
    light(Hat, same(at(&[0, 2, 4, 6, 8, 10, 12, 14], 60)), 45),
    off(OpenHat),
    off(Perc),
]);

/// Le jerk du rappeur `xaviersobased` (tuto `4trPh3mBANo`, 299 k) : des claps sur chaque temps.
const CLAPS: Spec = jerk(&[
    kick(two(plus(at(&[0], 100), &[12], 40), at(&[4], 100))),
    hits(Clap, ON_BEATS),
    hits(Snare, two(at(&[0, 6, 12], 100), plus(at(&[2, 4, 10], 100), &[14], 35))),
    light(Hat, same(at(&[2, 6, 10, 14], 60)), 40),
    off(OpenHat),
    off(Perc),
]);

/// Les modèles du jerk, version 2 ; le premier est la fiche de la version.
pub const JERK_MODELS: &[&Spec] = &[&LEGION, &REBEL, &HOODTRAP, &PHANTOM, &TUTO, &DARK, &CLAPS];

#[cfg(test)]
mod tests {
    use super::{JERK_MODELS, TRACKS};

    #[test]
    fn every_model_keeps_the_tracks_and_the_snare() {
        for spec in JERK_MODELS {
            assert_eq!(spec.tracks, TRACKS);
            assert!(spec.parts[2].steps.contains(&100));
        }
    }
}
