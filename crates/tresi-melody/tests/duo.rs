//! La mélodie et la batterie dans les deux sens : la batterie d'abord garde la boucle du code et la mélodie l'entend ;
//! la mélodie d'abord choisit une batterie qui va au moins aussi bien avec elle, et qu'un vrai code rejoue.

use tresi_core::rng::Seed;
use tresi_harmony::{HarmonyPlan, plan};
use tresi_melody::duo::{fit, pair};
use tresi_melody::lead::lead;
use tresi_rhythm::{Rhythm, RhythmCode, Style as RhythmStyle, generate, parse_code};
use tresi_session::layer::Layer;
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;

const STYLES: [(StyleId, RhythmStyle); 6] = [
    (StyleId::UkDrill, RhythmStyle::UkDrill),
    (StyleId::BoomBap, RhythmStyle::BoomBap),
    (StyleId::Trap, RhythmStyle::Trap),
    (StyleId::HoodTrap, RhythmStyle::HoodTrap),
    (StyleId::SuperTrap, RhythmStyle::SuperTrap),
    (StyleId::Rage, RhythmStyle::Rage),
];

/// Une boucle de chaque style et de chaque graine : son code, sa demande dans l'ordre `start`, son harmonie.
fn cases(start: StartFrom) -> Vec<(StyleId, RhythmCode, Request, HarmonyPlan)> {
    let mut out = Vec::new();
    for (id, rs) in STYLES {
        let style = id.style();
        for seed in 1..9_u64 {
            let text = format!(
                "{}-{}-{seed}-{}-50-0",
                rs.id(),
                rs.version(),
                style.groove.default_tempo
            );
            let code = parse_code(&text).expect("code");
            let request = Request {
                style: StyleName::new(style.name).expect("nom"),
                seed: Seed::new(seed).expect("graine"),
                key: None,
                energy: Amount::MIDDLE,
                ambiance: Amount::MIDDLE,
                start,
                chords: ChordSource::Automatic,
            };
            let harmony = plan(style, &request, generate(&code).groove).expect("harmonie");
            out.push((id, code, request, harmony));
        }
    }
    out
}

fn duo(id: StyleId, code: &RhythmCode, request: &Request, harmony: &HarmonyPlan) -> (Rhythm, Layer) {
    pair(id.style(), request, code, &harmony.harmony, harmony.melody_scale).expect("paire")
}

/// Le code qui rejoue `rhythm`.
fn code_of(rhythm: &Rhythm) -> RhythmCode {
    let text = format!(
        "{}-{}-{}-{}-{}-{}",
        rhythm.style.id(),
        rhythm.engine_version,
        rhythm.seed,
        rhythm.tempo,
        rhythm.energy,
        rhythm.key
    );
    parse_code(&text).expect("code de la batterie choisie")
}

#[test]
fn drums_first_keep_the_loop_of_the_code_and_the_melody_hears_them() {
    for (id, code, request, harmony) in cases(StartFrom::Rhythm) {
        let (rhythm, melody) = duo(id, &code, &request, &harmony);
        assert_eq!(rhythm, generate(&code));
        let heard = lead(
            id.style(),
            &request,
            rhythm.groove,
            &rhythm.drums(),
            &harmony.harmony,
            harmony.melody_scale,
        );
        assert_eq!(Some(melody), heard.ok());
    }
}

#[test]
fn melody_first_picks_drums_that_fit_it_at_least_as_well_and_a_real_code_replays() {
    let (mut chosen, mut plain) = (0.0, 0.0);
    for (id, code, request, harmony) in cases(StartFrom::Melody) {
        let (rhythm, melody) = duo(id, &code, &request, &harmony);
        let base = generate(&code);
        let (with, without) = (fit(&rhythm.drums(), &melody), fit(&base.drums(), &melody));
        assert!(with >= without, "{id:?} : {with} < {without}");
        assert_eq!(
            rhythm.groove, base.groove,
            "{id:?} : la mélodie est écrite sur ce groove"
        );
        assert_eq!(
            generate(&code_of(&rhythm)),
            rhythm,
            "{id:?} : la batterie choisie a son code"
        );
        assert_eq!(
            duo(id, &code, &request, &harmony),
            (rhythm, melody),
            "{id:?} : toujours la même"
        );
        (chosen, plain) = (chosen + with, plain + without);
    }
    assert!(
        chosen > plain,
        "les batteries choisies ({chosen}) vont mieux que celles du code ({plain})"
    );
}
