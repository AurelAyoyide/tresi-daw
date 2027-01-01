//! Les styles du catalogue (`src/world`) : chaque fiche se joue sans erreur d'oreille connue, toujours pareil, avec
//! les pistes qu'elle déclare, et aucune mesure ne se répète note pour note sur toute la boucle.

use tresi_rhythm::critic::issues;
use tresi_rhythm::world::spec::Bass;
use tresi_rhythm::{Maturity, Rhythm, Style, TrackKey, generate, parse_code, rhythm_midi};

/// Les styles du catalogue.
fn catalogue() -> impl Iterator<Item = Style> {
    Style::ALL.into_iter().filter(|s| matches!(s, Style::World(_)))
}

fn code(style: Style, seed: u64, energy: u32, tempo: u32) -> String {
    format!(
        "{}-{}-{}-{tempo}-{energy}-{}",
        style.id(),
        style.version(),
        seed * 7_919 + 3,
        seed % 12
    )
}

fn loop_of(style: Style, seed: u64, energy: u32) -> Rhythm {
    let c = code(style, seed, energy, style.tempo().default);
    generate(&parse_code(&c).unwrap_or_else(|e| panic!("{c} : {e}")))
}

/// Les styles validés à l'écoute : le bouyon, le shatta, les dancehalls, la famille dembow et la famille afro (sauf le
/// zouglou et l'azonto).
const VALIDATED: [&str; 50] = [
    "ukunder",
    "bouyon",
    "jerk",
    "pluggnb",
    "rnbwest",
    "memphis",
    "phonk",
    "shatta",
    "dancehall",
    "afrodancehall",
    "dancehallclassique",
    "dancehallmcgregor",
    "dancehallrim",
    "dancehalltrap",
    "reggaeton",
    "reggaetonrich",
    "reggaetonoldschool",
    "reggaetonmoderne",
    "neoperreo",
    "dembow",
    "moombahton",
    "afroswing",
    "afrobeats",
    "afrobeatsclassique",
    "afrotrap",
    "afropop",
    "coupedecale",
    "drillfr",
    "nydrill",
    "sexydrill",
    "chicagodrill",
    "afrodrill",
    "winnersdrill",
    "rnbdrill",
    "compton",
    "gfunk",
    "westbounce",
    "neptunes",
    "swag",
    "westcoast",
    "newwest",
    "ratchet",
    "hyphy",
    "jerseyclub",
    "jerseydrill",
    "funkcarioca",
    "funkcent",
    "mandelao",
    "bregafunk",
    "brphonk",
];

#[test]
fn every_style_has_a_unique_code_prefix_and_an_unfinished_state() {
    let mut ids: Vec<&str> = Style::ALL.iter().map(|s| s.id()).collect();
    ids.sort_unstable();
    let count = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), count, "deux styles ont le même préfixe");
    for style in catalogue() {
        assert!(style.id().chars().all(|c| c.is_ascii_lowercase()), "{}", style.id());
        assert_eq!(
            matches!(style.maturity(), Maturity::Finished { .. }),
            VALIDATED.contains(&style.id()),
            "{} : seuls les styles de VALIDATED, écoutés, sont validés",
            style.id()
        );
        let t = style.tempo();
        assert!(t.min <= t.default && t.default <= t.max, "{}", style.id());
    }
}

#[test]
fn every_loop_has_the_declared_tracks_and_no_known_mistake() {
    for style in catalogue() {
        for seed in 0..100 {
            let energy = [15, 50, 85][usize::try_from(seed % 3).unwrap_or_default()];
            let r = loop_of(style, seed, energy);
            let keys: Vec<TrackKey> = r.tracks.iter().map(|(k, _)| *k).collect();
            assert_eq!(keys, style.tracks(style.version()), "{}", style.id());
            let c = code(style, seed, energy, style.tempo().default);
            // Le rap UK underground rejoue de vrais morceaux : certains bouclent sur deux mesures, « Prague » roule
            // beaucoup sa charleston (voir `critic.rs`).
            let as_recorded = |i: &String| {
                style.id() == "ukunder" && (i.starts_with("les quatre cellules") || i.starts_with("hat : "))
            };
            let found: Vec<String> = issues(&r).into_iter().filter(|i| !as_recorded(i)).collect();
            assert_eq!(found, Vec::<String>::new(), "{c}");
        }
    }
}

#[test]
fn the_same_code_gives_the_same_midi() {
    for style in catalogue() {
        let (a, b) = (loop_of(style, 4, 60), loop_of(style, 4, 60));
        assert_eq!(rhythm_midi(&a, None).ok(), rhythm_midi(&b, None).ok(), "{}", style.id());
    }
}

#[test]
fn every_tempo_of_the_range_is_accepted() {
    for style in catalogue() {
        let t = style.tempo();
        for tempo in [t.min, t.default, t.max] {
            let c = code(style, 1, 50, tempo);
            assert!(parse_code(&c).is_ok(), "{c}");
        }
        assert!(parse_code(&code(style, 1, 50, t.max + 1)).is_err(), "{}", style.id());
    }
}

#[test]
fn the_bass_track_is_there_only_when_the_spec_has_a_bass() {
    for style in catalogue() {
        let Style::World(w) = style else { continue };
        let spec = w.meta().spec(style.version());
        let has = style.tracks(style.version()).contains(&TrackKey::Bass808);
        assert_eq!(has, spec.bass != Bass::None, "{}", style.id());
        assert!((50..=75).contains(&spec.swing), "{}", style.id());
        assert!(!spec.degrees.is_empty(), "{}", style.id());
    }
}
