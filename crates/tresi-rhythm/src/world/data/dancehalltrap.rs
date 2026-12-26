//! Le dancehall trap, version 2 (2026-12-26) : le squelette du dancehall d'aujourd'hui et la charleston de la trap,
//! rare, qui rebondit avec le kick et roule en triples croches.
//!
//! Sources, lues dans FL Studio sur `YouTube` :
//! - Jay Cactus, « Trap Dancehall Beats Are Going Crazy » (53 k vues, vers 100 BPM) : snare sur 3 et 12, kick sur 0,
//!   6, 10 ; une charleston « qui rebondit comme le kick » et laisse de l'espace (un coup sur 8, un roulement en
//!   triples croches sur 14 et 15) ; les roulements de la drill et de la trap ralentis ; une 808 qui glisse ;
//! - `WolfHillLeaks`, Skillibeng (104 BPM) : kick 0, 6, 10 puis 0, 9, 10 ;
//! - Itz-Beez-Da `TrackStar` : la quatrième génération, « surtout la trap », plus lente, kick sur 0 et 10.

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Snare};
use crate::world::data::dancehall::BASE;
use crate::world::data::grid::{LOUD, MID, SOFT, at, plus};
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Le dancehall trap : kick 0, 6, 10, snare 3 et 12, charleston rare et ses roulements, 808 qui glisse.
pub const TRAP2: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        Part {
            vary: 60,
            ..cell(
                Kick,
                two(
                    plus(at(&[0, 6, 10], 100), &[14], 25),
                    plus(at(&[0, 10], 100), &[3, 6, 9, 14], 35),
                ),
                LOUD,
                MID,
            )
        },
        part(Snare, at(&[3, 12], 100), LOUD, MID),
        Part {
            presence: 50,
            ..part(Clap, at(&[12], 60), LOUD, MID)
        },
        Part {
            fill: Fill::Rolls {
                most: 3,
                triplet: false,
            },
            vary: 50,
            ..part(Hat, plus(at(&[8], 99), &[0, 6, 10, 14], 30), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 35 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5, 7],
};

/// Le dancehall trap 3 (2026-12-26) : le même squelette, la charleston en rafales de trois ou quatre doubles croches
/// qui changent de place à chaque mesure (relevée dans le projet FL « Trap Dancehall » de l'utilisateur, d'accord avec
/// la charleston « qui rebondit » de Jay Cactus).
pub const TRAP3: Spec = Spec {
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    parts: &[
        Part {
            vary: 60,
            ..cell(
                Kick,
                two(
                    plus(at(&[0, 6, 10], 100), &[14], 25),
                    plus(at(&[0, 10], 100), &[3, 6, 9, 14], 35),
                ),
                LOUD,
                MID,
            )
        },
        part(Snare, at(&[3, 12], 100), LOUD, MID),
        Part {
            presence: 50,
            ..part(Clap, at(&[12], 60), LOUD, MID)
        },
        Part {
            fill: Fill::Bursts,
            vary: 60,
            ..part(Hat, plus(at(&[0, 6], 40), &[10], 25), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 35 },
    swing: 50,
    degrees: &[0, 0, -2, 3, 5, 7],
};

/// Le dancehall trap (Jamaïque, Ghana).
pub const TRAP_META: Meta = Meta {
    id: "dancehalltrap",
    label: "dancehall trap",
    tempo: bpm(88, 100, 110),
    specs: &[&crate::world::data::dancehall::TRAP, &TRAP2, &TRAP3],
    missing: "trois projets `YouTube` et le projet FL de l'utilisateur (voir `dancehalltrap.rs`)",
    validated_on: Some("2026-12-26"),
    ..BASE
};
