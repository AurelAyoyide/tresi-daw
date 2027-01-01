//! Le ratchet : le son de YG et de DJ Mustard (2010-2015 : « Rack City », « My Nigga », « Who Do You Love »,
//! « Toot It and Boot It »). Voir `docs/rythmes/RAP-2000.md`.
//!
//! Sources (2026-12-27), grilles lues au canvas dans le navigateur :
//!
//! - Busy Works Beats, « How to make a DJ Mustard beat in FL Studio » (`OcPWlHtG2V4`, 41 k, 92 BPM, swing à 0) :
//!   kick 0, 2, 4, 6 puis 0, 3, 6, 8 ; clap 4, 12 ; charleston 0, 2, 4, 6, 8, 10, 11, 12 puis 0, 2, 3, 4, 8, 10, 11,
//!   12 ;
//! - `ListenUpJames`, « How to make a DJ Mustard club beat » (`GJ3_OorEg5E`, 64 k) : kick 0, 1, 10 puis 0, 6, 10 ;
//!   clap 4, 12 ; charleston en croches et un roulement en triples croches d'une croche (2 à 4) ; ouverte sur 6 ;
//!   « et bien sûr un chant » : le « hey » sur chaque contretemps (2, 6, 10, 14) ;
//! - The Dynamicz, refait de « Rack City » (`tDt8Co-6fHI`, 45 k) : trois snaps empilés sur 4 et 12 ; charleston en
//!   croches ; roulements de caisse claire en doubles croches et de clap en croches aux transitions ;
//! - `FrankJavCee`, « How to DJ Mustard » (`RmFeUaO6THg`, 452 k, parodie) : « le hey est sur chaque contretemps » ;
//! - tempo MESURÉ sur les instrumentales (autocorrélation, `WebAudio`) : « Rack City » 100, « Who Do You Love » 98,
//!   « Toot It and Boot It » 96, « My Nigga » 86.
//!
//! Choix : le kick garde ce qui revient (0 toujours, 6 et 10 souvent) et tire le reste ; le « hey » va sur la piste
//! perc (le moteur n'a pas de piste de voix), joué une boucle sur deux à peu près ; droit (swing 50).

use tresi_session::groove::Feel;

use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::data::ratchet2;
use crate::world::meta::{Meta, bpm};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Le kick : 0 toujours, 6 et 10 souvent, les doubles des tutos tirés.
const KICK: [u8; 32] = two(
    plus(plus(plus(at(&[0], 100), &[6], 60), &[10], 50), &[1, 2, 4], 25),
    plus(plus(plus(at(&[0], 100), &[6], 70), &[10], 50), &[3, 8], 30),
);

/// La charleston : des croches, un 11 de temps en temps, un trou possible sur 14.
const HAT: [u8; 16] = plus(plus(EIGHTHS, &[14], 70), &[11, 3], 25);

/// Le ratchet, version 1.
pub const RATCHET: Spec = Spec {
    tracks: &[Kick, Clap, Hat, OpenHat, Perc, Bass808],
    parts: &[
        Part {
            vary: 50,
            ..cell(Kick, KICK, LOUD, MID)
        },
        Part {
            fill: Fill::PhraseEnd,
            ..part(Clap, at(&[4, 12], 100), LOUD, MID)
        },
        Part {
            fill: Fill::Rolls {
                most: 3,
                triplet: false,
            },
            ..part(Hat, HAT, MID, SOFT)
        },
        Part {
            presence: 60,
            ..part(OpenHat, at(&[6], 35), MID, SOFT)
        },
        Part {
            presence: 55,
            vary: 70,
            ..cell(Perc, two(at(&[2, 6, 10, 14], 30), at(&[2, 6, 10, 14], 45)), MID, SOFT)
        },
    ],
    bass: Bass::OnKicks { most: 6, glide: 10 },
    swing: 50,
    degrees: &[0, 0, 3, 7, 10, 5],
};

/// Le ratchet (YG, DJ Mustard, 2010-2015).
pub const RATCHET_META: Meta = Meta {
    id: "ratchet",
    label: "West Coast club (ratchet)",
    family: "rap 2000",
    tempo: bpm(84, 97, 104),
    feel: Feel::Normal,
    specs: &[&RATCHET, &ratchet2::RACK, &ratchet2::RACK],
    missing: "version 2 : sept modèles, un par morceau de DJ Mustard, grille lue dans le son",
    doc: "docs/rythmes/RAP-2000.md",
    bass_name: "808",
    validated_on: Some("2027-01-02"),
};
