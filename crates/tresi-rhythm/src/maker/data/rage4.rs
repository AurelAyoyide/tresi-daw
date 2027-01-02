//! La rage (Che, 2hollis) au moteur unique : ce que joue la version 2, relevé sur 2 000 de ses boucles.

use crate::maker::data::rage4_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux kits mesurés et la rage 2 (docs/rythmes/RAGE.md)");
const HEARD: Proof = Proof::Heard("rage 2 validée (docs/rythmes/RAGE.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "rage",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Perc, Bass808],
    sounds: &[
        sound(Kick, HEARD),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Perc, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(130, 145, 170), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 13),
            downbeat: true,
        },
        Proof::Unverified(
            "les deux kits n'ont aucune piste de kick : il est collé à la 808, comme dans la version validée",
        ),
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 16,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 67.1), (2, 9.1), (3, 5.9), (7, 10.3), (8, 3.2), (-5, 1.5)],
            glide: (0.11, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: true,
            relay: None,
            calls_on: None,
            calls: &[],
        },
        READ,
    ),
    hats: known(HATS, READ),
    rolls: known(
        Rolls {
            kinds: &[(60, 2, 4.0), (60, 4, 1.0)],
            starts: &[(8, 1.0), (10, 1.0), (12, 1.0)],
            most: 4,
        },
        Proof::Unverified(
            "le kit frise en 4 coups dans une double croche, trop serré pour ce moteur : les roulements vont deux fois moins vite",
        ),
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
