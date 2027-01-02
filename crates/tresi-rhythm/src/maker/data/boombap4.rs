//! Le boom bap au moteur unique : ce que joue la version 2, relevé sur 2 000 de ses boucles.

use crate::maker::data::boombap4_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass, Hat, Kick, Shaker, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("99 boucles de batterie et 11 de shaker, mesurées (docs/rythmes/BOOM-BAP.md)");
const HEARD: Proof = Proof::Heard("boombap 2 validée (docs/rythmes/BOOM-BAP.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "boombap",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Snare, Hat, Shaker, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Hat, READ),
        sound(Shaker, READ),
        sound(Bass, READ),
    ],
    tempo: known(bpm(80, 90, 100), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(53, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (1, 25),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 7,
        },
        Proof::Unverified("aucune boucle de basse dans le kit : la ligne vient des guides"),
    ),
    pitch: known(
        Pitch {
            degrees: &[
                (0, 52.3),
                (3, 6.7),
                (5, 6.6),
                (7, 13.4),
                (10, 10.2),
                (12, 7.1),
                (-1, 3.7),
            ],
            glide: (0.0, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Snare,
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
