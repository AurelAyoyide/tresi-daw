//! Le dancehall trap au moteur unique : ce que joue la version 3, relevé sur 2 000 de ses boucles.

use crate::maker::data::dancehalltrap4_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass808, Clap, Hat, Kick, Snare};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("trois projets lus dans des tutos et un projet FL (docs/rythmes/DANCEHALL.md)");
const HEARD: Proof = Proof::Heard("dancehalltrap 3 validée (docs/rythmes/DANCEHALL.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "dancehalltrap",
    version: 4,
    validated_on: None,
    tracks: &[Kick, Snare, Clap, Hat, Bass808],
    sounds: &[
        sound(Kick, READ),
        sound(Snare, READ),
        sound(Clap, READ),
        sound(Hat, READ),
        sound(Bass808, READ),
    ],
    tempo: known(bpm(88, 100, 110), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (5, 10),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: false,
            longest: 6,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 72.0), (3, 6.9), (5, 7.3), (7, 6.9), (-2, 6.9)],
            glide: (0.35, 0.0),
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
