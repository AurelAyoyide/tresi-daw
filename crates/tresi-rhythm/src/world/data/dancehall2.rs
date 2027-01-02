//! Les secondes versions de la famille dancehall, relevées image par image dans des projets FL Studio sur `YouTube`
//! (2026-12-26) : le dancehall moderne de Jamaïque et l'afro-dancehall de « BADMAN GANGSTA » (Asake et Tiakola).
//!
//! Le dancehall moderne, d'après quatre sources qui s'accordent :
//! - Itz-Beez-Da `TrackStar`, « The Evolution Of Dancehall Drum Patterns » (108 BPM) : la forme 3 + 3 + 2 du vieux
//!   dancehall est « quasi éteinte » ; la génération actuelle garde le kick sur 0 et 10 et le rim sur 3 et 12 (6 et 15
//!   en plus une mesure sur deux), la génération d'avant mettait le kick sur 0, 3, 10 et la snare sur 6, 12, 14 ;
//! - `WolfHillLeaks`, « SIMPLE dancehall beats for Skillibeng » (104 BPM) : kick 0, 6, 10 puis 0, 9, 10 ; rim 3, 12
//!   puis 3, 12, 14 ; snare sur 6 et clap sur 12 une mesure sur deux ; charlestons retirées de la version finale ;
//! - Jay Cactus, « Trap Dancehall Beats » (vers 100 BPM) : kick 0, 6, 10, snare 3, 12 ;
//! - Missy Melon Beats, « Learn 3 Dancehall Drum Patterns », la forme moderne : kick sur 0 et 10, rim sur 3 et 12.
//!
//! L'afro-dancehall de « BADMAN GANGSTA », d'après le projet de DJ Toka (97 BPM, comme le remake de `BadMan` Beats et
//! Beatport) : rim sur 6 et 14 à chaque mesure, doublé une mesure sur deux, un rim sur 3 dans la seconde mesure ;
//! kick rare (0, puis 11 et 13 ou 8 et 11) ; charleston sur 0, 3, 6, 9, 11, 13, 14, petit roulement en fin de phrase.
//! Une seule source pour les positions : à confirmer à l'oreille.

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Perc, Rim, Snare};
use crate::world::data::dancehall::BASE;
use crate::world::data::grid::{EIGHTHS, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Le dancehall moderne : kick sur 0 et 10, rim sur 3 et 12, peu de chose autour.
pub const MODERN: Spec = Spec {
    tracks: &[Kick, Rim, Snare, Clap, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 60,
            ..cell(
                Kick,
                two(
                    plus(plus(at(&[0, 10], 100), &[6], 45), &[3, 14], 15),
                    plus(at(&[0, 10], 100), &[3, 6, 9, 14], 25),
                ),
                LOUD,
                MID,
            )
        },
        Part {
            vary: 60,
            ..cell(
                Rim,
                two(
                    plus(at(&[3, 12], 100), &[6], 15),
                    plus(at(&[3, 12], 100), &[6, 14, 15], 35),
                ),
                LOUD,
                MID,
            )
        },
        Part {
            presence: 50,
            ..cell(Snare, two([0; 16], at(&[6], 70)), MID, SOFT)
        },
        Part {
            presence: 60,
            ..cell(Clap, two([0; 16], at(&[12], 80)), LOUD, MID)
        },
        Part {
            presence: 50,
            ..part(Hat, plus(at(&[0, 4, 8, 12], 60), &[2, 6, 10, 14], 35), SOFT, GHOST)
        },
        Part {
            presence: 50,
            ..part(Perc, at(&[7, 15], 14), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 4, glide: 15 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 10],
};

/// Les pistes des trois dancehalls d'avant.
const REAL: &[crate::note::TrackKey] = &[Kick, Snare, Rim, Hat, Perc, Bass808];

/// La perc rare des trois dancehalls d'avant : un ornement.
const PERC: Part = Part {
    presence: 50,
    ..part(Perc, at(&[7, 15], 14), MID, SOFT)
};

/// Le dancehall classique (`MusicRadar`, Missy Melon « standard », `DancehallMag`) : le kick en 3 + 3 + 2 sur le 1 et le
/// 3 (0, 3, 8, 11, parfois 6 et 14), la snare sur 6 et 14, un rim doux sur les contretemps, la charleston en croches.
pub const CLASSIC: Spec = Spec {
    tracks: REAL,
    parts: &[
        part(
            Kick,
            plus(plus(at(&[0, 8], 100), &[3, 11], 85), &[6, 14], 30),
            LOUD,
            MID,
        ),
        part(Snare, at(&[6, 14], 100), LOUD, MID),
        Part {
            presence: 50,
            ..part(Rim, at(&[2, 10], 35), MID, GHOST)
        },
        part(Hat, plus(EIGHTHS, &[5, 13], 30), MID, SOFT),
        PERC,
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 10],
};

/// La génération de Stephen `McGregor` (`TrackStar`) : kick 0, 3, 10 ; snare 6, 12 puis 6, 14 ; charleston en doubles
/// croches.
pub const STEPHEN: Spec = Spec {
    tracks: &[Kick, Snare, Hat, Perc, Bass808],
    parts: &[
        Part {
            vary: 60,
            ..part(Kick, plus(at(&[0, 3, 10], 100), &[6, 8, 14], 25), LOUD, MID)
        },
        cell(
            Snare,
            two(plus(at(&[6, 12], 100), &[3], 15), plus(at(&[6, 14], 100), &[3, 11], 15)),
            LOUD,
            MID,
        ),
        part(Hat, plus([99; 16], &[0, 4, 8, 12], 100), MID, GHOST),
        PERC,
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 10],
};

/// La génération suivante (`TrackStar`) : kick 0 et 10 ; le rim prend la snare sur 3, 6, 12 (et 15 une mesure sur
/// deux) ; une snare qui double le 12 parfois ; charleston simple (0, 3, 9, 10 puis 0, 3) et ses premiers roulements.
pub const HAMPTON: Spec = Spec {
    tracks: REAL,
    parts: &[
        Part {
            vary: 60,
            ..part(Kick, plus(plus(at(&[0, 10], 100), &[6], 35), &[14], 20), LOUD, MID)
        },
        part(Snare, at(&[12], 35), MID, SOFT),
        cell(
            Rim,
            two(plus(at(&[3, 6, 12], 100), &[14, 15], 20), at(&[3, 6, 12, 15], 100)),
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::Rolls {
                most: 2,
                triplet: false,
            },
            ..cell(Hat, two(at(&[0, 3, 9, 10], 100), at(&[0, 3], 100)), MID, SOFT)
        },
        PERC,
    ],
    bass: Bass::OnKicks { most: 4, glide: 10 },
    swing: 52,
    degrees: &[0, 0, 7, 5, 10],
};

/// Le dancehall classique, la figure 3 + 3 + 2 (« quasi éteinte » aujourd'hui, d'après `TrackStar`).
pub const CLASSIC_META: Meta = Meta {
    id: "dancehallclassique",
    label: "dancehall classique",
    tempo: bpm(88, 96, 108),
    specs: &[&CLASSIC],
    missing: "positions de `MusicRadar`, Missy Melon et `DancehallMag`",
    validated_on: Some("2026-12-26"),
    ..BASE
};

/// Le dancehall de la génération de Stephen `McGregor`.
pub const STEPHEN_META: Meta = Meta {
    id: "dancehallmcgregor",
    label: "dancehall génération McGregor",
    tempo: bpm(90, 100, 110),
    specs: &[&STEPHEN, &super::mcgregor2::BASE, &crate::world::data::mcgregor3::BASE],
    missing: "écoute de la version avec une forme (la version d'avant est validée)",
    validated_on: None,
    ..BASE
};

/// Le dancehall de la génération du rimshot, entre `McGregor` et le dancehall d'aujourd'hui.
pub const RIM_META: Meta = Meta {
    id: "dancehallrim",
    label: "dancehall génération rimshot",
    tempo: bpm(90, 100, 110),
    specs: &[&HAMPTON],
    missing: "positions d'un seul projet (`TrackStar`)",
    validated_on: Some("2026-12-26"),
    ..BASE
};

/// L'afro-dancehall de « BADMAN GANGSTA » : le rim sur 6 et 14, un kick rare, la charleston en 3 + 3 + 3 + 2 + 2.
pub const BADMAN: Spec = Spec {
    tracks: &[Kick, Rim, Hat, Bass808],
    parts: &[
        Part {
            vary: 60,
            ..cell(
                Kick,
                two(at(&[0], 100), plus(plus(at(&[11], 100), &[13], 60), &[8], 35)),
                LOUD,
                MID,
            )
        },
        cell(
            Rim,
            two(at(&[6, 14], 100), plus(at(&[6, 14], 100), &[3], 45)),
            LOUD,
            MID,
        ),
        Part {
            fill: Fill::PhraseEnd,
            ..part(Hat, at(&[0, 3, 6, 9, 11, 13, 14], 99), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 10 },
    swing: 50,
    degrees: &[0, 0, 7, 5, 3],
};

#[cfg(test)]
mod tests {
    use super::{BADMAN, MODERN};

    #[test]
    fn the_modern_kick_and_rim_sit_on_0_10_and_3_12() {
        let (kick, rim) = (MODERN.parts[0].steps, MODERN.parts[1].steps);
        for bar in [0, 16] {
            assert_eq!((kick[bar], kick[bar + 10]), (100, 100));
            assert_eq!((rim[bar + 3], rim[bar + 12]), (100, 100));
        }
        assert_eq!(BADMAN.parts[1].steps[6], 100);
    }
}
