//! Le R&B West Coast (Blxst, Kalan.FrFr) au moteur unique : les ingrédients de la version 2, lus dans six modèles.

use crate::maker::data::rnbwest3_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, OpenHat, Perc, Rim, Shaker, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof =
    Proof::Read("deux projets lus, quatre instrumentales et deux chansons mesurées (docs/rythmes/RNB-WESTCOAST.md)");
const HEARD: Proof = Proof::Heard("rnbwest 2 validée (docs/rythmes/RNB-WESTCOAST.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "rnbwest",
    version: 3,
    validated_on: None,
    tracks: &[Kick, Clap, Hat, OpenHat, Perc, Rim, Shaker, Tom, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Perc, READ),
        sound(Rim, READ),
        sound(Shaker, READ),
        sound(Tom, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(88, 95, 100), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (3, 7),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 16,
        },
        Proof::Unverified("la 808 des projets n'est pas reprise : elle est posée sur la grosse caisse"),
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 66.7), (3, 8.3), (5, 8.3), (7, 8.3), (10, 8.3)],
            glide: (0.25, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Clap,
            ways: WAYS,
            over_kick: true,
            calls_on: None,
            calls: &[],
            relay: None,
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
    links: known(&[], READ),
    forces: known(FORCES, HEARD),
    forms: known(usual::FORMS, usual::NO_FORM),
    answer: known(
        Answer {
            kick: 85,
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
