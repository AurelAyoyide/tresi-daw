//! Le drift phonk (Kordhell, SHADXWBXRN, MC ORSEN) au moteur unique : les ingrédients de la version 6, mesurés sur treize morceaux.

use crate::maker::data::driftphonk7_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Cowbell, Hat, Kick, OpenHat, Perc, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("treize morceaux mesurés, deux projets lus et 120 MIDI de cloche (docs/rythmes/DRIFT-PHONK.md)");
const HEARD: Proof = Proof::Heard("driftphonk 6 validée (docs/rythmes/DRIFT-PHONK.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "driftphonk",
    version: 7,
    validated_on: None,
    tracks: &[Kick, Clap, Snare, Hat, OpenHat, Perc, Cowbell, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Perc, READ),
        sound(Cowbell, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(105, 124, 140), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 11),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 8,
        },
        Proof::Unverified("un seul projet lu et les courbes du grave donnent le rythme de la 808"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 75.0), (1, 8.3), (3, 8.3), (-2, 8.3)],
            glide: (0.2, 0.0),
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
        HEARD,
    ),
    colours: known(COLOURS, READ),
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 60,
            low: 40,
            calls: 40,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Hat, OpenHat, Perc, Cowbell],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
