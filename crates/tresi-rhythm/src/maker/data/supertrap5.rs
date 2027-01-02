//! La super trap au moteur unique : ce que joue la version 4, relevé sur 2 000 de ses boucles.

use crate::maker::data::supertrap5_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("un kit de 100 MIDI mesuré, deux vidéos lues et la super trap 4 (docs/rythmes/SUPER-TRAP.md)");
const HEARD: Proof = Proof::Heard("supertrap 4 validée (docs/rythmes/SUPER-TRAP.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "supertrap",
    version: 5,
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
    tempo: known(bpm(130, 144, 170), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 14),
            downbeat: true,
        },
        Proof::Unverified("le kit n'a pas de piste de kick : il est collé à la 808, comme dans la version validée"),
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 4,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[
                (0, 62.8),
                (3, 3.0),
                (5, 4.1),
                (6, 2.0),
                (7, 3.9),
                (12, 6.6),
                (-12, 2.8),
                (-7, 2.1),
                (-5, 4.6),
                (-4, 2.9),
                (-1, 2.0),
            ],
            glide: (0.0, 0.0),
            hats: &[(0, 2.0), (2, 1.0), (3, 1.0), (5, 1.0), (-3, 1.0), (-2, 1.0)],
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
            kinds: &[(80, 2, 4.0), (80, 4, 1.0)],
            starts: &[(2, 1.0), (6, 2.0), (10, 1.0), (14, 2.0)],
            most: 4,
        },
        HEARD,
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
