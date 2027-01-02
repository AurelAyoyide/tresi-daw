//! Le kompa au moteur unique : les ingrédients de la version 4, lus dans quatre tutos et trois batteries seules.

use crate::maker::data::kompa5_drums::{COLOURS, DENSITY, ENDINGS, FORCES, HATS, KICKS, LINES, TOUCHES, WAYS};
use crate::maker::data::{sound, usual};
use crate::maker::sheet::{Answer, Backbeat, Low, Pitch, Proof, Rolls, Sheet, Skeleton, known};
use crate::note::TrackKey::{Bass, Conga, Cowbell, Hat, Kick, OpenHat, Rim, Shaker, Tom};
use crate::style::bpm;
use tresi_session::groove::Meter;

const READ: Proof = Proof::Read("quatre tutos et trois batteries seules, lus (docs/rythmes/ZOUK.md)");
const HEARD: Proof = Proof::Heard("kompa 4 validée (docs/rythmes/ZOUK.md)");
const GUIDE: Proof = Proof::Read("les maracas du compas direct, deux kits et un guide (docs/rythmes/ZOUK.md)");

/// La fiche.
pub const SHEET: Sheet = Sheet {
    id: "kompa",
    version: 5,
    validated_on: None,
    tracks: &[Kick, Rim, Tom, Hat, OpenHat, Cowbell, Conga, Shaker, Bass],
    sounds: &[
        sound(Kick, READ),
        sound(Rim, READ),
        sound(Tom, READ),
        sound(Hat, READ),
        sound(OpenHat, READ),
        sound(Cowbell, READ),
        sound(Conga, READ),
        sound(Shaker, GUIDE),
        sound(Bass, READ),
    ],
    tempo: known(bpm(76, 84, 120), READ),
    meter: known(Meter::FOUR_FOUR, READ),
    swing: known(50, READ),
    push: known(&[], READ),
    density: known(DENSITY, HEARD),
    skeleton: known(
        Skeleton {
            families: KICKS,
            gaps: &[],
            count: (8, 9),
            downbeat: true,
        },
        READ,
    ),
    low: known(
        Low {
            lines: LINES,
            near: true,
            longest: 3,
        },
        READ,
    ),
    pitch: known(
        Pitch {
            degrees: &[(0, 70.0), (5, 10.0), (7, 10.0), (12, 10.0)],
            glide: (0.0, 0.0),
            hats: &[],
        },
        HEARD,
    ),
    backbeat: known(
        Backbeat {
            key: Rim,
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
    forms: known(usual::HEARD_FORMS, usual::FORMS_HEARD),
    answer: known(
        Answer {
            kick: 0,
            low: 40,
            calls: 0,
            hats: 40,
            motif: 50,
            keeps_first_bar: 40,
            moving: &[Tom, Hat, OpenHat, Cowbell, Conga],
        },
        usual::NO_ANSWER,
    ),
    touches: known(TOUCHES, usual::NO_TOUCH),
    endings: known(ENDINGS, usual::NO_ENDING),
    energy: known(usual::ENERGY, usual::NO_ENERGY),
    variety: known(0.95, usual::GOAL),
    rules: known(&[], HEARD),
};
