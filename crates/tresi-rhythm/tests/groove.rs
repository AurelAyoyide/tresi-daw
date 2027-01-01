//! La batterie joue le groove commun : celui que la mélodie lira. Si ces tests passent, une mélodie posée sur les
//! appuis du groove tombe avec la batterie.

use tresi_rhythm::world::{World, mix, model};
use tresi_rhythm::{Rhythm, Style, TrackKey, generate, parse_code};
use tresi_session::groove::{Accent, Feel, Swing, Tempo};

fn loops(style: Style) -> Vec<(String, Rhythm)> {
    let range = style.tempo();
    style
        .accepted_versions()
        .iter()
        .flat_map(|&v| (0..30_u32).map(move |seed| (v, seed)))
        .map(|(v, seed)| {
            let tempo = range.min + (seed * 11) % (range.max - range.min + 1);
            let code = format!(
                "{}-{v}-{}-{tempo}-{}-{}",
                style.id(),
                seed * 104_729 + 3,
                (seed * 37) % 101,
                seed % 12
            );
            let rhythm = generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")));
            (code, rhythm)
        })
        .collect()
}

/// Les pas de la boucle qui portent le contretemps fort du groove.
fn backbeats(rhythm: &Rhythm) -> Vec<u32> {
    let groove = rhythm.groove;
    (0..groove.loop_steps())
        .filter(|&s| groove.accent(s) == Accent::Backbeat)
        .collect()
}

#[test]
fn every_style_tempo_fits_the_groove() {
    for style in Style::ALL {
        assert!(
            Tempo::new(style.tempo().min).is_ok() && Tempo::new(style.tempo().max).is_ok(),
            "{style:?}"
        );
    }
}

/// Les swings permis à une version : ceux de ses modèles (une version mélangée garde le swing de la source de son
/// kick), sinon celui de la fiche.
fn swings(w: World, version: u32) -> Vec<u32> {
    let mixed = mix::sources(w.meta(), version);
    let models = if mixed.is_empty() {
        model::of(w.meta(), version)
    } else {
        mixed
    };
    if models.is_empty() {
        vec![w.meta().spec(version).swing]
    } else {
        models.iter().map(|m| m.swing).collect()
    }
}

#[test]
fn the_groove_describes_the_loop() {
    for style in Style::ALL {
        for (code, r) in loops(style) {
            let g = r.groove;
            assert_eq!(
                (g.tempo().bpm(), g.bars(), g.loop_ticks()),
                (r.tempo, r.bars, r.loop_ticks),
                "{code}"
            );
            assert_eq!(g.feel(), style.feel(), "{code}");
            if let Style::World(w) = style {
                let version = code
                    .split('-')
                    .nth(1)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(style.version());
                let swings = swings(w, version);
                assert!(
                    swings.contains(&g.swing().percent()),
                    "{code} : le swing de la fiche ou d'un de ses modèles"
                );
                continue;
            }
            let straight = style != Style::BoomBap;
            assert_eq!(
                g.swing() == Swing::STRAIGHT,
                straight,
                "{code} : seul le boom bap swingue"
            );
        }
    }
}

#[test]
fn half_time_styles_feel_at_half_tempo() {
    for style in [Style::UkDrill, Style::Trap, Style::Rage] {
        assert_eq!(style.feel(), Feel::HalfTime);
        let (_, r) = &loops(style)[0];
        assert!((r.groove.felt_tempo() * 2.0 - f64::from(r.tempo)).abs() < 1e-9);
    }
    assert_eq!(Style::BoomBap.feel(), Feel::Normal);
}

#[test]
fn the_backbeat_instrument_plays_every_groove_backbeat() {
    for (style, key) in [
        (Style::Trap, TrackKey::Clap),
        (Style::Rage, TrackKey::Clap),
        (Style::BoomBap, TrackKey::Snare),
    ] {
        for (code, r) in loops(style) {
            let hits = r.track(key).unwrap_or_default();
            for step in backbeats(&r) {
                let at = r.groove.tick_of(f64::from(step));
                assert!(
                    hits.iter().any(|n| (f64::from(n.start_tick) - at).abs() < 0.5),
                    "{code} : rien sur le contretemps fort, pas {step}"
                );
            }
        }
    }
}
