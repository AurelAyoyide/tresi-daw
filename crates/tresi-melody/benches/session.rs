//! La vitesse de chaque étape d'une boucle, style par style : le rythme, l'harmonie, la basse, la mélodie principale
//! (8 candidates écrites et notées) et les couches. `cargo bench -p tresi-melody` ; la vérification les lance aussi et
//! écrit leurs temps dans son résumé.
#![allow(missing_docs, reason = "les points d'entrée générés par divan")]

use divan::{Bencher, black_box};
use tresi_core::rng::Seed;
use tresi_harmony::{HarmonyPlan, plan};
use tresi_melody::bass::shared_bass;
use tresi_melody::ensemble::ensemble;
use tresi_melody::lead::lead;
use tresi_melody::support::Ctx;
use tresi_rhythm::{Rhythm, Style as RhythmStyle, generate, parse_code};
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::StyleId;

fn main() {
    divan::main();
}

/// Les styles mesurés, chacun avec son moteur de rythme.
const STYLES: [(StyleId, RhythmStyle); 6] = [
    (StyleId::UkDrill, RhythmStyle::UkDrill),
    (StyleId::BoomBap, RhythmStyle::BoomBap),
    (StyleId::Trap, RhythmStyle::Trap),
    (StyleId::HoodTrap, RhythmStyle::HoodTrap),
    (StyleId::SuperTrap, RhythmStyle::SuperTrap),
    (StyleId::Rage, RhythmStyle::Rage),
];

/// Les noms montrés dans les résultats, dans l'ordre de [`STYLES`].
const NAMES: [&str; 6] = ["ukdrill", "boombap", "trap", "hoodtrap", "supertrap", "rage"];

/// La place du style `name` dans [`STYLES`].
fn index_of(name: &str) -> usize {
    NAMES.iter().position(|n| *n == name).expect("un style mesuré")
}

/// Une boucle d'écoute du style : son rythme, sa demande et son harmonie.
fn setup(index: usize) -> (StyleId, Rhythm, Request, HarmonyPlan) {
    let (id, rs) = STYLES[index];
    let style = id.style();
    let code = format!("{}-{}-7919-{}-50-5", rs.id(), rs.version(), style.groove.default_tempo);
    let rhythm = generate(&parse_code(&code).expect("code de rythme"));
    let request = Request {
        style: StyleName::new(style.name).expect("nom"),
        seed: Seed::new(7_919).expect("graine"),
        key: None,
        energy: Amount::MIDDLE,
        ambiance: Amount::MIDDLE,
        start: StartFrom::Melody,
        chords: ChordSource::Automatic,
    };
    let harmony = plan(style, &request, rhythm.groove).expect("harmonie");
    (id, rhythm, request, harmony)
}

#[divan::bench(args = NAMES)]
fn rhythm(bencher: Bencher, name: &str) {
    let index = index_of(name);
    let (id, rs) = STYLES[index];
    let tempo = id.style().groove.default_tempo;
    let code = parse_code(&format!("{}-{}-7919-{tempo}-50-5", rs.id(), rs.version())).expect("code de rythme");
    bencher.bench(|| generate(black_box(&code)));
}

#[divan::bench(args = NAMES)]
fn harmony(bencher: Bencher, name: &str) {
    let index = index_of(name);
    let (id, rhythm, request, _) = setup(index);
    bencher.bench(|| plan(id.style(), black_box(&request), rhythm.groove));
}

#[divan::bench(args = NAMES)]
fn bass(bencher: Bencher, name: &str) {
    let index = index_of(name);
    let (_, rhythm, _, harmony) = setup(index);
    bencher.bench(|| shared_bass(black_box(&rhythm), &harmony.harmony));
}

#[divan::bench(args = NAMES)]
fn melody(bencher: Bencher, name: &str) {
    let index = index_of(name);
    let (id, rhythm, request, harmony) = setup(index);
    bencher.bench(|| {
        lead(
            id.style(),
            black_box(&request),
            rhythm.groove,
            &rhythm.drums(),
            &harmony.harmony,
            harmony.melody_scale,
        )
    });
}

#[divan::bench(args = NAMES)]
fn layers(bencher: Bencher, name: &str) {
    let index = index_of(name);
    let (id, rhythm, request, harmony) = setup(index);
    let melody = lead(
        id.style(),
        &request,
        rhythm.groove,
        &rhythm.drums(),
        &harmony.harmony,
        harmony.melody_scale,
    )
    .expect("mélodie");
    let cx = Ctx {
        style: id.style(),
        request: &request,
        groove: rhythm.groove,
        harmony: &harmony.harmony,
        melody_scale: harmony.melody_scale,
    };
    bencher.bench(|| ensemble(black_box(&cx), &melody));
}
