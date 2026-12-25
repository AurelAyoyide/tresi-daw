//! La mélodie entend la batterie : sur les vraies boucles de chaque style, elle attaque plus souvent avec un kick que
//! la même mélodie écrite sans batterie ; la snare ne change rien (`docs/mesures/BILLBOARD.md`).

use tresi_core::rng::Seed;
use tresi_core::time::STEP_TICKS;
use tresi_harmony::plan;
use tresi_melody::lead::lead;
use tresi_rhythm::{Rhythm, Style as RhythmStyle, TrackKey, generate, parse_code};
use tresi_session::drums::Drums;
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

/// Les pas où frappe une piste de `rhythm`.
fn steps(rhythm: &Rhythm, keys: &[TrackKey]) -> Vec<u32> {
    keys.iter()
        .filter_map(|&k| rhythm.track(k))
        .flatten()
        .map(|n| n.start_tick / STEP_TICKS)
        .collect()
}

/// Combien d'attaques de `lead` tombent sur un pas de `on` (au pas le plus proche, le jeu en arrière du temps compris).
fn landing(lead: &Layer, on: &[u32]) -> usize {
    lead.notes()
        .iter()
        .filter(|n| on.contains(&((n.start + STEP_TICKS / 2) / STEP_TICKS)))
        .count()
}

/// La demande d'une graine, au milieu de l'Énergie et de l'ambiance.
fn request(name: &str, seed: u64) -> Request {
    Request {
        style: StyleName::new(name).expect("nom"),
        seed: Seed::new(seed).expect("graine"),
        key: None,
        energy: Amount::MIDDLE,
        ambiance: Amount::MIDDLE,
        start: StartFrom::Melody,
        chords: ChordSource::Automatic,
    }
}

/// Les attaques sur un kick et sur une snare, avec la batterie puis sans, sur 12 boucles de chaque style.
fn tally() -> [usize; 4] {
    let mut out = [0; 4];
    for (id, rs) in STYLES {
        let style = id.style();
        for seed in 0..12_u64 {
            let code = format!(
                "{}-{}-{seed}-{}-50-0",
                rs.id(),
                rs.version(),
                style.groove.default_tempo
            );
            let rhythm = generate(&parse_code(&code).expect("code"));
            let request = request(style.name, seed);
            let harmony = plan(style, &request, rhythm.groove).expect("harmonie");
            let write = |drums: &Drums| {
                lead(
                    style,
                    &request,
                    rhythm.groove,
                    drums,
                    &harmony.harmony,
                    harmony.melody_scale,
                )
                .expect("mélodie")
            };
            let (heard, alone) = (write(&rhythm.drums()), write(&Drums::none()));
            let kicks = steps(&rhythm, &[TrackKey::Kick]);
            let snares = steps(&rhythm, &[TrackKey::Snare, TrackKey::Clap]);
            out[0] += landing(&heard, &kicks);
            out[1] += landing(&alone, &kicks);
            out[2] += landing(&heard, &snares);
            out[3] += landing(&alone, &snares);
        }
    }
    out
}

#[test]
fn the_melody_leans_a_little_on_the_kick_and_ignores_the_snare() {
    let [kick_heard, kick_alone, snare_heard, snare_alone] = tally();
    eprintln!("kicks {kick_heard} / {kick_alone}, snares {snare_heard} / {snare_alone}");
    assert!(
        kick_heard > kick_alone,
        "kicks : {kick_heard} avec la batterie, {kick_alone} sans"
    );
    assert!(
        snare_heard * 10 > snare_alone * 8 && snare_heard * 10 < snare_alone * 12,
        "snares : {snare_heard} avec la batterie, {snare_alone} sans (la snare ne doit rien changer)"
    );
}
