//! Le hood trap (Nemzzz) au moteur unique : ce que joue la version 6, relevé sur 2 000 de ses boucles.

use crate::maker::data::hoodtrap7_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Link, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Fx, Hat, Kick, OpenHat, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("deux kits mesurés, trois vidéos lues et le hood trap 6 (docs/rythmes/HOOD-TRAP.md)");
const HEARD: Proof = Proof::Heard("hoodtrap 6 validée (docs/rythmes/HOOD-TRAP.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "hoodtrap",
    version: 7,
    validated_on: None,
    tracks: &[Kick, Snare, Clap, Hat, OpenHat, Fx, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Fx, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(140, 165, 180), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 9),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 12,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 77.6), (12, 20.9)],
            glide: (0.04, 0.0),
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
            kinds: &[],
            starts: &[],
            most: 0,
        },
        READ,
    ),
    colours: known(COLOURS, READ),
    links: known(
        &[Link {
            of: Snare,
            with: Bass808,
            share: (1.0, 1.0),
        }],
        READ,
    ),
    forces: known(FORCES, HEARD),
    forms: known(usual::FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 90,
            low: 40,
            calls: 0,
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
