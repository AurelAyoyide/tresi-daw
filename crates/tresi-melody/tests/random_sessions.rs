//! Des sessions tirées au hasard, dans tout ce que l'utilisateur peut demander : n'importe quel style, graine, Énergie,
//! ambiance, tonalité et tempo de sa plage. La basse, la mélodie et les couches s'écrivent sans erreur, chaque note
//! tient dans la boucle, et la même demande rend toujours la même session.

use proptest::prelude::*;
use tresi_core::rng::{SEED_MAX, Seed};
use tresi_harmony::plan;
use tresi_melody::bass::shared_bass;
use tresi_melody::ensemble::ensemble;
use tresi_melody::lead::lead;
use tresi_melody::support::Ctx;
use tresi_rhythm::{Style as RhythmStyle, generate, parse_code};
use tresi_session::layer::Layer;
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;
use tresi_theory::pitch::PitchClass;

/// Une demande tirée au hasard, et le code de rythme du même style et du même tempo.
#[derive(Clone, Debug)]
struct Draw {
    id: StyleId,
    seed: u64,
    energy: u32,
    ambiance: u32,
    key: Option<u8>,
    tempo: u32,
}

/// Le moteur de rythme du style.
fn rhythm_style(id: StyleId) -> RhythmStyle {
    match id {
        StyleId::UkDrill => RhythmStyle::UkDrill,
        StyleId::BoomBap => RhythmStyle::BoomBap,
        StyleId::Trap => RhythmStyle::Trap,
        StyleId::HoodTrap => RhythmStyle::HoodTrap,
        StyleId::SuperTrap => RhythmStyle::SuperTrap,
        StyleId::Rage => RhythmStyle::Rage,
        StyleId::Swag => RhythmStyle::from_prefix("swag").expect("la rythmique swag"),
    }
}

fn draw() -> impl Strategy<Value = Draw> {
    let key = prop_oneof![Just(None), (0..12_u8).prop_map(Some)];
    (0..StyleId::ALL.len(), 0..=SEED_MAX, 0..=100_u32, 0..=100_u32, key).prop_flat_map(
        |(style, seed, energy, ambiance, key)| {
            let id = StyleId::ALL[style];
            let range = rhythm_style(id).tempo();
            (range.min..=range.max).prop_map(move |tempo| Draw {
                id,
                seed,
                energy,
                ambiance,
                key,
                tempo,
            })
        },
    )
}

/// La basse, la mélodie et les couches d'une demande, ou la première erreur.
fn session(d: &Draw) -> Result<(Layer, Layer, Vec<Layer>, u32), String> {
    let style = d.id.style();
    let rs = rhythm_style(d.id);
    let key = d.key.unwrap_or(0);
    let code = format!("{}-{}-{}-{}-{}-{key}", rs.id(), rs.version(), d.seed, d.tempo, d.energy);
    let rhythm = generate(&parse_code(&code).map_err(|e| format!("{code} : {e}"))?);
    let request = Request {
        style: StyleName::new(style.name).map_err(|e| e.to_string())?,
        seed: Seed::new(d.seed).ok_or("graine")?,
        key: d.key.and_then(PitchClass::new),
        energy: Amount::new(d.energy).map_err(|e| e.to_string())?,
        ambiance: Amount::new(d.ambiance).map_err(|e| e.to_string())?,
        start: StartFrom::Melody,
        chords: ChordSource::Automatic,
    };
    let harmony = plan(style, &request, rhythm.groove).map_err(|e| e.to_string())?;
    let bass = shared_bass(&rhythm, &harmony.harmony).map_err(|e| e.to_string())?;
    let melody = lead(
        style,
        &request,
        rhythm.groove,
        &rhythm.drums(),
        &harmony.harmony,
        harmony.melody_scale,
    )
    .map_err(|e| e.to_string())?;
    let cx = Ctx {
        style,
        request: &request,
        groove: rhythm.groove,
        harmony: &harmony.harmony,
        melody_scale: harmony.melody_scale,
    };
    let layers = ensemble(&cx, &melody).map_err(|e| e.to_string())?;
    Ok((bass, melody, layers, rhythm.groove.loop_ticks()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn any_request_gives_a_whole_session_that_fits_the_loop(d in draw()) {
        let (bass, melody, layers, loop_ticks) = session(&d).map_err(|e| TestCaseError::fail(format!("{d:?} : {e}")))?;
        prop_assert!(!melody.notes().is_empty(), "{d:?} : une mélodie sans note");
        for layer in [&bass, &melody].into_iter().chain(&layers) {
            for note in layer.notes() {
                prop_assert!(note.start < loop_ticks, "{d:?} : {:?} commence hors de la boucle", layer.role());
                prop_assert!(note.length > 0 && note.velocity > 0, "{d:?} : {:?} a une note muette", layer.role());
            }
        }
    }

    #[test]
    fn the_same_request_gives_the_same_session(d in draw()) {
        let first = session(&d).map_err(TestCaseError::fail)?;
        prop_assert_eq!(session(&d).map_err(TestCaseError::fail)?, first);
    }
}

/// Une graine de trap trouvée par la couverture de tests (2026-12-27) : la 808 glissait vers un accord dont aucune
/// note n'était à une octave du glissé ; la note se joue maintenant sans glisser.
#[test]
fn a_glide_out_of_reach_is_dropped() {
    let d = Draw {
        id: StyleId::Trap,
        seed: 6_279_763_252_319_648,
        energy: 49,
        ambiance: 49,
        key: None,
        tempo: 130,
    };
    assert!(session(&d).is_ok(), "{:?}", session(&d).err());
}
